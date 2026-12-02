// test_textured.c (A9): your asm_draw_textured_column against draw_textured_column of your C
// course (M9), and against a few texels worked out by hand.
//
// Textures built here: an 8 x 8 gradient (texel (row, col) = rgb(row * 32, col * 32, 0x40)) and
// a 64 x 64 one (rgb(row * 4, col * 4, 0x40)).
// Each check fills two buffers with 0x5A bytes, draws one column into one with the C function and
// into the other with yours, and compares EVERY pixel. Each buffer has one extra row of guard
// pixels above and below the 320 x 200 picture, so a store just outside the picture is caught
// too. The message names the first wrong index and its (x, y); y counts from the first GUARD
// row, so the picture's row 0 is y = 1 in the message.
//
// The big matrix (x, line_height, tex_x, factor, both textures: 972 combinations) prints only
// its failures and one summary line. Your function is called through call_dirty
// (tests/callee_check.s): the upper 32 bits of x, line_height, tex_x and factor hold garbage,
// like a real caller is allowed to leave them.

#include <limits.h>
#include <stdio.h>
#include <string.h>

#include "asm.h"
#include "asm_test.h"
#include "draw.h"
#include "image.h"

#define COLS 320
#define ROWS 200
#define TOTAL (COLS * (ROWS + 2))   // picture + a guard row above and below
#define JUNK 0x5A5A5A5Au

typedef void (*AnyFn)(void);
void call_dirty(AnyFn fn, unsigned mask, long a, long b, long c, long d, long e, long f);

static uint32_t want[TOTAL];
static uint32_t got[TOTAL];

static uint32_t px8[8 * 8];
static uint32_t px64[64 * 64];
static Texture tex8 = {.width = 8, .height = 8, .pixels = px8};
static Texture tex64 = {.width = 64, .height = 64, .pixels = px64};

static uint32_t texel8(int row, int col) {
    return ((uint32_t)(row * 32) << 16) | ((uint32_t)(col * 32) << 8) | 0x40u;
}

static void make_textures(void) {
    for (int r = 0; r < 8; r++) {
        for (int c = 0; c < 8; c++) {
            px8[r * 8 + c] = texel8(r, c);
        }
    }
    for (int r = 0; r < 64; r++) {
        for (int c = 0; c < 64; c++) {
            px64[r * 64 + c] = ((uint32_t)(r * 4) << 16) | ((uint32_t)(c * 4) << 8) | 0x40u;
        }
    }
}

// mask 0b110110: x, line_height, tex_x and factor get a dirty upper half; buf and tex stay clean.
static void run_both(int x, int h, const Texture *tex, int tex_x, uint32_t factor) {
    memset(want, 0x5A, sizeof want);
    memset(got, 0x5A, sizeof got);
    draw_textured_column(want + COLS, x, h, tex, tex_x, factor);
    call_dirty((AnyFn)asm_draw_textured_column, 0x36, (long)(got + COLS), x, h, (long)tex, tex_x, (long)factor);
}

static void run_case(const char *name, int x, int h, const Texture *tex, int tex_x, uint32_t factor) {
    run_both(x, h, tex, tex_x, factor);
    buffers_equal(name, want, got, TOTAL);
}

static uint32_t pixel(int x, int y) {
    return got[COLS + y * COLS + x];   // the picture's pixel (x, y)
}

int main(void) {
    make_textures();

    // ---- the matrix, quietly
    const int xs[] = {0, 160, 319};
    const int hs[] = {1, 2, 50, 199, 200, 201, 400, 401, 1600};
    const int tex_xs[] = {-3, 0, 5, 7, 8, 100};
    const uint32_t factors[] = {256, 128, 32};
    const Texture *texs[] = {&tex8, &tex64};
    int total = 0;
    int bad = 0;
    for (size_t t = 0; t < 2; t++) {
        for (size_t i = 0; i < sizeof xs / sizeof xs[0]; i++) {
            for (size_t j = 0; j < sizeof hs / sizeof hs[0]; j++) {
                for (size_t k = 0; k < sizeof tex_xs / sizeof tex_xs[0]; k++) {
                    for (size_t m = 0; m < sizeof factors / sizeof factors[0]; m++) {
                        run_both(xs[i], hs[j], texs[t], tex_xs[k], factors[m]);
                        total++;
                        if (memcmp(want, got, sizeof want) != 0) {
                            bad++;
                            if (bad <= 3) {
                                size_t d = 0;
                                while (want[d] == got[d]) {
                                    d++;
                                }
                                printf("  FAIL  matrix %dx%d texture, x=%d h=%d tex_x=%d factor=%u: first difference at index %zu "
                                       "(x %zu, y %zu): expected 0x%08X, got 0x%08X\n",
                                       texs[t]->width, texs[t]->height, xs[i], hs[j], tex_xs[k], (unsigned)factors[m], d,
                                       d % COLS, d / COLS, want[d], got[d]);
                            }
                        }
                    }
                }
            }
        }
    }
    if (bad > 0) {
        printf("  FAIL  matrix: %d of %d combinations differ from the C function (first three shown)\n", bad, total);
        fails++;
    } else {
        printf("  ok    matrix: all %d combinations identical to the C function\n", total);
    }

    printf("asm_draw_textured_column: named cases\n");
    run_case("8x8, h=50, x=160", 160, 50, &tex8, 3, 256);
    // h = 50: top = 75, row y samples texture row (y - 75) * 8 / 50. y = 100 -> row 4.
    check_u32("h=50: picture row 100 is texel (4, 3)", texel8(4, 3), pixel(160, 100));
    check_u32("h=50: first row is 75", texel8(0, 3), pixel(160, 75));
    check_u32("h=50: row 74 untouched", JUNK, pixel(160, 74));

    run_case("h=401 top", 160, 401, &tex8, 3, 256);
    // h = 401: top = (200 - 401) / 2 = -100 (C rounds toward zero; an asr would give -101).
    // Picture row 0 is slice row 100: 100 * 8 / 401 = 1. Row 199 is slice row 299: 299 * 8 / 401 = 5.
    check_u32("h=401 top: row 0 samples texel row 1", texel8(1, 3), pixel(160, 0));
    check_u32("h=401 top: row 199 samples texel row 5", texel8(5, 3), pixel(160, 199));

    run_case("tex_x clamped (-3)", 160, 50, &tex8, -3, 256);
    check_u32("tex_x=-3 is column 0", texel8(4, 0), pixel(160, 100));
    run_case("tex_x clamped (100)", 160, 50, &tex8, 100, 256);
    check_u32("tex_x=100 is the last column", texel8(4, 7), pixel(160, 100));
    run_case("tex_x=8 is the last column too", 160, 50, &tex8, 8, 256);
    check_u32("tex_x=8 is column 7", texel8(4, 7), pixel(160, 100));

    run_case("h=1600", 160, 1600, &tex8, 5, 256);
    // top = (200 - 1600) / 2 = -700; picture row 0 is slice row 700: 700 * 8 / 1600 = 3.
    check_u32("h=1600: row 0 samples texel row 3", texel8(3, 5), pixel(160, 0));

    run_case("factor 128", 160, 50, &tex8, 0, 128);
    check_u32("factor 128 halves every channel", 0x400020u, pixel(160, 100));   // texel (4,0) = 0x800040
    run_case("x=319, last column", 319, 100, &tex64, 10, 256);
    check("x=319 draws", pixel(319, 100) != JUNK);
    run_case("h=1", 160, 1, &tex8, 2, 256);
    check("h=1 draws row 99", pixel(160, 99) != JUNK);
    check_u32("h=1 leaves row 100", JUNK, pixel(160, 100));

    printf("asm_draw_textured_column: draws nothing\n");
    const int bad_xs[] = {-1, 320, INT_MIN, INT_MAX};
    for (size_t i = 0; i < sizeof bad_xs / sizeof bad_xs[0]; i++) {
        char name[64];
        snprintf(name, sizeof name, "x=%d nothing", bad_xs[i]);
        run_case(name, bad_xs[i], 100, &tex8, 3, 256);
    }
    const int bad_hs[] = {0, -4, INT_MIN};
    for (size_t i = 0; i < sizeof bad_hs / sizeof bad_hs[0]; i++) {
        char name[64];
        snprintf(name, sizeof name, "h=%d nothing", bad_hs[i]);
        run_case(name, 10, bad_hs[i], &tex8, 3, 256);
    }
    return finish();
}
