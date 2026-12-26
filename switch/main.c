// Homebrew runtime using libnx, the common console catalogue and software decoder.
#include "app.h"
#include "draw.h"
#include <switch.h>
#include <stdio.h>
#include <malloc.h>
#include <stdatomic.h>
#include <sys/stat.h>

#define TV_PLATFORM "Switch"
#define TV_FAV "Y"
#define TV_SEARCH "X"
#define TV_HELP "A    Ouvrir     B    Retour     X    Recherche     Y    Ma liste     L / R    Onglets     +    Quitter"
#include "tv.h"
#include "touch.h"

static Framebuffer fb;
static uint32_t canvas[1280 * 720];
static Screen display = {.width = 1280, .height = 720, .pitch = 1280};
static Thread worker;
static atomic_bool ready;
static int (*task)(int, const char **);
static void run(void *unused) {
    (void)unused;
    task(0, NULL);
    atomic_store(&ready, true);
}
bool worker_start(int (*fn)(int, const char **)) {
    task = fn;
    atomic_store(&ready, false);
    if (R_FAILED(threadCreate(&worker, run, NULL, NULL, 1024 * 1024, worker_background() ? 0x34 : 0x31, -2)))
        return false;
    if (R_SUCCEEDED(threadStart(&worker)))
        return true;
    threadClose(&worker);
    return false;
}
bool worker_ready(void) { return atomic_load(&ready); }
void worker_join(void) {
    threadWaitForExit(&worker);
    threadClose(&worker);
}

uint64_t playback_time(void) { return armTicksToNs(armGetSystemTick()) / 1000000; }

static AudioOutBuffer wave;
static bool audio_ready;
void audio_init(void) {
    if (R_FAILED(audoutInitialize()))
        return;
    wave.buffer_size = (48000 * 30 * 4 + 4095) & ~4095;
    wave.buffer = memalign(4096, wave.buffer_size);
    audio_ready = wave.buffer && R_SUCCEEDED(audoutStartAudioOut());
    if (!audio_ready) {
        free(wave.buffer);
        audoutExit();
    }
}
void stop_sound(void) {
    if (!audio_ready)
        return;
    bool flushed = false;
    audoutFlushAudioOutBuffers(&flushed);
    AudioOutBuffer *released;
    u32 count;
    audoutGetReleasedAudioOutBuffer(&released, &count);
}
void play_sound(Segment *segment, int length_ms, int ms) {
    if (!audio_ready || ms >= length_ms)
        return;
    bool busy = true;
    if (R_FAILED(audoutContainsAudioOutBuffer(&wave, &busy)) || busy)
        return;
    int16_t *samples = wave.buffer;
    int frames = (length_ms - ms) * 48;
    for (int i = 0; i < frames; i++)
        samples[2*i] = samples[2*i+1] = segment->pcm[ms*48+i];
    wave.data_size = frames * 4;
    audoutAppendAudioOutBuffer(&wave);
}
void audio_close(void) {
    if (audio_ready) {
        audoutStopAudioOut();
        audoutExit();
        free(wave.buffer);
    }
}

bool screen_init(void) {
    surface = &display;
    pixels = canvas;
    return R_SUCCEEDED(framebufferCreate(&fb, nwindowGetDefault(), 1280, 720, PIXEL_FORMAT_RGBA_8888, 2)) &&
           R_SUCCEEDED(framebufferMakeLinear(&fb));
}
void screen_close(void) { framebufferClose(&fb); }
void draw(const App *app, const uint32_t *frame) {
    if (app->mode != MENU && app->mode != BOOT && !frame)
        background();
    switch (app->mode) {
    case READER: tv_reader(app); break;
    case BOOT: boot(app->boot_ms, false); break;
    case MENU:
        menu(app, false);
        box(14, 440, 206, 68, PALE);
        box(14, 516, 206, 68, PALE);
        text(14, 457, 206, 23, PRIMARY, "B   Retour", true);
        text(14, 533, 206, 23, PRIMARY, "Y   Favoris +/-", true);
        break;
    case KEYBOARD:
        keyboard(app, false);
        box(80, 602, 1114, 76, PANEL);
        text(80, 622, 1114, 26, INK, "B    Retour", true);
        break;
    case PLAYER:
        player(app, false, frame);
        break;
    default:
        header(app->page->source.title);
        text(32, 287, 1216, 28, INK, app->mode == LOADING ? loading_text(app) : app->message, true);
        text(32, 400, 1216, 26, MINT, "B    Retour", true);
    }
    u32 stride;
    u8 *buf = framebufferBegin(&fb, &stride);
    for (int y = 0; y < 720; y++) {
        u32 *line = (u32 *)(buf + y * stride);
        for (int x = 0; x < 1280; x++)
            line[x] = __builtin_bswap32(canvas[y*1280+x]);
    }
    framebufferEnd(&fb);
}
static Button controls(u64 keys) {
    static const struct { u64 mask; Button action; } map[] = {
        {HidNpadButton_A, ACCEPT}, {HidNpadButton_B, BACK}, {HidNpadButton_X, SUBMIT},
        {HidNpadButton_Y, ERASE}, {HidNpadButton_AnyUp, UP}, {HidNpadButton_AnyDown, DOWN},
        {HidNpadButton_AnyLeft, LEFT}, {HidNpadButton_AnyRight, RIGHT},
        {HidNpadButton_L, TAB_LEFT}, {HidNpadButton_R, TAB_RIGHT}, {HidNpadButton_Minus, TRY_DEMO}
    };
    for (unsigned i = 0; i < sizeof map / sizeof *map; i++)
        if (keys & map[i].mask)
            return map[i].action;
    return NONE;
}
int main(void) {
    PadState pad;
    padConfigureInput(1, HidNpadStyleSet_NpadStandard);
    padInitializeDefault(&pad);
    hidInitializeTouchScreen();
    Gesture gesture = {0};
    if (!screen_init())
        return 1;
    bool network = R_SUCCEEDED(socketInitializeDefault());
    mkdir("sdmc:/switch", 0777);
    mkdir("sdmc:/switch/Anime-Sama", 0777);
    audio_init();
    client_init("sdmc:/switch/Anime-Sama/list.bin");
    while (appletMainLoop()) {
        padUpdate(&pad);
        u64 keys = padGetButtonsDown(&pad);
        if (keys & HidNpadButton_Plus)
            break;
        Input input = {.button = controls(keys)};
        HidTouchScreenState state = {0};
        if (hidGetTouchScreenStates(&state, 1)) {
            HidTouchState t = state.touches[0];
            input = sample_touch(&gesture, state.count, t.finger_id, t.x, t.y, input.button);
        }
        int delay = client_step(input, (unsigned)playback_time());
        svcSleepThread(delay * 1000000LL);
    }
    client_close();
    audio_close();
    if (network)
        socketExit();
    screen_close();
    return 0;
}
