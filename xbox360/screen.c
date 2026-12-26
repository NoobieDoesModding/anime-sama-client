#include "app.h"
#include "draw.h"
#include <stdio.h>
#include <xsdk/gpu.h>
#include <xsdk/log.h>
#include <xsdk/present.h>
#include <xsdk/texture.h>

#define TV_PLATFORM "Xbox 360"
#define TV_FAV "Y"
#define TV_SEARCH "X"
#define TV_HELP                                                                                    \
    "A    Ouvrir       B    Retour / Menu       X    Recherche       Y    Ma liste       LB / RB " \
    "   Onglets"
#include "tv.h"

enum { WIDTH = 1280, HEIGHT = 720 };
static uint32_t canvas[WIDTH * HEIGHT];
static Screen tv = {.width = WIDTH, .height = HEIGHT, .pitch = WIDTH};
static XsdkTexture texture;

bool screen_init(void) {
    uint32_t w, h;
    NTSTATUS status = xsdk_gpu_open();
    if (NT_SUCCESS(status))
        status = xsdk_present_open(XSDK_DISPLAY_720P, 3, 1, &w, &h);
    xsdk_log_write("Anime-Sama: display %08X", (unsigned)status);
    if (!NT_SUCCESS(status) || w != WIDTH || h != HEIGHT)
        return false;
    surface = &tv;
    pixels = canvas;
    return NT_SUCCESS(xsdk_texture_init(&texture, XSDK_FORMAT_A8R8G8B8, WIDTH, HEIGHT, 1, true));
}
void screen_close(void) {
    xsdk_present_close();
    xsdk_gpu_close();
}
static void present(void) {
    uint32_t address;
    if (!NT_SUCCESS(xsdk_present_begin(&address, 300)))
        return;
    // The scanout surface is a tiled texture. Its bytes in memory are B G R A.
    for (unsigned i = 0; i < WIDTH * HEIGHT; i++)
        canvas[i] = __builtin_bswap32(0xff000000u | (canvas[i] >> 8));
    xsdk_texture_attach(&texture, xsdk_present_pixels(address));
    xsdk_texture_upload(&texture, 0, canvas, WIDTH * 4);
    xsdk_present_end();
}
void draw(const App *app, const uint32_t *frame) {
    static int last_mode = -1;
    if ((int)app->mode != last_mode) {
        last_mode = app->mode;
        xsdk_log_write("Anime-Sama: screen %d", last_mode);
    }
    if (app->mode != MENU && app->mode != BOOT && !frame)
        background();
    switch (app->mode) {
    case READER: tv_reader(app); break;
    case BOOT: boot(app->boot_ms, false); break;
    case MENU:
        menu(app, false);
        break;
    case KEYBOARD:
        keyboard(app, false);
        break;
    case PLAYER:
        player(app, false, frame);
        break;
    default:
        header(app->page->source.title);
        text(32, 287, 1216, 28, INK, app->mode == LOADING ? loading_text(app) : app->message, true);
        box(415, 401, 450, 64, PURPLE);
        text(415, 416, 450, 24, INK, "B    Retour", true);
        text(60, 565, 1160, 23, SOFT, "START    Test vidéo hors ligne       BACK    Quitter", true);
        break;
    }
    present();
}
Button touch(const App *app, int x, int y, int *selection) {
    (void)app;
    (void)x;
    (void)y;
    (void)selection;
    return NONE;
}
