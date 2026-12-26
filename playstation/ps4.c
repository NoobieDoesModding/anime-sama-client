#include "app.h"
#include "draw.h"

#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

#define TV_PLATFORM "PS4"
#ifndef DATA_DIR
#define DATA_DIR "/data/Anime-Sama"
#endif
#define TV_ACCEPT "\001"
#define TV_BACK "\002"
#define TV_FAV "\003"
#define TV_SEARCH "\004"
#define TV_DIRECTION "\007"
#define TV_SEEK "\010"
#define TV_HELP TV_ACCEPT "  Ouvrir      " TV_BACK "  Retour      " TV_SEARCH "  Recherche      " TV_FAV "  Favoris      \005 \006  Onglets"
#include "tv.h"

enum { WIDTH = 1920, HEIGHT = 1080 };
static uint32_t canvas[WIDTH * HEIGHT];
static Screen display = {.width = WIDTH, .height = HEIGHT, .pitch = WIDTH};
#include <orbis/Pad.h>
#include <orbis/UserService.h>
static int pad = -1;
static Button input(void) {
    static unsigned held;
    OrbisPadData data = {0};
    if (pad < 0 || scePadReadState(pad, &data) < 0)
        return NONE;
    // Convert the dominant axis to an edge, with hysteresis near the dead zone.
    static unsigned stick_button;
    int x=(int)data.leftStick.x-128, y=(int)data.leftStick.y-128;
    int ax=x<0?-x:x, ay=y<0?-y:y;
    if (!data.connected || (ax<45 && ay<45)) stick_button=0;
    else if (ax>78 || ay>78)
        stick_button = ax>ay ? (x<0 ? ORBIS_PAD_BUTTON_LEFT : ORBIS_PAD_BUTTON_RIGHT)
                             : (y<0 ? ORBIS_PAD_BUTTON_UP : ORBIS_PAD_BUTTON_DOWN);
    data.buttons |= stick_button;
    unsigned pressed = data.buttons & ~held;
    held = data.buttons;
    if (pressed & ORBIS_PAD_BUTTON_UP) return UP;
    if (pressed & ORBIS_PAD_BUTTON_DOWN) return DOWN;
    if (pressed & ORBIS_PAD_BUTTON_LEFT) return LEFT;
    if (pressed & ORBIS_PAD_BUTTON_RIGHT) return RIGHT;
    if (pressed & ORBIS_PAD_BUTTON_CROSS) return ACCEPT;
    if (pressed & ORBIS_PAD_BUTTON_CIRCLE) return BACK;
    if (pressed & ORBIS_PAD_BUTTON_SQUARE) return SUBMIT;
    if (pressed & ORBIS_PAD_BUTTON_TRIANGLE) return ERASE;
    if (pressed & ORBIS_PAD_BUTTON_L1) return TAB_LEFT;
    if (pressed & ORBIS_PAD_BUTTON_R1) return TAB_RIGHT;
    if (pressed & ORBIS_PAD_BUTTON_OPTIONS) return TRY_DEMO;
    return NONE;
}
Button touch(const App *app, int x, int y, int *selection) {
    (void)app; (void)x; (void)y; (void)selection;
    return NONE;
}


#include <orbis/libkernel.h>
#include <orbis/VideoOut.h>
#include <orbis/AudioOut.h>
#include <stdatomic.h>

static int video, audio = -1;
static void *buffers[2];
static OrbisPthread worker, speaker;
static atomic_bool done, silent;
static int (*request)(int, const char **);

static void *run(void *arg) {
    request(0, NULL);
    atomic_store(&done, true);
    return NULL;
}
bool worker_start(int (*fn)(int, const char **)) {
    request = fn;
    atomic_store(&done, false);
    return !scePthreadCreate(&worker, NULL, run, NULL, "catalogue");
}
bool worker_ready(void) { return atomic_load(&done); }
void worker_join(void) { scePthreadJoin(worker, NULL); }
uint64_t playback_time(void) { return sceKernelGetProcessTime() / 1000; }

// Join the audio thread before the shared player releases the segment.
static const int16_t *pcm;
static int remaining;
static bool playing;
static void *output(void *arg) {
    while (remaining > 0 && !atomic_load(&silent)) {
        int16_t block[1024 * 2] = {0};
        int n = remaining > 1024 ? 1024 : remaining;
        for (int i = 0; i < n; i++)
            block[i*2] = block[i*2+1] = pcm[i];
        if (sceAudioOutOutput(audio, block) < 0) break;
        pcm += n;
        remaining -= n;
    }
    return NULL;
}
void stop_sound(void) {
    if (!playing) return;
    atomic_store(&silent, true);
    scePthreadJoin(speaker, NULL);
    playing = false;
}
void play_sound(Segment *segment, int length_ms, int ms) {
    stop_sound();
    if (audio < 0 || ms < 0 || ms >= length_ms || length_ms > 30000) return;
    int end = length_ms * 48;
    if (end > segment->samples) end = segment->samples;
    remaining = end - ms * 48;
    if (remaining <= 0) return;
    pcm = segment->pcm + ms * 48;
    atomic_store(&silent, false);
    playing = !scePthreadCreate(&speaker, NULL, output, NULL, "audio");
}

bool screen_init(void) {
    pixels = canvas;
    surface = &display;
    video = sceVideoOutOpen(ORBIS_VIDEO_USER_MAIN, ORBIS_VIDEO_OUT_BUS_MAIN, 0, NULL);
    off_t addr;
    size_t stride = (sizeof canvas + 0x3fff) & ~(size_t)0x3fff;
    size_t bytes = stride * 2;
    if (video < 0 || sceKernelAllocateDirectMemory(0, sceKernelGetDirectMemorySize(),
        bytes, 0x4000, 3, &addr) ||
        sceKernelMapDirectMemory(buffers, bytes, 0x33, 0, addr, 0x4000)) return false;
    buffers[1] = (char *)buffers[0] + stride;
    OrbisVideoOutBufferAttribute attr;
    sceVideoOutSetBufferAttribute(&attr, 0x80000000, 1, 0, WIDTH, HEIGHT, WIDTH);
    return !sceVideoOutRegisterBuffers(video, 0, buffers, 2, &attr);
}
void draw(const App *app, const uint32_t *frame) {
    if (app->mode != MENU && app->mode != BOOT && !frame)
        background();
    switch (app->mode) {
    case READER: tv_reader(app); break;
    case BOOT: boot(app->boot_ms, false); break;
    case MENU: menu(app, false); break;
    case KEYBOARD: keyboard(app, false); break;
    case PLAYER: player(app, false, frame); break;
    default:
        header(app->page->source.title);
        text(32, 287, 1216, 28, INK, app->mode == LOADING ? loading_text(app) : app->message, true);
        text(32, 400, 1216, 26, MINT, TV_BACK "  Retour", true);
    }

    static int64_t frame_id;
    OrbisVideoOutFlipStatus status;
    while (frame_id && !sceVideoOutGetFlipStatus(video, &status) && status.flipArg != frame_id)
        sceKernelUsleep(1000);
    int index = frame_id & 1;
    uint32_t *dst = buffers[index];
    for (int i = 0; i < WIDTH * HEIGHT; i++)
        dst[i] = 0xff000000 | (canvas[i] >> 8);
    if (!sceVideoOutSubmitFlip(video, index, ORBIS_VIDEO_OUT_FLIP_VSYNC, frame_id + 1))
        frame_id++;
}

int main(void) {
    int user;
    sceUserServiceInitialize(NULL);
    scePadInit();
    if (sceUserServiceGetInitialUser(&user) || !screen_init()) return 1;
    pad = scePadOpen(user, ORBIS_PAD_PORT_TYPE_STANDARD, 0, NULL);
    if (pad < 0) return 1;
    sceAudioOutInit();
    audio = sceAudioOutOpen(user, ORBIS_AUDIO_OUT_PORT_TYPE_MAIN, 0, 1024, 48000,
                           ORBIS_AUDIO_OUT_PARAM_FORMAT_S16_STEREO);
    mkdir(DATA_DIR, 0777);
    client_init(DATA_DIR "/list.bin");
    for (;;) {
        Input event = {.button = input()};
        sceKernelUsleep(1000 * client_step(event, playback_time()));
    }
}
