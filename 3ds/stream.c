#include "codec.h"
#include <3ds.h>
#include <string.h>

uint64_t playback_time(void) { return osGetTime(); }

static ndspWaveBuf wave;
static int16_t *audio;
static bool dsp, csnd;
bool sound_available(void) { return dsp || csnd; }

void audio_init(void) {
    audio = linearAlloc(48000 * 30 * sizeof *audio);
    if (!audio)
        return;
    dsp = R_SUCCEEDED(ndspInit());
    if (dsp) {
        ndspSetOutputMode(NDSP_OUTPUT_STEREO);
        ndspChnReset(0);
        ndspChnSetInterp(0, NDSP_INTERP_LINEAR);
        ndspChnSetRate(0, 48000);
        ndspChnSetFormat(0, NDSP_FORMAT_MONO_PCM16);
        float mix[12] = {1, 1};
        ndspChnSetMix(0, mix);
    } else
        csnd = R_SUCCEEDED(csndInit());
}
void audio_close(void) {
    if (dsp)
        ndspExit();
    if (csnd)
        csndExit();
    if (audio)
        linearFree(audio);
}
void stop_sound(void) {
    if (dsp)
        ndspChnWaveBufClear(0);
    if (csnd) {
        CSND_SetPlayState(8, 0);
        csndExecCmds(true);
    }
}
void play_sound(Segment *segment, int length_ms, int ms) {
    if (!sound_available() || ms >= length_ms)
        return;
    int samples = (length_ms - ms) * 48;
    memcpy(audio, segment->pcm + ms * 48, samples * 2);
    DSP_FlushDataCache(audio, samples * 2);
    if (dsp) {
        wave = (ndspWaveBuf){.data_pcm16 = audio, .nsamples = samples};
        ndspChnWaveBufAdd(0, &wave);
    } else
        csndPlaySound(8, SOUND_ONE_SHOT | SOUND_FORMAT_16BIT, 48000, 1, 0, audio, audio,
                      samples * 2);
}
