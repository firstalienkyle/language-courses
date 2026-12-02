// asm_test.h: tiny helpers shared by every test program in tests/aN/.
//
// Each check prints one line:   "  ok    <name>"   or   "  FAIL  <name> expected ... got ...".
// finish() prints the summary and returns the number of failures, which main() returns as
// the program's exit code (0 = everything passed), so `make` notices a failing test.
// Everything is `static inline`: each test program gets its own copy, nothing needs linking,
// and unused helpers cause no warning.

#ifndef ASM_TEST_H
#define ASM_TEST_H

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static int fails = 0;

// A yes/no check.
static inline void check(const char *name, bool ok) {
    if (ok) {
        printf("  ok    %s\n", name);
    } else {
        printf("  FAIL  %s\n", name);
        fails++;
    }
}

// A 64-bit signed number, printed in decimal.
static inline void check_long(const char *name, long expected, long got) {
    if (expected == got) {
        printf("  ok    %s\n", name);
    } else {
        printf("  FAIL  %s  expected %ld, got %ld\n", name, expected, got);
        fails++;
    }
}

// A 32-bit unsigned number (colours, bit patterns), printed in hex.
static inline void check_u32(const char *name, uint32_t expected, uint32_t got) {
    if (expected == got) {
        printf("  ok    %s\n", name);
    } else {
        printf("  FAIL  %s  expected 0x%08X, got 0x%08X\n", name, expected, got);
        fails++;
    }
}

// Two floats that may differ by at most eps.
static inline void check_float(const char *name, float expected, float got, float eps) {
    if (fabsf(expected - got) <= eps) {
        printf("  ok    %s\n", name);
    } else {
        printf("  FAIL  %s  expected %.6f, got %.6f\n", name, expected, got);
        fails++;
    }
}

// Two strings (both NUL-terminated).
static inline void check_str(const char *name, const char *expected, const char *got) {
    if (strcmp(expected, got) == 0) {
        printf("  ok    %s\n", name);
    } else {
        printf("  FAIL  %s  expected \"%s\", got \"%s\"\n", name, expected, got);
        fails++;
    }
}

// Two pixel buffers of n uint32_t. On a difference, names the first index that differs and,
// for a 320-wide picture, its (x, y).
static inline bool buffers_equal(const char *name, const uint32_t *expected, const uint32_t *got, size_t n) {
    for (size_t i = 0; i < n; i++) {
        if (expected[i] != got[i]) {
            printf("  FAIL  %s  first difference at index %zu (x %zu, y %zu): expected 0x%08X, got 0x%08X\n",
                   name, i, i % 320, i / 320, expected[i], got[i]);
            fails++;
            return false;
        }
    }
    printf("  ok    %s\n", name);
    return true;
}

// Prints the summary; returns the exit code (number of failures, at most 255).
static inline int finish(void) {
    if (fails == 0) {
        printf("all checks passed\n");
    } else {
        printf("%d check(s) failed\n", fails);
    }
    return fails > 255 ? 255 : fails;
}

#endif
