// test_util.h: small helpers shared by the test programs in tests/mN/ (not part of the game).
//
// Each check prints "ok" or "FAIL" and its name. A test program ends with
//     return finish();
// so its exit code is the number of failed checks (0 = everything passed).

#ifndef TEST_UTIL_H
#define TEST_UTIL_H

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

static int failures = 0;

// Prints a heading for a group of checks.
static inline void section(const char *name) {
    printf("%s\n", name);
}

static inline void check(const char *name, bool condition) {
    printf("  %s  %s\n", condition ? "ok  " : "FAIL", name);
    if (!condition) failures++;
}

// true if a and b differ by at most eps (floats are never compared with ==).
static inline bool near(double a, double b, double eps) {
    return fabs(a - b) <= eps;
}

static inline int finish(void) {
    printf(failures ? "\n%d check(s) failed\n" : "\nall checks passed\n", failures);
    return failures;
}

#ifdef WIDTH   // only when draw.h was included before this file
// The colour at (x, y) of a WIDTH x HEIGHT buffer. Only used with valid coordinates.
static inline uint32_t at(const uint32_t *buf, int x, int y) {
    return buf[y * WIDTH + x];
}

// How many pixels of a WIDTH x HEIGHT buffer have exactly this colour.
static inline int count_color(const uint32_t *buf, uint32_t color) {
    int n = 0;
    for (int i = 0; i < WIDTH * HEIGHT; i++) {
        if (buf[i] == color) n++;
    }
    return n;
}

// How many pixels of column x have exactly this colour.
static inline int count_in_column(const uint32_t *buf, int x, uint32_t color) {
    int n = 0;
    for (int y = 0; y < HEIGHT; y++) {
        if (buf[y * WIDTH + x] == color) n++;
    }
    return n;
}

static inline void fill_buffer(uint32_t *buf, uint32_t color) {
    for (int i = 0; i < WIDTH * HEIGHT; i++) buf[i] = color;
}
#endif

#endif
