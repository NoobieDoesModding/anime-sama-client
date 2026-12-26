// One client worker owns the HTTP context and all its handles.
#include "app.h"
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <orbis/Net.h>
#include <orbis/Ssl.h>
#include <orbis/Http.h>
#include <orbis/Sysmodule.h>

static int pool = -1, ssl = -1, http = -1;

void net_close(void) {
    if (http >= 0) sceHttpTerm(http);
    if (ssl >= 0) sceSslTerm(ssl);
    if (pool >= 0) sceNetPoolDestroy(pool);
    pool = ssl = http = -1;
}

static bool init(void) {
    if (http >= 0) return true;
    sceSysmoduleLoadModuleInternal(ORBIS_SYSMODULE_INTERNAL_NET);
    sceSysmoduleLoadModuleInternal(ORBIS_SYSMODULE_INTERNAL_SSL);
    sceSysmoduleLoadModuleInternal(ORBIS_SYSMODULE_INTERNAL_HTTP);
    sceNetInit();
    pool = sceNetPoolCreate("AnimeSama", 1024 * 1024, 0);
    if (pool >= 0) ssl = sceSslInit(1024 * 1024);
    if (ssl >= 0) http = sceHttpInit(pool, ssl, 1024 * 1024);
    if (http < 0) net_close();
    return http >= 0;
}

static bool fetch_bytes(const char *url, const char *referer, size_t limit, Buffer *out,
                        ChunkSink sink, void *ctx) {
    *out = (Buffer){0};
    if (strncmp(url, "https://", 8) || strpbrk(url, "\r\n") ||
        (referer && strpbrk(referer, "\r\n")) || interrupted() || !init())
        return false;
    int tpl = sceHttpCreateTemplate(http, "anime-sama-ps4/1", ORBIS_HTTP_VERSION_1_1, 0);
    if (tpl < 0) return false;
    sceHttpSetConnectTimeOut(tpl, 8000000);
    sceHttpSetResolveTimeOut(tpl, 5000000);
    int conn = sceHttpCreateConnectionWithURL(tpl, url, false);
    int req = conn < 0 ? -1 : sceHttpCreateRequestWithURL(conn, ORBIS_METHOD_GET, url, 0);
    bool ok = false;
    int status = 0;
    if (req < 0) goto done;
    if (referer) sceHttpAddRequestHeader(req, "Referer", referer, 0);
    if (sceHttpSendRequest(req, NULL, 0) < 0 ||
        sceHttpGetStatusCode(req, &status) < 0 || status != 200) goto done;
    static char chunk[32768];
    if (!sink) {
        out->data = malloc(limit + 1);
        if (!out->data) goto done;
    }
    while (!interrupted() && out->len <= limit) {
        size_t left = limit + 1 - out->len;
        char *dst = sink ? chunk : out->data + out->len;
        int n = sceHttpReadData(req, dst, left > sizeof chunk ? sizeof chunk : left);
        if (n <= 0) {
            if (!sink) out->data[out->len] = 0;
            ok = n == 0 && out->len > 0;
            break;
        }
        if (sink && !sink(ctx,chunk,(size_t)n)) break;
        out->len += n;
    }
done:
    if (req >= 0) sceHttpDeleteRequest(req);
    if (conn >= 0) sceHttpDeleteConnection(conn);
    sceHttpDeleteTemplate(tpl);
    if (!ok) {
        free(out->data);
        *out = (Buffer){0};
    }
    return ok;
}

static bool fetch_cover(const char *url, uint32_t *pixels) {
    Buffer b;
    if (!download(url, NULL, 5 * 1024 * 1024, &b)) return false;
    bool ok = decode_cover(&b, pixels);
    free(b.data);
    return ok;
}

bool artwork(const char *url, uint32_t *pixels) {
    const char *cdn = "https://cdn.jsdelivr.net/gh/Anime-Sama/IMG@img/";
    if (site_image(url)) return fetch_cover(url, pixels);
    if (strncmp(url, cdn, strlen(cdn))) return false;
    // Try the same wide artwork as the featured carousel before the CDN thumbnail.
    const char *name = url + strlen(cdn);
    if (!strncmp(name, "contenu/thumb/", 14)) {
        name += 14;
        size_t n = strspn(name, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_");
        if (n && n < 200 && !strcmp(name + n, ".webp")) {
            char full[400];
            snprintf(full, sizeof full, "%s/img/grandes/%.*s-1280.webp", site_root, (int)n, name);
            if (fetch_cover(full, pixels)) return true;
        }
    }
    return fetch_cover(url, pixels);
}

bool download(const char *url, const char *referer, size_t limit, Buffer *out) {
    return fetch_bytes(url, referer, limit, out, NULL, NULL);
}

bool download_into(const char *url, ChunkSink sink, void *ctx) {
    Buffer out;
    return sink && fetch_bytes(url, NULL, SEGMENT_LIMIT, &out, sink, ctx);
}
