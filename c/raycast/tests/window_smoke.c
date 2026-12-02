// window_smoke.c: checks that window.c works, without any game code.
//
//   make smoke                   runs until you press Escape or close the window
//   SMOKE_FRAMES=120 make smoke  closes by itself after 120 frames (2 seconds)
//
// Expected: 8 sharp colour bars with a 1-pixel white border, and the name of each
// key printed in the terminal when you press it. At the end it prints
//     frames: 120  seconds: 2.00  fps: 60.0
//
// M12 pass conditions for YOUR window.c:
//   (a) SMOKE_FRAMES=120 make smoke exits 0 and prints fps between 59.0 and 61.0
//   (b) 8 sharp colour bars with a white 1-pixel border, no blurring, no fading
//   (c) each of the 17 keys prints pressed X / released X
//   (d) hold D, then Cmd-Tab to another app: released D is printed
//   (e) Escape -> "escape", exit 0; the red close button -> "window closed", exit 0
//   (f) make check-window prints "window ok"

#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include "window.h"

#define W 320
#define H 200

static uint32_t pixels[W * H];

static const char *key_names[KEY_COUNT] = {
    "W", "A", "S", "D", "UP", "DOWN", "LEFT", "RIGHT",
    "SPACE", "TAB", "M", "ESCAPE", "F12",
    "O", "N", "Q", "E",
};

int main(void) {
    const uint32_t bars[8] = { 0xFFFFFF, 0xFFFF00, 0x00FFFF, 0x00FF00,
                               0xFF00FF, 0xFF0000, 0x0000FF, 0x000000 };
    for (int y = 0; y < H; y++) {
        for (int x = 0; x < W; x++) {
            bool border = (x == 0 || y == 0 || x == W - 1 || y == H - 1);
            pixels[y * W + x] = border ? 0xFFFFFF : bars[x * 8 / W];
        }
    }

    if (!window_open("window smoke test", W, H, 3)) {
        fprintf(stderr, "could not open window\n");
        return 1;
    }

    const char *limit_text = getenv("SMOKE_FRAMES");
    long limit = limit_text ? strtol(limit_text, NULL, 10) : -1;

    bool was_down[KEY_COUNT] = { false };
    struct timespec start, end;
    timespec_get(&start, TIME_UTC);
    long frame = 0;
    for (frame = 0; limit < 0 || frame < limit; frame++) {
        if (!window_frame(pixels)) {
            printf("window closed\n");
            break;
        }
        for (int k = 0; k < KEY_COUNT; k++) {
            bool down = window_key_down((Key)k);
            if (down && !was_down[k]) printf("pressed %s\n", key_names[k]);
            if (!down && was_down[k]) printf("released %s\n", key_names[k]);
            was_down[k] = down;
        }
        if (window_key_down(KEY_ESCAPE)) {
            printf("escape\n");
            break;
        }
    }
    timespec_get(&end, TIME_UTC);
    double seconds = (double)(end.tv_sec - start.tv_sec) + (end.tv_nsec - start.tv_nsec) / 1e9;
    printf("frames: %ld  seconds: %.2f  fps: %.1f\n", frame, seconds, seconds > 0 ? frame / seconds : 0.0);
    return 0;
}
