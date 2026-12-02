// bench_render.c (A9): how long does one frame take? C render_frame against your asm_render_frame.
// Run by  make bench  (twice: the C course compiled at -O0 and at -O2, both WITHOUT the sanitizers).
// It is a program with its own main, not a test: it prints numbers, nothing passes or fails.
//
// What it does (lesson a9_2 explains the rules):
//   - loads lessons/level1.txt and the textures "brick" and "stone" from YOUR C course folder
//     (make bench starts it there),
//   - builds 300 poses: 150 steps walking in a straight line (along the longest free direction
//     from the start) and 150 steps turning on the spot through a full circle,
//   - for each of the two renderers: one pass over the 300 poses thrown away, then 5 timed passes;
//     the number printed is the MEDIAN pass, in milliseconds per frame,
//   - adds a pixel of every frame to a global sink, so an optimising compiler cannot delete the work.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "asm.h"
#include "draw.h"
#include "image.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "renderer.h"
#include "vec2.h"

#define POSES 300
#define PASSES 5
#define TWO_PI 6.2831853f

#ifdef __OPTIMIZE__
#define BUILD_NAME "-O2"
#else
#define BUILD_NAME "-O0"
#endif

typedef void (*FrameFn)(uint32_t *, const Map *, const Player *);

static Map map;
static TextureSet textures;
static Player poses[POSES];
static uint32_t frame_buf[WIDTH * HEIGHT];
static volatile uint32_t sink;

static void c_frame(uint32_t *buf, const Map *m, const Player *p) {
    render_frame(buf, m, p);   // through the C table: renderer = &renderer_c
}

static void make_poses(void) {
    Vec2 start = map.start;
    float best_distance = 0.0f;
    float best_angle = 0.0f;
    for (int i = 0; i < 64; i++) {
        float a = TWO_PI * (float)i / 64.0f;
        RayHit hit;
        if (cast_ray(&map, start, vec2_from_angle(a), &hit) && hit.distance > best_distance) {
            best_distance = hit.distance;
            best_angle = a;
        }
    }
    float walk = best_distance - 0.4f;
    if (walk < 0.0f) {
        walk = 0.0f;
    }
    Vec2 dir = vec2_from_angle(best_angle);
    for (int i = 0; i < 150; i++) {   // the walk
        float f = walk * (float)i / 149.0f;
        poses[i].pos.x = start.x + dir.x * f;
        poses[i].pos.y = start.y + dir.y * f;
        poses[i].angle = best_angle;
    }
    for (int i = 0; i < 150; i++) {   // the turn
        poses[150 + i].pos = start;
        poses[150 + i].angle = best_angle + TWO_PI * (float)i / 150.0f;
    }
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

static void one_pass(FrameFn f) {
    for (int i = 0; i < POSES; i++) {
        f(frame_buf, &map, &poses[i]);
        sink += frame_buf[(HEIGHT / 2) * WIDTH + (i % WIDTH)];
    }
}

static double median_ms_per_frame(FrameFn f) {
    one_pass(f);   // the first pass: cold caches, thrown away
    double t[PASSES];
    for (int p = 0; p < PASSES; p++) {
        double t0 = now_ms();
        one_pass(f);
        t[p] = (now_ms() - t0) / POSES;
    }
    qsort(t, PASSES, sizeof t[0], compare_double);
    return t[PASSES / 2];
}

int main(void) {
    if (map_load_file(&map, "lessons/level1.txt") != MAP_OK) {
        printf("bench: cannot load lessons/level1.txt (make bench must run from your C course folder)\n");
        return 1;
    }
    const char *const names[] = {"brick", "stone"};
    if (!textures_load(&textures, "lessons", names, 2)) {
        printf("bench: no textures in lessons/: run  make textures  in your C course first\n");
        return 1;
    }
    render_set_textures(&textures);
    renderer = &renderer_c;
    make_poses();

    // Do both give the same picture? (If asm_render_frame is still the do-nothing stub, no.)
    static uint32_t want[WIDTH * HEIGHT];
    c_frame(want, &map, &poses[0]);
    memset(frame_buf, 0, sizeof frame_buf);
    asm_render_frame(frame_buf, &map, &poses[0]);
    bool same = memcmp(want, frame_buf, sizeof want) == 0;

    double ms_c = median_ms_per_frame(c_frame);
    double ms_asm = median_ms_per_frame(asm_render_frame);

    printf("  C %s  %8.3f ms/frame   ASM %8.3f ms/frame   (median of %d passes over %d poses, textured)\n", BUILD_NAME,
           ms_c, ms_asm, PASSES, POSES);
    printf("  budget at 60 fps: 16.7 ms per frame for everything.  C uses %.1f %% of it, ASM %.1f %%.\n", ms_c / 16.7 * 100.0,
           ms_asm / 16.7 * 100.0);
    if (!same) {
        printf("  NOTE: the ASM picture differs from the C picture (asm_render_frame unfinished?): its time means nothing yet.\n");
    }
    printf("  (the ASM line also runs the C helpers asm_render_frame calls: cosf, wall_shade ...: compiled %s here)\n",
           BUILD_NAME);
    printf("  (sink: %u)\n", (unsigned)sink);

    textures_free(&textures);
    map_free(&map);
    return 0;
}
