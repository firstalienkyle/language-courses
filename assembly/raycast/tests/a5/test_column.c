// test_column.c (A5): your asm_draw_wall_column against a simple C answer key.
//
// Each check fills a buffer with 0x5A5A5A first, draws one column into it with the answer key
// (the plain C way) and into a second buffer with your function, then compares EVERY pixel.
// Each buffer has one extra row of guard pixels above and below the 320 x 200 picture, so a
// store that lands just outside the picture (a wrong top, a negative x) is caught too.
// The message names the first wrong index and its (x, y); y counts from the first GUARD row,
// so the picture's row 0 is y = 1 in the message.
//
// Your function is called through call_dirty (tests/callee_check.s): the upper 32 bits of
// x, line_height and color hold garbage, like a real caller is allowed to leave them.

#include <limits.h>
#include <stdio.h>

#include "asm.h"
#include "asm_test.h"

#define COLS 320
#define ROWS 200
#define TOTAL (COLS * (ROWS + 2))   // picture + a guard row above and below
#define JUNK 0x5A5A5Au
#define COLOR 0xC0FFEEu

typedef void (*AnyFn)(void);
void call_dirty(AnyFn fn, unsigned mask, long a, long b, long c, long d, long e, long f);

static uint32_t want[TOTAL];
static uint32_t got[TOTAL];

static void fill_all(uint32_t *buf, uint32_t v) {
    for (int i = 0; i < TOTAL; i++) {
        buf[i] = v;
    }
}

// The answer key. picture points at the first picture pixel (one row after the guard row).
static void ref_column(uint32_t *picture, int x, int h, uint32_t color) {
    if (x < 0 || x >= COLS || h <= 0) {
        return;
    }
    long top = ((long)ROWS - h) / 2;        // C division: rounds toward zero
    long bottom = top + h - 1;
    if (top < 0) {
        top = 0;
    }
    if (bottom > ROWS - 1) {
        bottom = ROWS - 1;
    }
    for (long y = top; y <= bottom; y++) {
        picture[y * COLS + x] = color;
    }
}

// One whole-buffer comparison. Returns the compared "got" picture row start for extra checks.
static void run_case(const char *name, int x, int h) {
    fill_all(want, JUNK);
    fill_all(got, JUNK);
    ref_column(want + COLS, x, h, COLOR);
    // mask 0b1110: x, line_height and color get a dirty upper half; buf (argument 0) stays clean.
    call_dirty((AnyFn)asm_draw_wall_column, 0xE, (long)(got + COLS), x, h, COLOR, 0, 0);
    buffers_equal(name, want, got, TOTAL);
}

static void matrix_case(int x, int h) {
    char name[64];
    snprintf(name, sizeof name, "x=%d h=%d", x, h);
    run_case(name, x, h);
}

static uint32_t pixel(int x, int y) {
    return got[COLS + y * COLS + x];     // the picture's pixel (x, y)
}

int main(void) {
    printf("asm_draw_wall_column: x on the screen, every kind of height\n");
    const int xs[] = {0, 1, 160, 318, 319};
    const int hs[] = {1, 2, 100, 101, 199, 200, 201, 400, 1600};
    for (size_t i = 0; i < sizeof xs / sizeof xs[0]; i++) {
        for (size_t j = 0; j < sizeof hs / sizeof hs[0]; j++) {
            matrix_case(xs[i], hs[j]);
        }
    }

    printf("asm_draw_wall_column: named cases\n");
    run_case("h=1 row 99", 160, 1);
    check_u32("h=1 draws row 99", COLOR, pixel(160, 99));
    check_u32("h=1 leaves row 100", JUNK, pixel(160, 100));
    run_case("h=101 rows 49..149", 160, 101);
    check_u32("h=101 first row is 49", COLOR, pixel(160, 49));
    check_u32("h=101 last row is 149", COLOR, pixel(160, 149));
    run_case("h=1600 fills the whole column", 160, 1600);
    check_u32("h=1600 row 0", COLOR, pixel(160, 0));
    check_u32("h=1600 row 199", COLOR, pixel(160, 199));
    run_case("x=319 (the last column)", 319, 100);
    check_u32("x=319 draws", COLOR, pixel(319, 100));

    printf("asm_draw_wall_column: draws nothing\n");
    const int bad_xs[] = {-1, 320, INT_MIN, INT_MAX};
    for (size_t i = 0; i < sizeof bad_xs / sizeof bad_xs[0]; i++) {
        char name[64];
        snprintf(name, sizeof name, "x=%d nothing", bad_xs[i]);
        run_case(name, bad_xs[i], 100);
    }
    const int bad_hs[] = {0, -5, INT_MIN};
    for (size_t i = 0; i < sizeof bad_hs / sizeof bad_hs[0]; i++) {
        char name[64];
        snprintf(name, sizeof name, "h=%d nothing", bad_hs[i]);
        run_case(name, 10, bad_hs[i]);
    }
    return finish();
}
