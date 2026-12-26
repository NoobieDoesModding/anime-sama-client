/* Run from an empty temporary directory. No external server or console is required. */
#include "app.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#include <direct.h>
#define mkdir(path, mode) _mkdir(path)
#define strdup _strdup
#define __XSDK__ 1
#endif
#include "../offline.c"

static int calls;
static bool failure = true;
bool valid_path(const char *s, int parts) {
    return parts == 3 && !strcmp(s,"test/s1/vf");
}
bool interrupted(void) { return false; }
bool download_into(const char *url, ChunkSink sink, void *ctx) {
    if (failure && !strcmp(url, "second")) return false;
    calls++;
    static char packets[188*811];
    for (size_t i=0;i<sizeof packets;i+=188) packets[i]=0x47;
    for (size_t i=0;i<sizeof packets;i+=777) {
        size_t len=sizeof packets-i;
        if (!sink(ctx,packets+i,len<777?len:777)) return false;
    }
    return true;
}
Playlist *resolve(const Row *row) {
    (void)row;
    Playlist *p = calloc(1,sizeof *p);
    assert(p);
    p->count = 2;
    p->duration_ms = 7000;
    p->segments[0] = (Link){strdup("first"),0};
    p->segments[1] = (Link){strdup("second"),3000};
    return p;
}
void free_playlist(Playlist *p) {
    if (!p) return;
    for (int i=0;i<p->count;i++) free(p->segments[i].url);
    free(p);
}
int main(void) {
    Row r = {.kind=SAVE_ALL,.path="test/s1/vf",.title="Test"};
    offline_init("list.bin");
    Writer w = {0};
    char broken[189] = {0x47};
    assert(receive_segment(&w,broken,113));
    assert(!receive_segment(&w,broken+113,76) && w.invalid);
    offline_save(r,2);
    assert(calls == 1 && !offline_open(&r));
    failure = false;
    offline_save(r,2);
    assert(calls == 4);
    Page page = {0};
    assert(offline_list(&page) && page.count == 2);
    for (int i=0; i<page.count; i++) {
        Playlist *p = offline_open(&page.rows[i]);
        assert(p && p->count == 2 && p->segments[1].start_ms == 3000);
        FILE *f = fopen(p->segments[0].url+6,"rb");
        assert(f && fgetc(f)==0x47);
        assert(!fseek(f,0,SEEK_END) && ftell(f)==188*811);
        fclose(f);
        free_playlist(p);
    }
    free(page.rows);
    offline_save(r,2);
    assert(calls == 4);
    puts("offline season resume and replay OK");
}
