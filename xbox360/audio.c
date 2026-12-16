#include "codec.h"
#include <stdatomic.h>
#include <string.h>
#include <xsdk/audio.h>
#include <xsdk/log.h>
#include <xsdk/thread.h>

// The audio consumer runs separately so decoding a large I-frame cannot empty
// the console's short output queue. Never retain a segment after stop_sound.
static HANDLE feeder;
static atomic_bool closing;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static const int16_t *samples;
static int cursor, end;

static uint32_t feed(void *unused) {
    (void)unused;
    while (!atomic_load(&closing)) {
        float *frame;
        if (xsdk_audio_next_frame(20, &frame) != STATUS_SUCCESS) {
            xsdk_thread_sleep(1);
            continue;
        }
        pthread_mutex_lock(&lock);
        if (!samples || cursor >= end) {
            pthread_mutex_unlock(&lock);
            xsdk_thread_sleep(5);
            continue;
        }
        memset(frame, 0, sizeof(float) * XSDK_AUDIO_FRAME_FLOATS);
        for (int i = 0; i < XSDK_AUDIO_FRAME_SAMPLES && cursor < end; i++) {
            float sample = samples[cursor++] / 32768.0f;
            frame[i] = frame[i + XSDK_AUDIO_FRAME_SAMPLES] = sample;
        }
        xsdk_audio_queue_frame();
        pthread_mutex_unlock(&lock);
    }
    return 0;
}
void audio_init(void) {
    NTSTATUS status = xsdk_audio_open(XSDK_AUDIO_FRAMES_AHEAD_DEFAULT);
    if (NT_SUCCESS(status)) {
        status = xsdk_thread_create_on(&feeder, 128 * 1024, feed, NULL, 4);
        if (!NT_SUCCESS(status)) {
            xsdk_audio_close();
            feeder = 0;
        }
    }
    xsdk_log_write("Anime-Sama: audio %08X", (unsigned)status);
}
void stop_sound(void) {
    if (!feeder)
        return;
    pthread_mutex_lock(&lock);
    samples = NULL;
    pthread_mutex_unlock(&lock);
}
void play_sound(Segment *segment, int length_ms, int ms) {
    static bool attempted;
    if (!attempted) {
        attempted = true;
        audio_init();
    }
    if (!feeder)
        return;
    pthread_mutex_lock(&lock);
    cursor = ms * 48;
    end = length_ms * 48;
    samples = segment->pcm;
    pthread_mutex_unlock(&lock);
}
void audio_close(void) {
    if (!feeder)
        return;
    atomic_store(&closing, true);
    NtWaitForSingleObjectEx(feeder, USER_MODE, 0, NULL);
    NtClose(feeder);
    xsdk_audio_close();
}
