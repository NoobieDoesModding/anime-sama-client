#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

#define SITE "https://anime-sama.tv"
enum { ROWS = 5, MAX_ROWS = 2048, MAX_URL = 4096 };
#ifdef __3DS__
enum { CARD_W = 240, CARD_H = 135, SEGMENT_LIMIT = 4 * 1024 * 1024 };
#else
enum { CARD_W = 384, CARD_H = 216, SEGMENT_LIMIT = 16 * 1024 * 1024 };
#endif
typedef enum { DISCOVER, CATALOGUE, RECENT, LIST, SERIES, SEASON, LANGUAGE, EPISODE, HISTORY } Kind;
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
typedef enum { MENU, KEYBOARD, LOADING, MESSAGE, PLAYER } Mode;
typedef struct {
    Mode mode;
    Page *page;
    int tab, nav, hero;
    char playing[128];
    bool sidebar;
    char query[36];
    int key;
    char message[160];
    int seconds, duration;
    bool paused, buffering;
} App;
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
#if defined(__3DS__) || defined(__XSDK__)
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

bool worker_start(int (*fn)(int, const char **));
bool worker_ready(void);
void worker_join(void);
void history_init(const char *storage);
void history_record(const Row *episode, const Row *series, const Row *season);
Row history_link(void);
void history_page(Page *p);
void client_init(const char *path);
int client_step(Input input, unsigned now);
void client_close(void);
