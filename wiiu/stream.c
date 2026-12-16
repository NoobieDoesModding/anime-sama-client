#include "app.h"
#include <coreinit/cache.h>
#include <coreinit/time.h>
#include <h264/decode.h>
#include <malloc.h>
#include <sndcore2/core.h>
#include <sndcore2/voice.h>
#include <string.h>

// Buffered mode keeps several pictures for reordering. Output buffers remain
// owned by the decoder until it calls back, including the final flush.
enum { SLOTS = 16, SURFACE = 2048 * 1088 * 3 / 2 };
static struct {
    void *work;
    uint8_t *images;
    Segment *current;
    H264DecodeResult ready[SLOTS];
    int read, write, submitted, shown;
    bool opened, active, invalid;
    int start_ms, length_ms;
    unsigned last_draw;
    uint32_t rgb[640 * 360];
} video;
static AXVoice *voice;

void audio_init(void) {
    AXInitParams init = {.renderer = AX_INIT_RENDERER_48KHZ};
    AXInitWithParams(&init);
    voice = AXAcquireVoice(31, NULL, NULL);
    if (!voice)
        return;
    AXVoiceDeviceMixData mix[6] = {0};
    mix[0].bus[0].volume = mix[1].bus[0].volume = 0x8000;
    AXSetVoiceDeviceMix(voice, AX_DEVICE_TYPE_TV, 0, mix);
    AXSetVoiceDeviceMix(voice, AX_DEVICE_TYPE_DRC, 0, mix);
    AXVoiceVeData gain = {.volume = 0x8000};
    AXSetVoiceVe(voice, &gain);
    AXSetVoiceSrcType(voice, AX_VOICE_SRC_TYPE_NONE);
    AXSetVoiceSrcRatio(voice, 1.0f);
}
void audio_close(void) {
    if (voice)
        AXFreeVoice(voice);
    AXQuit();
}

static void frame_ready(H264DecodeOutput *out) {
    for (int i = 0; i < out->frameCount; i++) {
        H264DecodeResult *f = out->decodeResults[i];
        if (!f || !f->framebuffer || f->width < 2 || f->width > 1920 || f->height < 2 ||
            f->height > 1088 || f->nextLine < f->width || f->nextLine > 2048 ||
            video.write - video.read >= SLOTS) {
            video.invalid = true;
            return;
        }
        video.ready[video.write++ % SLOTS] = *f;
    }
}

static uint32_t clamp(int value) { return value < 0 ? 0 : value > 255 ? 255 : value; }
static void render(const H264DecodeResult *f) {
    const uint8_t *y = f->framebuffer, *uv = y + f->nextLine * f->height;
    int width = f->width, height = f->height;
    if (f->cropEnableFlag && f->cropBottom > 0 && f->cropBottom < height)
        height -= f->cropBottom;
    int xmap[640];
    for (int x = 0; x < 640; x++)
        xmap[x] = x * width / 640;
    for (int j = 0; j < 360; j++) {
        int sy = j * height / 360;
        const uint8_t *line = y + sy * f->nextLine, *chroma = uv + (sy / 2) * f->nextLine;
        for (int i = 0; i < 640; i++) {
            int x = xmap[i], a = 298 * (line[x] - 16) + 128, u = chroma[x & ~1] - 128,
                v = chroma[x | 1] - 128;
            video.rgb[j * 640 + i] = (clamp((a + 409 * v) >> 8) << 24) |
                                     (clamp((a - 100 * u - 208 * v) >> 8) << 16) |
                                     (clamp((a + 516 * u) >> 8) << 8) | 255;
        }
    }
}

static bool prepare(void) {
    if (video.opened)
        return true;
    uint32_t size;
    if (!voice || H264DECMemoryRequirement(100, 41, 1920, 1088, &size))
        return false;
    video.work = memalign(256, size);
    video.images = memalign(256, SLOTS * SURFACE);
    if (!video.work || !video.images || H264DECInitParam(size, video.work) ||
        H264DECSetParam_FPTR_OUTPUT(video.work, frame_ready) ||
        H264DECSetParam_OUTPUT_PER_FRAME(video.work, 0) || H264DECOpen(video.work))
        return false;
    video.opened = true;
    return true;
}
void player_close(void) {
    if (voice)
        AXSetVoiceState(voice, AX_VOICE_STATE_STOPPED);
    if (video.active)
        H264DECEnd(video.work);
    if (video.opened)
        H264DECClose(video.work);
    segment_free(video.current);
    free(video.work);
    free(video.images);
    memset(&video, 0, sizeof video);
}

static bool decode_next(void) {
    if (video.submitted >= video.current->count) {
        if (video.active) {
            H264DECEnd(video.work);
            video.active = false;
        }
        return !video.invalid && video.read < video.write;
    }
    Packet *pkt = &video.current->frames[video.submitted];
    if (H264DECSetBitstream(video.work, video.current->video + pkt->offset, pkt->size,
                            video.submitted))
        return false;
    uint32_t status =
        H264DECExecute(video.work, video.images + (video.submitted % SLOTS) * SURFACE);
    video.submitted++;
    return !video.invalid && status < 0x1000000;
}
// Cemu's size query expects the sequence parameter set to end at the last
// RBSP byte. Passing a whole access unit also includes PPS and slice data.
static bool dimensions_ok(const Segment *s) {
    const uint8_t *data = s->video + s->frames[0].offset;
    int size = s->frames[0].size;
    for (int i = 0; i + 4 < size; i++) {
        if (data[i] || data[i + 1] || data[i + 2] != 1 || (data[i + 3] & 31) != 7)
            continue;
        int end = i + 4;
        while (end + 2 < size && (data[end] || data[end + 1] || data[end + 2] != 1))
            end++;
        if (end + 2 >= size)
            return false;
        while (end > i + 4 && !data[end - 1])
            end--;
        int32_t width = 0, height = 0;
        return !H264DECGetImageSize(data + i, end - i, 0, &width, &height) && width >= 16 &&
               width <= 1920 && height >= 16 && height <= 1088;
    }
    return false;
}

bool player_push(Segment *s, int start_ms, int length_ms) {
    video.current = s;
    if (!dimensions_ok(s))
        return false;
    if (!prepare() || H264DECBegin(video.work))
        return false;
    video.active = true;
    video.read = video.write = video.submitted = video.shown = 0;
    video.start_ms = start_ms;
    video.length_ms = length_ms;
    // Prime the native reorder queue before starting the audio clock.
    while (!video.write && video.submitted < 16)
        if (!decode_next())
            return false;
    if (!video.write)
        return false;
    AXVoiceOffsets off = {
        .dataType = AX_VOICE_FORMAT_LPCM16, .endOffset = length_ms * 48 - 1, .data = s->pcm};
    DCFlushRange(s->pcm, length_ms * 96);
    AXSetVoiceOffsets(voice, &off);
    AXSetVoiceState(voice, AX_VOICE_STATE_PLAYING);
    return true;
}
bool player_needs_data(void) { return !video.current; }
void player_pause(App *app) {
    if (!video.current)
        return;
    app->paused = !app->paused;
    AXSetVoiceState(voice, app->paused ? AX_VOICE_STATE_STOPPED : AX_VOICE_STATE_PLAYING);
    draw(app, video.rgb);
}

// Use the actual sound cursor, including paused time. Skip rendering late
// pictures, but always submit their references to the H.264 decoder.
bool player_tick(App *app) {
    Segment *s = video.current;
    if (!s)
        return true;
    int ms = AXGetVoiceCurrentOffsetEx(voice, s->pcm) / 48;
    app->seconds = (video.start_ms + ms) / 1000;
    if (!app->paused && video.shown && (!AXIsVoiceRunning(voice) || ms >= video.length_ms)) {
        if (video.active) {
            H264DECEnd(video.work);
            video.active = false;
        }
        segment_free(s);
        video.current = NULL;
        return true;
    }
    int want = (int)((int64_t)ms * s->count / video.length_ms);
    bool changed = false;
    for (int i = 0; i < 3 && video.shown <= want && video.shown < s->count; i++) {
        if (video.read == video.write && !decode_next())
            return false;
        if (video.read == video.write)
            break;
        H264DecodeResult *f = &video.ready[video.read++ % SLOTS];
        if (video.shown++ == want || i == 2 || video.shown == s->count) {
            render(f);
            changed = true;
        }
    }
    unsigned now = OSTicksToMilliseconds(OSGetTime());
    if (changed || now - video.last_draw > 300) {
        draw(app, video.rgb);
        video.last_draw = now;
    }
    return true;
}
