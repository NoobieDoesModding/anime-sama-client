#include "app.h"
#include <curl/curl.h>
#include <stdlib.h>
#include <string.h>
#ifndef USE_AVCODEC
#include <webp/decode.h>
#endif

#ifdef __XSDK__
#include <xsdk/log.h>
extern const unsigned char roots[], roots_end[];
asm(".section .rodata\n.balign 32\nroots:\n.incbin \"target/xbox360/cacert.pem\"\n.byte "
    "0\nroots_end:\n.previous");
static bool use_doh;
#endif

#ifdef __WIIU__
#include <mbedtls/ssl.h>
#include <nn/ac.h>
// The Wii U port of curl uses mbedTLS. Keep the trust store in the RPX,
// independent of the console browser, SD card and Cemu's filesystem.
extern const unsigned char roots[], roots_end[];
asm(".section .rodata\n.balign 32\nroots:\n.incbin \"target/wiiu/cacert.pem\"\n.byte "
    "0\nroots_end:\n.previous");
static mbedtls_x509_crt cert;
static CURLcode trust(CURL *c, void *ctx, void *user) {
    (void)c;
    (void)user;
    mbedtls_ssl_conf_ca_chain(ctx, &cert, NULL);
    return CURLE_OK;
}
#endif

// All network and image work is serialized on one worker.
static CURL *client;
static bool init(void) {
#ifdef __3DS__
    extern bool sockets_ready;
    if (!sockets_ready)
        return false;
#endif
    if (client)
        return true;
#ifdef __WIIU__
    ACInitialize();
    ACConnect();
    mbedtls_x509_crt_init(&cert);
    if (mbedtls_x509_crt_parse(&cert, roots, roots_end - roots) < 0)
        return false;
#endif
    if (curl_global_init(CURL_GLOBAL_DEFAULT))
        return false;
    client = curl_easy_init();
    if (!client)
        return false;
#ifdef __WIIU__
    curl_easy_setopt(client, CURLOPT_CAINFO, NULL);
    curl_easy_setopt(client, CURLOPT_CAPATH, NULL);
    if (curl_easy_setopt(client, CURLOPT_SSL_CTX_FUNCTION, trust) != CURLE_OK) {
        net_close();
        return false;
    }
#endif
#if LIBCURL_VERSION_NUM >= 0x075500
    curl_easy_setopt(client, CURLOPT_PROTOCOLS_STR, "https");
#else
    curl_easy_setopt(client, CURLOPT_PROTOCOLS, CURLPROTO_HTTPS);
#endif
#ifdef __3DS__
    curl_easy_setopt(client, CURLOPT_CAINFO, "romfs:/cacert.pem");
    curl_easy_setopt(client, CURLOPT_USERAGENT, "anime-sama-3ds/1");
#elif defined(__XSDK__)
    struct curl_blob ca = {(void *)roots, (size_t)(roots_end - roots), CURL_BLOB_NOCOPY};
    if (curl_easy_setopt(client, CURLOPT_CAINFO_BLOB, &ca) != CURLE_OK) {
        net_close();
        return false;
    }
    curl_easy_setopt(client, CURLOPT_USERAGENT, "anime-sama-xbox360/1");
    if (use_doh)
        curl_easy_setopt(client, CURLOPT_DOH_URL, "https://1.1.1.1/dns-query");
#elif defined(ANIME_PLAYSTATION)
    curl_easy_setopt(client, CURLOPT_USERAGENT, "anime-sama-playstation/1");
#ifdef ANIME_CA_FILE
    curl_easy_setopt(client, CURLOPT_CAINFO, ANIME_CA_FILE);
#endif
#elif defined(__SWITCH__)
    curl_easy_setopt(client, CURLOPT_USERAGENT, "anime-sama-switch/1");
#elif defined(__vita__)
    curl_easy_setopt(client, CURLOPT_CAINFO, "app0:/cacert.pem");
    curl_easy_setopt(client, CURLOPT_USERAGENT, "anime-sama-vita/1");
#else
    curl_easy_setopt(client, CURLOPT_USERAGENT, "anime-sama-wiiu/1");
#endif
#ifndef __XSDK__
    curl_easy_setopt(client, CURLOPT_ACCEPT_ENCODING, "gzip");
#endif
    curl_easy_setopt(client, CURLOPT_CONNECTTIMEOUT, 10L);
    curl_easy_setopt(client, CURLOPT_TIMEOUT, 30L);
    curl_easy_setopt(client, CURLOPT_NOSIGNAL, 1L);
    return true;
}

void net_close(void) {
    if (!client)
        return;
    curl_easy_cleanup(client);
    client = NULL;
    curl_global_cleanup();
#ifdef __WIIU__
    mbedtls_x509_crt_free(&cert);
    ACFinalize();
#endif
}

typedef struct {
    Buffer *out;
    ChunkSink sink;
    void *ctx;
} Receiver;

static size_t append(char *chunk, size_t size, size_t count, void *arg) {
    Receiver *dest = arg;
    Buffer *b = dest->out;
    size_t n = size * count;
    if (n > b->limit - b->len || interrupted())
        return 0;
    if (dest->sink) {
        if (!dest->sink(dest->ctx,chunk,n)) return 0;
        b->len += n;
        return n;
    }
    if (b->len + n + 1 > b->capacity) {
        size_t capacity = (b->len + n + 1) * 2;
        if (capacity > b->limit + 1)
            capacity = b->limit + 1;
        char *p = realloc(b->data, capacity);
        if (!p)
            return 0;
        b->capacity = capacity;
        b->data = p;
    }
    memcpy(b->data + b->len, chunk, n);
    b->len += n;
    b->data[b->len] = 0;
    return n;
}
static int progress(void *p, curl_off_t a, curl_off_t b, curl_off_t c, curl_off_t d) {
    (void)p;
    (void)a;
    (void)b;
    (void)c;
    (void)d;
    return interrupted();
}
static bool fetch_bytes(const char *url, const char *referer, size_t limit, Buffer *out,
                        ChunkSink sink, void *ctx) {
    *out = (Buffer){.limit = limit};
    if (interrupted() || !init())
        return false;
    curl_easy_setopt(client, CURLOPT_URL, url);
    curl_easy_setopt(client, CURLOPT_REFERER, referer);
    curl_easy_setopt(client, CURLOPT_WRITEFUNCTION, append);
    Receiver dest = {out,sink,ctx};
    curl_easy_setopt(client, CURLOPT_WRITEDATA, &dest);
    curl_easy_setopt(client, CURLOPT_NOPROGRESS, 0L);
    curl_easy_setopt(client, CURLOPT_XFERINFOFUNCTION, progress);
    CURLcode result = curl_easy_perform(client);
#ifdef __XSDK__
    // Xenia Edge currently reports a lookup failure for every XNet DNS request.
    // Replace the handle to clear libcurl's negative DNS cache before retrying.
    if (!use_doh && result == CURLE_COULDNT_RESOLVE_HOST && !interrupted()) {
        xsdk_log_write("Anime-Sama: using DNS over HTTPS");
        use_doh = true;
        net_close();
        free(out->data);
        return fetch_bytes(url, referer, limit, out, sink, ctx);
    }
#endif
    long status = 0;
    curl_easy_getinfo(client, CURLINFO_RESPONSE_CODE, &status);
#ifdef __XSDK__
    xsdk_log_write("Anime-Sama: request %d HTTP %ld, %lu bytes", (int)result, status,
                   (unsigned long)out->len);
#endif
    if (result == CURLE_OK && status == 200 && out->len)
        return true;
    free(out->data);
    *out = (Buffer){0};
    return false;
}

bool artwork(const char *url, uint32_t *pixels) {
    const char *cdn = "https://cdn.jsdelivr.net/gh/Anime-Sama/IMG@img/";
    if (!site_image(url) && strncmp(url, cdn, strlen(cdn)))
        return false;
    Buffer b;
    if (!download(url, NULL, 5 * 1024 * 1024, &b))
        return false;
#ifdef USE_AVCODEC
    bool ok = decode_cover(&b, pixels);
#else
    WebPDecoderConfig config;
    bool ok = WebPInitDecoderConfig(&config) &&
              WebPGetFeatures((uint8_t *)b.data, b.len, &config.input) == VP8_STATUS_OK &&
              config.input.width <= 4096 && config.input.height <= 4096;
    if (ok) {
        config.options.use_scaling = 1;
        config.options.scaled_width = CARD_W;
        config.options.scaled_height = CARD_H;
        config.output.colorspace = MODE_RGBA;
        config.output.is_external_memory = 1;
        config.output.u.RGBA.rgba = (uint8_t *)pixels;
        config.output.u.RGBA.stride = CARD_W * 4;
        config.output.u.RGBA.size = CARD_W * CARD_H * 4;
        ok = WebPDecode((uint8_t *)b.data, b.len, &config) == VP8_STATUS_OK;
        WebPFreeDecBuffer(&config.output);
#if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__
        if (ok)
            for (int i = 0; i < CARD_W * CARD_H; i++)
                pixels[i] = __builtin_bswap32(pixels[i]);
#endif
    }
#endif
    free(b.data);
    return ok;
}

bool download(const char *url, const char *referer, size_t limit, Buffer *out) {
    return fetch_bytes(url, referer, limit, out, NULL, NULL);
}

bool download_into(const char *url, ChunkSink sink, void *ctx) {
    Buffer out;
    return sink && fetch_bytes(url, NULL, SEGMENT_LIMIT, &out, sink, ctx);
}
