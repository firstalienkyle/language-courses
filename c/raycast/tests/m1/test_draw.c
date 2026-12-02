// test_draw.c: checks the drawing functions in draw.c, without opening a window.
// Run with `make test`. Each check prints "ok" or "FAIL"; the program's exit code
// is the number of failures (0 = everything passed).

#include <stdio.h>
#include "draw.h"

static int failures = 0;

static void check(const char *name, int condition) {
    printf("  %s  %s\n", condition ? "ok  " : "FAIL", name);
    if (!condition) failures++;
}

// The colour at (x, y). Only used with valid coordinates.
static uint32_t at(int x, int y) {
    return pixels[y * WIDTH + x];
}

// How many pixels in the whole picture have exactly this colour.
static int count(uint32_t color) {
    int n = 0;
    for (int i = 0; i < WIDTH * HEIGHT; i++) {
        if (pixels[i] == color) n++;
    }
    return n;
}

int main(void) {
    const uint32_t c = 0xABCDEF;

    printf("clear\n");
    clear(0x123456);
    check("first pixel", pixels[0] == 0x123456);
    check("last pixel", pixels[WIDTH * HEIGHT - 1] == 0x123456);
    check("middle pixel", at(160, 100) == 0x123456);

    printf("put_pixel\n");
    clear(0);
    put_pixel(5, 7, c);
    check("sets (5, 7)", at(5, 7) == c && count(c) == 1);
    clear(0);
    put_pixel(-1, 0, c);
    put_pixel(WIDTH, 0, c);
    put_pixel(0, HEIGHT, c);
    put_pixel(0, -1, c);
    check("ignores off-screen points", count(0) == WIDTH * HEIGHT);

    printf("fill_gradient\n");
    fill_gradient();
    check("top-left is black", at(0, 0) == rgb(0, 0, 0));
    check("top-right is red 255", at(WIDTH - 1, 0) == rgb(255, 0, 0));
    check("bottom-left is blue 255", at(0, HEIGHT - 1) == rgb(0, 0, 255));
    check("bottom-right is magenta", at(WIDTH - 1, HEIGHT - 1) == rgb(255, 0, 255));
    check("middle", at(160, 100) == rgb(160 * 255 / (WIDTH - 1), 0, 100 * 255 / (HEIGHT - 1)));

    printf("fill_rect\n");
    clear(0);
    fill_rect(10, 20, 5, 3, c);
    check("5x3 rectangle has 15 pixels", count(c) == 15);
    check("top-left corner set", at(10, 20) == c);
    check("bottom-right corner set", at(14, 22) == c);
    check("one past the right edge not set", at(15, 20) == 0);
    check("one past the bottom edge not set", at(10, 23) == 0);

    clear(0);
    fill_rect(-5, -5, 10, 10, c);
    check("clipped at top-left: 25 pixels", count(c) == 25);
    clear(0);
    fill_rect(WIDTH - 5, HEIGHT - 5, 100, 100, c);
    check("clipped at bottom-right: 25 pixels", count(c) == 25);
    clear(0);
    fill_rect(400, 10, 5, 5, c);
    check("fully off-screen draws nothing", count(c) == 0);
    fill_rect(10, 10, 0, 5, c);
    check("width 0 draws nothing", count(c) == 0);
    fill_rect(10, 10, 5, -3, c);
    check("negative height draws nothing", count(c) == 0);

    printf(failures ? "\n%d check(s) failed\n" : "\nall checks passed\n", failures);
    return failures;
}
