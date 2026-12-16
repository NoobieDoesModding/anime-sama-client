// Pixel drawing routines shared by the two console frontends.
// Colors in the drawing buffer are packed as 0xRRGGBBAA.
#pragma once
#include <string.h>
#include "font.h"
#define INK 0xf6f6ffff
#define SOFT 0xbbc0e0ff
#define LILAC 0xb5a6ffff
#define PURPLE 0x6146dcff
#define PANEL 0x202442ff
#define DARK 0x101329ff
#define MINT 0x61e5cbff

typedef struct {
    uint32_t *base;
    unsigned half, index;
    int pitch, width, height;
} Screen;
static Screen *surface;
static uint32_t *pixels;

static uint32_t blend(uint32_t a, uint32_t b, unsigned alpha) {
    unsigned inv = 256 - alpha;
    uint32_t rb = (((a >> 8) & 0xff00ff) * inv + ((b >> 8) & 0xff00ff) * alpha) & 0xff00ff00;
    uint32_t g = (((a >> 8) & 0xff00) * inv + ((b >> 8) & 0xff00) * alpha) & 0xff0000;
    return rb | g | 255;
}

static void box(int x, int y, int w, int h, uint32_t color) {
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
        uint32_t c = blend(0x202047ff, DARK, j * 256 / surface->height);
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
static int measure(const char *s, int size) {
    const unsigned char *it = (const unsigned char *)s;
    int n = 0;
    while (*it)
        n += ((display_font ? display_advance : advance)[letter(&it)] * size + 14) / 28;
    return n;
}
static void text(int x, int y, int width, int size, uint32_t color, const char *label,
                 bool center) {
    int length = 0;
    const unsigned char *start = (const unsigned char *)label, *end = start;
    while (*end) {
        const unsigned char *next = end;
        int step = ((display_font ? display_advance : advance)[letter(&next)] * size + 14) / 28;
        if (length + step > width)
            break;
        length += step;
        end = next;
    }
    if (center)
        x += (width - length) / 2;
    while (start < end) {
        unsigned code = letter(&start);
        for (int j = 0; j < 36 * size / 28; j++) {
            if (y + j >= surface->height)
                break;
            uint32_t *line = pixels + (y + j) * surface->pitch;
            for (int i = 0; i < 32 * size / 28 && x + i < surface->width; i++) {
                unsigned a =
                    (display_font ? display_glyph : glyph)[code][j * 28 / size][i * 28 / size];
                if (a)
                    line[x + i] = blend(line[x + i], color, a);
            }
        }
        x += ((display_font ? display_advance : advance)[code] * size + 14) / 28;
    }
}

#define PAPER 0xf6f7fcff
#define WHITE 0xffffffff
#define TEXT 0x151938ff
#define MUTED 0x525b82ff
#define PRIMARY 0x493ce0ff
#define PALE 0xe7e9faff
#define LIME 0xe5ff67ff

static void fill(int x, int y, int w, int h, uint32_t c) {
    for (int j = y; j < y + h; j++) {
        uint32_t *p = pixels + j * surface->pitch + x;
        for (int i = 0; i < w; i++)
            p[i] = c;
    }
}
static void badge(int x, int y, int size) {
    box(x, y, size, size, PRIMARY);
    for (int j = 4; j < size - 4; j++)
        for (int i = 4; i < size - 4; i++) {
            uint32_t *p = pixels + (j + y) * surface->pitch + x + i;
            *p = blend(*p, WHITE, logo[(j - 4) * 64 / (size - 8) * 64 + (i - 4) * 64 / (size - 8)]);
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
    for (int j = 0; j < h; j++) {
        int d = j < h / 2 ? j : h - 1 - j, skip = d == 0 ? 7 : d < 3 ? 4 : d < 6 ? 1 : 0;
        uint32_t *p = pixels + (y + j) * surface->pitch + x;
        const uint32_t *line = src + (j * CARD_H / h) * CARD_W;
        for (int i = skip; i < w - skip; i++)
            p[i] = line[i * CARD_W / w];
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
