#pragma once
#include "app.h"
#include <libavcodec/avcodec.h>

AVCodecContext *decoder_open(enum AVCodecID id, int max_pixels);
bool send_packet(AVCodecContext *ctx, const uint8_t *bytes, size_t length);
bool scale_frame(const AVFrame *picture, uint32_t *output, int width, int height);

#ifdef __XSDK__
enum { FRAME_WIDTH = 640, FRAME_HEIGHT = 360 };
#else
enum { FRAME_WIDTH = 400, FRAME_HEIGHT = 224 };
#endif
uint64_t playback_time(void);
void play_sound(Segment *segment, int length_ms, int ms);
void stop_sound(void);
