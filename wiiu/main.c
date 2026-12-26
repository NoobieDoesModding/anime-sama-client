#include "app.h"
#include <coreinit/thread.h>
#include <coreinit/time.h>
#include <padscore/kpad.h>
#include <vpad/input.h>
#include <whb/proc.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>

#include <stdatomic.h>
#include <whb/sdcard.h>

static Button remote(uint32_t buttons) {
    if (buttons & WPAD_BUTTON_A)
        return ACCEPT;
    if (buttons & WPAD_BUTTON_B)
        return BACK;
    if (buttons & WPAD_BUTTON_UP)
        return UP;
    if (buttons & WPAD_BUTTON_DOWN)
        return DOWN;
    if (buttons & WPAD_BUTTON_LEFT)
        return LEFT;
    if (buttons & WPAD_BUTTON_RIGHT)
        return RIGHT;
    if (buttons & WPAD_BUTTON_MINUS)
        return ERASE;
    if (buttons & WPAD_BUTTON_PLUS)
        return SUBMIT;
    return NONE;
}

// Pro and Classic controllers share the same button masks for these actions.
static Button classic(uint32_t buttons) {
    if (buttons & WPAD_CLASSIC_BUTTON_A)
        return ACCEPT;
    if (buttons & WPAD_CLASSIC_BUTTON_B)
        return BACK;
    if (buttons & WPAD_CLASSIC_BUTTON_UP)
        return UP;
    if (buttons & WPAD_CLASSIC_BUTTON_DOWN)
        return DOWN;
    if (buttons & WPAD_CLASSIC_BUTTON_LEFT)
        return LEFT;
    if (buttons & WPAD_CLASSIC_BUTTON_RIGHT)
        return RIGHT;
    if (buttons & WPAD_CLASSIC_BUTTON_MINUS)
        return ERASE;
    if (buttons & WPAD_CLASSIC_BUTTON_PLUS)
        return SUBMIT;
    return NONE;
}

Input controls(void) {
    static bool held;
    Input input = {0};
    VPADStatus pad;
    VPADReadError error;
    if (VPADRead(VPAD_CHAN_0, &pad, 1, &error) > 0 && error == VPAD_READ_SUCCESS) {
        bool pressed = pad.tpNormal.touched && !pad.tpNormal.validity;
        if (pressed && !held) {
            VPADTouchData p;
            VPADGetTPCalibratedPointEx(VPAD_CHAN_0, VPAD_TP_854X480, &p, &pad.tpNormal);
            input = (Input){NONE, true, p.x, p.y};
        }
        held = pressed;
        uint32_t b = pad.trigger;
        if (b & VPAD_BUTTON_A)
            input.button = ACCEPT;
        else if (b & VPAD_BUTTON_B)
            input.button = BACK;
        else if (b & (VPAD_BUTTON_UP | VPAD_STICK_L_EMULATION_UP))
            input.button = UP;
        else if (b & (VPAD_BUTTON_DOWN | VPAD_STICK_L_EMULATION_DOWN))
            input.button = DOWN;
        else if (b & (VPAD_BUTTON_LEFT | VPAD_STICK_L_EMULATION_LEFT))
            input.button = LEFT;
        else if (b & (VPAD_BUTTON_RIGHT | VPAD_STICK_L_EMULATION_RIGHT))
            input.button = RIGHT;
        else if (b & VPAD_BUTTON_MINUS)
            input.button = ERASE;
        else if (b & VPAD_BUTTON_PLUS)
            input.button = SUBMIT;
    } else if (error == VPAD_READ_INVALID_CONTROLLER)
        held = false;
    // Cemu may return a successful empty VPAD sample with no GamePad mapped.
    for (int i = 0; i < 4; i++) {
        KPADStatus pad;
        KPADError err;
        if (!KPADReadEx(i, &pad, 1, &err) || err != KPAD_ERROR_OK || pad.error)
            continue;
        Button b = remote(pad.trigger);
        if (pad.extensionType == WPAD_EXT_PRO_CONTROLLER)
            b = classic(pad.pro.trigger);
        else if (pad.extensionType == WPAD_EXT_CLASSIC ||
                 pad.extensionType == WPAD_EXT_MPLUS_CLASSIC) {
            Button ext = classic(pad.classic.trigger);
            if (ext)
                b = ext;
        }
        if (!input.button)
            input.button = b;
    }
    return input;
}

static OSThread thread;
static uint8_t stack[1024 * 1024] __attribute__((aligned(32)));

static int (*request)(int, const char **);
static int run_worker(int argc, void *argv) { return request(argc, argv); }

bool worker_start(int (*fn)(int, const char **)) {
    request = fn;
    if (!OSCreateThread(&thread, run_worker, 0, NULL, stack + sizeof stack, sizeof stack, worker_background() ? 22 : 16,
                        OS_THREAD_ATTRIB_AFFINITY_CPU0))
        return false;
    OSResumeThread(&thread);
    return true;
}
bool worker_ready(void) { return OSIsThreadTerminated(&thread); }
void worker_join(void) { OSJoinThread(&thread, NULL); }

int main(void) {
    WHBProcInit();
    KPADInit();
    WPADEnableURCC(true);
    if (!screen_init())
        return 1;
    audio_init();
    char storage[256] = {0};
    if (WHBMountSdCard())
        snprintf(storage, sizeof storage, "%s/anime-sama-list.bin", WHBGetSdCardMountPath());
    client_init(storage);
    while (WHBProcIsRunning()) {
        int delay = client_step(controls(), OSTicksToMilliseconds(OSGetTime()));
        OSSleepTicks(OSMillisecondsToTicks(delay));
    }
    client_close();
    audio_close();
    screen_close();
    if (*storage)
        WHBUnmountSdCard();
    KPADShutdown();
    WHBProcShutdown();
    return 0;
}
