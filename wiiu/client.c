// Shared handheld client. Each platform supplies display, input, worker and decoder backends.
#include "app.h"
#ifdef PS4
#define LOCAL_PROMPT(action) "\001 pour " action ". \002 pour revenir."
#elif defined(ANIME_PLAYSTATION)
#define LOCAL_PROMPT(action) "Croix pour " action ". Rond pour revenir."
#else
#define LOCAL_PROMPT(action) "A : " action ". B : retour."
#endif
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdatomic.h>
#include "themes.h"

enum { THEME_COUNT = sizeof themes / sizeof *themes };
const ConsoleTheme *ui_theme = themes;
static int chosen;
static char theme_file[280];
static char bookmark_file[280];
static Row bookmark;
static bool reader_zoom, reader_hidden;

// Keep the resume row current even when returning to an already open catalogue.
static void show_bookmark(Page *p) {
    if (p->source.kind != MANGAS || p->source.number || *p->source.path ||
        bookmark.kind != READ_CHAPTER || !p->count) return;
    if (p->rows[0].kind != READ_CHAPTER) {
        // manga_browse reserves two extra rows. Page zero has no previous link.
        memmove(p->rows + 1, p->rows, p->count * sizeof(Row));
        p->count++;
        p->selected++;
    }
    p->rows[0] = bookmark;
    snprintf(p->rows[0].title, sizeof bookmark.title, "Reprendre   ·   %.96s", bookmark.detail);
    snprintf(p->rows[0].detail, sizeof bookmark.detail, "%.88s   ·   p. %d",
             bookmark.title, bookmark.number + 1);
}

static void load_theme(const char *path) {
    const char *suffix = strstr(path, "list.bin");
    if (!suffix || suffix - path > 255)
        return;
    snprintf(theme_file, sizeof theme_file, "%.*stheme.bin", (int)(suffix - path), path);
    snprintf(bookmark_file, sizeof bookmark_file, "%.*smanga.bin", (int)(suffix - path), path);
    FILE *saved_page = fopen(bookmark_file, "rb");
    if (saved_page) {
        Row r;
        if (fread(&r, sizeof r, 1, saved_page) == 1 && r.kind == READ_CHAPTER &&
            r.number >= 0 && r.number < 4096) {
            r.path[255] = r.title[127] = r.detail[127] = 0;
            *r.image = 0;
            bookmark = r;
        }
        fclose(saved_page);
    }
    FILE *f = fopen(theme_file, "rb");
    if (!f)
        return;
    int id = fgetc(f);
    fclose(f);
    for (int i = 0; i < THEME_COUNT; ++i)
        if (themes[i].id == id)
            chosen = i;
    ui_theme = &themes[chosen];
}

static Page pages[5];
static bool offer_local;
static int resume_ms;
static App app = {.page = pages};
// Only the favourites after the local actions are saved in list.bin.
#ifdef TV_LAYOUTS
enum { LIST_ACTIONS = 5 };
static const char *layout_names[LAYOUT_COUNT] = {"Classique", "Cinéma", "Galerie"};
static const char *layout_hints[LAYOUT_COUNT] = {
    "Menu latéral et liste verticale", "Bannière panoramique et carrousel",
    "Grande affiche et sélection à droite"
};
static char layout_file[280];
#else
enum { LIST_ACTIONS = 4 };
#endif
static Row library[128 + LIST_ACTIONS];
static Row *const favourites = library + LIST_ACTIONS;
static bool track;
static int favourite_count;
static const char *storage;
static char site_file[280];
static bool apply_site;

static void load_site(void) {
    const char *suffix = strstr(storage, "list.bin");
    if (!suffix || suffix - storage > 255)
        return;
    snprintf(site_file, sizeof site_file, "%.*ssite.txt", (int)(suffix - storage), storage);
    FILE *f = fopen(site_file, "rb");
    if (!f)
        return;
    char name[DOMAIN_SIZE + 1] = {0};
    size_t n = fread(name, 1, DOMAIN_SIZE, f);
    if (!ferror(f) && n == strlen(name) && valid_domain(name))
        snprintf(site_root, sizeof site_root, "https://%.*s", DOMAIN_SIZE - 1, name);
    fclose(f);
}

static void restore(void) {
    if (!*storage)
        return;
    FILE *f = fopen(storage, "rb");
    if (!f)
        return;
    Row row;
    while (favourite_count < 128 && fread(&row, sizeof row, 1, f) == 1) {
        row.path[255] = row.image[255] = row.title[127] = row.detail[127] = 0;
        if (row.kind == SERIES && valid_path(row.path, 1))
            favourites[favourite_count++] = row;
    }
    fclose(f);
}
static int favourite_index(const Row *row) {
    for (int i = 0; i < favourite_count; i++)
        if (!strcmp(row->path, favourites[i].path))
            return i;
    return -1;
}
bool saved(const Row *row) { return favourite_index(row) >= 0; }

// One worker owns curl, the TLS session and the AAC decoder. Requests are
// copied so a cancelled page or playlist can be freed immediately on cancellation.
typedef enum { IDLE, BROWSE, IMAGE, RESOLVE, SEGMENT, DOWNLOAD, READ_PAGE } Job;
typedef struct {
    Job kind;
    Page page;
    char url[MAX_URL];
    Playlist *playlist;
    Segment *segment;
    uint32_t *picture;
    Scan scan;
    bool ok;
    const char *notice;
} Work;
static Work work;
bool worker_background(void) { return work.kind == DOWNLOAD; }
static atomic_bool cancelled;
static Row pending;
static bool requested;
static Playlist *playlist;
static int next_segment;
static Segment *prefetched;
static bool dirty;
// Jobs are copied, never pointers into pages that can be popped during a transfer.
enum { JOB_CAP = 12 };
static struct { Row row; int count; } jobs[JOB_CAP];
static int head;
static unsigned notice_ms, elapsed_ms;
static bool discard_job;
static void finish_job(const char *notice) {
    head = (head + 1) % JOB_CAP;
    app.transfer_count--;
    app.transfer_paused = discard_job = false;
    elapsed_ms = 0;
    offline_reset();
    app.transfer = 0;
    snprintf(app.transfer_label, sizeof app.transfer_label, "%s", notice);
    notice_ms = 3500;
    dirty = true;
}

static void enqueue(Row row) {
    if (app.transfer_count == JOB_CAP) {
        snprintf(app.transfer_label, sizeof app.transfer_label, "File pleine");
        notice_ms = 2000;
        return;
    }
    for (int i = 0; i < app.transfer_count; i++) {
        const Row *old = &jobs[(head+i)%JOB_CAP].row;
        if (!strcmp(old->path,row.path) && (old->kind == SAVE_ALL ||
            (row.kind == SAVE_ONE && old->number == row.number))) return;
    }
    int tail = (head+app.transfer_count++) % JOB_CAP;
    jobs[tail].row = row;
    jobs[tail].count = pages[3].count;
    notice_ms = 0;
}

typedef struct { float x, v; } Spring;
static Spring motion[4];
#ifdef RUST_MOTION
extern void anime_advance(Spring *, int, unsigned);
extern unsigned anime_ease(unsigned);
#endif
static float advance(int slot, float target, unsigned ms) {
    Spring *s = &motion[slot];
    // Bounded semi-implicit steps remain stable across a slow frame or resume.
    if (ms > 128) { *s = (Spring){target,0}; return target; }
#ifdef RUST_MOTION
    anime_advance(s, (int)(target*1000.f+.5f), ms);
#else
    while (ms) {
        unsigned n = ms > 4 ? 4 : ms;
        float dt = n * .001f;
        s->v += ((target - s->x)*637.f - 42.f*s->v)*dt;
        s->x += s->v * dt;
        ms -= n;
    }
#endif
    float d = target - s->x;
    if (d*d < .000001f && s->v*s->v < .0001f) *s = (Spring){target,0};
    else dirty = true;
    return s->x;
}
static void animate(unsigned now) {
    static unsigned previous;
    static int selected = -1, episode = -1;
    static const Page *page;
    unsigned dt = now-previous;
    previous = now;
    if (work.kind == DOWNLOAD && !interrupted()) elapsed_ms += dt;
    if (notice_ms) {
        if (dt >= notice_ms) { notice_ms = 0; app.transfer_label[0] = 0; dirty = true; }
        else notice_ms -= dt;
    }
    if (app.mode != MENU || !app.page) return;
    app.phase = now % 1500;
    int pos = 0;
    for (int i=0; i<ROWS; i++)
        if (visible(&app,i)==app.page->selected) pos=i;
    if (page != app.page) {
        page = app.page;
        motion[0] = (Spring){(float)pos,0};
        motion[2] = (Spring){0};
        selected = -1;
    }
    if (selected != page->selected) {
        selected = page->selected;
        motion[1] = (Spring){0};
    }
    app.focus = advance(0,(float)pos,dt);
    app.lift = advance(1,app.sidebar?0.f:1.f,dt);
    float t = advance(2,1.f,dt);
#ifdef RUST_MOTION
    app.slide = 1.f - .001f*anime_ease((unsigned)(t*1000.f));
#else
    app.slide = (1.f-t)*(1.f-t)*(1.f-t);
#endif
    if (episode != app.transfer_episode || !app.transfer_count) {
        motion[3] = (Spring){0};
        episode = app.transfer_episode;
    }
    app.transfer = advance(3,app.transfer_count ? offline_percent()*.01f : 0.f,dt);
    if (app.transfer > 1.f) app.transfer = 1.f;
    if (app.transfer < 0.f) app.transfer = 0.f;
}

static struct {
    char url[256];
    uint32_t *data;
} images[24];
static unsigned slot;

bool interrupted(void) { return atomic_load(&cancelled); }
const uint32_t *cover(const char *url) {
    if (*url)
        for (unsigned i = 0; i < 24; i++)
            if (!strcmp(images[i].url, url))
                return images[i].data;
    return NULL;
}
static int process(int argc, const char **argv) {
    (void)argc;
    (void)argv;
    switch (work.kind) {
    case READ_PAGE:
        work.ok = manga_read(&work.page.source, &work.scan);
        break;
    case BROWSE:
        work.ok = manga_menu(&work.page) ? manga_browse(&work.page) :
                  work.page.source.kind == RECENT ? offline_list(&work.page) : browse(&work.page);
        break;
    case IMAGE:
        work.picture = malloc(CARD_W * CARD_H * 4);
        work.ok = work.picture && artwork(work.url, work.picture);
        break;
    case DOWNLOAD:
        work.notice = offline_save(work.page.source, work.page.count);
        break;
    case RESOLVE:
        work.playlist = work.page.source.kind == LOCAL ? offline_open(&work.page.source)
                                                       : resolve(&work.page.source);
        break;
    case SEGMENT:
        work.segment = segment_load(work.url);
        if (!work.segment && !interrupted())
            work.segment = segment_load(work.url);
        break;
    default:
        break;
    }
    return 0;
}
static void message(const char *s) {
    snprintf(app.message, sizeof app.message, "%s", s);
    app.mode = MESSAGE;
    dirty = true;
}
static void stop(void);
static void start(Job kind, Row row, const char *url) {
    atomic_store(&cancelled, false);
    work = (Work){.kind = kind, .page.source = row};
    if (kind == DOWNLOAD)
        work.page.count = jobs[head].count;
    if (url)
        strcpy(work.url, url);
    if (!worker_start(process)) {
        work.kind = IDLE;
        stop();
        message("Mémoire insuffisante.");
        return;
    }
}
static void stop(void) {
    free(app.scan.rgb);
    app.scan = (Scan){0};
    atomic_store(&cancelled, true);
    requested = false;
    app.progress[0] = 0;
    offer_local = false;
    track = false;
    if (playlist)
        player_close();
    free_playlist(playlist);
    playlist = NULL;
    segment_free(prefetched);
    prefetched = NULL;
    app.mode = MENU;
    app.paused = false;
    app.buffering = false;
    dirty = true;
}
static void pop(void) {
    if (app.page != pages) {
        if (app.page->source.kind != HISTORY)
            free(app.page->rows);
        app.page--;
    }
}
static void reset(void) {
    while (app.page != pages)
        pop();
    if (pages->rows != library)
        free(pages->rows);
    *pages = (Page){0};
    app.hero = 0;
}
static void list(void) {
    reset();
    app.tab = app.nav = LIST;
    pages->source.kind = LIST;
    strcpy(pages->source.title, "Ma liste");
    library[0] = (Row){.kind = MANGAS, .title = "Mangas", .detail = "MangaDex   ·   FR / EN"};
    library[1] = history_link();
    library[2] = (Row){.kind = SITE_SETTINGS, .title = "Réglages : site Anime-Sama"};
    strcpy(library[2].detail, site_root + 8);
    library[3] = (Row){.kind = APPEARANCE, .title = "Apparence"};
    strcpy(library[3].detail, themes[chosen].name);
#ifdef TV_LAYOUTS
    library[4] = (Row){.kind = LAYOUTS, .title = "Disposition"};
    strcpy(library[4].detail, layout_names[app.layout]);
#endif
    pages->rows = library;
    pages->count = favourite_count + LIST_ACTIONS;
}
static void toggle(const Row *row) {
    if (row->kind != SERIES)
        return;
    int pos = favourite_index(row);
    if (pos < 0) {
        if (favourite_count == 128) {
            message("Ma liste est pleine.");
            return;
        }
        favourites[favourite_count++] = *row;
    } else {
        favourite_count--;
        memmove(favourites + pos, favourites + pos + 1, (favourite_count - pos) * sizeof(Row));
    }
    if (app.tab == LIST) {
        pages->count = favourite_count + LIST_ACTIONS;
        if (pages->selected >= pages->count)
            pages->selected = pages->count ? pages->count - 1 : 0;
    }
    FILE *f = *storage ? fopen(storage, "wb") : NULL;
    if (f) {
        size_t n = fwrite(favourites, sizeof(Row), favourite_count, f);
        if (fclose(f) == 0 && n == (size_t)favourite_count)
            return;
    }
    message("Liste en mémoire. Écriture sur le stockage indisponible.");
}

static void open_row(Row row) {
    stop();
    app.sidebar = false;
    if (row.kind == READ_CHAPTER) {
        if (app.page->source.kind == CHAPTERS) {
            snprintf(row.detail, sizeof row.detail, "%s", app.page->source.title);
            if (!strcmp(row.path, bookmark.path)) row.number = bookmark.number;
        }
        snprintf(app.playing, sizeof app.playing, "%.85s   /   %.34s", row.detail, row.title);
    }
    if (manga_menu(app.page) && row.kind == app.page->source.kind && !strcmp(row.path, app.page->source.path))
        strcpy(row.title, app.page->source.title);
    if (row.kind == LIST) {
        list();
        return;
    }
#ifdef TV_LAYOUTS
    if (row.kind == LAYOUTS) {
        Row *rows = calloc(LAYOUT_COUNT, sizeof *rows);
        if (!rows) {
            message("Mémoire insuffisante.");
            return;
        }
        for (int i = 0; i < LAYOUT_COUNT; i++) {
            rows[i].kind = CHOOSE_LAYOUT;
            rows[i].number = i;
            strcpy(rows[i].title, layout_names[i]);
            strcpy(rows[i].detail, layout_hints[i]);
        }
        *++app.page = (Page){.source = row, .rows = rows, .count = LAYOUT_COUNT, .selected = app.layout};
        return;
    }
    if (row.kind == CHOOSE_LAYOUT) {
        app.layout = row.number;
        pop();
        strcpy(library[4].detail, layout_names[app.layout]);
        FILE *f = *layout_file ? fopen(layout_file, "wb") : NULL;
        bool ok = f && fputc(app.layout, f) != EOF;
        if (f && fclose(f)) ok = false;
        if (!ok) message("Disposition active pour cette session seulement.");
        return;
    }
#endif
    if (row.kind == APPEARANCE) {
        Row *rows = calloc(THEME_COUNT, sizeof *rows);
        if (!rows) {
            message("Mémoire insuffisante.");
            return;
        }
        for (int i = 0; i < THEME_COUNT; ++i) {
            rows[i].kind = CHOOSE_THEME;
            rows[i].number = i;
            snprintf(rows[i].title, sizeof rows[i].title, "%s%s",
                     themes[i].name, i == chosen ? "  (actif)" : "");
            strcpy(rows[i].detail, themes[i].hint);
        }
        *++app.page = (Page){.source = row, .rows = rows, .count = THEME_COUNT, .selected = chosen};
        return;
    }
    if (row.kind == CHOOSE_THEME) {
        chosen = row.number;
        pop();
        strcpy(library[3].detail, themes[chosen].name);
        FILE *f = *theme_file ? fopen(theme_file, "wb") : NULL;
        bool ok = f && fputc(themes[chosen].id, f) != EOF;
        if (f && fclose(f) != 0)
            ok = false;
        if (!ok)
            message("Thème actif pour cette session seulement.");
        return;
    }
    if (row.kind == SITE_SETTINGS) {
        app.editing_site = true;
        strcpy(app.domain, site_root + 8);
        app.key = 37;
        app.mode = KEYBOARD;
        return;
    }
    if (row.kind == HISTORY) {
        if (app.page == pages)
            history_page(++app.page);
        return;
    }
    if (row.kind == EPISODE && app.page == pages + 3) {
        Row *actions = calloc(3, sizeof *actions);
        if (!actions) {
            message("Mémoire insuffisante.");
            return;
        }
        actions[0] = actions[1] = actions[2] = row;
        actions[1].kind = SAVE_ONE;
        actions[2].kind = SAVE_ALL;
        strcpy(actions[0].title, "Lecture");
        strcpy(actions[1].title, "Télécharger cet épisode");
        strcpy(actions[2].title, "Télécharger la saison");
        *++app.page = (Page){.source = row, .count = 3, .rows = actions};
        return;
    }
    if (row.kind == SAVE_ONE || row.kind == SAVE_ALL) {
        strcpy(row.title, pages[1].source.title);
        enqueue(row);
        pop();
        return;
    }
    if (row.kind == EPISODE && app.page == pages + 4)
        row = app.page->source;
    resume_ms = 0;
    pending = row;
    app.mode = LOADING;
    requested = true;
    if (row.kind == LOCAL) {
        track = true;
        strcpy(app.playing, row.title);
    }
    if (row.kind == EPISODE) {
        track = true;
        bool replay = app.page->source.kind == HISTORY;
        snprintf(app.playing, sizeof app.playing, "%.78s  /  %.40s",
                 replay ? row.title : pages[1].source.title, replay ? row.detail : row.title);
    }
}
static void tab(int n) {
    static const char *names[] = {"Découvrir", "Catalogue", "Hors ligne", "Ma liste"};
    Row row = {.kind = n, .number = 1};
    strcpy(row.title, names[n]);
    open_row(row);
}
static void demo(void) {
    stop();
    app.sidebar = false;
    playlist = calloc(1, sizeof *playlist);
    if (!playlist) {
        message("Mémoire insuffisante.");
        return;
    }
    playlist->count = 12;
    playlist->duration_ms = 60000;
    for (int i = 0; i < 12; i++)
        playlist->segments[i].start_ms = i * 5000;
    next_segment = 0;
    app.duration = 60;
    app.seconds = 0;
    strcpy(app.playing, "Test audio et vidéo");
    app.mode = LOADING;
}
static void release_work(void) {
    free(work.scan.rgb);
    free(work.page.rows);
    free(work.picture);
    free_playlist(work.playlist);
    segment_free(work.segment);
    work.kind = IDLE;
}
static void collect(void) {
    if (work.kind == IDLE || !worker_ready())
        return;
    worker_join();
    if (!interrupted()) {
        switch (work.kind) {
        case READ_PAGE:
            if (!work.ok) {
                message("Page indisponible. Revenez au chapitre pour réessayer.");
                break;
            }
            app.scan = work.scan;
            work.scan.rgb = NULL;
            app.scan.zoom = reader_zoom;
            app.scan.hidden = reader_hidden;
            app.mode = READER;
            bookmark = pending;
            bookmark.number = app.scan.index;
            show_bookmark(pages + 1);
            if (*bookmark_file) {
                FILE *out = fopen(bookmark_file, "wb");
                if (out) {
                    fwrite(&bookmark, sizeof bookmark, 1, out);
                    fclose(out);
                }
            }
            break;
        case BROWSE: {
            Kind k = work.page.source.kind;
            if (!work.ok) {
                if (manga_menu(&work.page)) {
                    message(k == CHAPTERS ? "Aucun chapitre FR / EN disponible sur MangaDex."
                                          : "Aucun résultat ou MangaDex indisponible.");
                    break;
                }
                message(k == RECENT ? "Stockage hors ligne inaccessible." : k == CATALOGUE ? "Aucun résultat ou catalogue indisponible."
                                       : "Page indisponible. Vérifiez la connexion Internet.");
                break;
            }
            show_bookmark(&work.page);
            work.page.selected = 0;
            if (k == MANGAS && manga_menu(app.page)) {
                if (app.page->source.kind == CHAPTERS) pop();
                free(app.page->rows);
            } else if (k == CHAPTERS && app.page->source.kind == CHAPTERS) {
                free(app.page->rows);
            } else if (k <= LIST) {
                reset();
                app.tab = app.nav = k;
            } else if (app.page < pages + 3)
                app.page++;
            else {
                message("Rubrique invalide.");
                break;
            }
            *app.page = work.page;
            work.page.rows = NULL;
            app.mode = MENU;
            break;
        }
        case IMAGE: {
            unsigned i = slot++ % 24;
            free(images[i].data);
            images[i].data = NULL;
            strcpy(images[i].url, work.url);
            if (work.ok) {
                images[i].data = work.picture;
                work.picture = NULL;
            }
            break;
        }
        case DOWNLOAD:
            finish_job(work.notice);
            break;
        case RESOLVE:
            playlist = work.playlist;
            work.playlist = NULL;
            if (!playlist) {
                offer_local = pending.kind == EPISODE;
                message(offer_local ? "Source indisponible. " LOCAL_PROMPT("essayer la copie locale")
                                    : "Copie locale indisponible. Vérifiez le stockage.");
            } else {
                next_segment = 0;
                while (next_segment + 1 < playlist->count &&
                       playlist->segments[next_segment + 1].start_ms <= resume_ms)
                    next_segment++;
                app.duration = playlist->duration_ms / 1000;
                app.seconds = 0;
            }
            break;
        case SEGMENT:
            if (!work.segment) {
                stop();
                offer_local = pending.kind == EPISODE;
                resume_ms = app.seconds * 1000;
                message(offer_local ? "Coupure. " LOCAL_PROMPT("reprendre hors ligne")
                                    : "Lecture impossible. Vérifiez le stockage.");
            } else {
                prefetched = work.segment;
                work.segment = NULL;
            }
            break;
        default:
            break;
        }
        dirty = true;
    }
    release_work();
}

int visible(const App *a, int i) {
    const Page *p = a->page;
    int row;
    if (p->featured) {
        if (!i)
            return a->hero;
        int offset = p->selected < p->featured ? 0 : (p->selected - p->featured) / 4 * 4;
        row = p->featured + offset + i - 1;
    } else
        row = p->selected / ROWS * ROWS + i;
    return row < p->count ? row : -1;
}

static void load_covers(void) {
    Page *p = app.page;
    for (int i = -1; i < ROWS; i++) {
        int n = i < 0 ? p->selected : visible(&app, i);
        if (n < 0 || n >= p->count)
            continue;
        const char *url = p->rows[n].image;
        if (!*url)
            continue;
        bool known = false;
        for (int j = 0; j < 24; j++)
            if (!strcmp(images[j].url, url))
                known = true;
        if (!known) {
            start(IMAGE, (Row){0}, url);
            break;
        }
    }
}

static void update(void) {
    collect();
    if (discard_job && work.kind != DOWNLOAD) finish_job("Téléchargement annulé");
    if (work.kind == DOWNLOAD && (requested || apply_site || app.transfer_paused || discard_job))
        atomic_store(&cancelled, true);
    // Never change a URL while the worker is still reading it.
    if (apply_site && work.kind == IDLE) {
        apply_site = false;
        snprintf(site_root, sizeof site_root, "https://%s", app.domain);
        strcpy(library[2].detail, app.domain);
        FILE *f = *site_file ? fopen(site_file, "wb") : NULL;
        bool written = f && fputs(app.domain, f) >= 0;
        if (f && fclose(f) != 0)
            written = false;
        message(written ? "Site enregistré." : "Site actif pour cette session seulement.");
    }
    if (requested && work.kind == IDLE) {
        requested = false;
        Job job = pending.kind == READ_CHAPTER ? READ_PAGE :
                  pending.kind == EPISODE || pending.kind == LOCAL ? RESOLVE : BROWSE;
        start(job, pending, NULL);
    }
    if (app.mode == MENU && work.kind == IDLE) {
        load_covers();
        if (work.kind == IDLE && app.transfer_count && !app.transfer_paused && !playlist)
            start(DOWNLOAD, jobs[head].row, NULL);
    }
    if (app.transfer_count && !notice_ms) {
        const Row *row=&jobs[head].row;
        strcpy(app.transfer_path,row->path);
        strcpy(app.transfer_name,row->title);
        unsigned current = offline_episode();
        app.transfer_episode=row->kind==SAVE_ONE ? row->number : current ? (int)current-1 : 0;
        char status[96];
        offline_progress(status,sizeof status);
        unsigned tenths = (unsigned)((uint64_t)offline_kib()*10000/1024/((uint64_t)elapsed_ms+1));
        snprintf(app.transfer_label,sizeof app.transfer_label,"%d  |  %.90s  %u.%u Mio/s",app.transfer_count,
                 discard_job ? "Annulation..." : app.transfer_paused ? "En pause" : status,
                 app.transfer_paused ? 0u : tenths/10, app.transfer_paused ? 0u : tenths%10);
    }
    if (!playlist)
        return;
    if (player_needs_data()) {
        if (next_segment == playlist->count) {
            stop();
            return;
        }
        if (prefetched) {
            int start_ms = playlist->segments[next_segment++].start_ms;
            int end = next_segment == playlist->count ? playlist->duration_ms
                                                      : playlist->segments[next_segment].start_ms;
            Segment *s = prefetched;
            prefetched = NULL;
            if (end <= start_ms || end - start_ms > 30000) {
                segment_free(s);
                stop();
                message("Durée HLS invalide.");
                return;
            }
            if (!player_push(s, start_ms, end - start_ms)) {
                stop();
                message("Impossible de décoder la vidéo H.264.");
                return;
            }
            if (track) {
                if (pending.kind == LOCAL && app.tab == RECENT)
                    history_local(&pending);
                else {
                    Row played = pending;
                    played.kind = EPISODE;
                    history_record(&played, &pages[1].source, &pages[2].source);
                }
                library[1] = history_link();
                if (app.page->source.kind == HISTORY)
                    history_page(app.page);
                track = false;
            }
            app.mode = PLAYER;
            app.buffering = false;
        } else if (app.mode == PLAYER && !app.buffering) {
            app.buffering = true;
            draw(&app, NULL);
        }
    }
    if (work.kind == IDLE && !prefetched && next_segment < playlist->count)
        start(SEGMENT, (Row){0}, playlist->segments[next_segment].url);
    if (app.mode == PLAYER && !player_tick(&app)) {
        stop();
        message("Lecture interrompue.");
    }
}

static void navigate(Button b) {
    Page *p = app.page;
    if (b == SUBMIT || b == FIND) {
        app.editing_site = false;
        app.mode = KEYBOARD;
        app.sidebar = false;
        return;
    }
    if (b >= TAB_0 && b <= TAB_3) {
        tab(b - TAB_0);
        return;
    }
    if (b == TRY_DEMO) {
        demo();
        return;
    }
    if (b == BACK) {
        if (app.sidebar)
            app.sidebar = false;
        else if (p != pages)
            pop();
        else {
            app.sidebar = true;
            app.nav = app.tab;
        }
        return;
    }
#ifdef TV_LAYOUTS
    if (app.layout != CLASSIC && app.sidebar && (p->featured || p->source.kind == CATALOGUE)) {
        if (b == LEFT || b == RIGHT) {
            app.nav = (app.nav + (b == LEFT ? 4 : 1)) % 5;
            return;
        }
        if (b == DOWN) {
            app.sidebar = false;
            return;
        }
    }
#endif
    if (app.sidebar) {
        if (b == UP)
            app.nav = (app.nav + 4) % 5;
        if (b == DOWN)
            app.nav = (app.nav + 1) % 5;
        if (b == RIGHT)
            app.sidebar = false;
        if (b == ACCEPT) {
            if (app.nav == 4)
                demo();
            else
                tab(app.nav);
        }
        return;
    }
    if (!p->count) {
        if (b == ACCEPT)
            tab(app.tab);
        if (b == LEFT)
            app.sidebar = true;
        return;
    }
    Row *row = &p->rows[p->selected];
    if (b == ERASE || b == FAVOURITE) {
        if (row->kind == SERIES)
            toggle(row);
        else if (p != pages)
            toggle(&pages[1].source);
        return;
    }
    if (b == ACCEPT) {
        open_row(row->kind == READ_CHAPTER && p->source.kind == MANGAS ? bookmark : *row);
        return;
    }
    bool hero = p->selected < p->featured;
#ifdef TV_LAYOUTS
    if (app.layout == CINEMA && p->source.kind == CATALOGUE) {
        if (b == LEFT || b == RIGHT) {
            if (b == LEFT && !p->selected) {
                app.sidebar = true;
                app.nav = app.tab;
            } else if (b == LEFT) p->selected--;
            else if (p->selected + 1 < p->count) p->selected++;
            return;
        }
        if (b == UP || b == DOWN) {
            if (b == UP && p->selected < ROWS) {
                app.sidebar = true;
                app.nav = app.tab;
            } else if (b == UP) p->selected -= ROWS;
            else if (p->selected + ROWS < p->count) p->selected += ROWS;
            else p->selected = p->count - 1;
            return;
        }
    }
#endif
    if (b == UP) {
        if (hero || !p->selected) {
            app.sidebar = true;
            app.nav = app.tab;
        } else if (p->selected == p->featured)
            p->selected = app.hero;
        else
            p->selected--;
    } else if (b == DOWN) {
        if (hero && p->count > p->featured)
            p->selected = p->featured;
        else if (p->selected + 1 < p->count)
            p->selected++;
    } else if (b == LEFT || b == RIGHT || b == PREV || b == NEXT) {
        int dir = (b == LEFT || b == PREV) ? -1 : 1;
        if (hero) {
            app.hero = (app.hero + p->featured + dir) % p->featured;
            p->selected = app.hero;
        } else {
            int step = p->featured ? 1 : ROWS;
            if (b == NEXT || b == PREV)
                step = p->featured ? 4 : ROWS;
            int n = p->selected + step * dir;
            if (n < 0 && p->selected == 0) {
                app.sidebar = true;
                app.nav = app.tab;
            } else
                p->selected = n < p->featured ? p->featured : n >= p->count ? p->count - 1 : n;
        }
    }
}

static void handle(Input input) {
    Button b = input.button;
    if (input.touch) {
        int selection = -1;
        b = touch(&app, input.x, input.y, &selection);
        if (selection >= 0) {
            if (app.mode == KEYBOARD)
                app.key = selection;
            else {
                app.page->selected = selection;
                app.sidebar = false;
            }
        }
    }
    if (!b)
        return;
    dirty = true;
#if defined(__XSDK__) || defined(PS4)
    if (b == TRY_DEMO && (app.mode == LOADING || app.mode == MESSAGE)) {
        demo();
        return;
    }
#endif
    if (app.mode == MENU) {
        if (app.tab == RECENT && app.transfer_count && (b == FIND || b == SUBMIT || b == FAVOURITE || b == ERASE)) {
            if (b == FIND || b == SUBMIT) app.transfer_paused = !app.transfer_paused;
            else discard_job = true;
            return;
        }
        if (b == TAB_LEFT || b == TAB_RIGHT)
            b = TAB_0 + (app.tab + (b == TAB_LEFT ? 3 : 1)) % 4;
        navigate(b);
        return;
    }
    if (app.mode == MESSAGE && offer_local && b == ACCEPT) {
        offer_local = false;
        pending.kind = LOCAL;
        app.mode = LOADING;
        requested = true;
        return;
    }
    if (b == BACK || (app.mode == MESSAGE && b == ACCEPT)) {
        stop();
        if (!app.page->count)
            app.sidebar = true;
        return;
    }
    if (app.mode == KEYBOARD) {
        char *input_text = app.editing_site ? app.domain : app.query;
        size_t limit = app.editing_site ? sizeof app.domain : sizeof app.query;
        size_t len = strlen(input_text);
        if (b == LEFT)
            app.key = (app.key + 39) % 40;
        if (b == RIGHT)
            app.key = (app.key + 1) % 40;
        if (b == UP)
            app.key = (app.key + 30) % 40;
        if (b == DOWN)
            app.key = (app.key + 10) % 40;
        if (b == ACCEPT) {
            if (app.key == 37)
                b = ERASE;
            else if (app.key == 38 && !app.editing_site)
                app.query[0] = 0;
            else if (app.key == 39)
                b = SUBMIT;
            else if (len < limit - 1 && app.key >= 0 && app.key < 39) {
                input_text[len] = app.editing_site ? "abcdefghijklmnopqrstuvwxyz0123456789. -"[app.key]
                                                    : "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 "[app.key];
                input_text[len + 1] = 0;
            }
        }
        if (b == ERASE && len)
            input_text[len - 1] = 0;
        if (b == SUBMIT && app.editing_site) {
            if (!*app.domain)
                strcpy(app.domain, &SITE[8]);
            if (!valid_domain(app.domain)) {
                message("Domaine invalide. Exemple : anime-sama.tv");
                return;
            }
            apply_site = true;
            app.mode = LOADING;
            return;
        }
        if (b == SUBMIT) {
            bool manga = manga_menu(app.page);
            Row q = {.kind = manga ? MANGAS : CATALOGUE, .number = manga ? 0 : 1};
            strcpy(q.path, app.query);
            strcpy(q.title, *app.query ? app.query : manga ? "Mangas" : "Catalogue");
            open_row(q);
        }
    } else if (app.mode == READER) {
        Scan *s = &app.scan;
        int next = s->index;
        if (b == LEFT || b == TAB_LEFT || b == PREV) next--;
        if (b == RIGHT || b == TAB_RIGHT || b == NEXT) next++;
        if (next != s->index && next >= 0 && next < s->count) {
            free(s->rgb);
            *s = (Scan){0};
            pending.number = next;
            requested = true;
            app.mode = LOADING;
        } else if (b == ACCEPT) {
            s->zoom = reader_zoom = !s->zoom;
            s->scroll = 0;
        } else if (b == FIND || b == SUBMIT) {
            s->hidden = reader_hidden = !s->hidden;
        } else if (b == UP || b == DOWN) {
            s->zoom = reader_zoom = true;
            s->scroll += b == UP ? -1 : 1;
            if (s->scroll < 0) s->scroll = 0;
            if (s->scroll > scan_steps(s)) s->scroll = scan_steps(s);
        }
    } else if (app.mode == PLAYER) {
        if (b == ACCEPT)
            player_pause(&app);
        if (b == LEFT || b == RIGHT) {
            int target = (app.seconds + (b == LEFT ? -10 : 10)) * 1000;
            int index = 0;
            while (index + 1 < playlist->count && playlist->segments[index + 1].start_ms <= target)
                index++;
            atomic_store(&cancelled, true);
            segment_free(prefetched);
            prefetched = NULL;
            player_close();
            next_segment = index;
            app.mode = LOADING;
            app.paused = false;
        }
    }
}

#if defined(TV_LAYOUTS) || defined(__SWITCH__) || defined(__WIIU__)
static bool intro;
static unsigned intro_start;
#endif
void client_init(const char *path) {
    storage = path;
    load_theme(path);
#ifdef TV_LAYOUTS
    const char *tail = strstr(path, "list.bin");
    if (tail && tail - path <= 255) {
        snprintf(layout_file, sizeof layout_file, "%.*slayout.bin", (int)(tail - path), path);
        FILE *f = fopen(layout_file, "rb");
        if (f) {
            int id = fgetc(f);
            if (id >= 0 && id < LAYOUT_COUNT) app.layout = id;
            fclose(f);
        }
    }
#endif
#if defined(TV_LAYOUTS) || defined(__SWITCH__) || defined(__WIIU__)
    intro = true;
    intro_start = 0;
#endif
    offline_init(path);
    load_site();
    history_init(path);
    restore();
    tab(DISCOVER);
}
int client_step(Input input, unsigned now) {
    static unsigned last;
#if defined(TV_LAYOUTS) || defined(__SWITCH__) || defined(__WIIU__)
    if (intro) {
        if (!intro_start) intro_start = now;
        unsigned elapsed = now - intro_start;
        if (elapsed < 2200 && !input.button && !input.touch) {
            update();
            App splash = {.mode = BOOT, .boot_ms = elapsed};
            draw(&splash, NULL);
            return 16;
        }
        intro = false;
        dirty = true;
        if (input.button == ACCEPT || input.button == BACK || input.touch) input = (Input){0};
    }
#endif
    handle(input);
    ui_theme = &themes[app.mode == MENU && app.page->source.kind == APPEARANCE
                           ? app.page->selected : chosen];
    update();
    animate(now);
    if (app.mode != PLAYER && (dirty || now - last > (app.transfer_count ? 140u : 500u))) {
        draw(&app, NULL);
        last = now;
        dirty = false;
    }
    return app.mode == PLAYER ? 2 : 10;
}
void client_close(void) {
    stop();
    if (work.kind != IDLE) {
        worker_join();
        release_work();
    }
    for (int i = 0; i < 24; i++)
        free(images[i].data);
    reset();
    manga_close();
    net_close();
}
