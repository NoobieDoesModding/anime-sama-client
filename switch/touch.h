#pragma once
#include "app.h"

// Sample in the same 1280x720 coordinate space as tv.h. A gesture produces
// at most one action. Ignore multiple contacts until all fingers are lifted.
typedef struct {
    bool down, cancelled;
    int x, y, dx, dy;
    unsigned finger;
} Gesture;

static Input sample_touch(Gesture *g, int count, unsigned finger, int x, int y, Button key) {
    Input input = {.button = key};
    if (count) {
        if (!g->down)
            *g = (Gesture){.down = true, .finger = finger, .x = x, .y = y};
        if (count != 1 || finger != g->finger || key)
            g->cancelled = true;
        g->dx = x - g->x;
        g->dy = y - g->y;
    } else if (g->down) {
        g->down = false;
        if (g->cancelled || key)
            return input;
        int dx = g->dx, dy = g->dy;
        int ax = dx < 0 ? -dx : dx, ay = dy < 0 ? -dy : dy;
        if (ax < 22 && ay < 22)
            return (Input){.touch = true, .x = g->x, .y = g->y};
        if (ax > 65 && ax > ay)
            input.button = dx < 0 ? NEXT : PREV;
        else if (ay > 65 && ay > ax)
            input.button = dy < 0 ? NEXT : PREV;
    }
    return input;
}

Button touch(const App *a, int x, int y, int *selection) {
    if (x < 0 || y < 0 || x >= 1280 || y >= 720)
        return NONE;
    if (a->mode == READER) {
        if (y < 65) return BACK;
        return x < 385 ? LEFT : x > 895 ? RIGHT : ACCEPT;
    }
    if (a->mode == PLAYER) {
        if (x < 200 && y < 100)
            return BACK;
        if (y >= 630 && (a->paused || a->buffering || a->seconds < 4)) {
            if (x < 255) return ACCEPT;
            if (x < 405) return LEFT;
            if (x < 540) return RIGHT;
            if (x >= 1080) return BACK;
        }
        return x < 360 ? LEFT : x >= 920 ? RIGHT : ACCEPT;
    }
    if (a->mode == MESSAGE || a->mode == LOADING)
        return y >= 374 && y < 480 ? BACK : a->mode == MESSAGE ? ACCEPT : NONE;
    if (a->mode == KEYBOARD) {
        if (y >= 602)
            return BACK;
        x -= 80;
        y -= 235;
        if (x < 0 || x >= 1120 || y < 0 || y >= 344 || x % 112 >= 106 || y % 86 >= 80)
            return NONE;
        *selection = y / 86 * 10 + x / 112;
        return ACCEPT;
    }
    if (x < 234) {
        if (y >= 116 && y < 420 && (y - 116) % 76 < 62)
            return TAB_0 + (y - 116) / 76;
        if (y >= 608 && y < 670)
            return TRY_DEMO;
        if (y >= 440 && y < 508)
            return BACK;
        if (y >= 516 && y < 584)
            return FAVOURITE;
        return NONE;
    }
    if (x >= 899 && x < 1242 && y >= 23 && y < 72)
        return FIND;
    const Page *p = a->page;
    int slot;
    if (p->featured) {
        if (x >= 268 && x < 1242 && y >= 92 && y < 392)
            slot = 0;
        else if (x >= 268 && x < 1242 && y >= 464 && y < 658 && (x - 268) % 248 < 231)
            slot = 1 + (x - 268) / 248;
        else
            return NONE;
    } else {
        if (p->source.kind == SERIES && x >= 268 && x < 642 && y >= 316 && y < 382)
            return FAVOURITE;
        if (x < (p->source.kind == SERIES ? 674 : 268) || x >= 1242 ||
            y < 102 || y >= 652 || (y - 102) % 110 >= 98)
            return NONE;
        slot = (y - 102) / 110;
    }
    *selection = visible(a, slot);
    return *selection >= 0 ? ACCEPT : NONE;
}
