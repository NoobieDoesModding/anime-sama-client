#pragma once

// Screen-space fades leave the decoded frame untouched for pause and resume.
static void shade(int y, int height, int from, int to, uint32_t color) {
    int start = ui_px(y), end = ui_px(y + height);
    for (int j = start; j < end; j++) {
        unsigned alpha = from + (to - from) * (j - start) / (end - start);
        uint32_t *p = pixels + j * surface->pitch;
        for (int x = 0; x < surface->width; x++)
            p[x] = blend(p[x], color, alpha);
    }
}

static int fade(int t, int length) {
    if (t <= 0) return 0;
    if (t >= length) return 256;
    int s = t * 256 / length;
    return s * s * (768 - 2 * s) / 65536;
}

static inline void boot(int ms, bool pad) {
    int w = pad ? 854 : 1280, h = pad ? 480 : 720;
    int mid = h / 2, rise = fade(ms, 620), end = fade(ms - 1860, 340);
    uint32_t night = 0x070817ff;
    fill(0, 0, w, h, night);
    int pulse = fade(ms, 850) - fade(ms - 1250, 950);
    for (int j = 0; j < h; j++) {
        int d = j - mid;
        int a = (mid * mid - d * d) * pulse / (mid * mid * 3);
        fill(0, j, w, 1, blend(night, PURPLE, a));
    }
    // The emblem settles first, then a diagonal highlight travels across it.
    int size = ui_px(92 + rise / 8);
    int top = ui_px(mid - 114 + (256 - rise) / 6);
    for (int y = 0; y < size; y++) {
        uint32_t *p = pixels + (top + y) * surface->pitch + (surface->width - size) / 2;
        for (int x = 0; x < size; x++) {
            int sweep = (x + y / 2) * 256 / size - (ms - 540) / 2;
            int light = sweep > -70 && sweep < 70 ? 220 - 3 * (sweep < 0 ? -sweep : sweep) : 0;
            int mask = logo[y * 64 / size * 64 + x * 64 / size];
            p[x] = blend(p[x], blend(INK, LIME, light), mask * rise / 256);
        }
    }
    const char *name = "Anime-Sama";
    int x = (w - measure(name, 54)) / 2;
    for (int i = 0; name[i]; i++) {
        char ch[2] = {name[i], 0};
        int a = fade(ms - 320 - i * 48, 390);
        if (a) text(x, mid + 22 + (256 - a) / 10, 90, 54, blend(night, INK, a), ch, false);
        x += measure(ch, 54);
    }
    int half = fade(ms - 630, 740) * 140 / 256;
    fill(w / 2 - half, mid + 110, half * 2, 3, LIME);
    const char *credit = "NoobieDoesModding";
    text(w - 34 - measure(credit, 20), h - 54, 255, 20, SOFT, credit, false);
    if (end) shade(0, h, end, end, night);
}

static void playback_overlay(const App *a, const char *state) {
    const uint32_t black = 0x000000ff, red = 0xff1844ff;
    shade(0, 156, 235, 0, black);
    shade(498, 222, 0, 245, black);
    char title[sizeof a->playing];
    snprintf(title, sizeof title, "%s", a->playing);
    char *episode = strstr(title, "  /  ");
    if (episode) {
        *episode = 0;
        episode += 5;
    }
    fill(31, 51, 26, 3, INK);
    for (int i = 0; i < 12; i++) {
        fill(30 + i, 51 - i, 4, 3, INK);
        fill(30 + i, 51 + i, 4, 3, INK);
    }
    text(77, 24, 980, 32, INK, title, false);
    text(78, 66, 950, 19, SOFT, episode ? episode : TV_PLATFORM, false);
    text(1050, 35, 202, 20, INK, state, true);

    int pos = a->duration > 0 ? (int)((int64_t)a->seconds * 1216 / a->duration) : 0;
    pos = pos < 0 ? 0 : pos > 1216 ? 1216 : pos;
    fill(32, 616, 1216, 4, 0x77777bff);
    fill(32, 616, pos, 4, red);
    for (int y = -7; y <= 7; y++) {
        int r = 0;
        while ((r+1)*(r+1) + y*y <= 49) r++;
        fill(32 + pos - r, 618 + y, r * 2 + 1, 1, red);
    }
    if (a->paused) {
        for (int x = 0; x < 22; x++) {
            int half = (22 - x) * 2 / 3;
            fill(38 + x, 667 - half, 1, 2 * half + 1, INK);
        }
    } else {
        fill(38, 654, 7, 26, INK);
        fill(52, 654, 7, 26, INK);
    }
    text(82, 652, 172, 23, INK, a->paused ? TV_ACCEPT "  Reprendre" : TV_ACCEPT "  Pause", false);
    text(258, 652, 310, 20, INK, TV_SEEK "   -10 s  /  +10 s", false);
    char clock_text[48];
    snprintf(clock_text, sizeof clock_text, "%02d:%02d   /   %02d:%02d",
             a->seconds / 60, a->seconds % 60, a->duration / 60, a->duration % 60);
    text(540, 652, 260, 22, INK, clock_text, true);
    text(1080, 652, 168, 22, INK, TV_BACK "  Retour", true);
}
