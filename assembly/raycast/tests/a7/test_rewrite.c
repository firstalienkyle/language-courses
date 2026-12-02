// test_rewrite.c (A7): after you rewrite asm_clear and asm_fill_rect with a wider store, are
// they still exactly right? The same answer key as test_fill (A3), plus the three things a
// rewrite breaks first:
//
//   1. clear:       every one of the 64000 pixels, and the LAST one (an unroll that stops early)
//   2. fill_rect:   a "width sweep": w = 1 ... 17 at x = 0 ... 3 (every leftover pixel count
//                   of a 2-, 4-, 8- or 16-pixel round, and every alignment of the first pixel),
//                   plus the same widths ending exactly at the right edge of the picture
//   3. registers:   after the call x19-x28, the low half of d8-d15 and sp are what they were
//                   (v0-v7 and v16-v31 are free to use, v8-v15 are not)
//
// Each check fills the picture with 0x5A5A5A first, so a pixel you forget stays 0x5A5A5A and
// the message names its (x, y).

#include "asm.h"
#include "asm_test.h"
#include "draw.h"

#define N (WIDTH * HEIGHT)
#define JUNK 0x5A5A5Au

typedef void (*AnyFn)(void);
void call_dirty(AnyFn fn, unsigned mask, long a, long b, long c, long d, long e, long f);
long call_checked(AnyFn fn, long a, long b, long c);
extern int callee_check_failed;

static uint32_t expect[N];

static void fill_all(uint32_t *buf, uint32_t v) {
    for (int i = 0; i < N; i++) {
        buf[i] = v;
    }
}

// The answer key: the plain C way, one pixel at a time.
static void ref_fill_rect(uint32_t *buf, int x, int y, int w, int h, uint32_t color) {
    for (int row = y; row < y + h; row++) {
        for (int col = x; col < x + w; col++) {
            if (row >= 0 && row < HEIGHT && col >= 0 && col < WIDTH) {
                buf[row * WIDTH + col] = color;
            }
        }
    }
}

static void clear_case(const char *name, uint32_t color) {
    fill_all(expect, color);
    fill_all(pixels, JUNK);
    call_dirty((AnyFn)asm_clear, 0x1, color, 0, 0, 0, 0, 0);
    buffers_equal(name, expect, pixels, N);
}

static void fill_case(const char *name, int x, int y, int w, int h, uint32_t color) {
    fill_all(expect, JUNK);
    ref_fill_rect(expect, x, y, w, h, color);
    fill_all(pixels, JUNK);
    call_dirty((AnyFn)asm_fill_rect, 0x1F, x, y, w, h, color, 0);
    buffers_equal(name, expect, pixels, N);
}

// Draws w = 1 ... 17 (y = 7, h = 3) for one start column x0(w) and compares each with the key.
// One check line for the whole sweep; on a failure it names the width and the first bad pixel.
// edge = 0: the rect starts at x. edge = 1: the rect ENDS at the right edge (x = WIDTH - w - x).
static void sweep(const char *name, int x, int edge) {
    for (int w = 1; w <= 17; w++) {
        int left = edge ? WIDTH - w - x : x;
        fill_all(expect, JUNK);
        ref_fill_rect(expect, left, 7, w, 3, 0xC0FFEE);
        fill_all(pixels, JUNK);
        call_dirty((AnyFn)asm_fill_rect, 0x1F, left, 7, w, 3, 0xC0FFEE, 0);
        for (int i = 0; i < N; i++) {
            if (expect[i] != pixels[i]) {
                printf("  FAIL  %s  at width %d (x %d): first difference at pixel (%d, %d): expected 0x%06X, got 0x%06X\n",
                       name, w, left, i % WIDTH, i / WIDTH, expect[i], pixels[i]);
                fails++;
                return;
            }
        }
    }
    printf("  ok    %s\n", name);
}

// Runs fn through call_checked and reports WHICH kind of register changed.
static void preserved(const char *name, AnyFn fn, long a, long b, long c) {
    callee_check_failed = 0;
    fill_all(pixels, JUNK);
    call_checked(fn, a, b, c);
    if (callee_check_failed == 0) {
        printf("  ok    %s: x19-x28, d8-d15 preserved\n", name);
        return;
    }
    printf("  FAIL  %s: x19-x28, d8-d15 preserved  changed:%s%s%s\n", name,
           (callee_check_failed & 1) ? " x19-x28" : "",
           (callee_check_failed & 2) ? " d8-d15 (you used v8-v15: save d8-d15 first, or use v0-v7 / v16-v31)" : "",
           (callee_check_failed & 4) ? " sp (stack not balanced)" : "");
    fails++;
}

int main(void) {
    printf("asm_clear\n");
    clear_case("clear 0", 0);
    clear_case("clear 0xFF8800", 0xFF8800);
    clear_case("clear 0xFFFFFFFF", 0xFFFFFFFF);
    clear_case("clear 0x123456 (every pixel)", 0x123456);
    fill_all(pixels, JUNK);
    asm_clear(0x654321);
    check_u32("clear first pixel", 0x654321, pixels[0]);
    check_u32("clear pixel 63999 (the last)", 0x654321, pixels[N - 1]);
    check_u32("clear pixel 63992 (start of the last 8)", 0x654321, pixels[N - 8]);

    printf("asm_fill_rect: the A3 cases\n");
    fill_case("inside (10,20,30,40)", 10, 20, 30, 40, 0xFF0000);
    fill_case("one pixel (5,7,1,1)", 5, 7, 1, 1, 0x00FF00);
    fill_case("full screen", 0, 0, WIDTH, HEIGHT, 0x0000FF);
    fill_case("last row", 0, HEIGHT - 1, WIDTH, 1, 0x111111);
    fill_case("last column", WIDTH - 1, 0, 1, HEIGHT, 0x222222);
    fill_case("off top-left (-10,-10,30,30)", -10, -10, 30, 30, 0x333333);
    fill_case("off bottom-right (310,190,30,30)", 310, 190, 30, 30, 0x444444);
    fill_case("wider than the screen (-5,50,330,10)", -5, 50, 330, 10, 0x555555);
    fill_case("just right of the screen (320,0,5,5)", 320, 0, 5, 5, 0x777777);
    fill_case("w=0", 5, 5, 0, 5, 0x999999);
    fill_case("negative h", 5, 5, 5, -5, 0xBBBBBB);

    printf("asm_fill_rect: width sweep (w = 1..17, y = 7, h = 3)\n");
    sweep("width sweep x=0", 0, 0);
    sweep("width sweep x=1", 1, 0);
    sweep("width sweep x=2", 2, 0);
    sweep("width sweep x=3", 3, 0);
    sweep("width sweep ending at the right edge", 0, 1);
    sweep("width sweep ending 1 short of the right edge", 1, 1);

    printf("registers\n");
    // call_checked passes three arguments: x0, x1, x2. For asm_clear that is the colour.
    preserved("asm_clear", (AnyFn)asm_clear, 0x123456, 0, 0);
    check_u32("asm_clear through call_checked: last pixel", 0x123456, pixels[N - 1]);
    // For asm_fill_rect they are x = 3, y = 4, w = 50; h and colour are whatever the register
    // checker left in w3 / w4: only the registers matter here, the pixels are checked above.
    preserved("asm_fill_rect (3,4,50,...)", (AnyFn)asm_fill_rect, 3, 4, 50);
    preserved("asm_fill_rect (3,4,51,...) odd width", (AnyFn)asm_fill_rect, 3, 4, 51);
    return finish();
}
