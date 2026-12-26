// H.264 playback shared by the 3DS and Xbox 360.
#include "codec.h"

static struct {
    Segment *segment;
    AVCodecContext *ctx;
    AVFrame *frame;
    int submitted, shown, start_ms, length_ms, paused_ms;
    uint64_t clock, last_draw;
    bool flushing;
    uint32_t pixels[FRAME_WIDTH * FRAME_HEIGHT];
} video;

void player_close(void) {
    stop_sound();
    segment_free(video.segment);
    video.segment = NULL;
    av_frame_free(&video.frame);
    avcodec_free_context(&video.ctx);
}
bool player_needs_data(void) { return !video.segment; }

// Decode in display order. Delayed B frames are drained at the end of each
// independent segment. Late pictures can be skipped without losing references.
// An Annex B access unit can start with AUD, SPS, PPS or SEI. Only drop
// pictures with nal_ref_idc == 0, and never discard new parameter sets.
static bool disposable(const uint8_t *data, int size) {
    for (int i = 3; i < size; i++) {
        if (data[i - 3] || data[i - 2] || data[i - 1] != 1)
            continue;
        int type = data[i] & 31;
        if (type == 1)
            return !(data[i] & 0x60);
        if (type != 9 && type != 6)
            return false;
    }
    return false;
}
static bool decode(int wanted) {
    while (true) {
        int result = avcodec_receive_frame(video.ctx, video.frame);
        if (result == 0)
            return true;
        if (result != AVERROR(EAGAIN) || video.flushing)
            return false;
        if (video.submitted == video.segment->count) {
            video.flushing = true;
            if (avcodec_send_packet(video.ctx, NULL) < 0)
                return false;
        } else {
            Packet pkt = video.segment->frames[video.submitted++];
            if (video.shown + 1 < wanted && video.submitted < video.segment->count &&
                disposable(video.segment->video + pkt.offset, pkt.size)) {
                video.shown++;
                continue;
            }
            if (!send_packet(video.ctx, video.segment->video + pkt.offset, pkt.size))
                return false;
        }
    }
}
bool player_push(Segment *segment, int start_ms, int length_ms) {
    video.segment = segment;
    video.start_ms = start_ms;
    video.length_ms = length_ms;
    video.shown = video.submitted = 0;
    video.flushing = false;
#ifdef PS4
    video.ctx = decoder_open(AV_CODEC_ID_H264, 1920 * 1088);
#else
    video.ctx = decoder_open(AV_CODEC_ID_H264, 1280 * 736);
#endif
    video.frame = av_frame_alloc();
    if (!video.ctx || !video.frame || !decode(0))
        return false;
    play_sound(segment, length_ms, 0);
    video.last_draw = video.clock = playback_time();
    return true;
}
void player_pause(App *app) {
    if (!video.segment)
        return;
    app->paused = !app->paused;
    if (app->paused) {
        video.paused_ms = (int)(playback_time() - video.clock);
        stop_sound();
    } else {
        play_sound(video.segment, video.length_ms, video.paused_ms);
        video.clock = playback_time() - video.paused_ms;
    }
    draw(app, video.pixels);
}
bool player_tick(App *app) {
    if (!video.segment || app->paused)
        return true;
    int ms = (int)(playback_time() - video.clock);
    if (ms < 0 || ms >= video.length_ms) {
        player_close();
        return true;
    }
    app->seconds = (video.start_ms + ms) / 1000;
    int wanted = (int)((int64_t)ms * video.segment->count / video.length_ms);
    // Bound the time spent catching up so touch and pause stay responsive.
    uint64_t started = playback_time();
    while (video.shown <= wanted) {
        if (video.shown && !decode(wanted))
            return false;
        // Avoid spending another refresh interval painting an already late frame.
        if (video.shown++ == wanted || playback_time() - video.last_draw >= 80) {
            if (!scale_frame(video.frame, video.pixels, FRAME_WIDTH, FRAME_HEIGHT))
                return false;
            video.last_draw = playback_time();
            draw(app, video.pixels);
            break;
        }
        if (playback_time() - started >= 24)
            break;
    }
    return true;
}
