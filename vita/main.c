#include "app.h"
#include <psp2/ctrl.h>
#include <psp2/touch.h>
#include <psp2/kernel/processmgr.h>
#include <psp2/kernel/threadmgr.h>
#include <psp2/io/stat.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdlib.h>

// Two compressed segments, PCM, artwork and the temporary TLS buffers.
unsigned int _newlib_heap_size_user = 112 * 1024 * 1024;
static pthread_t worker;
static atomic_bool done;
static int (*job)(int, const char **);

static void *run(void *arg) {
    (void)arg;
    job(0, NULL);
    atomic_store(&done, true);
    return NULL;
}
bool worker_start(int (*fn)(int, const char **)) {
    job = fn;
    atomic_store(&done, false);
    pthread_attr_t attr;
    pthread_attr_init(&attr);
    pthread_attr_setstacksize(&attr, 1024 * 1024);
    int status = pthread_create(&worker, &attr, run, NULL);
    pthread_attr_destroy(&attr);
    return !status;
}
bool worker_ready(void) { return atomic_load(&done); }
void worker_join(void) { pthread_join(worker, NULL); }

static Input controls(void) {
    static uint32_t previous;
    static bool touching, tracking;
    static int origin, start_x, start_y, dx, dy;
    SceTouchData t;
    Input input = {0};
    if (sceTouchPeek(SCE_TOUCH_PORT_FRONT, &t, 1) > 0) {
        if (t.reportNum) {
            int x = t.report[0].x / 2, y = t.report[0].y / 2;
            if (!touching) {
                start_x = x;
                start_y = y;
            }
            dx = x - start_x;
            dy = y - start_y;
        } else if (touching) {
            if (abs(dy) > 58 && abs(dy) > abs(dx))
                input.button = dy < 0 ? NEXT : PREV;
            else if (abs(dx) > 74)
                input.button = dx < 0 ? NEXT : PREV;
            else
                input = (Input){NONE, true, start_x, start_y};
        }
        touching = t.reportNum != 0;
    }
    // Require a deliberate horizontal stroke, once per contact.
    if (sceTouchPeek(SCE_TOUCH_PORT_BACK, &t, 1) > 0) {
        if (!t.reportNum)
            tracking = false;
        else if (!tracking) {
            tracking = true;
            origin = t.report[0].x;
        } else if (origin >= 0 && abs(t.report[0].x - origin) > 480) {
            if (!player_needs_data() && !input.touch)
                input.button = t.report[0].x > origin ? RIGHT : LEFT;
            origin = -1;
        }
    }
    SceCtrlData pad;
    if (sceCtrlPeekBufferPositive(0, &pad, 1) > 0) {
        unsigned b = pad.buttons & ~previous;
        previous = pad.buttons;
        static const struct {
            unsigned mask;
            Button action;
        } keys[] = {{SCE_CTRL_CROSS, ACCEPT},
                    {SCE_CTRL_CIRCLE, BACK},
                    {SCE_CTRL_SQUARE, ERASE},
                    {SCE_CTRL_TRIANGLE | SCE_CTRL_START, SUBMIT},
                    {SCE_CTRL_LEFT, LEFT},
                    {SCE_CTRL_RIGHT, RIGHT},
                    {SCE_CTRL_UP, UP},
                    {SCE_CTRL_DOWN, DOWN},
                    {SCE_CTRL_LTRIGGER, TAB_LEFT},
                    {SCE_CTRL_RTRIGGER, TAB_RIGHT},
                    {SCE_CTRL_SELECT, TRY_DEMO}};
        for (unsigned i = 0; i < sizeof keys / sizeof *keys; i++)
            if (b & keys[i].mask)
                return (Input){.button = keys[i].action};
    }
    return input;
}
int main(void) {
    if (!screen_init())
        return 1;
    sceTouchSetSamplingState(SCE_TOUCH_PORT_FRONT, SCE_TOUCH_SAMPLING_STATE_START);
    sceTouchSetSamplingState(SCE_TOUCH_PORT_BACK, SCE_TOUCH_SAMPLING_STATE_START);
    // VitaSDK newlib initializes SceNet on first use of POSIX sockets.
    sceIoMkdir("ux0:data", 0777);
    sceIoMkdir("ux0:data/AnimeSama", 0777);
    audio_init();
    client_init("ux0:data/AnimeSama/list.bin");
    unsigned next_tick = 0;
    for (;;) {
        unsigned now = sceKernelGetProcessTimeWide() / 1000;
        int delay = client_step(controls(), now);
        if (now >= next_tick && !player_needs_data()) {
            sceKernelPowerTick(SCE_KERNEL_POWER_TICK_DEFAULT);
            next_tick = now + 10000;
        }
        sceKernelDelayThread(delay * 1000);
    }
}
