#include "app.h"
#ifndef USE_AVCODEC
#include <neaacdec.h>
#endif
#include <stdlib.h>
#include <stdio.h>
#include <string.h>

// The elementary streams of each independent MPEG-TS segment are Annex B
// video and ADTS audio. PES boundaries need not match access unit boundaries.
static bool demux(Segment *s, const uint8_t *ts, size_t len, uint8_t *audio, size_t *alen) {
    if (len % 188)
        return false;
    int video_pid = -1, audio_pid = -1;
    size_t vlen = 0;
    for (size_t pos = 0; pos < len; pos += 188) {
        const uint8_t *t = ts + pos;
        if (t[0] != 0x47 || t[1] & 0x80 || t[3] & 0xc0)
            return false;
        if (!(t[3] & 16))
            continue;
        int pid = ((t[1] & 31) << 8) | t[2];
        int off = (t[3] & 32) ? 5 + t[4] : 4;
        if (off >= 188)
            continue;
        if (t[1] & 64) {
            const uint8_t *p = t + off;
            if (off > 179 || p[0] || p[1] || p[2] != 1)
                continue;
            if (p[3] == 0xe0)
                video_pid = pid;
            if (p[3] == 0xc0)
                audio_pid = pid;
            off += 9 + p[8];
            if (off > 188)
                continue;
        }
        if (pid == video_pid) {
            memcpy(s->video + vlen, t + off, 188 - off);
            vlen += 188 - off;
        } else if (pid == audio_pid) {
            memcpy(audio + *alen, t + off, 188 - off);
            *alen += 188 - off;
        }
    }
    for (size_t i = 0; i + 4 < vlen; i++) {
        const uint8_t *p = s->video + i;
        if (p[0] || p[1] || p[2] != 1 || (p[3] & 31) != 9)
            continue;
        int start = i && p[-1] == 0 ? (int)i - 1 : (int)i;
        if (s->count >= 2048)
            return false;
        if (s->count)
            s->frames[s->count - 1].size = start - s->frames[s->count - 1].offset;
        s->frames[s->count++].offset = start;
    }
    if (!s->count || !*alen)
        return false;
    s->frames[s->count - 1].size = vlen - s->frames[s->count - 1].offset;
    return true;
}

#ifndef USE_AVCODEC
static bool decode_audio(Segment *s, uint8_t *data, size_t len) {
    NeAACDecHandle decoder = NeAACDecOpen();
    if (!decoder)
        return false;
    unsigned long rate;
    unsigned char channels;
    long skip = NeAACDecInit(decoder, data, len, &rate, &channels);
    if (skip < 0 || (size_t)skip > len || rate < 8000 || rate > 96000)
        goto done;
    data += skip;
    len -= skip;
    unsigned phase = 0;
    while (len >= 7 && !interrupted()) {
        NeAACDecFrameInfo info = {0};
        int16_t *pcm = NeAACDecDecode(decoder, &info, data, len);
        if (info.error || !info.bytesconsumed || info.bytesconsumed > len)
            break;
        data += info.bytesconsumed;
        len -= info.bytesconsumed;
        if (!pcm || !info.channels)
            continue;
        for (unsigned i = 0; i + info.channels <= info.samples; i += info.channels) {
            int sum = 0;
            for (int j = 0; j < info.channels; j++)
                sum += pcm[i + j];
            // Resample to the AX output clock without fractional drift.
            phase += 48000;
            while (phase >= rate) {
                if (s->samples >= 48000 * 31)
                    goto done;
                s->pcm[s->samples++] = sum / info.channels;
                phase -= rate;
            }
        }
    }
done:
    NeAACDecClose(decoder);
    return s->samples > 0;
}

#endif

void segment_free(Segment *s) {
    if (s) {
        free(s->video);
        free(s->pcm);
        free(s);
    }
}

Segment *segment_load(const char *url) {
    Buffer b;
#ifndef DEMO_PATH
#define DEMO_PATH "target/wiiu/demo.ts"
#endif
    extern const char demo_ts[], demo_end[];
    asm(".section .rodata\n.balign 32\ndemo_ts:\n.incbin "
        "\"" DEMO_PATH "\"\ndemo_end:\n.previous");
    if (!*url) {
        b.len = demo_end - demo_ts;
        b.data = malloc(b.len);
        if (!b.data)
            return NULL;
        memcpy(b.data, demo_ts, b.len);
    } else if (!strncmp(url, "local:", 6)) {
        FILE *file = fopen(url + 6, "rb");
        if (!file)
            return NULL;
        long len = !fseek(file, 0, SEEK_END) ? ftell(file) : -1;
        rewind(file);
        b.data = len > 0 && len <= SEGMENT_LIMIT ? malloc((size_t)len) : NULL;
        b.len = b.data ? fread(b.data, 1, (size_t)len, file) : 0;
        fclose(file);
        if (!b.data || b.len != (size_t)len) {
            free(b.data);
            return NULL;
        }
    } else if (!download(url, NULL, SEGMENT_LIMIT, &b))
        return NULL;
    Segment *s = calloc(1, sizeof *s);
    size_t len = 0;
    uint8_t *audio = malloc(b.len + 64);
    if (s) {
        s->video = malloc(b.len + 64);
        s->pcm = calloc(48000 * 31, sizeof(int16_t));
    }
    bool ok = audio && s && s->pcm && s->video && demux(s, (uint8_t *)b.data, b.len, audio, &len);
    free(b.data);
    if (ok)
        ok = decode_audio(s, audio, len);
    free(audio);
    if (!ok) {
        segment_free(s);
        return NULL;
    }
    return s;
}
