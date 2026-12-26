// Build with cc -Iwiiu switch/tests/touch.c
#include "../touch.h"
#include <assert.h>
#include <stdio.h>

int visible(const App *a, int i) {
    if (i == 0 && a->page->featured)
        return a->hero;
    int n = a->page->featured ? a->page->featured + i - 1 : i;
    return n < a->page->count ? n : -1;
}

int main(void) {
    Gesture g = {0};
    sample_touch(&g, 1, 0, 100, 100, NONE);
    Input tap = sample_touch(&g, 0, 0, 0, 0, NONE);
    assert(tap.touch && tap.x == 100 && tap.y == 100);
    assert(!sample_touch(&g, 0, 0, 0, 0, NONE).touch);
    sample_touch(&g, 1, 1, 500, 300, NONE);
    sample_touch(&g, 1, 1, 500, 100, NONE);
    assert(sample_touch(&g, 0, 0, 0, 0, NONE).button == NEXT);
    sample_touch(&g, 2, 1, 200, 200, NONE);
    sample_touch(&g, 1, 1, 200, 200, NONE);
    assert(!sample_touch(&g, 0, 0, 0, 0, NONE).touch);
    Page page = {.count = 6, .featured = 3};
    App app = {.page = &page, .hero = 2};
    int n = -1;
    assert(touch(&app, 70, 355, &n) == TAB_3);
    assert(touch(&app, 920, 60, &n) == FIND);
    assert(touch(&app, 402, 280, &n) == ACCEPT && n == 2);
    assert(touch(&app, 516, 520, &n) == ACCEPT && n == 4);
    assert(touch(&app, 1100, 520, &n) == NONE);
    page.featured = 0;
    assert(touch(&app, 300, 322, &n) == ACCEPT && n == 2);
    assert(touch(&app, 300, 321, &n) == NONE);
    app.mode = KEYBOARD;
    for (int i = 0; i < 40; ++i)
        assert(touch(&app, 90 + i % 10 * 112, 245 + i / 10 * 86, &n) == ACCEPT && i == n);
    assert(touch(&app, 1200, 245, &n) == NONE);
    app.mode = READER;
    assert(touch(&app, 120, 310, &n) == LEFT);
    assert(touch(&app, 600, 310, &n) == ACCEPT);
    assert(touch(&app, 1100, 310, &n) == RIGHT);
    assert(touch(&app, 1100, 10, &n) == BACK);
    app.mode = PLAYER;
    app.paused = true;
    assert(touch(&app, 120, 667, &n) == ACCEPT);
    assert(touch(&app, 330, 667, &n) == LEFT);
    assert(touch(&app, 470, 667, &n) == RIGHT);
    assert(touch(&app, 1160, 667, &n) == BACK);
    assert(touch(&app, 110, 40, &n) == BACK);
    assert(touch(&app, 150, 300, &n) == LEFT);
    assert(touch(&app, 555, 300, &n) == ACCEPT);
    assert(touch(&app, 1100, 300, &n) == RIGHT);
    puts("Switch touch tests passed");
}
