#include "app.h"
#include <assert.h>
#include <stdlib.h>
#include <string.h>
#define TEST_SITE "https://new-site.example"

// Serve the same small catalogue and episode entirely in memory.
static const char *media;
bool interrupted(void) { return false; }
bool download(const char *url, const char *referer, size_t limit, Buffer *out) {
    (void)referer;
    const char *body = NULL;
    if (!strcmp(url, TEST_SITE "/catalogue/?search=TEST+SHOW&page=1"))
        body = "<div id=\"list_catalog\"><div class=\"as-carte item\" data-nom=\"A &amp; B\" "
               "data-url=\"/catalogue/test/\"></div></div><div id=\"list_pagination\">"
               "<a rel=\"next\"></a></div>";
    else if (!strcmp(url, TEST_SITE "/catalogue/test/"))
        body = "/*\npanneauAnime('Hidden','s2/vf')\n*/\npanneauAnime('Season 1','s1/vostfr/')\n";
    else if (!strcmp(url, TEST_SITE "/catalogue/test/s1/vostfr/"))
        body = "<a href=\"../vf\" class=\"ct-langue\">VF</a>\n"
               "var eps1 = [null,\"lien:42\"]; var epsMeta = {\"42\":[\"vidmoly.to\"]};"
               "var epsJeton = \"abc\";";
    else if (!strcmp(url, TEST_SITE "/api/lien.php?j=abc&l=42"))
        body = "{\"u\":\"https://vidmoly.to/embed\"}";
    else if (!strcmp(url, "https://vidmoly.to/embed"))
        body = "sources: [{file: \"https://test.vmptp.online/a/master.m3u8\"}]";
    else if (!strcmp(url, "https://test.vmptp.online/a/master.m3u8"))
        body = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=2000\nhigh.m3u8\n"
               "#EXT-X-STREAM-INF:BANDWIDTH=500\nlow.m3u8\n";
    else if (!strcmp(url, "https://test.vmptp.online/a/low.m3u8"))
        body = media;
    assert(body && strlen(body) < limit);
    *out = (Buffer){.data = strdup(body), .len = strlen(body)};
    return true;
}

static Row select_row(Row source, int count, int index) {
    Page page = {.source = source};
    assert(browse(&page) && page.count == count);
    Row result = page.rows[index];
    free(page.rows);
    return result;
}

int main(void) {
    assert(valid_domain("new-site.example"));
    assert(!valid_domain("a.example/home"));
    assert(!valid_domain("a..example"));
    assert(!valid_domain("a.example:8080"));
    assert(!valid_domain("-a.example"));
    assert(!valid_domain("127.0.0.1"));
    strcpy(site_root, TEST_SITE);
    assert(site_image(TEST_SITE "/img/a.webp"));
    assert(!site_image(TEST_SITE ".invalid/img/a.webp"));
    assert(!valid_path("../test", 2));
    assert(!valid_path("https://external.invalid", 3));
    assert(!valid_path("a/./b", 3));
    Row query = {.kind = CATALOGUE, .path = "TEST SHOW", .number = 1};
    assert(select_row(query, 2, 1).number == 2);
    Row series = select_row(query, 2, 0);
    assert(!strcmp(series.title, "A & B"));
    Row season = select_row(series, 1, 0);
    assert(!strcmp(select_row(season, 2, 1).title, "VF"));
    Row lang = select_row(season, 2, 0);
    Row missing = select_row(lang, 2, 0);
    assert(!resolve(&missing));
    Row ep = select_row(lang, 2, 1);
    media = "#EXTM3U\r\n#EXTINF:4.25,\r\n1.ts?key=x\r\n#EXTINF:5,\n/2.ts\n#EXT-X-ENDLIST\n";
    Playlist *p = resolve(&ep);
    assert(p && p->count == 2 && p->duration_ms == 9250 && p->segments[1].start_ms == 4250);
    assert(!strcmp(p->segments[0].url, "https://test.vmptp.online/a/1.ts?key=x"));
    assert(!strcmp(p->segments[1].url, "https://test.vmptp.online/2.ts"));
    free_playlist(p);
    media = "#EXTM3U\n#EXTINF:4,\nhttps://other.invalid/file.ts\n#EXT-X-ENDLIST";
    assert(!resolve(&ep));
    media = "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128\n#EXTINF:4,\nfile.ts\n#EXT-X-ENDLIST";
    assert(!resolve(&ep));
    media = "#EXTM3U\n#EXTINF:31,\nfile.ts\n#EXT-X-ENDLIST";
    assert(!resolve(&ep));
    media = "#EXTM3U\n#EXTINF:1,\nfile.ts";
    assert(!resolve(&ep));
}
