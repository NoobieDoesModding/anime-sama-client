// Host regression for the 720p TV software renderer. No SDK or GPU required.
#define TV_LAYOUTS 1
#include "app.h"
#include "draw.h"
#include "themes.h"
#include <assert.h>
#include <stdio.h>
#define TV_PLATFORM "Xbox 360"
#define TV_FAV "Y"
#define TV_SEARCH "X"
#define TV_HELP "A   Ouvrir     B   Retour     LB / RB   Onglets"
#include "tv.h"

const ConsoleTheme *ui_theme = themes;
static uint32_t buffer[1280 * 720 + 2], still[640 * 360], art[CARD_W * CARD_H];
const uint32_t *cover(const char *url) { return *url ? art : NULL; }
bool saved(const Row *r) { return r->number == 1; }
int visible(const App *a, int i) { return i < a->page->count ? i : -1; }

int main(void) {
    Screen screen = {.width = 1280, .height = 720, .pitch = 1280};
    surface = &screen;
    pixels = buffer + 1;
    buffer[0] = buffer[1280 * 720 + 1] = 123;
    Row rows[ROWS] = {0};
    for (int i = 0; i < ROWS; i++) {
        strcpy(rows[i].title, "Anime-Sama");
        strcpy(rows[i].image, "test.webp");
    }
    Page page = {.rows = rows, .count = ROWS};
    App a = {.page = &page, .playing = "Série  /  Épisode 11", .duration = 100,
             .seconds = 50, .paused = true};
    boot(1400, false);
    int credit = 0;
    for (int y = 665; y < 705; y++)
        for (int x = 995; x < 1260; x++)
            credit += pixels[y * 1280 + x] != pixels[y * 1280];
    assert(credit > 100);
    for (size_t t = 0; t < sizeof themes / sizeof *themes; t++) {
        ui_theme = themes + t;
        for (int i = 0; i < LAYOUT_COUNT; i++) {
            a.layout = i;
            page.featured = 1;
            page.source.kind = DISCOVER;
            menu(&a, false);
            assert(pixels[710 * 1280 + 500] == ui_theme->paper);
            page.featured = 0;
            page.source.kind = CATALOGUE;
            menu(&a, false);
        }
    }
    player(&a, false, still);
    assert(pixels[618 * 1280 + 640] == 0xff1844ff);
    assert(pixels[618 * 1280 + 680] == 0x77777bff);
    assert(pixels[360 * 1280 + 640] == 0);
    uint8_t stripe[] = {255,0,0, 0,255,0, 0,0,255};
    a.scan = (Scan){.rgb = stripe, .width = 1, .height = 3, .count = 1, .hidden = true};
    tv_reader(&a);
    assert(pixels[0] == 0x090a0eff && pixels[640] == 0xff0000ff);
    a.scan.zoom = true;
    a.scan.scroll = scan_steps(&a.scan);
    tv_reader(&a);
    assert(pixels[720 * 1280 - 1] == 0x0000ffff);
    assert(buffer[0] == 123 && buffer[1280 * 720 + 1] == 123);
    puts("720p boot, themes, layouts and pause passed");
    return 0;
}
