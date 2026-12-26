#include "app.h"
#include "draw.h"
#include <coreinit/cache.h>
#include <coreinit/screen.h>
#include <malloc.h>
#include <stdio.h>
#include <string.h>

static Screen screens[] = {{.width = 1280, .height = 720}, {.width = 854, .height = 480}};
bool screen_init(void) {
    OSScreenInit();
    for (int id = 0; id < 2; id++) {
        Screen *s = &screens[id];
        unsigned size = OSScreenGetBufferSizeEx(id);
        s->half = size / 8;
        s->pitch = s->half / s->height;
        if (s->pitch < s->width)
            return false;
        s->base = memalign(0x100, size);
        if (!s->base)
            return false;
        OSScreenSetBufferEx(id, s->base);
        OSScreenEnableEx(id, true);
    }
    return true;
}

void screen_close(void) {
    for (int id = 0; id < 2; id++) {
        OSScreenEnableEx(id, false);
        free(screens[id].base);
    }
    OSScreenShutdown();
}

#define TV_PLATFORM "Wii U"
#define TV_FAV "-"
#define TV_SEARCH "+"
#define TV_HELP "Croix    Naviguer       A    Ouvrir       B    Retour / Menu       -    Ma liste       +    Rechercher"
#include "tv.h"

void draw(const App *app, const uint32_t *frame) {
    for (int id = 0; id < 2; id++) {
        surface = &screens[id];
        pixels = surface->base + surface->index * surface->half;
        if (app->mode != MENU && app->mode != BOOT && (id || !frame))
            background();
        switch (app->mode) {
        case READER:
            if (id) scan_draw(app, 854, 480, "A   Zoom     B   Retour     Gauche / Droite   Pages");
            else tv_reader(app);
            break;
        case BOOT: boot(app->boot_ms, id); break;
        case MENU:
            menu(app, id);
            break;
        case KEYBOARD:
            keyboard(app, id);
            break;
        case PLAYER:
            player(app, id, frame);
            break;
        default:
            header(app->page->source.title);
            text(24, id ? 165 : 290, surface->width - 48, 28, INK,
                 app->mode == LOADING ? loading_text(app) : app->message, true);
            box(surface->width / 2 - 160, id ? 300 : 430, 320, 75, PURPLE);
            text(surface->width / 2 - 160, id ? 319 : 449, 320, 28, INK, "B    Retour", true);
        }
        DCFlushRange(pixels, surface->half * 4);
        OSScreenFlipBuffersEx(id);
        surface->index ^= 1;
    }
}

Button touch(const App *app, int x, int y, int *selection) {
    if (app->mode == READER) return y < 50 ? BACK : x < 280 ? LEFT : x > 570 ? RIGHT : ACCEPT;
    if (app->mode == KEYBOARD && x >= 665 && x < 820 && y >= 6 && y < 54)
        return BACK;
    if (app->mode == KEYBOARD && x >= 27 && x < 827 && y >= 136 && y < 456) {
        if ((x - 27) % 80 >= 74 || (y - 136) % 80 >= 74)
            return NONE;
        *selection = (y - 136) / 80 * 10 + (x - 27) / 80;
        return ACCEPT;
    }
    if (app->mode == MENU) {
        if (y >= 10 && y < 56) {
            static const int x0[] = {22, 147, 216, 286, 502, 711, 838};
            static const Button actions[] = {BACK, PREV, NEXT, FIND, FAVOURITE, TRY_DEMO};
            for (int i = 0; i < 6; i++)
                if (x >= x0[i] && x < x0[i + 1] - 7)
                    return actions[i];
        }
        if (y >= 405 && y < 470 && x >= 28 && x < 828)
            return TAB_0 + (x - 28) / 200;
        if (x < 22 || x >= 832)
            return NONE;
        int index = -1;
        if (app->page->featured) {
            if (y >= 66 && y < 210)
                index = 0;
            if (y >= 252 && y < 398)
                index = 1 + (x - 22) / 205;
        } else if (y >= 68 && y < 393 && (y - 68) % 65 < 59)
            index = (y - 68) / 65;
        if (index >= 0) {
            *selection = visible(app, index);
            if (*selection >= 0)
                return ACCEPT;
        }
        return NONE;
    }
    if (x < 30 || x >= 824)
        return NONE;
    int column = (x - 30) / 268;
    if (app->mode == PLAYER) {
        if (y >= 234 && y < 346 && (x - 30) % 268 < 258)
            return (Button[]){LEFT, ACCEPT, RIGHT}[column];
        if (y >= 366 && y < 446)
            return BACK;
    } else if ((app->mode == LOADING || app->mode == MESSAGE) && x >= 267 && x < 587 && y >= 300 &&
               y < 375)
        return BACK;
    return NONE;
}
