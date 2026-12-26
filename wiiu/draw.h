// Pixel drawing routines shared by the two console frontends.
// Colors in the drawing buffer are packed as 0xRRGGBBAA.
#pragma once
#include <string.h>
#include <stdio.h>
#include "font.h"
#define INK 0xffffffff
#define SOFT 0xe0e2f0ff
#define LILAC (ui_theme->glow)
#define PURPLE (ui_theme->hero)
#define PANEL (blend(ui_theme->hero, 0x000000ff, 90))
#define DARK (blend(ui_theme->hero, 0x000000ff, 155))
#define MINT (ui_theme->glow)

typedef struct {
    uint32_t *base;
    unsigned half, index;
    int pitch, width, height;
} Screen;
static Screen *surface;
static uint32_t *pixels;

// Keep the TV layout in 720p units. Scale edges to avoid seams on adjacent rows.
static inline int ui_px(int n) {
#ifdef PS4
    return n * 3 / 2;
#else
    return n;
#endif
}
static inline void ui_rect(int *x, int *y, int *w, int *h) {
    *w = ui_px(*x + *w) - ui_px(*x);
    *h = ui_px(*y + *h) - ui_px(*y);
    *x = ui_px(*x);
    *y = ui_px(*y);
}

static uint32_t blend(uint32_t a, uint32_t b, unsigned alpha) {
    unsigned inv = 256 - alpha;
    uint32_t rb = (((a >> 8) & 0xff00ff) * inv + ((b >> 8) & 0xff00ff) * alpha) & 0xff00ff00;
    uint32_t g = (((a >> 8) & 0xff00) * inv + ((b >> 8) & 0xff00) * alpha) & 0xff0000;
    return rb | g | 255;
}

static void box(int x, int y, int w, int h, uint32_t color) {
    ui_rect(&x, &y, &w, &h);
    static const int inset[] = {9, 6, 5, 4, 3, 2, 1, 1, 1, 0};
    for (int j = 0; j < h; j++) {
        int edge = j < h / 2 ? j : h - 1 - j;
        int skip = edge < 10 ? inset[edge] : 0;
        uint32_t *line = pixels + (y + j) * surface->pitch + x;
        for (int i = skip; i < w - skip; i++)
            line[i] = color;
    }
}

static void background(void) {
    for (int j = 0; j < surface->height; j++) {
        uint32_t c = blend(ui_theme->hero, DARK, j * 256 / surface->height);
        uint32_t *line = pixels + j * surface->pitch;
        for (int i = 0; i < surface->width; i++)
            line[i] = c;
    }
}

static unsigned letter(const unsigned char **str) {
    unsigned code = *(*str)++;
    if (code < 128)
        return code;
    if ((code == 194 || code == 195) && (**str & 192) == 128)
        return (code - 194) * 64 + (*(*str)++ & 63) + 128;
    while ((**str & 192) == 128)
        (*str)++;
    return '?';
}

// Coordinates are in pixels. Measure and draw with identical advances.
static bool display_font;
#ifdef PS4
#include "buttons.h"
#endif
static int text_step(unsigned code, int size) {
#ifdef PS4
    if (code >= 1 && code <= 8)
        return (code == 5 || code == 6 ? 44 : 36) * size / 28;
#endif
    return ((display_font ? display_advance : advance)[code] * size + 14) / 28;
}
static int measure(const char *s, int size) {
    const unsigned char *it = (const unsigned char *)s;
    int n = 0;
    while (*it)
        n += text_step(letter(&it), size);
    return n;
}
static void text(int x, int y, int width, int size, uint32_t color, const char *label,
                 bool center) {
    ui_rect(&x, &y, &width, &size);
    int length = 0;
    const unsigned char *start = (const unsigned char *)label, *end = start;
    while (*end) {
        const unsigned char *next = end;
        int step = text_step(letter(&next), size);
        if (length + step > width)
            break;
        length += step;
        end = next;
    }
    if (center)
        x += (width - length) / 2;
    while (start < end) {
        unsigned code = letter(&start);
#ifdef PS4
        if (code >= 1 && code <= 8) {
            int w = text_step(code, size), h = size * 36 / 28;
            for (int j = 0; j < h && y + j < surface->height; j++)
                for (int i = 0; i < w && x + i < surface->width; i++) {
                    uint32_t c = buttons[code - 1][j * 36 / h][i * 44 / w];
                    uint32_t *p = pixels + (y + j) * surface->pitch + x + i;
                    *p = blend(*p, c, c & 255);
                }
            x += w;
            continue;
        }
#endif
        for (int j = 0; j < 36 * size / 28; j++) {
            if (y + j >= surface->height)
                break;
            uint32_t *line = pixels + (y + j) * surface->pitch;
            for (int i = 0; i < 32 * size / 28 && x + i < surface->width; i++) {
#ifdef PS4
                const unsigned char (*mask)[64] = (display_font ? display_glyph : glyph)[code];
                int u = i * 56 / size, v = j * 56 / size;
                int u1 = (i * 56 + 28) / size, v1 = (j * 56 + 28) / size;
                unsigned a = (mask[v][u] + mask[v1][u] + mask[v][u1] + mask[v1][u1]) / 4;
#else
                unsigned a = (display_font ? display_glyph : glyph)[code][j * 28 / size][i * 28 / size];
#endif
                if (a)
                    line[x + i] = blend(line[x + i], color, a);
            }
        }
        x += text_step(code, size);
    }
}

#define PAPER (ui_theme->paper)
#define WHITE (ui_theme->surface)
#define TEXT (ui_theme->ink)
#define MUTED (ui_theme->muted)
#define PRIMARY (ui_theme->accent)
#define PALE (ui_theme->panel)
#define LIME (ui_theme->glow)

// Keep portrait pages in their original aspect ratio. Only the visible area
// is sampled, even for long, vertically scrolling chapters.
static inline void scan_draw(const App *a, int width, int height, const char *help) {
    const Scan *s = &a->scan;
    int bar = s->hidden || width < 500 ? 0 : width >= 1280 ? 50 : 40;
    int sw = surface->width, top = ui_px(bar), room = surface->height - 2 * top;
    int w = sw, h = s->height * w / s->width;
    if (!s->zoom && h > room) {
        h = room;
        w = s->width * h / s->height;
    }
    int offset = h > room ? (int)((int64_t)(h - room) * s->scroll / scan_steps(s)) : 0;
    int y0 = top + (h < room ? (room - h) / 2 : 0);
    for (int j = 0; j < surface->height; j++) {
        uint32_t *p = pixels + j * surface->pitch;
        for (int i = 0; i < sw; i++) p[i] = 0x090a0eff;
    }
    // Sample at pixel centres so small lettering survives fit-to-page scaling.
    int column[1920];
    for (int x = 0; x < w; x++) {
        int u = (int)(((int64_t)x * 2 + 1) * s->width * 128 / w) - 128;
        column[x] = u < 0 ? 0 : u > (s->width - 1) * 256 ? (s->width - 1) * 256 : u;
    }
    for (int y = 0; y < room && y < h; y++) {
        int v = (int)(((int64_t)(y + offset) * 2 + 1) * s->height * 128 / h) - 128;
        if (v < 0) v = 0;
        int sy = v >> 8, fy = v & 255;
        const uint8_t *row = s->rgb + sy * s->width * 3;
        const uint8_t *below = sy + 1 < s->height ? row + s->width * 3 : row;
        uint32_t *dst = pixels + (y0 + y) * surface->pitch + (sw - w) / 2;
        for (int x = 0; x < w; x++) {
            int sx = column[x] >> 8, fx = column[x] & 255;
            int l = sx * 3, r = sx + 1 < s->width ? l + 3 : l;
            uint32_t color = 0;
            for (int c = 0; c < 3; c++) {
                int upper = row[l+c] * (256-fx) + row[r+c] * fx;
                int lower = below[l+c] * (256-fx) + below[r+c] * fx;
                color = (color << 8) | ((upper * (256-fy) + lower * fy + 32768) >> 16);
            }
            dst[x] = (color << 8) | 255;
        }
    }
    if (!bar) return;
    char page[50];
    snprintf(page, sizeof page, "%d  /  %d", s->index + 1, s->count);
    int font = bar == 50 ? 21 : 17;
    text(28, 9, width - 260, font, INK, a->playing, false);
    text(width - 180, 9, 152, font, LIME, page, true);
    text(12, height - bar + 10, width - 24, font, SOFT, help, true);
    int end = sw * (s->index + 1) / s->count;
    for (int j = 0; j < ui_px(3); j++)
        for (int x = 0; x < end; x++)
            pixels[(surface->height - top + j) * surface->pitch + x] = LIME;
}

static void fill(int x, int y, int w, int h, uint32_t c) {
    ui_rect(&x, &y, &w, &h);
    for (int j = y; j < y + h; j++) {
        uint32_t *p = pixels + j * surface->pitch + x;
        for (int i = 0; i < w; i++)
            p[i] = c;
    }
}
static inline void progress_rail(const App *a, int x, int y, int w) {
    if (!a->transfer_count) return;
    int amount = (int)(w * a->transfer);
    fill(x,y,w,4,PANEL);
    if (amount) fill(x,y,amount,4,a->transfer_paused ? SOFT : MINT);
    if (amount > 16 && !a->transfer_paused)
        fill(x + (amount-16)*(int)a->phase/1500,y,16,4,INK);
}
static inline void episode_rail(const App *a, const Row *row, int x, int y, int w) {
    if (row->kind == EPISODE && row->number == a->transfer_episode &&
        !strcmp(row->path,a->transfer_path)) progress_rail(a,x,y,w);
}

static void badge(int x, int y, int size) {
    box(x, y, size, size, PURPLE);
    x = ui_px(x);
    y = ui_px(y);
    size = ui_px(size);
    for (int j = 4; j < size - 4; j++)
        for (int i = 4; i < size - 4; i++) {
            uint32_t *p = pixels + (j + y) * surface->pitch + x + i;
            *p = blend(*p, INK, logo[(j - 4) * 64 / (size - 8) * 64 + (i - 4) * 64 / (size - 8)]);
        }
}
static void image(int x, int y, int w, int h, const char *url) {
    const uint32_t *src = cover(url);
    if (!src) {
        box(x, y, w, h, PALE);
        if (h >= 40)
            badge(x + w / 2 - 16, y + h / 2 - 16, 32);
        return;
    }
    ui_rect(&x, &y, &w, &h);
    for (int j = 0; j < h; j++) {
        int d = j < h / 2 ? j : h - 1 - j, skip = d == 0 ? 7 : d < 3 ? 4 : d < 6 ? 1 : 0;
        uint32_t *p = pixels + (y + j) * surface->pitch + x;
#ifdef PS4
        int sy = ((2 * j + 1) * CARD_H * 128 / h) - 128;
        const uint32_t *row = src + (sy >> 8) * CARD_W;
        const uint32_t *next = sy >> 8 < CARD_H - 1 ? row + CARD_W : row;
        for (int i = skip; i < w - skip; i++) {
            int sx = ((2 * i + 1) * CARD_W * 128 / w) - 128;
            int u = sx >> 8, v = u < CARD_W - 1 ? u + 1 : u;
            p[i] = blend(blend(row[u], row[v], sx & 255),
                         blend(next[u], next[v], sx & 255), sy & 255);
        }
#else
        const uint32_t *line = src + (j * CARD_H / h) * CARD_W;
        for (int i = skip; i < w - skip; i++)
            p[i] = line[i * CARD_W / w];
#endif
    }
}
static void wrap(int x, int y, int width, int size, int lines, uint32_t color, const char *s) {
    for (int k = 0; k < lines && *s; k++) {
        const unsigned char *it = (const unsigned char *)s;
        const char *end = s, *space = NULL;
        int n = 0;
        while (*it) {
            if (*it == ' ')
                space = (const char *)it;
            n += (advance[letter(&it)] * size + 14) / 28;
            if (n > width) {
                if (space && space > s)
                    end = space;
                break;
            }
            end = (const char *)it;
        }
        char line[640];
        size_t len = end - s;
        if (!len || len >= sizeof line)
            break;
        memcpy(line, s, len);
        line[len] = 0;
        text(x, y + k * (size + 7), width, size, color, line, false);
        s = end;
        while (*s == ' ')
            s++;
    }
}
