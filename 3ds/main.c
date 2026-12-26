#include "app.h"
#include <3ds.h>
#include <malloc.h>
#include <stdatomic.h>
#include <sys/stat.h>
#include <libavutil/log.h>

u32 __stacksize__ = 512 * 1024;
static Thread worker;
bool sockets_ready;
static int (*request)(int, const char **);
static void run(void *unused) {
    (void)unused;
    request(0, NULL);
}
bool worker_start(int (*fn)(int, const char **)) {
    request = fn;
    worker = threadCreate(run, NULL, 512 * 1024, worker_background() ? 0x34 : 0x31, -2, false);
    return worker != NULL;
}
bool worker_ready(void) { return R_SUCCEEDED(threadJoin(worker, 0)); }
void worker_join(void) {
    threadJoin(worker, UINT64_MAX);
    threadFree(worker);
}

static Input controls(u32 keys) {
    if (keys & KEY_TOUCH) {
        touchPosition p;
        hidTouchRead(&p);
        return (Input){NONE, true, p.px, p.py};
    }
    static const struct {
        u32 mask;
        Button button;
    } buttons[] = {{KEY_A, ACCEPT},   {KEY_B, BACK},      {KEY_X, SUBMIT},       {KEY_Y, ERASE},
                   {KEY_UP, UP},      {KEY_DOWN, DOWN},   {KEY_LEFT, LEFT},      {KEY_RIGHT, RIGHT},
                   {KEY_L, TAB_LEFT}, {KEY_R, TAB_RIGHT}, {KEY_SELECT, TRY_DEMO}};
    for (unsigned i = 0; i < sizeof buttons / sizeof *buttons; i++)
        if (keys & buttons[i].mask)
            return (Input){.button = buttons[i].button};
    return (Input){0};
}

// A long decode can outlast a stylus tap. Keep one pending input, including
// the coordinates at press time, until the UI thread consumes it.
static Input pending;
static atomic_bool has_input, quitting;

static void scan(void) {
    hidScanInput();
    u32 keys = hidKeysDown();
    if (keys & KEY_START)
        atomic_store(&quitting, true);
    if (keys && !atomic_load(&has_input)) {
        pending = controls(keys);
        atomic_store(&has_input, true);
    }
}
static void poll_controls(void *unused) {
    (void)unused;
    while (!atomic_load(&quitting)) {
        scan();
        svcSleepThread(12000000LL);
    }
}

int main(void) {
    gfxInitDefault();
    osSetSpeedupEnable(true);
    av_log_set_level(AV_LOG_QUIET);
    romfsInit();
    u32 *sockets = memalign(4096, 1024 * 1024);
    sockets_ready = sockets && R_SUCCEEDED(socInit(sockets, 1024 * 1024));
    mkdir("sdmc:/3ds", 0777);
    mkdir("sdmc:/3ds/Anime-Sama", 0777);
    screen_init();
    audio_init();
    client_init("sdmc:/3ds/Anime-Sama/list.bin");
    Thread poller = threadCreate(poll_controls, NULL, 16 * 1024, 0x2f, -2, false);
    while (aptMainLoop()) {
        if (!poller)
            scan();
        if (atomic_load(&quitting))
            break;
        Input input = {0};
        if (atomic_load(&has_input)) {
            input = pending;
            atomic_store(&has_input, false);
        }
        int delay = client_step(input, (unsigned)osGetTime());
        svcSleepThread(delay * 1000000LL);
    }
    if (poller) {
        atomic_store(&quitting, true);
        threadJoin(poller, UINT64_MAX);
        threadFree(poller);
    }
    client_close();
    audio_close();
    screen_close();
    if (sockets_ready)
        socExit();
    free(sockets);
    romfsExit();
    gfxExit();
    return 0;
}
