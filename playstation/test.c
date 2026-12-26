#define ANIME_FRONTEND_TEST
#include "main.c"
#include <assert.h>
#include "themes.h"
const ConsoleTheme *ui_theme = themes;

int visible(const App *app, int i) { return -1; }
const uint32_t *cover(const char *url) { return NULL; }
bool saved(const Row *row) { return false; }
static int task(int argc, const char **argv) { return 0; }

int main(void) {
    SDL_SetMainReady();
    SDL_setenv("SDL_VIDEODRIVER", "dummy", 1);
    SDL_setenv("SDL_AUDIODRIVER", "dummy", 1);
    assert(!SDL_Init(SDL_INIT_VIDEO | SDL_INIT_GAMECONTROLLER | SDL_INIT_TIMER));
    assert(screen_init());
    static uint32_t frame[640 * 360];
    FILE *f = fopen("target/playstation/frame.rgba", "rb");
    assert(f && fread(frame, 1, sizeof frame, f) == sizeof frame);
    fclose(f);
    static App app;
    Page page = {0};
    app.page = &page;
    app.mode = MENU;
    for (size_t i = 0; i < sizeof themes / sizeof *themes; i++) {
        ui_theme = &themes[i];
        draw(&app, NULL);
        assert(canvas[0] == themes[i].surface);
        assert(canvas[WIDTH - 1] == themes[i].paper);
        assert(canvas[120 * WIDTH + 50] == themes[i].hero);
    }
    app.mode = PLAYER;
    app.seconds = 5;
    draw(&app, frame);
    for (int y = 0; y < HEIGHT; y++)
        for (int x = 0; x < WIDTH; x++)
            assert(canvas[y * WIDTH + x] == frame[y / 2 * 640 + x / 2]);
    SDL_Event event = {0};
    event.type = SDL_CONTROLLERBUTTONDOWN;
    event.cbutton.button = SDL_CONTROLLER_BUTTON_A;
    assert(SDL_PushEvent(&event) == 1 && input() == ACCEPT);
    assert(worker_start(task));
    worker_join();
    assert(worker_ready());
    audio_init();
    assert(device);
    static int16_t pcm[48000];
    Segment s = {.pcm = pcm, .samples = 48000};
    play_sound(&s, 2000, 100);
    unsigned queued = SDL_GetQueuedAudioSize(device);
    assert(queued && queued <= 43200 * sizeof *pcm);
    stop_sound();
    assert(!SDL_GetQueuedAudioSize(device));
    audio_close();
    screen_close();
    SDL_Quit();
    puts("PlayStation SDL host test passed");
    return 0;
}
