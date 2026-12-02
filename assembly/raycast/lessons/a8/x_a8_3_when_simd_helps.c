// x_a8_3_when_simd_helps.c: the C side of lesson a8_3. Written for you.
// Times three shaders on 64000 pixels (the best of 20 runs), then two tiny calls.

#include <stdint.h>
#include <stdio.h>
#include <time.h>

#define PIXELS 64000
#define RUNS 20
#define FACTOR 160

// The scalar shader of the lesson (a8_3_when_simd_helps.s).
void scalar_shade_pixels(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);

// YOUR asm_shade_pixels (lessons/shade_neon.s). "weak" makes it NULL when it is not linked.
void asm_shade_pixels(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);
#pragma weak asm_shade_pixels

static uint32_t src[PIXELS];
static uint32_t out_c[PIXELS];
static uint32_t out_scalar[PIXELS];
static uint32_t out_neon[PIXELS];

// The C course's shade_color, written out here so the driver stands alone.
static uint32_t shade_c(uint32_t color, uint32_t factor) {
    uint32_t r = (((color >> 16) & 0xFF) * factor) >> 8;
    uint32_t g = (((color >> 8) & 0xFF) * factor) >> 8;
    uint32_t b = ((color & 0xFF) * factor) >> 8;
    return (r << 16) | (g << 8) | b;
}

static void shade_pixels_c(uint32_t *dst, const uint32_t *s, int count, uint32_t factor) {
    for (int i = 0; i < count; i++) {
        dst[i] = shade_c(s[i], factor);
    }
}

typedef void (*Shader)(uint32_t *, const uint32_t *, int, uint32_t);

static double now_ms(void) {
    struct timespec t;
    timespec_get(&t, TIME_UTC);
    return (double)t.tv_sec * 1000.0 + (double)t.tv_nsec / 1e6;
}

static double best_ms(Shader f, uint32_t *dst) {
    f(dst, src, PIXELS, FACTOR);   // a first call to warm up the cache; not timed
    double best = 1e9;
    for (int run = 0; run < RUNS; run++) {
        double t0 = now_ms();
        f(dst, src, PIXELS, FACTOR);
        double t1 = now_ms();
        if (t1 - t0 < best) {
            best = t1 - t0;
        }
    }
    return best;
}

// How many nanoseconds one call with `count` pixels takes, on average over a million calls.
static double ns_per_call(Shader f, int count) {
    const int calls = 1000000;
    double t0 = now_ms();
    for (int i = 0; i < calls; i++) {
        f(out_scalar, src, count, FACTOR);
    }
    double t1 = now_ms();
    return (t1 - t0) * 1e6 / calls;
}

static int same(const uint32_t *a, const uint32_t *b) {
    for (int i = 0; i < PIXELS; i++) {
        if (a[i] != b[i]) {
            return 0;
        }
    }
    return 1;
}

int main(void) {
    uint32_t x = 0xC0FFEE;
    for (int i = 0; i < PIXELS; i++) {   // xorshift32: the same "random" pixels every run
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        src[i] = x & 0x00FFFFFF;
    }

    printf("shading %d pixels with factor %d, best of %d runs\n", PIXELS, FACTOR, RUNS);
    double ms_c = best_ms(shade_pixels_c, out_c);
    printf("  C (sanitizers, -O0)  %8.4f ms\n", ms_c);

    double ms_scalar = best_ms(scalar_shade_pixels, out_scalar);
    printf("  scalar assembly      %8.4f ms   %s\n", ms_scalar, same(out_c, out_scalar) ? "(same pixels as C)" : "(DIFFERS from C!)");

    int have_neon = asm_shade_pixels != NULL;
    if (!have_neon) {
        printf("  NEON                 not written yet (copy lessons/a8/provided/shade_neon.s to lessons/ first)\n");
    } else {
        double ms_neon = best_ms(asm_shade_pixels, out_neon);
        if (same(out_c, out_neon)) {
            printf("  NEON (yours)         %8.4f ms   (same pixels as C) = %.1f x faster than scalar\n", ms_neon, ms_scalar / ms_neon);
        } else {
            printf("  NEON (yours)         %8.4f ms   result DIFFERS from C (still the stub?): the time means nothing yet\n", ms_neon);
        }
    }

    uint32_t sum = 0;
    for (int i = 0; i < PIXELS; i++) {
        sum += out_c[i];
    }
    printf("  (checksum of the shaded pixels: %u)\n\n", sum);

    printf("tiny calls, average over 1 million calls (nanoseconds per call):\n");
    printf("  %-14s %10s %10s\n", "", "1 pixel", "3 pixels");
    printf("  %-14s %10.1f %10.1f\n", "scalar", ns_per_call(scalar_shade_pixels, 1), ns_per_call(scalar_shade_pixels, 3));
    if (have_neon) {
        printf("  %-14s %10.1f %10.1f\n", "NEON (yours)", ns_per_call(asm_shade_pixels, 1), ns_per_call(asm_shade_pixels, 3));
    }
    return 0;
}
