#include "app.h"
#include "codec.h"
#include <libavutil/log.h>
#include <time.h>
#include <xsdk/log.h>
#include <xsdk/thread.h>
#include <xsdk/xam.h>

static HANDLE worker;
static int (*request)(int, const char **);

static uint32_t run(void *unused) {
    (void)unused;
    return request(0, NULL);
}

bool worker_start(int (*fn)(int, const char **)) {
    request = fn;
    return NT_SUCCESS(xsdk_thread_create_on(&worker, 1024 * 1024, run, NULL, 2));
}
bool worker_ready(void) {
    const int64_t now = 0;
    return NtWaitForSingleObjectEx(worker, USER_MODE, 0, &now) == STATUS_SUCCESS;
}
void worker_join(void) {
    NtWaitForSingleObjectEx(worker, USER_MODE, 0, NULL);
    NtClose(worker);
}

uint64_t playback_time(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint64_t)t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

static uint16_t buttons(void) {
    INPUT_STATE state = {0};
    for (unsigned port = 0; port < 4; port++) {
        if (XamInputGetState(port, 0, &state) != ERROR_SUCCESS)
            continue;
        INPUT_GAMEPAD p = state.gamepad;
        uint16_t keys = p.buttons;
        if (p.thumb_lx < -18000)
            keys |= INPUT_GAMEPAD_DPAD_LEFT;
        if (p.thumb_lx > 18000)
            keys |= INPUT_GAMEPAD_DPAD_RIGHT;
        if (p.thumb_ly < -18000)
            keys |= INPUT_GAMEPAD_DPAD_DOWN;
        if (p.thumb_ly > 18000)
            keys |= INPUT_GAMEPAD_DPAD_UP;
        if (keys)
            return keys;
    }
    return 0;
}
static Button control(uint16_t pressed) {
    static const struct {
        uint16_t key;
        Button action;
    } mapping[] = {
        {INPUT_GAMEPAD_A, ACCEPT},
        {INPUT_GAMEPAD_B, BACK},
        {INPUT_GAMEPAD_X, SUBMIT},
        {INPUT_GAMEPAD_Y, ERASE},
        {INPUT_GAMEPAD_LEFT_SHOULDER, TAB_LEFT},
        {INPUT_GAMEPAD_RIGHT_SHOULDER, TAB_RIGHT},
        {INPUT_GAMEPAD_START, TRY_DEMO},
        {INPUT_GAMEPAD_DPAD_LEFT, LEFT},
        {INPUT_GAMEPAD_DPAD_RIGHT, RIGHT},
        {INPUT_GAMEPAD_DPAD_UP, UP},
        {INPUT_GAMEPAD_DPAD_DOWN, DOWN},
    };
    for (unsigned i = 0; i < sizeof mapping / sizeof mapping[0]; i++)
        if (pressed & mapping[i].key)
            return mapping[i].action;
    return NONE;
}
static XsdkSave save;
static bool save_done(uint32_t status) {
    if (status == ERROR_IO_PENDING)
        status = xsdk_save_wait(&save, 5000);
    return status == ERROR_SUCCESS;
}
int main(void) {
    av_log_set_level(AV_LOG_QUIET);
    xsdk_log_write("Anime-Sama: starting");
    if (!screen_init())
        return 1;
    const uint16_t name[] = {'A', 'n', 'i', 'm', 'e', '-', 'S', 'a', 'm', 'a', 0};
    bool mounted = save_done(xsdk_save_mount(&save, XSDK_XAM_USER_NONE, "anime", "MaListe", name));
    xsdk_log_write("Anime-Sama: save mounted %u", (unsigned)mounted);
    client_init(mounted ? "anime:/list.bin" : "game:/anime-sama-list.bin");
    uint16_t previous = 0;
    uint64_t repeat = 0;
    for (;;) {
        uint16_t keys = buttons(), pressed = keys & ~previous;
        uint64_t now = playback_time();
        if (pressed & INPUT_GAMEPAD_BACK)
            break;
        if (keys != previous)
            repeat = now + 380;
        else if (now >= repeat) {
            pressed |= keys & (INPUT_GAMEPAD_DPAD_UP | INPUT_GAMEPAD_DPAD_DOWN);
            repeat = now + 125;
        }
        previous = keys;
        int delay = client_step((Input){.button = control(pressed)}, (unsigned)now);
        xsdk_thread_sleep(delay);
    }
    client_close();
    audio_close();
    if (mounted)
        save_done(xsdk_save_unmount(&save));
    screen_close();
    return 0;
}

// FFmpeg uses clock() for timing. Newlib's default depends on POSIX times(),
// which xsdk doesn't provide. Use the same monotonic time base as the player.
clock_t clock(void) { return (clock_t)(playback_time() * CLOCKS_PER_SEC / 1000); }
