// 720p TV interface and optional companion display. The platform supplies button labels.
#pragma once
#ifndef TV_DIRECTION
#define TV_DIRECTION "Croix"
#define TV_SEEK "Gauche / Droite"
#endif
#ifndef TV_ACCEPT
#define TV_ACCEPT "A"
#define TV_BACK "B"
#endif
#include "presentation.h"
static inline void tv_reader(const App *app) {
    scan_draw(app, 1280, 720, TV_SEEK "  Pages     Haut / Bas  Défiler     " TV_ACCEPT
              "  Zoom     " TV_SEARCH "  Interface     " TV_BACK "  Retour");
}
static void header(const char *title) {
    if (surface->width == 854) {
        text(32, 18, 780, 28, INK, title, false);
        return;
    }
    int side = ui_px(64);
    for (int j = 0; j < side; j++)
        for (int i = 0; i < side; i++) {
            uint32_t *p = pixels + (j + ui_px(27)) * surface->pitch + i + ui_px(56);
            *p = blend(*p, INK, logo[j * 64 / side * 64 + i * 64 / side]);
        }
    text(138, 36, 270, 34, INK, "Anime-Sama", false);
    text(360, 46, 140, 21, LILAC, "/   " TV_PLATFORM, false);
    text(530, 39, 680, 28, SOFT, title, true);
}

static const char *tabs[] = {"Découvrir", "Catalogue", "Hors ligne", "Ma liste", "Test vidéo"};
static void nav(const App *a, bool pad) {
    if (pad) {
        box(20, 405, 814, 65, WHITE);
        for (int i = 0; i < 4; i++) {
            int x = 28 + i * 200;
            if (i == a->tab)
                box(x, 411, 194, 53, PURPLE);
            text(x, 422, 194, 23, i == a->tab ? INK : MUTED, tabs[i], true);
        }
        return;
    }
    fill(0, 0, 234, 720, WHITE);
    badge(19, 26, 47);
    text(75, 32, 158, 28, TEXT, "Anime-Sama", false);
    for (int i = 0; i < 5; i++) {
        int y = i == 4 ? 608 : 116 + i * 76;
        bool active = i == (a->sidebar ? a->nav : a->tab);
        if (active)
            box(14, y, 206, 62, PURPLE);
        if (a->sidebar && active)
            box(22, y + 12, 12, 38, LIME);
        text(45, y + 15, 170, 24, active ? INK : MUTED, tabs[i], false);
    }
    text(30, 674, 190, 17, MUTED, TV_PLATFORM "    /    01", false);
}
static void hero(const App *a, bool pad) {
    const Page *p = a->page;
    const Row *r = &p->rows[a->hero];
    bool focus = p->selected < p->featured && !a->sidebar;
    int x = pad ? 22 : 268, y = pad ? 66 : 92, w = pad ? 810 : 974, h = pad ? 144 : 300;
    box(x, y, w, h, PURPLE);
    int iw = (pad ? 282 : 536) + (int)(a->slide * 24);
#if defined(PS4) || defined(__SWITCH__)
    iw += (int)(a->focus * 5);
#endif
    image(x + w - iw, y, iw, h, r->image);
    for (int j = 0; j < h; j++) {
        int split = x + w - iw + (h - j) * 32 / 100;
        fill(x + w - iw, y + j, split - (x + w - iw) + 1, 1, PURPLE);
        fill(split, y + j, 4, 1, INK);
        fill(split + 7, y + j, 4, 1, LIME);
    }
    char info[64];
    snprintf(info, sizeof info, "À L'AFFICHE     %02d   /   %02d", a->hero + 1, p->featured);
    text(x + 28, y + (pad ? 12 : 28), 400, pad ? 17 : 19, LIME, info, false);
    display_font = true;
    int size = pad ? 36 : 55;
    while (size > 30 && measure(r->title, size) > 420)
        size -= 3;
    text(x + 26, y + (pad ? 41 : 73), 436, size, INK, r->title, false);
    display_font = false;
    if (!pad)
        text(x + 28, y + 155, 420, 21, INK, r->detail, false);
    int by = pad ? y + 92 : y + 218;
    box(x + 28, by, 185, pad ? 39 : 54, focus ? LIME : INK);
    text(x + 28, by + (pad ? 6 : 11), 185, pad ? 19 : 22, 0x151525ff, "Voir la fiche   >", true);
    if (saved(r))
        text(x + 235, by + 9, 195, 18, LIME, "Dans ma liste", false);
}
static void home(const App *a, bool pad) {
    const Page *p = a->page;
    hero(a, pad);
    int left = pad ? 22 : 268, y = pad ? 252 : 464, gap = pad ? 205 : 248,
        w = gap - (pad ? 10 : 17);
    text(left, pad ? 216 : 411, 670, pad ? 23 : 30, TEXT, "Derniers épisodes", false);
    for (int i = 1; i < ROWS; i++) {
        int index = visible(a, i);
        if (index < 0)
            break;
        const Row *row = &p->rows[index];
        int x = left + (i - 1) * gap, h = pad ? 104 : 130;
        bool focused = index == p->selected && !a->sidebar;
        int z = focused ? (int)(w*.03f*a->lift) : 0;
        image(x-z, y-z/2, w+2*z, h+z, row->image);
        if (focused) {
            float col = a->focus < 1.f ? 1.f : a->focus > 4.f ? 4.f : a->focus;
            fill(left+(int)((col-1.f)*gap), y-10, w, 5, PRIMARY);
        }
        text(x, y + h + 8, w, pad ? 17 : 21, focused ? PRIMARY : TEXT, row->title, false);
        if (!pad)
            text(x, y + h + 36, w, 16, PRIMARY, row->detail, false);
    }
}
static void listings(const App *a, bool pad) {
    const Page *p = a->page;
    bool details = !pad && p->source.kind == SERIES;
    if (!p->count) {
        if (a->tab==RECENT && a->transfer_count) {
            int left=pad ? 50 : 334, width=pad ? 752 : 820, y=pad ? 150 : 236;
            box(left,y,width,160,WHITE);
            text(left+26,y+16,width-52,26,TEXT,a->transfer_name,false);
            text(left+26,y+67,width-52,20,PRIMARY,a->transfer_label,false);
            progress_rail(a,left+26,y+120,width-52);
            return;
        }
        text(pad ? 30 : 300, pad ? 192 : 332, pad ? 790 : 880, 24, MUTED,
             a->tab == RECENT ? "Aucun téléchargement." : p->source.kind == HISTORY ? "Aucun épisode visionné." : a->tab == LIST ? "Appuyez sur " TV_FAV " sur une série pour l'ajouter ici."
                            : "Choisissez une rubrique ou relancez avec " TV_ACCEPT ".",
             true);
        return;
    }
    if (details) {
        image(268, 102, 374, 210, p->source.image);
        text(268, 334, 370, 23, PRIMARY,
             saved(&p->source) ? TV_FAV "    Retirer de ma liste" : TV_FAV "    Ajouter à ma liste", false);
        wrap(268, 395, 370, 20, 9, MUTED, p->synopsis);
    }
    for (int i = 0; i < ROWS; i++) {
        int n = visible(a, i);
        if (n < 0)
            break;
        const Row *r = &p->rows[n];
        bool active = p->selected == n && !a->sidebar;
        int x = pad ? 22 : details ? 674 : 268, y = pad ? 68 + i * 65 : 102 + i * 110;
        int w = pad ? 810 : 1242 - x, h = pad ? 59 : 98;
        box(x, y, w, h, active ? PURPLE : WHITE);
        if (active) fill(x+3,(pad ? 68 : 102)+(int)(a->focus*(pad ? 65 : 110))+9,5,h-18,LIME);
        episode_rail(a,r,x+10,y+h-5,w-20);
        int start = x + 24 + (int)(16*a->slide);
        if (*r->image) {
            image(x + 9, y + 6, pad ? 84 : 153, h - 12, r->image);
            start += pad ? 86 : 160;
        }
        int width = x + w - start - 88;
        bool detail = !pad && r->detail[0];
        if (pad && r->kind == EPISODE && p->source.kind == HISTORY) {
            text(start, y + 3, width, 20, active ? INK : TEXT, r->title, false);
            text(start, y + 30, width, 17, active ? INK : MUTED, r->detail, false);
            continue;
        }
        text(start,
             y + (pad      ? 14
                  : detail ? 13
                           : 29),
             width, pad ? 22 : 27, active ? INK : TEXT, r->title, false);
        if (detail)
            text(start, y + 55, width, 20, active ? INK : MUTED, r->detail, false);
        text(x + w - 82, y + (pad ? 15 : 32), 70, 22, active ? LIME : PRIMARY,
             r->kind == EPISODE ? "Lire"
             : saved(r)         ? "Suivi"
                                : ">",
             true);
    }
}
#ifdef TV_LAYOUTS
#include "layouts.h"
#endif
static void transfer_strip(const App *a, bool pad) {
    if (!*a->transfer_label) return;
    if (pad) {
        progress_rail(a,0,476,854);
        return;
    }
    fill(260,656,1000,60,PAPER);
    progress_rail(a,270,658,964);
    text(270,670,574,19,TEXT,a->transfer_label,false);
    if (a->transfer_count)
        text(850,670,390,18,PRIMARY,a->tab!=RECENT ? "Gérer dans Hors ligne" :
             a->transfer_paused ? TV_SEARCH " Reprendre    " TV_FAV " Annuler" :
                                  TV_SEARCH " Pause    " TV_FAV " Annuler",false);
}
static void menu(const App *a, bool pad) {
    const Page *p = a->page;
#ifdef TV_LAYOUTS
    if (a->layout != CLASSIC && p->count && (p->featured || p->source.kind == CATALOGUE)) {
        wide_menu(a);
        transfer_strip(a,pad);
        return;
    }
#endif
    fill(0, 0, pad ? 854 : 1280, pad ? 480 : 720, PAPER);
    nav(a, pad);
    if (pad) {
        static const char *names[] = {"Retour", "<", ">", "Recherche", "Ma liste +/-", "Test"};
        static const int x[] = {22, 147, 216, 286, 502, 711, 838};
        for (int i = 0; i < 6; i++) {
            box(x[i], 10, x[i + 1] - x[i] - 7, 46, PALE);
            text(x[i], 18, x[i + 1] - x[i] - 7, 21, PRIMARY, names[i], true);
        }
    } else {
        const char *title =
            p->source.kind == CATALOGUE && *p->source.path ? p->source.path : p->source.title;
        text(266, 23, 610, 37, TEXT, title, false);
        box(899, 23, 343, 49, WHITE);
        text(917, 34, 310, 21, MUTED, a->tab==RECENT && a->transfer_count ?
             (a->transfer_paused ? TV_SEARCH "   Reprendre" : TV_SEARCH "   Pause") : manga_menu(p) ? TV_SEARCH "     Rechercher un manga" :
             TV_SEARCH "     Rechercher un anime", false);
        text(268, 673, 999, 19, MUTED, manga_menu(p) ?
             TV_ACCEPT "  Ouvrir      " TV_BACK "  Retour      " TV_SEARCH "  Recherche MangaDex" :
             TV_HELP, false);
    }
    if (p->featured)
        home(a, pad);
    else
        listings(a, pad);
    transfer_strip(a,pad);
}

static void keyboard(const App *app, bool pad) {
    header(app->editing_site ? "Site HTTPS" : manga_menu(app->page) ? "Recherche MangaDex" : "Recherche");
    if (pad) {
        box(665, 6, 155, 48, PANEL);
        text(665, 14, 155, 22, SOFT, "Retour", true);
    }
    int x = pad ? 27 : 80, y = pad ? 136 : 235, w = pad ? 80 : 112, h = pad ? 80 : 86;
    box(x, pad ? 60 : 130, w * 10 - 6, pad ? 65 : 76, PANEL);
    text(x + 20, pad ? 74 : 148, w * 10 - 56, 28, MINT,
         app->editing_site ? (app->domain[0] ? app->domain : "OK = site par défaut") : app->query[0] ? app->query : "Titre de la série", false);
    for (int i = 0; i < 40; i++) {
        int left = x + i % 10 * w, top = y + i / 10 * h;
        char key[2] = {(char)(i < 26 ? 'A' + i : '0' + i - 26), 0};
        const char *extra[] = {app->editing_site ? "." : "Espace", "Effacer", app->editing_site ? "-" : "Vider", "OK"};
        box(left, top, w - 6, h - 6, i == app->key ? PURPLE : PANEL);
        text(left, top + 21, w - 6, i >= 36 ? 19 : 28, i == 39 ? MINT : INK,
             i >= 36 ? extra[i - 36] : key, true);
    }
    if (!pad)
        text(70, 630, 1140, 24, SOFT,
             TV_DIRECTION "    Déplacer        " TV_ACCEPT "    Saisir        " TV_FAV "    Effacer        " TV_SEARCH "    Chercher        "
             TV_BACK "    Retour",
             true);
}

static void player(const App *app, bool pad, const uint32_t *frame) {
    char time[32];
    snprintf(time, sizeof time, "%02d:%02d", app->seconds / 60, app->seconds % 60);
    const char *state = app->paused ? "En pause" : app->buffering ? "Chargement..." : "Lecture";
    if (!pad) {
        if (frame) {
#ifdef PS4
            memcpy(pixels, frame, 1920 * 1080 * sizeof *frame);
#else
            for (int j = 0; j < 360; j++) {
                uint32_t *line = pixels + 2 * j * surface->pitch;
                for (int i = 0; i < 640; i++)
                    line[2 * i] = line[2 * i + 1] = frame[j * 640 + i];
                memcpy(line + surface->pitch, line, 1280 * 4);
            }
#endif
        }
        if (app->paused || app->buffering || app->seconds < 4) {
            playback_overlay(app, state);
        }
        return;
    }
    header(app->playing);
    text(40, 86, 774, 24, MINT, state, true);
    text(40, 122, 774, 56, INK, time, true);
    box(40, 201, 774, 12, PANEL);
    if (app->duration > 0) {
        int width = 774 * app->seconds / app->duration;
        if (width > 774)
            width = 774;
        if (width > 0)
            fill(40, 201, width, 12, MINT);
    }
    const char *labels[] = {"- 10 s", app->paused ? "Reprendre" : "Pause", "+ 10 s"};
    for (int i = 0; i < 3; i++) {
        box(30 + i * 268, 234, 258, 112, i == 1 ? PURPLE : PANEL);
        text(30 + i * 268, 272, 258, 28, INK, labels[i], true);
    }
    box(30, 366, 794, 80, PANEL);
    text(30, 388, 794, 28, SOFT, "Arrêter et revenir", true);
}
