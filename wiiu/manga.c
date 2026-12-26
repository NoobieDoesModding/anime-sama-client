// Native MangaDex adapter for the Kotatsu Redo profile in kotatsu.h.
// Only the existing catalogue worker touches the manifest or decoder.
#include "app.h"
#include "kotatsu.h"
#include <jansson.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define STBI_NO_STDIO
#define STBI_NO_THREAD_LOCALS
#define STBI_ONLY_JPEG
#define STBI_ONLY_PNG
#define STBI_NO_LINEAR
#define STBI_NO_HDR
#define STBI_MAX_DIMENSIONS 16384
#define STB_IMAGE_IMPLEMENTATION
#include "stb_image.h"

static const char *field(json_t *obj, const char *key) {
    const char *s = json_string_value(json_object_get(obj, key));
    return s ? s : "";
}

static bool uuid(const char *s) {
    if (strlen(s) != 36) return false;
    for (int i = 0; i < 36; i++) {
        bool dash = i == 8 || i == 13 || i == 18 || i == 23;
        if (dash ? s[i] != '-' : !strchr("0123456789abcdefABCDEF", s[i])) return false;
    }
    return true;
}

static json_t *request_json(const char *url) {
    Buffer b;
    if (!download(url, NULL, 3 * 1024 * 1024, &b) &&
        (interrupted() || !download(url, NULL, 3 * 1024 * 1024, &b))) return NULL;
    json_t *obj = json_loadb(b.data, b.len, 0, NULL);
    free(b.data);
    return obj;
}

static const char *title_of(json_t *attrs) {
    json_t *titles = json_object_get(attrs, "title");
    const char *s = field(titles, "fr");
    if (!*s) s = field(titles, "en");
    if (!*s) s = field(titles, "ja-ro");
    if (!*s) {
        void *it = json_object_iter(titles);
        if (it) s = field(titles, json_object_iter_key(it));
    }
    return s;
}

bool manga_browse(Page *page) {
    const Row *q = &page->source;
    char url[768];
    bool feed = q->kind == CHAPTERS;
    if (q->number < 0 || q->number >= 10000) return false;
    if (feed) {
        if (!uuid(q->path)) return false;
        snprintf(url, sizeof url, MD_FEED "%s%d%s", q->path, MD_ORDER, q->number,
                 "&translatedLanguage%5B%5D=fr&translatedLanguage%5B%5D=en&includeExternalUrl=0");
    } else {
        char query[sizeof q->path];
        strcpy(query, q->path);
        if (strspn(query, "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ") != strlen(query)) return false;
        for (char *s = query; *s; s++) if (*s == ' ') *s = '+';
        snprintf(url, sizeof url, MD_LIST "%s%s%s", q->number,
                 MD_FILTER "&contentRating%5B%5D=safe&hasAvailableChapters=true",
                 *query ? "&title=" : "", query);
    }
    json_t *obj = request_json(url);
    if (!obj) return false;
    json_t *data = json_object_get(obj, "data");
    size_t n = json_array_size(data);
    if (n && n <= 500) page->rows = calloc(n + 2, sizeof(Row));
    if (!page->rows) {
        json_decref(obj);
        return false;
    }
    for (size_t i = 0; i < n; i++) {
        json_t *entry = json_array_get(data, i);
        json_t *attrs = json_object_get(entry, "attributes");
        const char *id = field(entry, "id");
        if (!uuid(id) || !json_is_object(attrs)) continue;
        Row *row = page->rows + page->count;
        if (feed) {
            if (*field(attrs, "externalUrl") || json_is_true(json_object_get(attrs, "isUnavailable")) ||
                json_integer_value(json_object_get(attrs, "pages")) <= 0) continue;
            row->kind = READ_CHAPTER;
            const char *num = field(attrs, "chapter");
            snprintf(row->title, sizeof row->title, "%s%s   ·   %s", *num ? "Chapitre " : "Hors série",
                     num, !strcmp(field(attrs, "translatedLanguage"), "fr") ? "FR" : "EN");
            const char *label = field(attrs, "title");
            snprintf(row->detail, sizeof row->detail, "%s", *label ? label : q->title);
        } else {
            const char *name = title_of(attrs);
            if (!*name) continue;
            row->kind = CHAPTERS;
            snprintf(row->title, sizeof row->title, "%s", name);
            const char *status = field(attrs, "status");
            const char *label = !strcmp(status, "ongoing") ? "En cours" :
                                !strcmp(status, "completed") ? "Terminé" :
                                !strcmp(status, "hiatus") ? "En pause" :
                                !strcmp(status, "cancelled") ? "Arrêté" : "FR / EN";
            snprintf(row->detail, sizeof row->detail, "MangaDex   ·   %s", label);
        }
        strcpy(row->path, id);
        page->count++;
    }
    int next = q->number + (int)n;
    if (next < 10000 && next < json_integer_value(json_object_get(obj, "total"))) {
        Row *link = &page->rows[page->count++];
        *link = *q;
        link->number = next;
        strcpy(link->title, "Page suivante");
    }
    if (q->number) {
        Row *link = &page->rows[page->count++];
        *link = *q;
        int step = (int)json_integer_value(json_object_get(obj, "limit"));
        link->number = step > 0 && step <= q->number ? q->number - step : 0;
        strcpy(link->title, "Page précédente");
    }
    json_decref(obj);
    return page->count > 0;
}

static char manifest_id[37];
static json_t *manifest;
void manga_close(void) {
    json_decref(manifest);
    manifest = NULL;
    *manifest_id = 0;
}

static bool image_host(const char *url) {
    if (strncmp(url, "https://", 8)) return false;
    const char *host = url + 8;
    size_t n = strspn(host, "abcdefghijklmnopqrstuvwxyz0123456789.-");
    if (host[n] && strcmp(host + n, ":443")) return false;
    const char *suffix = ".mangadex.network";
    return (n > strlen(suffix) && !memcmp(host + n - strlen(suffix), suffix, strlen(suffix))) ||
           (n == strlen("uploads.mangadex.org") && !memcmp(host, "uploads.mangadex.org", n));
}

static bool decode_page(Buffer *b, Scan *scan) {
    int w, h, channels;
    if (!stbi_info_from_memory((uint8_t *)b->data, (int)b->len, &w, &h, &channels)) return false;
#ifdef __3DS__
    const int limit = 3000000;
#else
    const int limit = 12000000;
#endif
    if (w <= 0 || h <= 0 || w > limit / h || w > h * 12 || h > w * 80) return false;
    scan->rgb = stbi_load_from_memory((uint8_t *)b->data, (int)b->len, &scan->width, &scan->height,
                                      &channels, 3);
    return scan->rgb != NULL;
}

bool manga_read(const Row *row, Scan *scan) {
    if (!uuid(row->path) || row->number < 0) return false;
    char url[1024];
    if (strcmp(manifest_id, row->path)) {
        manga_close();
        snprintf(url, sizeof url, MD_PAGES, row->path);
        manifest = request_json(url);
        if (!manifest) return false;
        strcpy(manifest_id, row->path);
    }
    const char *base = field(manifest, "baseUrl");
    json_t *chapter = json_object_get(manifest, "chapter");
    const char *hash = field(chapter, "hash");
    json_t *pages = json_object_get(chapter, "data");
    json_t *small = json_object_get(chapter, "dataSaver");
    size_t count = json_array_size(pages);
    if (!image_host(base) || !*hash || strspn(hash, "0123456789abcdefABCDEF") != strlen(hash) ||
        !count || count > 4096) {
        manga_close();
        return false;
    }
    scan->count = (int)count;
    scan->index = row->number < scan->count ? row->number : 0;
    for (int pass = 0; pass < 2 && !interrupted(); pass++) {
#if defined(__3DS__) || defined(__vita__) || defined(__WIIU__)
        bool saver = pass == 0;
#else
        bool saver = pass == 1;
#endif
        if (saver && json_array_size(small) != count) continue;
        const char *name = json_string_value(json_array_get(saver ? small : pages, scan->index));
        if (!name || !*name || strstr(name, "..") ||
            strspn(name, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.") != strlen(name))
            continue;
        int n = snprintf(url, sizeof url, "%s/%s/%s/%s", base, saver ? MD_SAVER : MD_ORIGINAL, hash, name);
        if (n < 0 || (size_t)n >= sizeof url) continue;
        Buffer b;
        if (!download(url, "https://mangadex.org/", 8 * 1024 * 1024, &b)) continue;
        bool ok = decode_page(&b, scan);
        free(b.data);
        if (ok) return true;
    }
    manga_close();
    return false;
}
