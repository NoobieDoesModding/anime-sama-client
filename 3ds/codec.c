#include "codec.h"
#include <string.h>

AVCodecContext *decoder_open(enum AVCodecID id, int max_pixels) {
    const AVCodec *codec = avcodec_find_decoder(id);
    if (!codec)
        return NULL;
    AVCodecContext *ctx = avcodec_alloc_context3(codec);
    if (!ctx)
        return NULL;
    ctx->thread_count = 1;
    ctx->max_pixels = max_pixels;
#ifndef PS4
    if (id == AV_CODEC_ID_H264) {
        ctx->skip_loop_filter = AVDISCARD_ALL;
        ctx->flags2 |= AV_CODEC_FLAG2_FAST;
    }
#endif
    if (avcodec_open2(ctx, codec, NULL) < 0)
        avcodec_free_context(&ctx);
    return ctx;
}
bool send_packet(AVCodecContext *ctx, const uint8_t *bytes, size_t length) {
    // Each access unit needs its own zero-filled bit reader padding.
    AVPacket *pkt = av_packet_alloc();
    bool ok = pkt && av_new_packet(pkt, (int)length) == 0;
    if (ok) {
        memcpy(pkt->data, bytes, length);
        ok = avcodec_send_packet(ctx, pkt) == 0;
    }
    av_packet_free(&pkt);
    return ok;
}
static uint32_t clamp(int v) { return v < 0 ? 0 : v > 255 ? 255 : v; }
bool scale_frame(const AVFrame *f, uint32_t *out, int width, int height) {
    if (f->format != AV_PIX_FMT_YUV420P && f->format != AV_PIX_FMT_YUVA420P &&
        f->format != AV_PIX_FMT_YUVJ420P && f->format != AV_PIX_FMT_ARGB)
        return false;
    int map[FRAME_WIDTH];
    if (width > FRAME_WIDTH || f->width <= 0 || f->height <= 0)
        return false;
    for (int x = 0; x < width; x++)
        map[x] = x * f->width / width;
    for (int y = 0; y < height; y++) {
        int sy = y * f->height / height;
        const uint8_t *line = f->data[0] + sy * f->linesize[0];
        if (f->format == AV_PIX_FMT_ARGB) {
            for (int x = 0; x < width; x++) {
                const uint8_t *c = line + 4 * map[x];
                *out++ = ((uint32_t)c[1] << 24) | (c[2] << 16) | (c[3] << 8) | 255;
            }
            continue;
        }
        const uint8_t *u = f->data[1] + (sy / 2) * f->linesize[1],
                      *v = f->data[2] + (sy / 2) * f->linesize[2];
        for (int x = 0; x < width; x++) {
            int sx = map[x], a = 298 * (line[sx] - 16) + 128, b = u[sx / 2] - 128,
                c = v[sx / 2] - 128;
            *out++ = (clamp((a + 409 * c) >> 8) << 24) |
                     (clamp((a - 100 * b - 208 * c) >> 8) << 16) |
                     (clamp((a + 516 * b) >> 8) << 8) | 255;
        }
    }
    return true;
}
bool decode_cover(const Buffer *b, uint32_t *output) {
    AVFrame *frame = av_frame_alloc();
    AVCodecContext *ctx = decoder_open(AV_CODEC_ID_WEBP, 4096 * 2160);
    bool ok = frame && ctx && send_packet(ctx, (uint8_t *)b->data, b->len) &&
              avcodec_receive_frame(ctx, frame) == 0 && scale_frame(frame, output, CARD_W, CARD_H);
    av_frame_free(&frame);
    avcodec_free_context(&ctx);
    return ok;
}

bool decode_audio(Segment *s, uint8_t *data, size_t len) {
    AVCodecContext *ctx = decoder_open(AV_CODEC_ID_AAC, 0x100000);
    AVFrame *frame = av_frame_alloc();
    unsigned phase = 0;
    while (ctx && frame && len >= 7 && !interrupted()) {
        if (data[0] != 255 || (data[1] & 0xf6) != 0xf0)
            break;
        size_t n = ((data[3] & 3) << 11) | (data[4] << 3) | (data[5] >> 5);
        if (n < 7 || n > len || !send_packet(ctx, data, n) || avcodec_receive_frame(ctx, frame) < 0)
            break;
        data += n;
        len -= n;
        int channels = frame->ch_layout.nb_channels;
        unsigned rate = frame->sample_rate;
        if (rate < 8000 || rate > 96000 || channels < 1 || channels > 8 ||
            (frame->format != AV_SAMPLE_FMT_S32P && frame->format != AV_SAMPLE_FMT_FLTP))
            break;
        for (int i = 0; i < frame->nb_samples; i++) {
            int sum = 0;
            for (int c = 0; c < channels; c++) {
                if (frame->format == AV_SAMPLE_FMT_S32P) {
                    sum += ((int32_t *)frame->data[c])[i] >> 16;
                } else {
                    float sample = ((float *)frame->data[c])[i];
                    if (sample == sample)
                        sum += sample >= 1 ? 32767 : sample <= -1 ? -32768 : (int)(sample * 32768);
                }
            }
            phase += 48000;
            while (phase >= rate) {
                if (s->samples >= 48000 * 31)
                    goto done;
                s->pcm[s->samples++] = sum / channels;
                phase -= rate;
            }
        }
    }
done:
    av_frame_free(&frame);
    avcodec_free_context(&ctx);
    return s->samples > 0;
}
