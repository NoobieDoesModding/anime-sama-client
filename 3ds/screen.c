#include "app.h"
#include "draw.h"
#include <3ds.h>
#include <stdio.h>

extern bool sound_available(void);
static Screen top = {.pitch = 400, .width = 400, .height = 240};
static Screen bottom = {.pitch = 320, .width = 320, .height = 240};
static uint32_t canvas[400 * 240];
static const char *names[] = {"Découvrir", "Catalogue", "Hors ligne", "Ma liste", "Test vidéo"};

bool screen_init(void) {
    pixels = canvas;
    return true;
}
void screen_close(void) {}
// The LCD framebuffers store columns bottom to top in BGR order.
static void present(gfxScreen_t id) {
    u8 *dst = gfxGetFramebuffer(id, GFX_LEFT, NULL, NULL);
    for (int x = 0; x < surface->width; x++)
        for (int y = 239; y >= 0; y--) {
            uint32_t color = pixels[y * surface->width + x];
            *dst++ = color >> 8;
            *dst++ = color >> 16;
            *dst++ = color >> 24;
        }
}
// Rotate the decoded frame directly into the LCD buffer. Eight adjacent
// columns share source cache lines, avoiding a full extra RGBA canvas copy.
static void present_video(const uint32_t *frame) {
    u8 *dst = gfxGetFramebuffer(GFX_TOP, GFX_LEFT, NULL, NULL);
    for (int x = 0; x < 400; x += 8) {
        for (int y = 0; y < 240; y++) {
            for (int i = 0; i < 8; i++) {
                uint32_t color = y < 8 || y >= 232 ? DARK : frame[(231 - y) * 400 + x + i];
                u8 *pixel = dst + ((x + i) * 240 + y) * 3;
                pixel[0] = color >> 8;
                pixel[1] = color >> 16;
                pixel[2] = color >> 24;
            }
        }
    }
}

static void key(int x, int y, int w, int h, const char *label, bool active) {
    box(x, y, w, h, active ? PURPLE : PALE);
    text(x, y + (h - 16) / 2, w, 13, active ? INK : PRIMARY, label, true);
}
static void header(const char *title) {
    fill(0, 0, 400, 240, PAPER);
    fill(0, 0, 400, 39, WHITE);
    badge(10, 6, 27);
    text(43, 9, 142, 17, TEXT, "Anime-Sama", false);
    text(191, 11, 193, 14, PRIMARY, title, true);
}
static void feature(const App *a) {
    const Page *p = a->page;
    header(p->source.kind <= LIST ? names[a->tab] : p->source.title);
    if (!p->count) {
        text(12, 99, 376, 17, TEXT,
             a->tab == RECENT ? "Aucun téléchargement." : p->source.kind == HISTORY ? "Aucun épisode visionné" : a->tab == LIST ? "Aucune série enregistrée" : "Choisissez une rubrique", true);
        text(10, 132, 380, 13, MUTED,
             p->source.kind == HISTORY ? "B pour revenir" : a->tab == LIST ? "Y sur une fiche pour l'ajouter" : "A pour réessayer", true);
        return;
    }
    const Row *r = &p->rows[p->selected];
    if (p->source.kind == SERIES) {
        image(10, 49, 163, 92, p->source.image);
        display_font = true;
        text(12, 148, 160, 20, TEXT, p->source.title, false);
        display_font = false;
        text(12, 182, 155, 13, PRIMARY,
             saved(&p->source) ? "Dans ma liste" : "Y   Ajouter à ma liste", false);
        wrap(183, 49, 204, 13, 8, MUTED, p->synopsis);
        text(12, 214, 376, 14, TEXT, r->title, false);
        return;
    }
    if (!*r->image || r->kind == EPISODE) {
        text(16, 87, 368, 21, TEXT, r->title, true);
        text(16, 126, 368, 15, PRIMARY, r->detail, true);
        text(16, 195, 368, 13, MUTED,
             r->kind == EPISODE ? "A   Lancer la lecture" : "A   Ouvrir     B   Retour", true);
        return;
    }
    box(9, 49, 382, 141, PURPLE);
    image(176, 49, 215, 141, r->image);
    for (int j = 0; j < 141; j++) {
        int dx = (141 - j) / 4;
        fill(176, 49 + j, dx + 1, 1, PURPLE);
        fill(176 + dx, 49 + j, 2, 1, INK);
        fill(180 + dx, 49 + j, 2, 1, LIME);
    }
    char info[45];
    bool hero = p->selected < p->featured;
    if (hero)
        snprintf(info, sizeof info, "À L'AFFICHE    %02d / %02d", a->hero + 1, p->featured);
    else
        snprintf(info, sizeof info, "SÉLECTION    %d / %d", p->selected + 1 - p->featured,
                 p->count - p->featured);
    text(19, 60, 159, 12, LIME, info, false);
    display_font = true;
    int size = 27;
    while (size > 17 && measure(r->title, size) > 158)
        size--;
    if (measure(r->title, size) > 162)
        wrap(18, 79, 162, 16, 2, INK, r->title);
    else
        text(18, 85, 162, size, INK, r->title, false);
    display_font = false;
    char detail[sizeof r->detail];
    snprintf(detail, sizeof detail, "%s", r->detail);
    while (measure(detail, 12) > 154) {
        char *end = strrchr(detail, '/');
        if (!end)
            break;
        *end = 0;
    }
    text(19, 123, 154, 12, INK, detail, false);
    box(18, 149, 136, 29, LIME);
    text(18, 155, 136, 13, 0x151525ff, "A   Voir la fiche", true);
    text(10, 204, 380, 14, MUTED,
         saved(r) ? "Y   Retirer de ma liste       X   Recherche"
                  : "Y   Ajouter à ma liste       X   Recherche",
         true);
}
static void menu(const App *a) {
    fill(0, 0, 320, 240, PAPER);
    for (int i = 0; i < 4; i++)
        key(2 + 80 * i, 3, 76, 29, names[i], a->tab == i && !a->sidebar);
    const Page *p = a->page;
    for (int i = 0; i < ROWS; i++) {
        int y = 36 + i * 33;
        if (a->sidebar) {
            key(5, y, 310, 30, names[i], a->nav == i);
            continue;
        }
        int index = visible(a, i);
        if (index < 0)
            break;
        const Row *r = &p->rows[index];
        bool active = index == p->selected;
        box(5, y, 310, 30, active ? PURPLE : WHITE);
        if (active) fill(6,39+(int)(33*a->focus),3,23,LIME);
        episode_rail(a,r,11,y+25,295);
        int x = 13 + (int)(a->slide*8);
        if (*r->image) {
            image(8, y + 2, 46, 26, r->image);
            x = 60;
        }
        text(x, y + 6, 282 - x, 14, active ? INK : TEXT, r->title, false);
        text(280, y + 7, 31, 12, active ? LIME : PRIMARY, r->kind == EPISODE ? "Lire" : ">", true);
    }
    if (!p->count && !a->sidebar)
        text(10, 108, 300, 15, MUTED, "A   Actualiser", true);
    progress_rail(a,0,200,320);
    key(4, 204, 55, 32, "Retour", false);
    key(62, 204, 39, 32, "<", false);
    key(104, 204, 39, 32, ">", false);
    bool manage = a->tab == RECENT && a->transfer_count;
    key(146, 204, 84, 32, manage ? (a->transfer_paused ? "Reprise" : "Pause") : "Recherche", false);
    key(233, 204, 83, 32, manage ? "Annuler" : "Liste +/-", false);
}
static void keyboard(const App *a) {
    fill(0, 0, 320, 240, PAPER);
    text(6, 9, 247, 15, TEXT, a->editing_site ? (a->domain[0] ? a->domain : "OK = site par défaut") : a->query[0] ? a->query : "Saisir un titre", false);
    key(255, 3, 61, 31, "Retour", false);
    for (int i = 0; i < 36; i++) {
        char label[2] = {(char)(i < 26 ? 'A' + i : '0' + i - 26), 0};
        key(1 + i % 10 * 32, 39 + i / 10 * 39, 30, 36, label, i == a->key);
    }
    const char *more[] = {a->editing_site ? "." : "Espace", "Effacer", a->editing_site ? "-" : "Vider", "OK"};
    for (int i = 0; i < 4; i++)
        key(2 + i * 80, 199, 76, 37, more[i], i + 36 == a->key);
}
static void remote(const App *a) {
    background();
    char time[40];
    snprintf(time, sizeof time, "%02d:%02d  /  %02d:%02d", a->seconds / 60, a->seconds % 60,
             a->duration / 60, a->duration % 60);
    text(8, 10, 304, 16, INK, a->playing, true);
    text(8, 44, 304, 15, LIME,
         a->paused      ? "En pause"
         : a->buffering ? "Chargement..."
                        : "Lecture",
         true);
    text(8, 66, 304, 23, INK, time, true);
    fill(14, 106, 292, 5, MUTED);
    if (a->duration > 0 && a->seconds <= a->duration)
        fill(14, 106, 292 * a->seconds / a->duration, 5, LIME);
    key(9, 124, 83, 48, "- 10 s", false);
    key(98, 124, 124, 48, a->paused ? "Reprendre" : "Pause", true);
    key(228, 124, 83, 48, "+ 10 s", false);
    key(9, 179, 302, 35, "Arrêter et revenir", false);
    text(6, 219, 308, 12, SOFT,
         sound_available() ? "A   Pause       B   Retour" : "Son indisponible sur ce système",
         true);
}
void draw(const App *a, const uint32_t *frame) {
    surface = &top;
    if (a->mode == READER)
        scan_draw(a, 400, 240, "");
    else if (a->mode == PLAYER && frame) {
        present_video(frame);
    } else if (a->mode == MENU)
        feature(a);
    else if (a->mode == KEYBOARD) {
        header(a->editing_site ? "Site HTTPS" : "Recherche");
        text(10, 90, 380, 19, TEXT, a->editing_site ? (a->domain[0] ? a->domain : "OK = site par défaut") : *a->query ? a->query : "Rechercher un anime", true);
        text(10, 165, 380, 14, MUTED, "A   Saisir    Y   Effacer    X   Chercher", true);
    } else {
        header("Nintendo 3DS");
        wrap(30, 99, 345, 17, 4, TEXT, a->mode == MESSAGE ? a->message : loading_text(a));
    }
    if (a->mode != PLAYER || !frame)
        present(GFX_TOP);
    surface = &bottom;
    // The remote changes at most once per second during uninterrupted playback.
    // Refresh both back buffers after a state change.
    static int second = -1, flags = -1, repaint;
    int state = a->paused + 2 * a->buffering;
    if (a->mode != PLAYER)
        second = -1;
    else if (second != a->seconds || flags != state) {
        second = a->seconds;
        flags = state;
        repaint = 2;
    }
    bool refresh = a->mode != PLAYER || repaint > 0;
    if (a->mode == READER) {
        char position[40];
        snprintf(position, sizeof position, "Page %d / %d", a->scan.index + 1, a->scan.count);
        background();
        text(8, 15, 304, 16, INK, a->playing, true);
        text(8, 54, 304, 18, LIME, position, true);
        text(8, 89, 304, 14, SOFT, "Haut / Bas   Défiler", true);
        key(8, 124, 92, 48, "< Page", false);
        key(110, 124, 100, 48, "Zoom", true);
        key(220, 124, 92, 48, "Page >", false);
        key(8, 180, 304, 42, "Retour", false);
    } else if (a->mode == MENU)
        menu(a);
    else if (a->mode == KEYBOARD)
        keyboard(a);
    else if (a->mode == PLAYER) {
        if (refresh) {
            remote(a);
            repaint--;
        }
    } else {
        background();
        text(8, 54, 304, 17, INK, a->mode == MESSAGE ? "Connexion ou lecture" : "Anime-Sama", true);
        key(51, 105, 218, 49, "B   Retour", true);
        text(6, 193, 308, 13, SOFT, "SELECT   Test vidéo depuis le menu", true);
    }
    if (refresh)
        present(GFX_BOTTOM);
    if (refresh)
        gfxFlushBuffers();
    else
        GSPGPU_FlushDataCache(gfxGetFramebuffer(GFX_TOP, GFX_LEFT, NULL, NULL), 400 * 240 * 3);
    gfxSwapBuffers();
    gspWaitForVBlank();
}
Button touch(const App *a, int x, int y, int *selection) {
    if (a->mode == READER)
        return y >= 180 ? BACK : y < 124 ? NONE : x < 105 ? LEFT : x > 215 ? RIGHT : ACCEPT;
    if (x < 0 || x >= 320 || y < 0 || y >= 240)
        return NONE;
    if (a->mode == PLAYER) {
        if (y >= 124 && y < 172)
            return x < 95 ? LEFT : x < 225 ? ACCEPT : RIGHT;
        return y >= 179 && y < 215 ? BACK : NONE;
    }
    if (a->mode == KEYBOARD) {
        if (y < 35 && x >= 255)
            return BACK;
        if (y >= 199)
            *selection = 36 + x / 80;
        else if (y >= 39 && y < 195) {
            int k = (y - 39) / 39 * 10 + x / 32;
            if (k < 36)
                *selection = k;
        }
        return *selection >= 0 ? ACCEPT : NONE;
    }
    if (a->mode != MENU)
        return y >= 105 && y < 154 ? BACK : NONE;
    if (y < 34)
        return TAB_0 + x / 80;
    if (y >= 204)
        return x < 61 ? BACK : x < 103 ? PREV : x < 145 ? NEXT : x < 232 ? FIND : FAVOURITE;
    if (y >= 36 && y < 201) {
        int i = (y - 36) / 33;
        if (a->sidebar)
            return i == 4 ? TRY_DEMO : TAB_0 + i;
        *selection = visible(a, i);
        if (*selection >= 0 || !a->page->count)
            return ACCEPT;
    }
    return NONE;
}
