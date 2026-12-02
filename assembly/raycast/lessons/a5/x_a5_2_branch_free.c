// x_a5_2_branch_free.c: the C side of lesson a5_2. Written for you.
// Part 1 checks the clamps on a few numbers, part 2 times them on 10 million numbers.

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

void clamp_array_branchy(int *a, long n, int lo, int hi);
void clamp_array_csel(int *a, long n, int lo, int hi);
int clamp_reversed(int v);
int clamp_row(int y);
int abs_csel(int v);

#define N 10000000L
#define LO 0
#define HI 199

static int original[N];
static int work[N];

static double now_ms(void) {
    struct timespec ts;
    timespec_get(&ts, TIME_UTC);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
}

// Best of 5 runs (after one warm-up run) of fn clamping a fresh copy of original.
// The copy is outside the timed part: clamping in place would make the second run's data easy.
static double best_ms(void (*fn)(int *, long, int, int)) {
    double best = 1e30;
    for (int run = 0; run < 6; run++) {
        memcpy(work, original, sizeof work);
        double t0 = now_ms();
        fn(work, N, LO, HI);
        double t1 = now_ms();
        if (run > 0 && t1 - t0 < best) {   // run 0 is the warm-up: not counted
            best = t1 - t0;
        }
    }
    return best;
}

static uint64_t checksum(void (*fn)(int *, long, int, int)) {
    memcpy(work, original, sizeof work);
    fn(work, N, LO, HI);
    uint64_t sum = 0;
    for (long i = 0; i < N; i++) {
        sum = sum * 31 + (uint64_t)work[i];
    }
    return sum;
}

static int compare_ints(const void *a, const void *b) {
    int x = *(const int *)a;
    int y = *(const int *)b;
    return (x > y) - (x < y);
}

static void report(const char *what) {
    double branchy = best_ms(clamp_array_branchy);
    double csel = best_ms(clamp_array_csel);
    printf("%-8s branchy: %7.1f ms (%.2f ns each)    csel: %7.1f ms (%.2f ns each)\n", what, branchy,
           branchy * 1e6 / N, csel, csel * 1e6 / N);
}

int main(void) {
    printf("clamp_reversed (the mistake; a clamp to 0..199 would give 0, 199, 120):\n");
    printf("    (-7) = %d   (250) = %d   (120) = %d\n\n", clamp_reversed(-7), clamp_reversed(250),
           clamp_reversed(120));

    printf("warm-up 1  clamp_row\n");
    printf("    clamp_row(-7)  = %d      expected 0\n", clamp_row(-7));
    printf("    clamp_row(250) = %d      expected 199\n", clamp_row(250));
    printf("    clamp_row(120) = %d      expected 120\n", clamp_row(120));
    printf("    clamp_row(0)   = %d      expected 0\n", clamp_row(0));
    printf("    clamp_row(199) = %d      expected 199\n\n", clamp_row(199));

    printf("warm-up 2  abs_csel\n");
    printf("    abs_csel(-9)           = %d      expected 9\n", abs_csel(-9));
    printf("    abs_csel(9)            = %d      expected 9\n", abs_csel(9));
    printf("    abs_csel(0)            = %d      expected 0\n", abs_csel(0));
    printf("    abs_csel(-2147483647)  = %d      expected 2147483647\n\n", abs_csel(-2147483647));

    // pseudo-random values from -100 to 299: half of them need a clamp, and no pattern
    uint32_t state = 12345;
    for (long i = 0; i < N; i++) {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        original[i] = (int)(state % 400) - 100;
    }

    printf("both give the same numbers: %s\n\n",
           checksum(clamp_array_branchy) == checksum(clamp_array_csel) ? "yes" : "NO: one of them is wrong");

    printf("clamping 10 million numbers to 0..199 (best of 5; your numbers will differ):\n");
    report("random");
    qsort(original, N, sizeof original[0], compare_ints);
    report("sorted");
    return 0;
}
