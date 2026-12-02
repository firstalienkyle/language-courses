// x_a9_2_measuring.c: the C side of lesson a9_2. Written for you.
// Part 1: summing 1,000,000 longs four ways. Part 2: clear() of your C course against your
// asm_clear. Every number is the MEDIAN of 7 timings after one thrown-away first call.
// The times vary from run to run and computer to computer; the expected SHAPE is in the lesson.

#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#include "draw.h"   // your C course: clear(), pixels[]

#define N 1000000
#define REPEATS 7
#define FRAMES 1000

// The lesson's worked example and the warm-up (lessons/a9/a9_2_measuring.s).
long sum_pairs(const long *arr, long n);
long sum_four(const long *arr, long n);

// Your A0 and A3 files. "weak" makes them NULL when they are not linked (not written yet).
long sum_array(const long *arr, long n);
void asm_clear(uint32_t color);
#pragma weak sum_array
#pragma weak asm_clear

static long data[N];
static volatile long sink;   // every result goes here: nothing is "unused" (rule 3)

static long c_sum(const long *arr, long n) {
    long total = 0;
    for (long i = 0; i < n; i++) {
        total += arr[i];
    }
    return total;
}

static double now_ms(void) {
    struct timespec t;
    timespec_get(&t, TIME_UTC);
    return (double)t.tv_sec * 1000.0 + (double)t.tv_nsec / 1e6;
}

static int compare_double(const void *a, const void *b) {
    double x = *(const double *)a;
    double y = *(const double *)b;
    return (x > y) - (x < y);
}

typedef long (*SumFn)(const long *, long);

static void time_sum(const char *name, SumFn f, long expected) {
    if (f == NULL) {
        printf("  %-18s not written yet\n", name);
        return;
    }
    double first_t0 = now_ms();
    long result = f(data, N);   // the first call: thrown away
    double first = now_ms() - first_t0;
    double t[REPEATS];
    for (int i = 0; i < REPEATS; i++) {
        double t0 = now_ms();
        result = f(data, N);
        t[i] = now_ms() - t0;
        sink += result;
    }
    qsort(t, REPEATS, sizeof t[0], compare_double);
    printf("  %-18s median %7.3f ms   (first call, thrown away: %.3f ms)   sum %ld %s\n", name,
           t[REPEATS / 2], first, result, result == expected ? "(right)" : "(WRONG: expected a different sum)");
}

typedef void (*ClearFn)(uint32_t);

// ms per frame: FRAMES clears of the whole picture per timing, median over REPEATS timings.
static double time_clear(ClearFn f) {
    f(0x203040);   // thrown away
    double t[REPEATS];
    for (int i = 0; i < REPEATS; i++) {
        double t0 = now_ms();
        for (int k = 0; k < FRAMES; k++) {
            f(0x203040u + (uint32_t)k);
        }
        t[i] = (now_ms() - t0) / FRAMES;
        sink += (long)pixels[WIDTH * HEIGHT - 1];
    }
    qsort(t, REPEATS, sizeof t[0], compare_double);
    return t[REPEATS / 2];
}

int main(void) {
    long expected = 0;
    for (long i = 0; i < N; i++) {
        data[i] = i % 7 - 3;   // -3 ... 3: a small sum, easy to check
        expected += data[i];
    }

    printf("part 1: the sum of %d longs (expected sum %ld), median of %d, in ms\n", N, expected, REPEATS);
    time_sum("C loop (-O0, san.)", c_sum, expected);
    time_sum("sum_array (A0)", sum_array, expected);
    time_sum("sum_pairs", sum_pairs, expected);
    time_sum("sum_four (warm-up)", sum_four, expected);

    printf("\npart 2: clear() of all %d pixels, median ms per frame (of %d frames per timing)\n", WIDTH * HEIGHT, FRAMES);
    double ms_c = time_clear(clear);
    printf("  %-18s %8.4f ms   = %5.2f %% of a 60 fps frame (16.7 ms)\n", "C clear (-O0, san.)", ms_c, ms_c / 16.7 * 100.0);
    if (asm_clear != NULL) {
        double ms_a = time_clear(asm_clear);
        printf("  %-18s %8.4f ms   = %5.2f %% of a 60 fps frame   (%.1f x faster than the C line)\n", "asm_clear (A3)", ms_a,
               ms_a / 16.7 * 100.0, ms_c / ms_a);
    } else {
        printf("  %-18s not written yet (lessons/clear.s, A3)\n", "asm_clear (A3)");
    }
    printf("\n(sink, so nothing is optimised away: %ld)\n", sink);
    return 0;
}
