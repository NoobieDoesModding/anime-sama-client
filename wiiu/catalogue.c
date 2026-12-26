#include "app.h"
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <jansson.h>

char site_root[DOMAIN_SIZE + 8] = SITE;

bool site_image(const char *url) {
    size_t len = strlen(site_root);
    return !strncmp(url, site_root, len) && !strncmp(url + len, "/img/", 5);
}

bool valid_domain(const char *name) {
    size_t label = 0;
    bool dot = false, alpha = false;
    for (size_t i = 0; name[i]; i++) {
        char c = name[i];
        if (i >= DOMAIN_SIZE - 1)
            return false;
        if (c == '.') {
            if (!label || name[i - 1] == '-')
                return false;
            label = 0;
            dot = true;
            alpha = false;
        } else {
            if (c >= 'a' && c <= 'z')
                alpha = true;
            else if (!(c >= '0' && c <= '9') && !(label && c == '-'))
                return false;
            if (++label > 63)
                return false;
        }
    }
    return dot && label && alpha && name[strlen(name) - 1] != '-';
}

void copy_text(char *dst, size_t size, const char *start, const char *end) {
    size_t n = 0;
    while (start < end && n + 1 < size) {
        if (*start == '<') {
            const char *tag = memchr(start, '>', end - start);
            if (!tag)
                break;
            start = tag + 1;
            continue;
        }
        if (*start == '&') {
            static const struct {
                const char *name;
                char c;
            } entities[] = {{"&amp;", '&'},  {"&quot;", '"'}, {"&#039;", 39}, {"&#39;", 39},
                            {"&nbsp;", ' '}, {"&lt;", '<'},   {"&gt;", '>'}};
            bool matched = false;
            for (unsigned i = 0; i < sizeof entities / sizeof *entities; i++) {
                size_t len = strlen(entities[i].name);
                if ((size_t)(end - start) >= len && !memcmp(start, entities[i].name, len)) {
                    dst[n++] = entities[i].c;
                    start += len;
                    matched = true;
                    break;
                }
            }
            if (matched)
                continue;
        }
        if (isspace((unsigned char)*start)) {
            if (n && dst[n - 1] != ' ')
                dst[n++] = ' ';
            start++;
        } else
            dst[n++] = *start++;
    }
    dst[n] = 0;
}

bool valid_path(const char *path, int parts) {
    if (!*path || strlen(path) > 230)
        return false;
    int n = 1;
    for (const char *p = path; *p; p++) {
        if (*p == '/') {
            if (p == path || p[-1] == '/' || !p[1])
                return false;
            n++;
        } else if (!isalnum((unsigned char)*p) && *p != '-' && *p != '_' && *p != '.')
            return false;
    }
    return n == parts && !strstr(path, "..") && *path != '.' && !strstr(path, "/.");
}

static bool field(char *dst, size_t size, const char *s, const char *key, char stop) {
    s = strstr(s, key);
    if (!s)
        return false;
    s += strlen(key);
    const char *end = strchr(s, stop);
    if (!end)
        return false;
    copy_text(dst, size, s, end);
    return *dst != 0;
}
static Row *add(Page *p, Kind kind) {
    if (p->count >= MAX_ROWS)
        return NULL;
    if (p->count % 16 == 0) {
        Row *rows = realloc(p->rows, (p->count + 16) * sizeof(Row));
        if (!rows)
            return NULL;
        p->rows = rows;
    }
    Row *row = &p->rows[p->count++];
    *row = (Row){.kind = kind};
    return row;
}
static void cards(Page *p, char *html, bool hero) {
    const char *key = hero ? "<div class=\"ak-slide\"" : "<div class=\"as-carte ";
    for (char *card = strstr(html, key); card && p->count < MAX_ROWS;) {
        char *next = strstr(card + 1, key);
        if (next)
            *next = 0;
        Row row = {.kind = SERIES};
        char tmp[256];
        bool valid;
        if (hero) {
            valid = !strncmp(card, "<div class=\"ak-slide\">", 22) &&
                    field(row.title, sizeof row.title, card, "class=\"ak-slide-title\">", '<') &&
                    field(row.path, sizeof row.path, card, "href=\"/catalogue/", '/');
            if (field(tmp, sizeof tmp, card, "<img src=\"", '"') && !strncmp(tmp, "/img/", 5) &&
                strlen(tmp) + strlen(site_root) < sizeof row.image) {
                strcpy(row.image, site_root);
                strcat(row.image, tmp);
            }
            const char *genre = card;
            for (int i = 0; i < 3 && (genre = strstr(genre, "class=\"ak-genre-tag\">")); i++) {
                genre += strlen("class=\"ak-genre-tag\">");
                const char *end = strchr(genre, '<');
                if (!end)
                    break;
                copy_text(tmp, sizeof tmp, genre, end);
                if (strlen(tmp) + strlen(row.detail) + 5 >= sizeof row.detail)
                    break;
                if (i)
                    strcat(row.detail, "  /  ");
                strcat(row.detail, tmp);
            }
        } else {
            valid = field(row.title, sizeof row.title, card, "data-nom=\"", '"') &&
                    field(row.path, sizeof row.path, card, "data-url=\"/catalogue/", '/');
            field(row.image, sizeof row.image, card, "<img src=\"", '"');
            const char *info = strstr(card, "class=\"as-carte-info\"");
            if (info)
                field(row.detail, sizeof row.detail, info, "<span>", '<');
        }
        if (valid && valid_path(row.path, 1)) {
            Row *slot = add(p, SERIES);
            if (slot)
                *slot = row;
        }
        if (next)
            *next = '<';
        card = next;
    }
}

static void pagination(Page *p, int number, const char *label) {
    Row *row = add(p, CATALOGUE);
    if (!row)
        return;
    *row = p->source;
    row->number = number;
    strcpy(row->title, label);
    snprintf(row->detail, sizeof row->detail, "Page %d", number);
}
static void seasons(Page *p, char *html) {
    const char *syn = strstr(html, "id=\"synopsisText\"");
    if (syn && (syn = strchr(syn, '>'))) {
        const char *end = strstr(syn, "</p>");
        if (end)
            copy_text(p->synopsis, sizeof p->synopsis, syn + 1, end);
    }
    for (char *s = html; *s;) {
        char *a = strstr(s, "/*"), *b = strstr(s, "<!--");
        char *comment = !a ? b : !b ? a : a < b ? a : b;
        if (!comment)
            break;
        char *end = strstr(comment, comment == a ? "*/" : "-->");
        if (!end)
            break;
        s = end + (comment == a ? 2 : 3);
        memset(comment, ' ', s - comment);
    }
    for (char *s = html; *s;) {
        char *next = strchr(s, '\n');
        if (next)
            *next = 0;
        while (isspace((unsigned char)*s))
            s++;
        if (!strncmp(s, "panneauAnime(", 13)) {
            char title[128], path[256];
            if (sscanf(s + 13, " %*[\"']%127[^\"']%*[\"'] , %*[\"']%255[^\"']", title, path) == 2) {
                size_t n = strlen(path);
                if (n && path[n - 1] == '/')
                    path[n - 1] = 0;
                if (valid_path(path, 2) && strlen(path) + strlen(p->source.path) < 230) {
                    Row *row = add(p, SEASON);
                    if (!row)
                        break;
                    strcpy(row->title, title);
                    strcpy(row->path, p->source.path);
                    strcat(row->path, "/");
                    strcat(row->path, path);
                    strcpy(row->detail, p->source.title);
                }
            }
        }
        if (!next)
            break;
        s = next + 1;
    }
}
static void languages(Page *p, char *html) {
    char *slash = strrchr(p->source.path, '/');
    if (!slash)
        return;
    int prefix = slash + 1 - p->source.path;
    const char *code = slash + 1;
    for (char *s = html;;) {
        bool exists = false;
        for (int i = 0; i < p->count; i++)
            if (!strcmp(p->rows[i].path + prefix, code))
                exists = true;
        if (!exists && valid_path(code, 1) && strlen(code) < 24 && prefix + strlen(code) < 230) {
            Row *r = add(p, LANGUAGE);
            if (!r)
                break;
            memcpy(r->path, p->source.path, prefix);
            strcpy(r->path + prefix, code);
            strcpy(r->detail, p->source.title);
            for (int i = 0; code[i]; i++)
                r->title[i] = toupper((unsigned char)code[i]);
        }
        static const char pattern[] = "<a href=\"../";
        char *a;
        while ((a = strstr(s, pattern))) {
            s = a + sizeof pattern - 1;
            char *end = strchr(s, '>'), *cls = strstr(s, "class=\"ct-langue");
            if (end && cls && cls < end)
                break;
        }
        if (!a)
            break;
        char *end = strchr(s, '"');
        if (!end)
            break;
        *end = 0;
        code = s;
        s = end + 1;
    }
}

json_t *variable(const char *doc, const char *key) {
    char marker[48];
    snprintf(marker, sizeof marker, "var %s = ", key);
    const char *s = strstr(doc, marker);
    return s ? json_loads(s + strlen(marker), JSON_DISABLE_EOF_CHECK | JSON_DECODE_ANY, NULL)
             : NULL;
}

bool browse(Page *p) {
    Row *q = &p->source;
    char url[768];
    snprintf(url, sizeof url, "%s/", site_root);
    if (q->kind == CATALOGUE) {
        char query[256];
        strcpy(query, q->path);
        for (char *c = query; *c; c++)
            if (*c == ' ')
                *c = '+';
        snprintf(url, sizeof url, "%s/catalogue/?%s%s%spage=%d", site_root, *query ? "search=" : "", query,
                 *query ? "&" : "", q->number);
    } else if (q->kind >= SERIES) {
        if (!valid_path(q->path, q->kind == SERIES ? 1 : 3))
            return false;
        snprintf(url, sizeof url, "%s/catalogue/%s/", site_root, q->path);
    }
    Buffer b;
    if (!download(url, NULL, 4 * 1024 * 1024, &b))
        return false;
    char *html = b.data;
    switch (q->kind) {
    case DISCOVER:
    case RECENT: {
        char *recent = strstr(html, "id=\"containerAjoutsAnimes\"");
        if (q->kind == DISCOVER) {
            cards(p, html, true);
            p->featured = p->count;
        }
        if (recent) {
            char *end = strstr(recent, "id=\"containerAjoutsScans\"");
            if (end)
                *end = 0;
            cards(p, recent, false);
        }
        break;
    }
    case CATALOGUE: {
        char *list = strstr(html, "id=\"list_catalog\"");
        if (!list)
            break;
        char *end = strstr(list, "id=\"list_pagination\"");
        if (end)
            *end = 0;
        if (q->number > 1)
            pagination(p, q->number - 1, "Page précédente");
        cards(p, list, false);
        if (end && strstr(end + 1, "rel=\"next\""))
            pagination(p, q->number + 1, "Page suivante");
        break;
    }
    case SERIES:
        seasons(p, html);
        break;
    case SEASON:
        languages(p, html);
        break;
    case LANGUAGE: {
        size_t count = 0;
        for (int i = 1; i <= 20; i++) {
            char name[16];
            snprintf(name, sizeof name, "eps%d", i);
            json_t *array = variable(html, name);
            if (json_array_size(array) > count)
                count = json_array_size(array);
            json_decref(array);
        }
        for (size_t i = 0; i < count && i < MAX_ROWS; i++) {
            Row *row = add(p, EPISODE);
            if (!row)
                break;
            row->number = i;
            strcpy(row->path, q->path);
            strcpy(row->detail, q->title);
            snprintf(row->title, sizeof row->title, "Épisode %u", (unsigned)i + 1);
        }
        break;
    }
    default:
        break;
    }
    free(b.data);
    return p->count > 0;
}
