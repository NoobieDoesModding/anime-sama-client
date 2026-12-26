// User-space front end for the shared console client. Requires an SDL2 port
// with working video, game controller, threads and PCM audio on the target.
#define SDL_MAIN_HANDLED
#include "app.h"
#include "draw.h"
#include <SDL.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

#if defined(ANIME_PS3)
#include <io/pad.h>
#include <sysutil/sysutil.h>
#define TV_PLATFORM "PS3"
#ifndef DATA_DIR
#define DATA_DIR "/dev_hdd0/game/ANSM00001/USRDIR"
#endif
bool ps3_network_start(void);
void ps3_network_stop(void);
#elif defined(ANIME_PS4)
#define TV_PLATFORM "PS4"
#elif defined(ANIME_PS5)
#define TV_PLATFORM "PS5"
#else
#define TV_PLATFORM "Test"
#endif
#ifndef DATA_DIR
#define DATA_DIR "/data/Anime-Sama"
#endif
#define TV_ACCEPT "Croix"
#define TV_BACK "Rond"
#define TV_FAV "Triangle"
#define TV_SEARCH "Carré"
#define TV_HELP "Croix   Ouvrir     Rond   Retour     Carré   Recherche     Triangle   Favoris     L1 / R1   Onglets"
#include "tv.h"

enum { WIDTH = 1280, HEIGHT = 720 };
static uint32_t canvas[WIDTH * HEIGHT];
static Screen display = {.width = WIDTH, .height = HEIGHT, .pitch = WIDTH};
static SDL_Window *window;
static SDL_Renderer *renderer;
static SDL_Texture *texture;
static SDL_AudioDeviceID device;
static SDL_Thread *worker;
static SDL_atomic_t done;
static int (*request)(int, const char **);
static bool quit;

static int SDLCALL run(void *unused) {
    (void)unused;
#ifndef ANIME_FRONTEND_TEST
    if (worker_background()) SDL_SetThreadPriority(SDL_THREAD_PRIORITY_LOW);
#endif
    int result = request(0, NULL);
    SDL_AtomicSet(&done, 1);
    return result;
}

bool worker_start(int (*fn)(int, const char **)) {
    request = fn;
    SDL_AtomicSet(&done, 0);
    worker = SDL_CreateThread(run, "catalogue", NULL);
    return worker != NULL;
}
bool worker_ready(void) { return SDL_AtomicGet(&done) != 0; }
void worker_join(void) {
    SDL_WaitThread(worker, NULL);
    worker = NULL;
}

uint64_t playback_time(void) {
    uint64_t ticks = SDL_GetPerformanceCounter(), hz = SDL_GetPerformanceFrequency();
    return ticks / hz * 1000 + (ticks % hz) * 1000 / hz;
}

void audio_init(void) {
    SDL_AudioSpec spec = {.freq = 48000, .format = AUDIO_S16SYS, .channels = 1, .samples = 1024};
    if (SDL_InitSubSystem(SDL_INIT_AUDIO) == 0)
        device = SDL_OpenAudioDevice(NULL, 0, &spec, NULL, 0);
}
void stop_sound(void) {
    if (device) {
        SDL_PauseAudioDevice(device, 1);
        SDL_ClearQueuedAudio(device);
    }
}
void play_sound(Segment *segment, int length_ms, int ms) {
    if (!device || ms < 0 || ms >= length_ms || length_ms > 30000)
        return;
    stop_sound();
    int end = length_ms * 48;
    if (end > segment->samples)
        end = segment->samples;
    if (end > ms * 48 && !SDL_QueueAudio(device, segment->pcm + ms * 48,
                                         (end - ms * 48) * sizeof *segment->pcm))
        SDL_PauseAudioDevice(device, 0);
}
void audio_close(void) {
    if (device)
        SDL_CloseAudioDevice(device);
    device = 0;
}

bool screen_init(void) {
    pixels = canvas;
    surface = &display;
    window = SDL_CreateWindow("Anime-Sama", SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED,
                              WIDTH, HEIGHT, SDL_WINDOW_SHOWN);
    if (!window)
        return false;
    renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_PRESENTVSYNC);
    if (!renderer)
        renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_SOFTWARE);
    if (!renderer)
        return false;
    SDL_RenderSetLogicalSize(renderer, WIDTH, HEIGHT);
    texture = SDL_CreateTexture(renderer, SDL_PIXELFORMAT_RGBA8888, SDL_TEXTUREACCESS_STREAMING,
                                WIDTH, HEIGHT);
    return texture != NULL;
}
void screen_close(void) {
    if (texture) SDL_DestroyTexture(texture);
    if (renderer) SDL_DestroyRenderer(renderer);
    if (window) SDL_DestroyWindow(window);
}

void draw(const App *app, const uint32_t *frame) {
    if (app->mode != MENU && !frame)
        background();
    switch (app->mode) {
    case READER: tv_reader(app); break;
    case MENU: menu(app, false); break;
    case KEYBOARD: keyboard(app, false); break;
    case PLAYER: player(app, false, frame); break;
    default:
        header(app->page->source.title);
        text(32, 287, 1216, 28, INK, app->mode == LOADING ? loading_text(app) : app->message, true);
        text(32, 400, 1216, 26, MINT, "Rond    Retour", true);
    }
    SDL_UpdateTexture(texture, NULL, canvas, WIDTH * sizeof *canvas);
    SDL_RenderClear(renderer);
    SDL_RenderCopy(renderer, texture, NULL, NULL);
    SDL_RenderPresent(renderer);
}

Button touch(const App *app, int x, int y, int *selection) {
    (void)app; (void)x; (void)y; (void)selection;
    return NONE;
}

#if defined(ANIME_PS3)
static void system_event(u64 status, u64 parameter, void *data) {
    (void)parameter;
    (void)data;
    if (status == SYSUTIL_EXIT_GAME)
        quit = true;
}
static Button input(void) {
    static unsigned held;
    sysUtilCheckCallback();
    SDL_PumpEvents();
    padData pad = {0};
    if (ioPadGetData(0, &pad) != 0 || !pad.len)
        return NONE;
    const unsigned keys = pad.BTN_UP | pad.BTN_DOWN << 1 | pad.BTN_LEFT << 2 |
        pad.BTN_RIGHT << 3 | pad.BTN_CROSS << 4 | pad.BTN_CIRCLE << 5 |
        pad.BTN_SQUARE << 6 | pad.BTN_TRIANGLE << 7 | pad.BTN_L1 << 8 |
        pad.BTN_R1 << 9 | pad.BTN_SELECT << 10;
    static const Button actions[] = {UP, DOWN, LEFT, RIGHT, ACCEPT, BACK, SUBMIT,
                                     ERASE, TAB_LEFT, TAB_RIGHT, TRY_DEMO};
    unsigned pressed = keys & ~held;
    held = keys;
    for (unsigned i = 0; i < sizeof actions / sizeof *actions; i++)
        if (pressed & (1u << i))
            return actions[i];
    return NONE;
}
#else
static SDL_GameController *controller;
static Button input(void) {
    SDL_Event e;
    while (SDL_PollEvent(&e)) {
        if (e.type == SDL_QUIT)
            quit = true;
        if (e.type == SDL_CONTROLLERDEVICEADDED && !controller)
            controller = SDL_GameControllerOpen(e.cdevice.which);
        if (e.type == SDL_CONTROLLERDEVICEREMOVED && controller &&
            !SDL_GameControllerGetAttached(controller)) {
            SDL_GameControllerClose(controller);
            controller = NULL;
        }
        if (e.type != SDL_CONTROLLERBUTTONDOWN)
            continue;
        switch (e.cbutton.button) {
        case SDL_CONTROLLER_BUTTON_DPAD_UP: return UP;
        case SDL_CONTROLLER_BUTTON_DPAD_DOWN: return DOWN;
        case SDL_CONTROLLER_BUTTON_DPAD_LEFT: return LEFT;
        case SDL_CONTROLLER_BUTTON_DPAD_RIGHT: return RIGHT;
        case SDL_CONTROLLER_BUTTON_A: return ACCEPT;
        case SDL_CONTROLLER_BUTTON_B: return BACK;
        case SDL_CONTROLLER_BUTTON_X: return SUBMIT;
        case SDL_CONTROLLER_BUTTON_Y: return ERASE;
        case SDL_CONTROLLER_BUTTON_LEFTSHOULDER: return TAB_LEFT;
        case SDL_CONTROLLER_BUTTON_RIGHTSHOULDER: return TAB_RIGHT;
        case SDL_CONTROLLER_BUTTON_BACK: return TRY_DEMO;
        case SDL_CONTROLLER_BUTTON_START: quit = true; break;
        }
    }
    return NONE;
}
#endif

#ifndef ANIME_FRONTEND_TEST
int main(void) {
    SDL_SetMainReady();
    unsigned flags = SDL_INIT_VIDEO | SDL_INIT_TIMER;
#ifndef ANIME_PS3
    flags |= SDL_INIT_GAMECONTROLLER;
#endif
    if (SDL_Init(flags) != 0 || !screen_init()) {
        screen_close();
        SDL_Quit();
        return 1;
    }
#ifdef ANIME_PS3
    bool network = ps3_network_start();
    sysUtilRegisterCallback(SYSUTIL_EVENT_SLOT0, system_event, NULL);
    ioPadInit(1);
#endif
    mkdir(DATA_DIR, 0777);
    audio_init();
    client_init(DATA_DIR "/list.bin");
    while (!quit) {
        Input event = {.button = input()};
        SDL_Delay(client_step(event, SDL_GetTicks()));
    }
    client_close();
    audio_close();
#ifdef ANIME_PS3
    ioPadEnd();
    sysUtilUnregisterCallback(SYSUTIL_EVENT_SLOT0);
    if (network) ps3_network_stop();
#else
    if (controller) SDL_GameControllerClose(controller);
#endif
    screen_close();
    SDL_Quit();
    return 0;
}
#endif
