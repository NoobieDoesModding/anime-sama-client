#include "app.h"
#include <psp2/audioout.h>
#include <psp2/kernel/sysmem.h>
#include <psp2/kernel/threadmgr.h>
#include <psp2/sysmodule.h>
#include <psp2/videodec.h>
#include <pthread.h>
#include <stdatomic.h>
#include <string.h>

// The hardware decoder writes planar YUV into contiguous memory. Keep the
// decoder memory and output allocation across independent HLS segments.
enum { PITCH = 1280, HEIGHT = 720, REFS = 5, BLOCK = 1024 };
static SceUID memory = -1;
static SceAvcdecCtrl decoder;
static SceAvcdecPicture picture;
static uint8_t *yuv;
static uint32_t rgb[960 * 544];
static bool initialized, created, running;
static Segment *current;
static int submitted, shown, start, length, port = -1;
static atomic_int cursor;
static atomic_bool paused, quit;
static pthread_t sound;

void audio_init(void) {
    sceSysmoduleLoadModule(SCE_SYSMODULE_AVCDEC);
    port = sceAudioOutOpenPort(SCE_AUDIO_OUT_PORT_TYPE_MAIN, BLOCK, 48000, SCE_AUDIO_OUT_MODE_MONO);
    if (port >= 0) {
        int volume[2] = {SCE_AUDIO_VOLUME_0DB, SCE_AUDIO_VOLUME_0DB};
        sceAudioOutSetVolume(port, SCE_AUDIO_VOLUME_FLAG_L_CH | SCE_AUDIO_VOLUME_FLAG_R_CH, volume);
    }
}
void audio_close(void) {
    if (port >= 0)
        sceAudioOutReleasePort(port);
    sceSysmoduleUnloadModule(SCE_SYSMODULE_AVCDEC);
}
static void *play_pcm(void *arg) {
    (void)arg;
    for (int pos = 0; pos < length * 48 && !atomic_load(&quit);) {
        if (atomic_load(&paused)) {
            sceKernelDelayThread(5000);
            continue;
        }
        // PCM storage includes one second of zero padding for the last block.
        if (sceAudioOutOutput(port, current->pcm + pos) < 0) {
            atomic_store(&cursor, -1);
            return NULL;
        }
        pos += BLOCK;
        atomic_store(&cursor, pos);
    }
    return NULL;
}
static void end_segment(void) {
    if (running) {
        atomic_store(&quit, true);
        pthread_join(sound, NULL);
        running = false;
    }
    if (created) {
        sceAvcdecDeleteDecoder(&decoder);
        created = false;
    }
    segment_free(current);
    current = NULL;
}
void player_close(void) {
    end_segment();
    if (memory >= 0)
        sceKernelFreeMemBlock(memory);
    memory = -1;
    if (initialized)
        sceVideodecTermLibrary(SCE_VIDEODEC_TYPE_HW_AVCDEC);
    initialized = false;
}
bool player_needs_data(void) { return !current; }
static bool prepare(void) {
    SceAvcdecQueryDecoderInfo format = {PITCH, HEIGHT, REFS};
    if (!initialized) {
        SceVideodecQueryInitInfoHwAvcdec init = {sizeof init, PITCH, HEIGHT, REFS, 1};
        if (sceVideodecInitLibrary(SCE_VIDEODEC_TYPE_HW_AVCDEC, &init) < 0)
            return false;
        initialized = true;
        SceAvcdecDecoderInfo info = {0};
        if (sceAvcdecQueryDecoderMemSize(SCE_VIDEODEC_TYPE_HW_AVCDEC, &format, &info) < 0 ||
            !info.frameMemSize)
            return false;
        unsigned offset = (info.frameMemSize + 0x3ffff) & ~0x3ffffU;
        unsigned bytes = (offset + PITCH * HEIGHT * 3 / 2 + 0x3ffff) & ~0x3ffffU;
        memory = sceKernelAllocMemBlock("AnimeSamaVideo", SCE_KERNEL_MEMBLOCK_TYPE_USER_CDRAM_RW,
                                        bytes, NULL);
        if (memory < 0 || sceKernelGetMemBlockBase(memory, &decoder.frameBuf.pBuf) < 0)
            return false;
        decoder.frameBuf.size = info.frameMemSize;
        yuv = (uint8_t *)decoder.frameBuf.pBuf + offset;
    }
    decoder.handle = 0;
    created = sceAvcdecCreateDecoder(SCE_VIDEODEC_TYPE_HW_AVCDEC, &decoder, &format) >= 0;
    return created;
}
static bool next_picture(void) {
    SceAvcdecPicture *ptr = &picture;
    SceAvcdecArrayPicture output = {.numOfElm = 1, .pPicture = &ptr};
    do {
        picture = (SceAvcdecPicture){.size = sizeof picture,
                                     .frame = {.pixelType = SCE_AVCDEC_PIXELFORMAT_YUV420_RASTER,
                                               .framePitch = PITCH,
                                               .frameWidth = PITCH,
                                               .frameHeight = HEIGHT,
                                               .pPicture = {yuv, NULL}}};
        if (submitted == current->count) {
            if (sceAvcdecDecodeStop(&decoder, &output) < 0 || !output.numOfOutput)
                return false;
        } else {
            Packet packet = current->frames[submitted];
            SceAvcdecAu au = {.pts = {UINT32_MAX, UINT32_MAX},
                              .dts = {UINT32_MAX, UINT32_MAX},
                              .es = {current->video + packet.offset, packet.size}};
            int rc = sceAvcdecDecode(&decoder, &au, &output);
            if (rc >= 0)
                submitted++;
            else if ((unsigned)rc != SCE_AVCDEC_ERROR_ES_BUFFER_FULL || !output.numOfOutput)
                return false;
        }
    } while (!output.numOfOutput);
    SceAvcdecFrame *f = &picture.frame;
    return f->horizontalSize >= 16 && f->horizontalSize <= PITCH && f->verticalSize >= 16 &&
           f->verticalSize <= HEIGHT;
}
static uint32_t clamp(int value) { return value < 0 ? 0 : value > 255 ? 255 : value; }
static void render(void) {
    SceAvcdecFrame *f = &picture.frame;
    int w = f->horizontalSize, h = f->verticalSize;
    if (f->frameCropBottomOffset < f->verticalSize)
        h -= f->frameCropBottomOffset;
    if (f->frameCropRightOffset < f->horizontalSize)
        w -= f->frameCropRightOffset;
    // Keep a 16:9 image centered on the 960 x 544 panel.
    int map[960];
    for (int x = 0; x < 960; x++)
        map[x] = x * w / 960;
    const uint8_t *u = yuv + PITCH * f->verticalSize, *v = u + (PITCH / 2) * (f->verticalSize / 2);
    for (int j = 0; j < 540; j++) {
        int sy = j * h / 540;
        const uint8_t *luma = yuv + PITCH * sy;
        int line = (PITCH / 2) * (sy / 2);
        uint32_t *dst = rgb + (j + 2) * 960;
        for (int i = 0; i < 960; i++) {
            int x = map[i], k = line + x / 2, a = 298 * (luma[x] - 16) + 128, b = u[k] - 128,
                c = v[k] - 128;
            dst[i] = (clamp((a + 409 * c) >> 8) << 24) |
                     (clamp((a - 100 * b - 208 * c) >> 8) << 16) |
                     (clamp((a + 516 * b) >> 8) << 8) | 255;
        }
    }
}
bool player_push(Segment *segment, int start_ms, int length_ms) {
    current = segment;
    start = start_ms;
    length = length_ms;
    submitted = shown = 0;
    if (port < 0 || !prepare() || !next_picture())
        return false;
    render();
    atomic_store(&cursor, 0);
    atomic_store(&paused, false);
    atomic_store(&quit, false);
    running = pthread_create(&sound, NULL, play_pcm, NULL) == 0;
    return running;
}
void player_pause(App *a) {
    a->paused = !a->paused;
    atomic_store(&paused, a->paused);
    draw(a, rgb);
}
bool player_tick(App *a) {
    if (!current || a->paused)
        return true;
    int sample = atomic_load(&cursor);
    if (sample < 0)
        return false;
    int ms = sample / 48;
    a->seconds = (start + ms) / 1000;
    if (ms >= length) {
        end_segment();
        return true;
    }
    int wanted = (int)((int64_t)ms * current->count / length);
    if (wanted < shown)
        return true;
    for (int i = 0; i < 3 && shown <= wanted; i++) {
        if (shown && !next_picture())
            return false;
        if (shown++ == wanted || i == 2) {
            if (shown > 1)
                render();
            draw(a, rgb);
        }
    }
    return true;
}
