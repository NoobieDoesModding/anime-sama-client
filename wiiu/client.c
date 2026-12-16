// Shared handheld client. Each platform supplies display, input, worker and decoder backends.
#include "app.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdatomic.h>

static Page pages[4];
static App app = {.page = pages};
// One extra menu row before the favourites, never written to list.bin.
static Row library[129];
static Row *const favourites = library + 1;
static bool track;
static int favourite_count;
static const char *storage;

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
typedef enum { IDLE, BROWSE, IMAGE, RESOLVE, SEGMENT } Job;
typedef struct {
    Job kind;
    Page page;
    char url[MAX_URL];
    Playlist *playlist;
    Segment *segment;
    uint32_t *picture;
    bool ok;
} Work;
static Work work;
static atomic_bool cancelled;
static Row pending;
static bool requested;
static Playlist *playlist;
static int next_segment;
static Segment *prefetched;
static bool dirty;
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
    case BROWSE:
        work.ok = browse(&work.page);
        break;
    case IMAGE:
        work.picture = malloc(CARD_W * CARD_H * 4);
        work.ok = work.picture && artwork(work.url, work.picture);
        break;
    case RESOLVE:
        work.playlist = resolve(&work.page.source);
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
    atomic_store(&cancelled, true);
    requested = false;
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
    library[0] = history_link();
    pages->rows = library;
    pages->count = favourite_count + 1;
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
        pages->count = favourite_count + 1;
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
    if (row.kind == LIST) {
        list();
        return;
    }
    if (row.kind == HISTORY) {
        if (app.page == pages)
            history_page(++app.page);
        return;
    }
    pending = row;
    app.mode = LOADING;
    requested = true;
    if (row.kind == EPISODE) {
        track = true;
        bool replay = app.page->source.kind == HISTORY;
        snprintf(app.playing, sizeof app.playing, "%.78s  /  %.40s",
                 replay ? row.title : pages[1].source.title, replay ? row.detail : row.title);
    }
}
static void tab(int n) {
    static const char *names[] = {"Découvrir", "Catalogue", "Épisodes", "Ma liste"};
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
        case BROWSE: {
            Kind k = work.page.source.kind;
            if (!work.ok) {
                message(k == CATALOGUE ? "Aucun résultat ou catalogue indisponible."
                                       : "Page indisponible. Vérifiez la connexion Internet.");
                break;
            }
            if (k <= LIST) {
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
        case RESOLVE:
            playlist = work.playlist;
            work.playlist = NULL;
            if (!playlist)
                message("Aucune source HLS compatible pour cet épisode.");
            else {
                next_segment = 0;
                app.duration = playlist->duration_ms / 1000;
                app.seconds = 0;
            }
            break;
        case SEGMENT:
            if (!work.segment) {
                stop();
                message("Segment indisponible ou format incompatible.");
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
    if (requested && work.kind == IDLE) {
        requested = false;
        start(pending.kind == EPISODE ? RESOLVE : BROWSE, pending, NULL);
    }
    if (app.mode == MENU && work.kind == IDLE)
        load_covers();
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
                history_record(&pending, &pages[1].source, &pages[2].source);
                library[0] = history_link();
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
        open_row(*row);
        return;
    }
    bool hero = p->selected < p->featured;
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
#ifdef __XSDK__
    if (b == TRY_DEMO && (app.mode == LOADING || app.mode == MESSAGE)) {
        demo();
        return;
    }
#endif
    if (app.mode == MENU) {
        if (b == TAB_LEFT || b == TAB_RIGHT)
            b = TAB_0 + (app.tab + (b == TAB_LEFT ? 3 : 1)) % 4;
        navigate(b);
        return;
    }
    if (b == BACK || (app.mode == MESSAGE && b == ACCEPT)) {
        stop();
        if (!app.page->count)
            app.sidebar = true;
        return;
    }
    if (app.mode == KEYBOARD) {
        size_t len = strlen(app.query);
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
            else if (app.key == 38)
                app.query[0] = 0;
            else if (app.key == 39)
                b = SUBMIT;
            else if (len < sizeof(app.query) - 1) {
                app.query[len] = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 "[app.key];
                app.query[len + 1] = 0;
            }
        }
        if (b == ERASE && len)
            app.query[len - 1] = 0;
        if (b == SUBMIT) {
            Row q = {.kind = CATALOGUE, .number = 1};
            strcpy(q.path, app.query);
            strcpy(q.title, *app.query ? app.query : "Catalogue");
            open_row(q);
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

void client_init(const char *path) {
    storage = path;
    history_init(path);
    restore();
    tab(DISCOVER);
}
int client_step(Input input, unsigned now) {
    static unsigned last;
    handle(input);
    update();
    if (app.mode != PLAYER && (dirty || now - last > 500)) {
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
    net_close();
}
