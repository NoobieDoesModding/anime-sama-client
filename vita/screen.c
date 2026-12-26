#include "app.h"
#include "draw.h"
#include <stdio.h>
#include <psp2/display.h>
#include <psp2/kernel/sysmem.h>

enum { WIDTH = 960, HEIGHT = 544, AREA = WIDTH * HEIGHT };
static Screen display = {.pitch = WIDTH, .width = WIDTH, .height = HEIGHT};
static uint32_t canvas[AREA];
static SceUID memory;

bool screen_init(void) {
    surface = &display;
    pixels = canvas;
    memory = sceKernelAllocMemBlock("AnimeSamaDisplay", SCE_KERNEL_MEMBLOCK_TYPE_USER_CDRAM_RW,
                                    4 * 1024 * 1024, NULL);
    return memory >= 0 && sceKernelGetMemBlockBase(memory, (void **)&surface->base) >= 0;
}
void screen_close(void) { sceKernelFreeMemBlock(memory); }
static void flip(void) {
    uint32_t *buffer = surface->base + surface->index * AREA;
    for (int i = 0; i < AREA; i++)
        buffer[i] = __builtin_bswap32(pixels[i]);
    SceDisplayFrameBuf fb = {sizeof fb, buffer, WIDTH, SCE_DISPLAY_PIXELFORMAT_A8B8G8R8,
                             WIDTH,     HEIGHT};
    sceDisplaySetFrameBuf(&fb, SCE_DISPLAY_SETBUF_NEXTFRAME);
    sceDisplayWaitVblankStart();
    surface->index ^= 1;
}
static void pill(int x, int y, int w, int h, const char *label, bool active) {
    box(x, y, w, h, active ? PURPLE : PALE);
    text(x, y + (h - 23) / 2, w, 19, active ? INK : PRIMARY, label, true);
}
static void home(const App *a) {
    const Page *p = a->page;
    const Row *r = &p->rows[a->hero];
    box(24, 72, 912, 200, PURPLE);
    image(535, 72, 401, 200, r->image);
    for (int j = 0; j < 200; j++) {
        int dx = (200 - j) / 3;
        fill(535, 72 + j, dx + 1, 1, PURPLE);
        fill(535 + dx, 72 + j, 3, 1, INK);
        fill(541 + dx, 72 + j, 4, 1, LIME);
    }
    char info[64];
    snprintf(info, sizeof info, "À L'AFFICHE     %02d   /   %02d", a->hero + 1, p->featured);
    text(48, 85, 320, 17, LIME, info, false);
    display_font = true;
    int size = 43;
    while (size > 28 && measure(r->title, size) > 480)
        size -= 3;
    text(47, 113, 480, size, INK, r->title, false);
    display_font = false;
    text(48, 170, 470, 18, INK, r->detail, false);
    box(48, 211, 172, 42, p->selected < p->featured && !a->sidebar ? LIME : INK);
    text(48, 219, 172, 20, 0x151525ff, "Voir la fiche  >", true);
    if (saved(r))
        text(242, 222, 193, 17, LIME, "Dans ma liste", false);
    pill(412, 211, 48, 42, "<", false);
    pill(470, 211, 48, 42, ">", false);
    text(25, 285, 470, 24, TEXT, "Derniers épisodes", false);
    for (int i = 1; i < ROWS; i++) {
        int n = visible(a, i);
        if (n < 0)
            break;
        const Row *item = &p->rows[n];
        int x = 24 + (i - 1) * 232;
        bool active = n == p->selected && !a->sidebar;
        if (active)
            box(x - 4, 328, 224, 129, PRIMARY);
        image(x, 332, 216, 121, item->image);
        text(x, 462, 216, 19, active ? PRIMARY : TEXT, item->title, false);
        text(x, 489, 216, 15, PRIMARY, item->detail, false);
    }
}
static void list(const App *a) {
    const Page *p = a->page;
    if (!p->count) {
        text(32, 242, 896, 22, MUTED,
             a->tab == RECENT ? "Aucun téléchargement." : p->source.kind == HISTORY ? "Aucun épisode visionné." : a->tab == LIST ? "Appuyez sur Carré pour ajouter une série depuis sa fiche."
                            : "Choisissez un onglet ou réessayez avec Croix.",
             true);
        return;
    }
    bool details = p->source.kind == SERIES;
    if (details) {
        image(24, 82, 338, 190, p->source.image);
        pill(24, 284, 338, 45, saved(&p->source) ? "Retirer de ma liste" : "+ Ajouter à ma liste",
             true);
        wrap(26, 344, 334, 18, 6, MUTED, p->synopsis);
    }
    int x = details ? 382 : 24;
    for (int i = 0; i < ROWS; i++) {
        int n = visible(a, i);
        if (n < 0)
            break;
        const Row *r = &p->rows[n];
        bool active = n == p->selected && !a->sidebar;
        int y = 79 + i * 85;
        box(x, y, 936 - x, 77, active ? PURPLE : WHITE);
        if (active) fill(x+2,87+(int)(85*a->focus),4,56,LIME);
        episode_rail(a,r,x+10,y+72,916-x);
        int start = x + 20 + (int)(a->slide*14);
        if (*r->image) {
            image(x + 8, y + 7, 112, 63, r->image);
            start += 120;
        }
        text(start, y + (*r->detail ? 9 : 22), 826 - start, 23, active ? INK : TEXT, r->title,
             false);
        if (*r->detail)
            text(start, y + 42, 826 - start, 17, active ? PALE : MUTED, r->detail, false);
        text(834, y + 24, 88, 20, active ? LIME : PRIMARY,
             r->kind == EPISODE ? "Lire"
             : saved(r)         ? "Suivi"
                                : ">",
             true);
    }
}
static void menu(const App *a) {
    static const char *names[] = {"Découvrir", "Catalogue", "Hors ligne", "Ma liste", "Test vidéo"};
    const Page *p = a->page;
    fill(0, 0, WIDTH, HEIGHT, PAPER);
    fill(0, 0, WIDTH, 64, WHITE);
    if (p->source.kind >= SERIES) {
        pill(18, 9, 108, 46, "< Retour", false);
        text(146, 16, 540, 24, TEXT, p->source.title, false);
    } else {
        badge(21, 12, 39);
        text(70, 18, 155, 22, TEXT, "Anime-Sama", false);
        for (int i = 0; i < 4; i++) {
            int x = 218 + 125 * i;
            if (a->tab == i && !a->sidebar)
                box(x, 10, 122, 44, PURPLE);
            text(x, 20, 122, 18, a->tab == i && !a->sidebar ? INK : MUTED, names[i], true);
        }
    }
    pill(726, 10, 144, 44, "Recherche", false);
    pill(880, 10, 60, 44, "Test", false);
    if (p->featured)
        home(a);
    else
        list(a);
    progress_rail(a,0,538,960);
    if (*a->transfer_label) {
        text(22,499,555,18,TEXT,a->transfer_label,false);
        if (a->tab==RECENT && a->transfer_count)
            text(580,499,360,17,PRIMARY,"Triangle : pause / Carré : annuler",false);
    }
    if (a->sidebar) {
        fill(0, 64, 960, 68, WHITE);
        for (int i = 0; i < 5; i++)
            pill(20 + i * 185, 73, 175, 46, names[i], i == a->nav);
    }
    fill(0, 513, 960, 31, WHITE);
    text(20, 518, 920, 16, MUTED,
         "L / R    Onglets           Croix    Ouvrir           Rond    Retour           Carré    "
         "Ma liste           Triangle    Rechercher",
         true);
}
static void keyboard(const App *a) {
    background();
    text(30, 18, 690, 30, INK, a->editing_site ? "Site HTTPS" : "Rechercher un anime", false);
    pill(774, 14, 150, 46, "Retour", false);
    box(30, 78, 900, 72, PANEL);
    text(54, 94, 850, 30, LIME, a->editing_site ? (a->domain[0] ? a->domain : "OK = site par défaut") : *a->query ? a->query : "Titre de la série", false);
    for (int i = 0; i < 40; i++) {
        const char *extra[] = {a->editing_site ? "." : "Espace", "Effacer", a->editing_site ? "-" : "Vider", "OK"};
        char key[2] = {(char)(i < 26 ? 'A' + i : '0' + i - 26), 0};
        int x = 30 + i % 10 * 91, y = 175 + i / 10 * 78;
        box(x, y, 81, 68, a->key == i ? PURPLE : PANEL);
        text(x, y + (i >= 36 ? 22 : 14), 81, i >= 36 ? 18 : 30, i == 39 ? LIME : INK,
             i >= 36 ? extra[i - 36] : key, true);
    }
    text(0, 503, 960, 18, SOFT,
         "Croix    Saisir           Carré    Effacer           Triangle    Rechercher           "
         "Rond    Retour",
         true);
}
static void playback(const App *a, const uint32_t *frame) {
    if (frame)
        memcpy(pixels, frame, sizeof canvas);
    else
        background();
    if (!a->paused && !a->buffering && a->seconds >= 4)
        return;
    box(24, 391, 912, 133, DARK);
    text(44, 403, 650, 21, INK, a->playing, false);
    char time[64];
    snprintf(time, sizeof time, "%02d:%02d  /  %02d:%02d", a->seconds / 60, a->seconds % 60,
             a->duration / 60, a->duration % 60);
    text(704, 404, 217, 20, LIME, time, true);
    fill(44, 440, 872, 4, MUTED);
    if (a->duration > 0 && a->seconds <= a->duration)
        fill(44, 440, 872 * a->seconds / a->duration, 4, LIME);
    pill(43, 457, 181, 51, "- 10 s", false);
    pill(236, 457, 276, 51,
         a->buffering ? "Chargement..."
         : a->paused  ? "Reprendre"
                      : "Pause",
         true);
    pill(524, 457, 181, 51, "+ 10 s", false);
    pill(717, 457, 199, 51, "Retour", false);
}
void draw(const App *a, const uint32_t *frame) {
    switch (a->mode) {
    case READER:
        scan_draw(a, 960, 544, "Gauche / Droite   Pages      Haut / Bas   Défiler      Croix   Zoom      Rond   Retour");
        break;
    case MENU:
        menu(a);
        break;
    case KEYBOARD:
        keyboard(a);
        break;
    case PLAYER:
        playback(a, frame);
        break;
    default:
        background();
        badge(453, 119, 54);
        text(10, 186, 940, 32, INK, "Anime-Sama", true);
        text(15, 252, 930, 22, SOFT, a->mode == LOADING ? loading_text(a) : a->message, true);
        pill(367, 327, 226, 54, "Retour", true);
    }
    flip();
}
Button touch(const App *a, int x, int y, int *selection) {
    if (a->mode == READER) return y < 50 ? BACK : x < 300 ? LEFT : x > 660 ? RIGHT : ACCEPT;
    if (a->mode == PLAYER) {
        if (y >= 450 && (a->paused || a->buffering || a->seconds < 4))
            return x < 230 ? LEFT : x < 518 ? ACCEPT : x < 711 ? RIGHT : BACK;
        return ACCEPT;
    }
    if (a->mode == KEYBOARD) {
        if (x >= 774 && y < 65)
            return BACK;
        if (x >= 30 && x < 940 && y >= 175 && y < 487) {
            *selection = (y - 175) / 78 * 10 + (x - 30) / 91;
            return ACCEPT;
        }
        return NONE;
    }
    if (a->mode != MENU)
        return y >= 325 && y < 385 && x >= 360 && x < 600 ? BACK : NONE;
    const Page *p = a->page;
    if (y < 64) {
        if (x >= 880)
            return TRY_DEMO;
        if (x >= 726)
            return FIND;
        if (p->source.kind >= SERIES)
            return x < 135 ? BACK : NONE;
        if (x >= 218 && x < 718)
            return TAB_0 + (x - 218) / 125;
    }
    if (a->sidebar) {
        if (y >= 70 && y < 125 && x >= 20 && x < 945) {
            int n = (x - 20) / 185;
            return n == 4 ? TRY_DEMO : TAB_0 + n;
        }
        return BACK;
    }
    int index = -1;
    if (p->featured) {
        if (y >= 72 && y < 272) {
            if (y >= 205 && x >= 410 && x < 524) {
                *selection = a->hero;
                return x < 465 ? PREV : NEXT;
            }
            index = 0;
        } else if (y >= 326 && y < 512 && x >= 24 && x < 936)
            index = 1 + (x - 24) / 232;
    } else if (p->source.kind == SERIES && x < 380)
        return y >= 280 && y < 335 ? FAVOURITE : NONE;
    else if (y >= 79 && y < 504)
        index = (y - 79) / 85;
    if (index >= 0 && (*selection = visible(a, index)) >= 0)
        return ACCEPT;
    return NONE;
}
