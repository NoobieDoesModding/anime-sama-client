#include "app.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

int main(int argc, char **argv) {
    char dir[] = "/tmp/anime-history-XXXXXX";
    assert(mkdtemp(dir) && !chdir(dir));
    Page p;
    if (argc == 2) {
        assert(symlink(argv[1], "import.json") == 0);
        history_init("list.bin");
        history_page(&p);
        printf("Imported videos: %d\n", p.count);
        assert(p.count > 0);
        int n = p.count;
        assert(!unlink("import.json"));
        history_init("list.bin");
        history_page(&p);
        assert(p.count == n);
        assert(!unlink("history.json"));
    }
    history_init("list.bin");
    Row series = {.kind = SERIES, .title = "Démo"};
    Row season = {.kind = SEASON, .title = "Saison 1"};
    Row ep = {.kind = EPISODE, .path = "demo/saison1/vf", .number = 0};
    history_record(&ep, &series, &season);
    ep.number = 1;
    history_record(&ep, &series, &season);
    ep.number = 0;
    history_record(&ep, &series, &season);
    history_init("list.bin");
    history_page(&p);
    assert(p.count == 2 && p.rows[0].number == 0 && p.rows[1].number == 1);
    assert(strstr(p.rows[0].detail, "VF") && !strcmp(p.rows[0].title, series.title));
    strcpy(ep.path, "demo/saison1/vostfr");
    history_record(&ep, &series, &season);
    strcpy(ep.path, "../demo/saison1/vostfr");
    history_record(&ep, &series, &season);
    history_page(&p);
    assert(p.count == 3 && strstr(p.rows[0].detail, "VOSTFR"));
    Row local = {.kind = LOCAL, .path = "offline/saison2/vf", .title = "Local / Ép. 7", .number = 6};
    history_local(&local);
    history_local(&local);
    history_init("list.bin");
    history_page(&p);
    assert(p.count == 4 && p.rows[0].kind == EPISODE && p.rows[0].number == 6);
    assert(!strcmp(p.rows[0].title, "Local") && strstr(history_link().detail, "Local"));
    for (int i = 0; i < 140; i++) {
        Row video = {.kind = EPISODE, .path = "demo/saison1/vf", .number = i};
        history_record(&video, &series, &season);
    }
    history_init("list.bin");
    history_page(&p);
    assert(p.count == 128 && p.rows[0].number == 139 && p.rows[127].number == 12);
    assert(!unlink("history.json") && !chdir("/") && !rmdir(dir));
}
