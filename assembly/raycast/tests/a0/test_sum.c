// test_sum.c (A0): checks your sum_array in lessons/sum.s against a C version.
//
// Run it:   make test-a0      (or make test, which runs every step you've reached)

#include <limits.h>

#include "asm_test.h"

// Defined in YOUR lessons/sum.s. The linker connects this declaration to your _sum_array.
long sum_array(const long *arr, long n);

// The answer key, in C. It adds as unsigned long so that overflow wraps around exactly like
// the hardware's add instruction does (signed overflow is undefined behaviour in C).
static long sum_c(const long *a, long n) {
    unsigned long total = 0;
    for (long i = 0; i < n; i++) {
        total += (unsigned long)a[i];
    }
    return (long)total;
}

// Checks one array against the C answer key AND the value written in the test.
static void same(const char *name, const long *a, long n, long literal) {
    long got = sum_array(a, n);
    if (sum_c(a, n) != literal) {
        printf("  (test bug: C says %ld for %s)\n", sum_c(a, n), name);
    }
    check_long(name, literal, got);
}

int main(void) {
    long a[] = {1, 2, 3, 4, 5};
    long mixed[] = {-10, 20, -30};
    long one[] = {42};
    long big[] = {4294967296L, 4294967296L};   // 2^32 each: too big for a w register
    long wrap[] = {LONG_MAX, 1};
    static long thousand[1000];
    for (long i = 0; i < 1000; i++) {
        thousand[i] = i + 1;
    }

    printf("test_sum: sum_array from lessons/sum.s\n");
    same("1..5", a, 5, 15);
    same("mixed signs", mixed, 3, -20);
    same("one element", one, 1, 42);
    same("empty (n=0)", a, 0, 0);
    same("NULL, n=0 (must not load)", NULL, 0, 0);
    same("needs x registers", big, 2, 8589934592L);
    same("wraps like C", wrap, 2, LONG_MIN);
    same("1..1000", thousand, 1000, 500500);
    return finish();
}
