// test_neon.c (A8): your asm_shade_pixels against a plain C answer key.
//
// Every check shades `count` random pixels with a factor and compares ALL of them with the C
// answer. The destination is surrounded by GUARD cells (0xA5A5A5A5): one before the first
// pixel and two after the last. If your function writes outside dst[0 .. count-1] (the tail
// handled wrongly, a vector store that is 4 pixels too long), a guard changes and the check
// says so. AddressSanitizer can't see stores made by assembly, so the guards are your safety net.
//
// The pixels are random, including the TOP byte (shade_color must return it as 0).
// The destination starts one cell into its buffer, so it is not 16-byte aligned: NEON loads
// and stores don't need alignment.

#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "asm.h"
#include "asm_test.h"

#define MAXN 64000
#define GUARD 0xA5A5A5A5u

typedef void (*AnyFn)(void);
long call_checked(AnyFn fn, long a, long b, long c);
extern int callee_check_failed;

static uint32_t src[MAXN + 8];
static uint32_t dstbuf[MAXN + 8];   // dstbuf[0] guard, dst = dstbuf + 1, then guards after count
static uint32_t expect[MAXN + 8];

// The answer key: shade_color of your C course, written out. factor is 0..256.
static uint32_t ref_shade(uint32_t color, uint32_t factor) {
    uint32_t r = (((color >> 16) & 0xFF) * factor) >> 8;
    uint32_t g = (((color >> 8) & 0xFF) * factor) >> 8;
    uint32_t b = ((color & 0xFF) * factor) >> 8;
    return (r << 16) | (g << 8) | b;
}

static void ref_shade_pixels(uint32_t *dst, const uint32_t *s, int count, uint32_t factor) {
    for (int i = 0; i < count; i++) {
        dst[i] = ref_shade(s[i], factor);
    }
}

static uint32_t rng_state = 0xC0FFEE;
static uint32_t next_random(void) {   // xorshift32: the same "random" numbers on every run
    uint32_t x = rng_state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    rng_state = x;
    return x;
}

static void random_src(void) {
    for (int i = 0; i < MAXN + 8; i++) {
        src[i] = next_random();   // all 32 bits random: the top byte too
    }
}

static void arm_guards(int count) {
    for (int i = 0; i < count + 4; i++) {
        dstbuf[i] = GUARD;
    }
}

// Did anything outside dst[0..count-1] change? Returns the offending dstbuf index, or -1.
static int guard_broken(int count) {
    if (dstbuf[0] != GUARD) {
        return 0;
    }
    for (int i = count + 1; i < count + 4; i++) {
        if (dstbuf[i] != GUARD) {
            return i;
        }
    }
    return -1;
}

// One check: count pixels, one factor, the source in `s`.
static void case_run(const char *what, const uint32_t *s, int count, uint32_t factor) {
    char name[96];
    snprintf(name, sizeof name, "%scount %d, factor %u", what, count, factor);
    ref_shade_pixels(expect, s, count, factor);
    arm_guards(count);
    asm_shade_pixels(dstbuf + 1, s, count, factor);

    int bad = guard_broken(count);
    if (bad >= 0) {
        printf("  FAIL  %s  wrote OUTSIDE the %d pixels (cell %d, which is dst[%d])\n", name, count, bad, bad - 1);
        fails++;
        return;
    }
    for (int i = 0; i < count; i++) {
        if (dstbuf[i + 1] != expect[i]) {
            printf("  FAIL  %s  pixel %d (%s) expected 0x%08X, got 0x%08X\n", name, i,
                   i < (count & ~3) ? "in the vector loop" : "in the tail",
                   expect[i], dstbuf[i + 1]);
            fails++;
            return;
        }
    }
    printf("  ok    %s\n", name);
}

static void in_place_case(const char *what, int count, uint32_t factor) {
    char name[96];
    snprintf(name, sizeof name, "%scount %d, factor %u", what, count, factor);
    ref_shade_pixels(expect, src, count, factor);
    memcpy(dstbuf + 1, src, (size_t)count * sizeof(uint32_t));
    asm_shade_pixels(dstbuf + 1, dstbuf + 1, count, factor);
    buffers_equal(name, expect, dstbuf + 1, (size_t)count);
}

// Through call_checked (tests/callee_check.s): after the call x19-x28, the low halves of
// d8-d15 and sp must be unchanged. call_checked(fn, a, b, c) calls fn(a, b, c) and leaves
// the 4th argument register x3 as it is, i.e. x3 = c: so c is BOTH the count and the factor
// (count = factor = 256 is a pure vector run; 7 and 101 end in a tail that calls
// asm_shade_color).
static void callee_case(int n) {
    char name[96];
    snprintf(name, sizeof name, "callee-saved registers kept (count = factor = %d)", n);
    ref_shade_pixels(expect, src, n, (uint32_t)n);
    arm_guards(n);
    callee_check_failed = 0;
    call_checked((AnyFn)asm_shade_pixels, (long)(dstbuf + 1), (long)src, n);
    if (callee_check_failed & 1) {
        printf("  FAIL  %s  one of x19-x28 changed: save it (stp) and restore it (ldp)\n", name);
        fails++;
    } else if (callee_check_failed & 2) {
        printf("  FAIL  %s  the low half of v8-v15 changed: use v0-v7, or save d8-d15\n", name);
        fails++;
    } else if (callee_check_failed & 4) {
        printf("  FAIL  %s  sp is not where it was: the frame is not balanced\n", name);
        fails++;
    } else {
        int bad = guard_broken(n);
        if (bad >= 0) {
            printf("  FAIL  %s  wrote OUTSIDE the %d pixels\n", name, n);
            fails++;
        } else {
            buffers_equal(name, expect, dstbuf + 1, (size_t)n);
        }
    }
}

// A stuck loop (the tail without a saved x30 returns to itself) would hang `make test`.
static void on_alarm(int sig) {
    (void)sig;
    printf("  FAIL  no answer after 10 seconds: an endless loop? (a bl that destroyed x30 or a counter that never reaches 0)\n");
    fflush(stdout);
    _exit(1);
}

int main(void) {
    signal(SIGALRM, on_alarm);
    alarm(10);

    random_src();

    static const int counts[] = {0, 1, 3, 4, 5, 7, 8, 64000};
    static const uint32_t factors[] = {0, 128, 256};

    printf("asm_shade_pixels: counts 0,1,3,4,5,7,8,64000 x factors 0,128,256\n");
    for (size_t c = 0; c < sizeof counts / sizeof counts[0]; c++) {
        for (size_t f = 0; f < sizeof factors / sizeof factors[0]; f++) {
            case_run("", src, counts[c], factors[f]);
        }
    }

    printf("other factors\n");
    case_run("", src, 64, 1);
    case_run("", src, 64, 255);
    case_run("", src, 67, 77);

    printf("the top byte\n");
    static uint32_t top[8] = {0xFF123456, 0xFF123456, 0x80FFFFFF, 0x01000000, 0xFFFFFFFF, 0, 0, 0};
    case_run("input top byte, ", top, 4, 256);
    case_run("input top byte, tail only, ", top, 3, 256);
    case_run("input top byte, ", top, 8, 100);

    printf("in place (dst == src)\n");
    in_place_case("in place, ", 64000, 200);
    in_place_case("in place, ", 7, 200);

    printf("calling rules\n");
    callee_case(256);
    callee_case(7);
    callee_case(101);

    return finish();
}
