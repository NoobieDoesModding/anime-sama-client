// Shared by Wii U, Vita, 3DS and Xbox 360. Keep the binary favourites layout unchanged.
#include "app.h"
#include <ctype.h>
#include <jansson.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

enum { CAP = 128, FILE_LIMIT = 1024 * 1024 };
typedef struct {
    char episode[64], season[128], language[24];
    json_int_t time;
} Info;
static const char *keys[] = {"histoNom",  "histoUrl", "histoImg", "histoType",
                             "histoLang", "histoEp",  "histoNum", "histoT"};
static Row rows[CAP];
static Info info[CAP];
static int count;
static char path[288];
static bool writable;

static int find(const Row *r) {
    for (int i = 0; i < count; i++)
        if (r->number == rows[i].number && !strcmp(r->path, rows[i].path))
            return i;
    return -1;
}

static void insert(Row r, Info meta) {
    int pos = find(&r);
    if (pos < 0) {
        if (count < CAP)
            count++;
        pos = count - 1;
    }
    memmove(rows + 1, rows, pos * sizeof *rows);
    memmove(info + 1, info, pos * sizeof *info);
    rows[0] = r;
    info[0] = meta;
    snprintf(rows[0].detail, sizeof rows[0].detail, "%.48s / %.22s / %.48s", meta.episode,
             meta.language, meta.season);
}

static bool decode(json_t *root) {
    json_t *cols[8] = {0};
    bool ok = false;
    json_t *data = json_object_get(root, "data");
    const char *app = json_string_value(json_object_get(root, "_app"));
    const char *type = json_string_value(json_object_get(root, "_type"));
    if (!app || strcmp(app, "anime-sama") || !type || strcmp(type, "sauvegarde-bibliotheque") ||
        json_integer_value(json_object_get(root, "_version")) != 1)
        return false;
    for (int i = 0; i < 8; i++) {
        const char *raw = json_string_value(json_object_get(data, keys[i]));
        cols[i] = raw ? json_loads(raw, 0, NULL) : NULL;
        if (!json_is_array(cols[i]) ||
            json_array_size(cols[i]) != json_array_size(cols[0]))
            goto done;
    }
    for (size_t i = 0; i < json_array_size(cols[0]); i++) {
        const char *fields[6];
        for (int k = 0; k < 6; k++) {
            fields[k] = json_string_value(json_array_get(cols[k], i));
            if (!fields[k])
                goto done;
        }
        const char *url = fields[1];
        size_t len = strlen(url);
        json_t *num = json_array_get(cols[6], i), *stamp = json_array_get(cols[7], i);
        if (len <= 12 || len > 242 || strncmp(url, "/catalogue/", 11) || url[len - 1] != '/' ||
            !json_is_integer(num) || !json_is_integer(stamp))
            goto done;
        Row row = {.kind = EPISODE};
        memcpy(row.path, url + 11, len - 12);
        if (!valid_path(row.path, 3))
            goto done;
        if (!strncmp(fields[5], "Chapitre ", 9) || strstr(row.path, "/scan/") ||
            json_integer_value(num) < 0 || json_integer_value(num) >= MAX_ROWS)
            continue;
        row.number = (int)json_integer_value(num);
        copy_text(row.title, sizeof row.title, fields[0], fields[0] + strlen(fields[0]));
        if (strlen(fields[2]) < sizeof row.image &&
            (site_image(fields[2]) ||
             !strncmp(fields[2], "https://cdn.jsdelivr.net/gh/Anime-Sama/IMG@img/",
                      strlen("https://cdn.jsdelivr.net/gh/Anime-Sama/IMG@img/"))))
            strcpy(row.image, fields[2]);
        Info meta = {.time = json_integer_value(stamp)};
        copy_text(meta.season, sizeof meta.season, fields[3], fields[3] + strlen(fields[3]));
        copy_text(meta.language, sizeof meta.language, fields[4], fields[4] + strlen(fields[4]));
        copy_text(meta.episode, sizeof meta.episode, fields[5], fields[5] + strlen(fields[5]));
        insert(row, meta);
    }
    ok = true;
done:
    for (int i = 0; i < 8; i++)
        json_decref(cols[i]);
    if (!ok)
        count = 0;
    return ok;
}

static bool save(void) {
    if (!*path || !writable)
        return false;
    bool ok = false;
    json_t *root =
        json_pack("{s:s,s:s,s:i,s:[s],s:{}}", "_app", "anime-sama", "_type",
                  "sauvegarde-bibliotheque", "_version", 1, "_categories", "histo", "data");
    json_t *data = json_object_get(root, "data");
    for (int k = 0; k < 8; k++) {
        json_t *column = json_array();
        for (int i = count - 1; i >= 0; i--) {
            char url[280];
            snprintf(url, sizeof url, "/catalogue/%s/", rows[i].path);
            const char *fields[] = {rows[i].title,    url,
                                    rows[i].image,    info[i].season,
                                    info[i].language, info[i].episode};
            json_t *item = k < 6 ? json_string(fields[k])
                                 : json_integer(k == 6 ? rows[i].number : info[i].time);
            if (json_array_append_new(column, item)) {
                json_decref(column);
                goto done;
            }
        }
        char *str = json_dumps(column, JSON_COMPACT);
        json_decref(column);
        if (!str)
            goto done;
        int result = json_object_set_new(data, keys[k], json_string(str));
        free(str);
        if (result)
            goto done;
    }
    char tmp[300];
    snprintf(tmp, sizeof tmp, "%s.tmp", path);
    FILE *f = fopen(tmp, "wb");
    if (f) {
        int result = json_dumpf(root, f, JSON_COMPACT);
        ok = fclose(f) == 0 && !result && rename(tmp, path) == 0;
    }
done:
    json_decref(root);
    return ok;
}

void history_init(const char *storage) {
    count = 0;
    writable = false;
    path[0] = 0;
    const char *suffix = strstr(storage, "list.bin");
    if (!suffix || suffix - storage > 255)
        return;
    snprintf(path, sizeof path, "%.*shistory.json", (int)(suffix - storage), storage);
    FILE *f = fopen(path, "rb");
    bool importing = !f;
    if (!f) {
        char source[288];
        snprintf(source, sizeof source, "%.*simport.json", (int)(suffix - storage), storage);
        f = fopen(source, "rb");
    }
    writable = true;
    if (!f)
        return;
    long size = fseek(f, 0, SEEK_END) == 0 ? ftell(f) : -1;
    rewind(f);
    json_t *root =
        size > 0 && size <= FILE_LIMIT ? json_loadf(f, JSON_REJECT_DUPLICATES, NULL) : NULL;
    fclose(f);
    bool ok = decode(root);
    json_decref(root);
    writable = ok || importing;
    if (ok && importing)
        writable = save();
}

void history_record(const Row *episode, const Row *series, const Row *season) {
    if (episode->kind != EPISODE || !valid_path(episode->path, 3))
        return;
    Row row = *episode;
    Info meta = {0};
    int pos = find(episode);
    if (pos >= 0) {
        row = rows[pos];
        meta = info[pos];
    } else {
        strcpy(row.title, series->title);
        strcpy(row.image, series->image);
        strcpy(meta.season, season->title);
        const char *lang = strrchr(row.path, '/') + 1;
        for (size_t i = 0; lang[i] && i + 1 < sizeof meta.language; i++)
            meta.language[i] = toupper((unsigned char)lang[i]);
        snprintf(meta.episode, sizeof meta.episode, "Episode %d", row.number + 1);
    }
    meta.time = (json_int_t)time(NULL) * 1000;
    if (meta.time < 0)
        meta.time = 0;
    insert(row, meta);
    writable = save();
}

// Local index titles end in " / Ép. N". Extract the series without
// depending on the (possibly empty) catalogue navigation stack.
void history_local(const Row *local) {
    if (local->kind != LOCAL || !valid_path(local->path, 3))
        return;
    Row episode = *local;
    episode.kind = EPISODE;
    Row season = {0};
    const char *start = strchr(local->path, '/') + 1;
    const char *end = strchr(start, '/');
    copy_text(season.title, sizeof season.title, start, end);
    char *suffix = strstr(episode.title, " / Ép. ");
    if (suffix)
        *suffix = 0;
    history_record(&episode, &episode, &season);
}

Row history_link(void) {
    Row link = {.kind = HISTORY, .title = "Historique"};
    snprintf(link.detail, sizeof link.detail, "%d épisode%s%s", count, count == 1 ? "" : "s",
             writable ? "" : " / En mémoire uniquement");
    if (count && writable)
        snprintf(link.detail, sizeof link.detail, "%d ép. / %.72s / %.28s",
                 count, rows[0].title, info[0].episode);
    return link;
}

void history_page(Page *p) { *p = (Page){.source = history_link(), .count = count, .rows = rows}; }
