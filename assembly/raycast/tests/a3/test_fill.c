// test_fill.c (A3): your asm_clear and asm_fill_rect against a simple C answer key.
//
// Each check fills the whole picture with 0x5A5A5A first, so a pixel you forget stays
// 0x5A5A5A and the message names its (x, y). AddressSanitizer can't see stores made by
// assembly, so these checks are your only guard: they compare all 64000 pixels every time.
//
// Your functions are called through call_dirty (tests/callee_check.s), which puts garbage in
// the UPPER 32 bits of every int argument, like a real caller is allowed to.

#include <string.h>

#include "asm.h"
#include "asm_test.h"
#include "draw.h"

#define N (WIDTH * HEIGHT)
#define JUNK 0x5A5A5Au

typedef void (*AnyFn)(void);
void call_dirty(AnyFn fn, unsigned mask, long a, long b, long c, long d, long e, long f);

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
    // mask 0x1F: x, y, w, h and color all get a dirty upper half
    call_dirty((AnyFn)asm_fill_rect, 0x1F, x, y, w, h, color, 0);
    buffers_equal(name, expect, pixels, N);
}

int main(void) {
    printf("asm_clear\n");
    clear_case("clear 0", 0);
    clear_case("clear 0xFF8800", 0xFF8800);
    clear_case("clear 0xFFFFFFFF", 0xFFFFFFFF);
    fill_all(pixels, JUNK);
    asm_clear(0x123456);
    check_u32("clear first pixel", 0x123456, pixels[0]);
    check_u32("clear last pixel", 0x123456, pixels[N - 1]);

    printf("asm_fill_rect\n");
    fill_case("inside (10,20,30,40)", 10, 20, 30, 40, 0xFF0000);
    fill_case("one pixel (5,7,1,1)", 5, 7, 1, 1, 0x00FF00);
    fill_case("full screen", 0, 0, WIDTH, HEIGHT, 0x0000FF);
    fill_case("last row", 0, HEIGHT - 1, WIDTH, 1, 0x111111);
    fill_case("last column", WIDTH - 1, 0, 1, HEIGHT, 0x222222);
    fill_case("off top-left (-10,-10,30,30)", -10, -10, 30, 30, 0x333333);
    fill_case("off bottom-right (310,190,30,30)", 310, 190, 30, 30, 0x444444);
    fill_case("wider than the screen (-5,50,330,10)", -5, 50, 330, 10, 0x555555);
    fill_case("entirely above (100,-50,10,40)", 100, -50, 10, 40, 0x666666);
    fill_case("just right of the screen (320,0,5,5)", 320, 0, 5, 5, 0x777777);
    fill_case("just below the screen (0,200,5,5)", 0, 200, 5, 5, 0x888888);
    fill_case("w=0", 5, 5, 0, 5, 0x999999);
    fill_case("h=0", 5, 5, 5, 0, 0x999999);
    fill_case("negative w", 5, 5, -5, 5, 0xAAAAAA);
    fill_case("negative h", 5, 5, 5, -5, 0xBBBBBB);
    return finish();
}
