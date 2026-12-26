#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

#define SITE "https://anime-sama.tv"
enum { DOMAIN_SIZE = 128 };
extern char site_root[DOMAIN_SIZE + 8];
bool site_image(const char *url);
bool valid_domain(const char *name);
enum { ROWS = 5, MAX_ROWS = 2048, MAX_URL = 4096 };
#ifdef PS4
enum { CARD_W = 1280, CARD_H = 720, SEGMENT_LIMIT = 32 * 1024 * 1024 };
#elif defined(__3DS__)
enum { CARD_W = 240, CARD_H = 135, SEGMENT_LIMIT = 4 * 1024 * 1024 };
#else
enum { CARD_W = 384, CARD_H = 216, SEGMENT_LIMIT = 16 * 1024 * 1024 };
#endif
typedef enum { DISCOVER, CATALOGUE, RECENT, LIST, SERIES, SEASON, LANGUAGE, EPISODE, HISTORY, SITE_SETTINGS, SAVE_ONE, SAVE_ALL, LOCAL, APPEARANCE, CHOOSE_THEME, LAYOUTS, CHOOSE_LAYOUT, MANGAS, CHAPTERS, READ_CHAPTER } Kind;
typedef struct {
    int id;
    const char *name, *hint;
    uint32_t paper, surface, panel, ink, muted, accent, hero, glow;
} ConsoleTheme;
extern const ConsoleTheme *ui_theme;
// Paths below /catalogue/ or simple search terms, never arbitrary hostnames.
typedef struct {
    Kind kind;
    int number;
    char path[256];
    char title[128], detail[128], image[256];
} Row;
typedef struct {
    int selected, count, featured;
    Row source;
    Row *rows;
    char synopsis[640];
} Page;
#if defined(PS4) || defined(__XSDK__)
#define TV_LAYOUTS 1
#endif
typedef enum { CLASSIC, CINEMA, GALLERY, LAYOUT_COUNT } Layout;
typedef enum { MENU, KEYBOARD, LOADING, MESSAGE, PLAYER, BOOT, READER } Mode;
typedef struct {
    uint8_t *rgb;
    int width, height, index, count;
    int scroll;
    bool zoom, hidden;
} Scan;
static inline int scan_steps(const Scan *s) {
    // At full width a step advances about two thirds of a screen.
    int rows = (s->height * 16 + s->width * 9 - 1) / (s->width * 9);
    return rows > 1 ? (rows - 1) * 2 : 1;
}
bool manga_browse(Page *page);
bool manga_read(const Row *chapter, Scan *scan);
void manga_close(void);
static inline bool manga_menu(const Page *p) {
    return p->source.kind == MANGAS || p->source.kind == CHAPTERS;
}
typedef struct {
    Mode mode;
    Layout layout;
    unsigned boot_ms;
    float focus, lift, slide, transfer;
    int transfer_count, transfer_episode;
    bool transfer_paused;
    char transfer_path[256], transfer_label[128], transfer_name[128];
    unsigned phase;
    Page *page;
    Scan scan;
    int tab, nav, hero;
    char playing[128];
    bool sidebar;
    char query[36], domain[DOMAIN_SIZE];
    bool editing_site;
    int key;
    char message[160], progress[128];
    int seconds, duration;
    bool paused, buffering;
} App;
static inline const char *loading_text(const App *a) {
    return *a->progress ? a->progress : "Chargement...";
}
typedef enum {
    NONE,
    UP,
    DOWN,
    LEFT,
    RIGHT,
    ACCEPT,
    BACK,
    ERASE,
    SUBMIT,
    FIND,
    FAVOURITE,
    TAB_0,
    TAB_1,
    TAB_2,
    TAB_3,
    PREV,
    NEXT,
    TAB_LEFT,
    TAB_RIGHT,
    TRY_DEMO
} Button;
typedef struct {
    Button button;
    bool touch;
    int x, y;
} Input;

bool screen_init(void);
void screen_close(void);
void draw(const App *app, const uint32_t *frame);
Button touch(const App *app, int x, int y, int *selection);
bool saved(const Row *row);
const uint32_t *cover(const char *url);
int visible(const App *app, int index);

typedef bool (*ChunkSink)(void *ctx, const char *bytes, size_t count);
bool download_into(const char *url, ChunkSink sink, void *ctx);
typedef struct {
    char *data;
    size_t len, capacity, limit;
} Buffer;
bool download(const char *url, const char *referer, size_t limit, Buffer *out);
void net_close(void);
bool interrupted(void);
bool browse(Page *page);
bool artwork(const char *url, uint32_t *pixels);
bool valid_path(const char *path, int parts);
void copy_text(char *dst, size_t size, const char *start, const char *end);

typedef struct {
    char *url;
    int start_ms;
} Link;
typedef struct {
    int count, duration_ms;
    Link segments[4096];
} Playlist;
void offline_init(const char *storage);
unsigned offline_kib(void);
unsigned offline_percent(void);
unsigned offline_episode(void);
void offline_reset(void);
void offline_progress(char *text, size_t size);
bool offline_list(Page *page);
Playlist *offline_open(const Row *row);
const char *offline_save(Row row, int count);
Playlist *resolve(const Row *episode);
void free_playlist(Playlist *playlist);

typedef struct {
    int offset, size;
} Packet;
typedef struct {
    uint8_t *video;
    int count, samples;
    Packet frames[2048];
    int16_t *pcm;
} Segment;
#if defined(__3DS__) || defined(__XSDK__) || defined(__SWITCH__) || defined(ANIME_PLAYSTATION)
#define USE_AVCODEC 1
#endif
#ifdef USE_AVCODEC
bool decode_audio(Segment *segment, uint8_t *data, size_t len);
bool decode_cover(const Buffer *buffer, uint32_t *pixels);
#endif
Segment *segment_load(const char *url);
void segment_free(Segment *segment);
void audio_init(void);
void audio_close(void);
bool player_push(Segment *s, int start_ms, int length_ms);
bool player_tick(App *app);
void player_close(void);
void player_pause(App *app);
bool player_needs_data(void);

bool worker_background(void);
bool worker_start(int (*fn)(int, const char **));
bool worker_ready(void);
void worker_join(void);
void history_init(const char *storage);
void history_local(const Row *episode);
void history_record(const Row *episode, const Row *series, const Row *season);
Row history_link(void);
void history_page(Page *p);
void client_init(const char *path);
int client_step(Input input, unsigned now);
void client_close(void);
