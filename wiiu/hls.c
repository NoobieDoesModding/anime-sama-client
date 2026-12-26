#include "app.h"
#include <ctype.h>
#include <jansson.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>

extern json_t *variable(const char *doc, const char *key);
static bool vidmoly(const char *s) {
    return !strcmp(s, "ansembed.net") || !strcmp(s, "vidmoly.to") || !strcmp(s, "vidmoly.net") ||
           !strcmp(s, "vidmoly.biz");
}
static bool suffix(const char *s, const char *end) {
    size_t n = strlen(s), k = strlen(end);
    return n > k && !strcmp(s + n - k, end);
}
static bool host(const char *url, char name[256]) {
    if (strncmp(url, "https://", 8) || strlen(url) >= MAX_URL || strpbrk(url, "\\\r\n\t "))
        return false;
    const char *path = strchr(url + 8, '/');
    if (!path || path - url - 8 > 255 || path == url + 8)
        return false;
    for (const char *s = url + 8; s < path; s++)
        if (!isalnum((unsigned char)*s) && *s != '.' && *s != '-')
            return false;
    memcpy(name, url + 8, path - url - 8);
    name[path - url - 8] = 0;
    return true;
}
static bool ext(const char *url, const char *extension) {
    size_t n = strcspn(url, "?#"), k = strlen(extension);
    return n > k && !strncmp(url + n - k, extension, k);
}
static bool playlist_url(const char *url, bool uq) {
    char domain[256];
    return host(url, domain) && ext(url, ".m3u8") &&
           (uq ? suffix(domain, ".uqload.vc")
               : (suffix(domain, ".vmptp.online") || suffix(domain, ".vmpx.online")));
}

// Only expand the source URL in Uqload's base-36 dictionary. No script execution.
static bool unpack(char *html, char *url) {
    for (char *block = html; (block = strstr(block, "return p}('"));) {
        block += 11;
        char *end = strstr(block, "',36,");
        if (!end)
            break;
        char *dict = strstr(end, ",'"), *raw = strstr(block, ":[{");
        if (!dict || !raw || raw >= end)
            continue;
        dict += 2;
        char *tail = strstr(dict, "'.split('|')");
        if (!tail || tail - dict > 131072)
            continue;
        raw = strstr(raw, ":\"");
        if (!raw || raw >= end)
            continue;
        raw += 2;
        char *last = strchr(raw, '"');
        if (!last || last > end || last - raw >= MAX_URL)
            continue;
        *tail = 0;
        char *words[4096];
        int count = 0;
        while (dict && count < 4096)
            words[count++] = strsep(&dict, "|");
        size_t used = 0;
        while (raw < last) {
            char *token = raw;
            size_t len = strspn(raw, "abcdefghijklmnopqrstuvwxyz0123456789_");
            if (!len)
                len = 1;
            raw += len;
            if (isalnum((unsigned char)*token)) {
                char *after;
                unsigned long idx = strtoul(token, &after, 36);
                if (after == raw && idx < (unsigned)count && *words[idx]) {
                    token = words[idx];
                    len = strlen(token);
                }
            }
            if (used + len >= MAX_URL)
                return false;
            memcpy(url + used, token, len);
            used += len;
        }
        url[used] = 0;
        return playlist_url(url, true);
    }
    return false;
}
static bool source(char *html, bool uq, char *url) {
    if (uq)
        return unpack(html, url);
    for (char *s = html; (s = strstr(s, "sources"));) {
        s += 7;
        char *file = strstr(s, "file");
        if (!file || file - s > 60)
            continue;
        char *start = strstr(file, "https://");
        if (!start || start - file > 20)
            continue;
        size_t n = strcspn(start, "\"' \t\r\n");
        if (n >= MAX_URL)
            continue;
        memcpy(url, start, n);
        url[n] = 0;
        if (playlist_url(url, false))
            return true;
    }
    return false;
}

// Resolve a relative HLS reference on its original HTTPS host.
static bool join(const char *base, const char *path, char *out) {
    char a[256], b[256];
    if (!host(base, a) || !*path)
        return false;
    size_t prefix = 0;
    if (strncmp(path, "https://", 8)) {
        const char *slash = strchr(base + 8, '/');
        if (*path != '/') {
            const char *end = base + strcspn(base, "?#");
            while (end > slash && end[-1] != '/')
                end--;
            slash = end;
        }
        prefix = slash - base;
    }
    if (prefix + strlen(path) >= MAX_URL)
        return false;
    memcpy(out, base, prefix);
    strcpy(out + prefix, path);
    return host(out, b) && !strcmp(a, b);
}
void free_playlist(Playlist *p) {
    if (p) {
        for (int i = 0; i < p->count; i++)
            free(p->segments[i].url);
        free(p);
    }
}

static Playlist *parse(char *text, const char *base, char *variant) {
    if (strncmp(text, "#EXTM3U", 7) || strstr(text, "#EXT-X-KEY:") || strstr(text, "#EXT-X-MAP:") ||
        strstr(text, "#EXT-X-BYTERANGE:") || strstr(text, "#EXT-X-MEDIA:"))
        return NULL;
    Playlist *p = calloc(1, sizeof *p);
    if (!p)
        return NULL;
    long best = 0, rate = 0;
    int duration = 0;
    char *line;
    while ((line = strsep(&text, "\r\n"))) {
        if (!*line)
            continue;
        if (!strncmp(line, "#EXT-X-STREAM-INF:", 18)) {
            char *band = strstr(line, "BANDWIDTH=");
            rate = band ? strtol(band + 10, NULL, 10) : 0;
#ifdef PS4
            const char *res = strstr(line, "RESOLUTION=");
            int width, height;
            if (res && sscanf(res + 11, "%dx%d", &width, &height) == 2 &&
                (width > 1920 || height > 1080))
                rate = -1;
#endif
        } else if (!strncmp(line, "#EXTINF:", 8)) {
            double sec = strtod(line + 8, NULL);
            if (!(sec > 0 && sec <= 30))
                break;
            duration = (int)(sec * 1000 + .5);
        } else if (!strcmp(line, "#EXT-X-ENDLIST")) {
            if (p->count)
                return p;
            break;
        } else if (*line != '#') {
            char url[MAX_URL];
            if (!join(base, line, url))
                break;
#ifdef PS4
            if (rate == -1) {
                rate = 0;
                continue;
            }
#endif
            if (rate > 0 && ext(url, ".m3u8")) {
#ifdef PS4
                if (rate > best) {
#else
                if (!best || rate < best) {
#endif
                    best = rate;
                    strcpy(variant, url);
                }
                rate = 0;
            } else if (duration > 0 && ext(url, ".ts") && p->count < 4096) {
                char *link = strdup(url);
                if (!link)
                    break;
                p->segments[p->count++] = (Link){link, p->duration_ms};
                p->duration_ms += duration;
                duration = 0;
            } else
                break;
        }
    }
    free_playlist(p);
    return NULL;
}

static Playlist *links(const char *page, const char *token, const char *id, bool uq) {
    char endpoint[MAX_URL], url[MAX_URL], name[256];
    if (snprintf(endpoint, sizeof endpoint, "%s/api/lien.php?j=%s&l=%s", site_root, token, id) >= MAX_URL)
        return NULL;
    Buffer b;
    if (!download(endpoint, page, 32768, &b))
        return NULL;
    json_t *data = json_loads(b.data, 0, NULL);
    free(b.data);
    char referer[sizeof site_root + 1];
    snprintf(referer, sizeof referer, "%s/", site_root);
    const char *embed = json_string_value(json_object_get(data, "u"));
    bool ok = embed && host(embed, name) && (uq ? !strcmp(name, "uqload.vc") : vidmoly(name)) &&
              download(embed, referer, 2 * 1024 * 1024, &b);
    json_decref(data);
    if (!ok)
        return NULL;
    ok = source(b.data, uq, url);
    free(b.data);
    if (!ok)
        return NULL;
    for (int i = 0; i < 2; i++) {
        if (!download(url, NULL, 512 * 1024, &b))
            return NULL;
        char variant[MAX_URL] = {0};
        Playlist *p = parse(b.data, url, variant);
        free(b.data);
        if (p || !*variant)
            return p;
        strcpy(url, variant);
    }
    return NULL;
}
Playlist *resolve(const Row *episode) {
    if (!valid_path(episode->path, 3))
        return NULL;
    char page[512];
    snprintf(page, sizeof page, "%s/catalogue/%s/", site_root, episode->path);
    Buffer b;
    if (!download(page, NULL, 4 * 1024 * 1024, &b))
        return NULL;
    json_t *meta = variable(b.data, "epsMeta"), *jeton = variable(b.data, "epsJeton");
    const char *token = json_string_value(jeton);
    char ids[2][24] = {{0}};
    for (int i = 1; i <= 20; i++) {
        char var[16];
        snprintf(var, sizeof var, "eps%d", i);
        json_t *array = variable(b.data, var);
        const char *entry = json_string_value(json_array_get(array, episode->number));
        if (entry && !strncmp(entry, "lien:", 5)) {
            const char *id = entry + 5;
            const char *domain = json_string_value(json_array_get(json_object_get(meta, id), 0));
            if (domain && *id && strlen(id) < sizeof ids[0] &&
                strspn(id, "0123456789") == strlen(id)) {
                if (!strcmp(domain, "uqload.vc"))
                    strcpy(ids[0], id);
                if (vidmoly(domain))
                    strcpy(ids[1], id);
            }
        }
        json_decref(array);
    }
    free(b.data);
    Playlist *result = NULL;
    if (token &&
        strspn(token, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.-") ==
            strlen(token))
        for (int i = 0; i < 2 && !result && !interrupted(); i++)
            if (*ids[i])
                result = links(page, token, ids[i], i == 0);
    json_decref(jeton);
    json_decref(meta);
    return result;
}
