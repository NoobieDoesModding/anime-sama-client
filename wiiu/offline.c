// File names are generated locally. A completed episode is indexed only after all
// independent transport segments have been flushed to the console's storage.
#include "app.h"
#include <stdio.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>
#if defined(ANIME_PS3)
#include <sys/param.h>
#include <lv2/sysfs.h>
#endif
#include <sys/stat.h>
#if defined(__vita__)
#include <psp2/appmgr.h>
#elif !defined(__XSDK__) && !defined(ANIME_PS3)
#include <sys/statvfs.h>
#endif

static atomic_uint current, last, percent, estimate, received;
unsigned offline_kib(void) { return atomic_load(&received); }

unsigned offline_percent(void) { return atomic_load(&percent); }
unsigned offline_episode(void) { return atomic_load(&current); }
void offline_reset(void) {
    atomic_store(&received,0);
    atomic_store(&percent, 0);
    atomic_store(&current, 0);
}

void offline_progress(char *text, size_t size) {
    unsigned n = atomic_load(&current);
    if (!n) {
        snprintf(text, size, "Préparation du téléchargement...");
        return;
    }
    snprintf(text, size, "Téléchargement %u/%u - %u %% - env. %u Mio", n, atomic_load(&last),
             atomic_load(&percent), atomic_load(&estimate));
}

static char root[280];
static char index_path[300];
static const char *disk_error = "Stockage retiré, plein ou inaccessible.";
static const char *network_error = "Connexion interrompue. Relancez pour reprendre.";

void offline_init(const char *storage) {
    const char *tail = strstr(storage, "list.bin");
    if (!tail || tail - storage > 255)
        return;
    snprintf(root, sizeof root, "%.*sdownloads", (int)(tail - storage), storage);
    snprintf(index_path, sizeof index_path, "%s/index.bin", root);
}

static bool enough(uint64_t bytes) {
#if defined(ANIME_PS3)
    u32 block_size;
    u64 blocks;
    if (sysFsGetFreeSize(root, &block_size, &blocks) != 0)
        return false;
    uint64_t available = blocks * block_size;
#elif defined(__vita__)
    uint64_t total = 0, available = 0;
    if (sceAppMgrGetDevInfo("ux0:", &total, &available) < 0)
        return false;
#elif defined(__XSDK__)
    // The XSDK save mount exposes write failures but no statvfs.
    (void)bytes;
    return true;
#else
    struct statvfs info = {0};
    int status = statvfs(root, &info);
#ifdef PS4
    // shadPS4's /data mount can be writable without reporting volume statistics.
    // Keep checking every open, write, close and rename even in that case.
    if (status != 0 || !info.f_blocks || !(info.f_frsize || info.f_bsize))
        return true;
#else
    if (status != 0)
        return false;
#endif
    uint64_t available = (uint64_t)info.f_bavail * (info.f_frsize ? info.f_frsize : info.f_bsize);
#endif
#ifndef __XSDK__
    return available >= bytes + 8 * 1024 * 1024;
#endif
}

typedef struct {
    Row row;
    uint32_t version;
    int count, duration;
} Record;

static uint32_t hash_text(uint32_t hash, const char *s) {
    for (; *s && *s != '?'; s++)
        hash = (hash ^ (unsigned char)*s) * 16777619u;
    return hash;
}

static void folder(char *dir, const Record *record) {
    uint32_t key = hash_text(2166136261u, record->row.path);
    snprintf(dir, 340, "%s/%08x-%d-%08x", root, (unsigned)key, record->row.number,
             (unsigned)record->version);
}

static bool read_record(FILE *f, Record *r) {
    if (fread(r, sizeof *r, 1, f) != 1)
        return false;
    r->row.path[255] = r->row.image[0] = r->row.title[127] = r->row.detail[127] = 0;
    return valid_path(r->row.path, 3) && r->row.kind == LOCAL && r->row.number >= 0 &&
           r->row.number < MAX_ROWS && r->count > 0 && r->count <= 4096 &&
           r->duration > 0 && r->duration <= r->count * 30000;
}

bool offline_list(Page *page) {
    if (!*root)
        return false;
    FILE *f = fopen(index_path, "rb");
    if (!f)
        return true;
    Record r;
    while (page->count < MAX_ROWS && read_record(f, &r)) {
        Row *rows = realloc(page->rows, (page->count + 1) * sizeof(Row));
        if (!rows) {
            fclose(f);
            return false;
        }
        page->rows = rows;
        rows[page->count++] = r.row;
    }
    fclose(f);
    return true;
}

Playlist *offline_open(const Row *row) {
    if (!*root)
        return NULL;
    FILE *f = fopen(index_path, "rb");
    if (!f)
        return NULL;
    Record r;
    bool found = false;
    while (read_record(f, &r))
        if (row->number == r.row.number && !strcmp(row->path, r.row.path)) {
            found = true;
            break;
        }
    fclose(f);
    if (!found)
        return NULL;
    char dir[340], path[384];
    folder(dir, &r);
    snprintf(path, sizeof path, "%s/times.bin", dir);
    f = fopen(path, "rb");
    if (!f)
        return NULL;
    Playlist *p = calloc(1, sizeof *p);
    if (p) {
        p->duration_ms = r.duration;
        while (p->count < r.count) {
            int start;
            if (fread(&start, sizeof start, 1, f) != 1 || start < 0 || start >= r.duration ||
                (!p->count ? start != 0 : start <= p->segments[p->count - 1].start_ms))
                break;
            snprintf(path, sizeof path, "local:%s/%d.ts", dir, p->count);
            char *url = strdup(path);
            if (!url)
                break;
            p->segments[p->count++] = (Link){url, start};
        }
        if (p->count != r.count) {
            free_playlist(p);
            p = NULL;
        }
    }
    fclose(f);
    return p;
}

static bool write_data(const char *path, const void *data, size_t size, const char *mode) {
    FILE *file = fopen(path, mode);
    if (!file)
        return false;
    // A single worker owns this buffer, including the final fclose flush.
    static char staging[32768];
    setvbuf(file, staging, _IOFBF, sizeof staging);
    size_t written = fwrite(data, 1, size, file);
    return fclose(file) == 0 && written == size;
}

// A single background worker drains this fixed ring. HTTP callbacks can split
// a transport packet anywhere, including immediately before its sync byte.
enum { BLOCK = 188 * 64, SLOTS = 4 };
static char ring[SLOTS][BLOCK];
typedef struct {
    FILE *file;
    size_t count, used;
    unsigned read, write, full;
    bool invalid, failed;
} Writer;
static bool drain(Writer *w) {
    if (fwrite(ring[w->read],1,BLOCK,w->file) != BLOCK) {
        w->failed = true;
        return false;
    }
    w->read = (w->read + 1) % SLOTS;
    w->full--;
    return true;
}
static bool receive_segment(void *ctx, const char *data, size_t n) {
    Writer *w = ctx;
    for (size_t i=(188-w->count%188)%188; i<n; i+=188)
        if ((unsigned char)data[i]!=0x47) { w->invalid=true; return false; }
    while (n) {
        if (interrupted() || (w->full == SLOTS && !drain(w))) return false;
        size_t len = BLOCK - w->used;
        if (len>n) len=n;
        memcpy(ring[w->write]+w->used,data,len);
        w->count+=len;
        w->used+=len;
        data+=len;
        n-=len;
        if (w->used==BLOCK) {
            w->full++;
            w->used=0;
            w->write=(w->write+1)%SLOTS;
        }
    }
    return true;
}
static const char *fetch_part(const char *url, const char *part, size_t *len) {
    Writer w = {.file=fopen(part,"wb")};
    if (!w.file) return disk_error;
    bool ok = download_into(url,receive_segment,&w);
    if (ok && (!w.count || w.count%188)) w.invalid=true;
    if (ok && !w.invalid) {
        while (w.full && drain(&w)) {}
        if (!w.failed && w.used && fwrite(ring[w.write],1,w.used,w.file)!=w.used)
            w.failed=true;
    }
    if (fclose(w.file)!=0) w.failed=true;
    *len=w.count;
    if (w.failed) return disk_error;
    if (w.invalid) return "Segment vidéo invalide.";
    return ok && !interrupted() ? NULL : network_error;
}

static const char *save_segments(Record *r, Playlist *p, int remaining) {
    char dir[340], path[384], part[384];
    int times[4096];
    r->count = p->count;
    r->duration = p->duration_ms;
    r->version = 2166136261u;
    for (int i = 0; i < p->count; i++) {
        times[i] = p->segments[i].start_ms;
        r->version = hash_text(r->version, p->segments[i].url) ^ (uint32_t)times[i];
    }
    folder(dir, r);
    mkdir(dir, 0777);
    snprintf(part, sizeof part, "%s/segment.part", dir);
    bool estimated = false;
    for (int i = 0; i < p->count; i++) {
        atomic_store(&percent, (unsigned)(100 * i / p->count));
        if (interrupted())
            return network_error;
        snprintf(path, sizeof path, "%s/%d.ts", dir, i);
#ifdef PS4
        // shadPS4 can return an empty stat structure on a mounted /data directory.
        FILE *prior = fopen(path, "rb");
        if (prior) {
            long length = fseek(prior, 0, SEEK_END) == 0 ? ftell(prior) : -1;
            fclose(prior);
            if (length > 0 && length % 188 == 0) continue;
        }
#else
        struct stat st;
        if (!stat(path, &st) && st.st_size > 0 && st.st_size % 188 == 0)
            continue;
#endif
        size_t len=0;
        const char *url = p->segments[i].url;
        const char *error = fetch_part(url,part,&len);
        if (error == network_error && !interrupted()) error=fetch_part(url,part,&len);
        if (error) { remove(part); return error; }
        atomic_fetch_add(&received,(unsigned)(len/1024));
        uint64_t bytes=len;
        if (!estimated) {
            bytes *= (uint64_t)remaining * p->count + p->count - i;
            atomic_store(&estimate, (unsigned)((bytes + 1048575) / 1048576));
        }
        estimated = true;
        if (!enough(bytes-len) || rename(part,path)!=0) {
            remove(part);
            return disk_error;
        }
    }
    snprintf(path, sizeof path, "%s/times.bin", dir);
    if (!write_data(path, times, p->count * sizeof *times, "wb") ||
        !write_data(index_path, r, sizeof *r, "ab"))
        return disk_error;
    return NULL;
}

const char *offline_save(Row row, int count) {
    if (!*root)
        return disk_error;
    mkdir(root, 0777);
    if (!enough(0) || !write_data(index_path, "", 0, "ab"))
        return disk_error;
    int first = row.kind == SAVE_ALL ? 0 : row.number;
    int end = row.kind == SAVE_ALL ? count : first + 1;
    row.kind = LOCAL;
    atomic_store(&last, (unsigned)(end - first));
    for (int i = first; i < end && !interrupted(); i++) {
        atomic_store(&percent, 0);
        atomic_store(&estimate, 0);
        atomic_store(&current, (unsigned)(i - first + 1));
        row.number = i;
        Playlist *old = offline_open(&row);
        if (old) {
            free_playlist(old);
            continue;
        }
        Playlist *p = resolve(&row);
        if (!p)
            return "Source indisponible. Relancez pour reprendre.";
        Record r = {.row = row};
        snprintf(r.row.title, sizeof r.row.title, "%.82s / Ép. %d", row.title, i + 1);
        snprintf(r.row.detail, sizeof r.row.detail, "%.127s", row.path);
        const char *error = save_segments(&r, p, end - i - 1);
        free_playlist(p);
        if (error)
            return error;
    }
    return "Téléchargement terminé. Ouvrez Hors ligne.";
}
