// Link with wiiu/manga.c and Jansson. No network or console SDK required.
#include "app.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define ID "12345678-4321-1234-1234-123456789abc"
static int calls;
static bool invalid_host;
bool interrupted(void) { return false; }

bool download(const char *url, const char *ref, size_t limit, Buffer *out) {
    const char *body;
    if (++calls == 1) return false;
    if (strstr(url, "/manga?")) {
        assert(strstr(url, "title=TEST+MANGA"));
        assert(strstr(url, "availableTranslatedLanguage%5B%5D=fr"));
        body = "{\"data\":[{\"id\":\"" ID "\",\"attributes\":{\"title\":{\"fr\":\"Titre\"}}}],\"total\":2}";
    } else if (strstr(url, "/feed?")) {
        assert(strstr(url, "/manga/" ID "/feed?"));
        body = "{\"data\":[{\"id\":\"" ID "\",\"attributes\":{\"externalUrl\":\"https://example.org\",\"pages\":4}},"
               "{\"id\":\"" ID "\",\"attributes\":{\"pages\":2,\"translatedLanguage\":\"fr\",\"chapter\":\"2.5\"}}]}";
    } else if (strstr(url, "/at-home/")) {
        body = invalid_host ?
            "{\"baseUrl\":\"https://a.mangadex.network.evil.example\",\"chapter\":{\"hash\":\"abcd\",\"data\":[\"x\"]}}" :
            "{\"baseUrl\":\"https://a.mangadex.network\",\"chapter\":{\"hash\":\"abcd\",\"data\":[\"a.png\",\"b.png\"],\"dataSaver\":[\"a.jpg\",\"b.jpg\"]}}";
    } else {
        assert(ref);
        if (strstr(url, "/data/")) return false;
        assert(!strcmp(url, "https://a.mangadex.network/data-saver/abcd/b.jpg"));
        return false;
    }
    out->len = strlen(body);
    assert(out->len < limit);
    out->data = malloc(out->len + 1);
    strcpy(out->data, body);
    return true;
}

int main(void) {
    Page titles = {.source = {.kind = MANGAS, .path = "TEST MANGA"}};
    assert(manga_browse(&titles) && calls == 2 && titles.count == 2);
    assert(titles.rows[1].number == 1 && !strcmp(titles.rows[0].title, "Titre"));
    Page chapters = {.source = titles.rows[0]};
    assert(manga_browse(&chapters) && chapters.count == 1);
    Row chapter = chapters.rows[0];
    assert(strstr(chapter.title, "2.5") && strstr(chapter.title, "FR"));
    chapter.number = 1;
    Scan scan = {0};
    invalid_host = true;
    assert(!manga_read(&chapter, &scan) && calls == 4);
    invalid_host = false;
    assert(!manga_read(&chapter, &scan) && calls == 7);
    manga_close();
    free(chapters.rows);
    free(titles.rows);
    puts("MangaDex pagination, retry, filters, host validation and fallback passed");
    return 0;
}
