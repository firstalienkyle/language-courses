// test_ray.c (A6): your asm_cast_ray against your C course's cast_ray, and against numbers
// worked out by hand.
//
// Three small maps (built with map_init / map_add_row of C milestone M8):
//     R1    20 x 12, a wall all around and a wall column at x = 10     (open corridor between)
//     R2    10 x 10, a wall all around and ONE wall at (5, 5)
//     OPEN  10 x 8, a wall all around, but the tile (0, 3) is open     (a ray can leave the map)
//
// Every check runs both functions and compares: the result, map_x, map_y and side exactly,
// distance and point to 0.0001. When the ray leaves the map (false), only the result counts.
// The "hit" struct is filled with 0x55 bytes first, so a field you forgot to store shows up.
//
// asm_cast_ray is called through call_checked (tests/callee_check.s), which fills x19-x28
// and d8-d15 with known values and tells at the end if your function changed one (or sp).
// The line "callee-saved registers kept" at the end reports that.

#include <math.h>
#include <string.h>

#include "asm.h"
#include "asm_test.h"
#include "map.h"
#include "ray.h"
#include "vec2.h"

typedef void (*AnyFn)(void);
long call_checked(AnyFn fn, long a, long b, long c);
extern int callee_check_failed;

// ---- calling asm_cast_ray through call_checked (it only passes 3 integers, so the real
// arguments travel in these globals, and a small C function calls asm_cast_ray with them)
static const Map *g_map;
static Vec2 g_origin, g_dir;
static RayHit *g_hit;

static long thunk(long a, long b, long c) {
    (void)a; (void)b; (void)c;
    return asm_cast_ray(g_map, g_origin, g_dir, g_hit) ? 1 : 0;
}

static bool call_asm(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit) {
    g_map = map;
    g_origin = origin;
    g_dir = dir;
    g_hit = hit;
    return call_checked((AnyFn)thunk, 0, 0, 0) != 0;
}

// ---- the maps
static Map r1, r2, open_map;

static bool wall_r1(int x, int y) { return x == 0 || y == 0 || x == 19 || y == 11 || x == 10; }
static bool wall_r2(int x, int y) { return x == 0 || y == 0 || x == 9 || y == 9 || (x == 5 && y == 5); }
static bool wall_open(int x, int y) {
    return (x == 0 && y != 3) || y == 0 || x == 9 || y == 7;
}

static void build(Map *map, int w, int h, bool (*wall)(int, int)) {
    map_init(map);
    for (int y = 0; y < h; y++) {
        char line[MAP_MAX_SIZE + 1];
        for (int x = 0; x < w; x++) {
            line[x] = wall(x, y) ? '#' : '.';
        }
        line[w] = '\0';
        map_add_row(map, line);
    }
}

// ---- comparing two results. Prints one line; with quiet only a failure.
static bool judge(const char *name, bool quiet, bool want_ret, const RayHit *want, bool got_ret,
                  const RayHit *got) {
    const char *bad = NULL;
    double e = 0, g = 0;
    if (want_ret != got_ret) {
        bad = "return value"; e = want_ret; g = got_ret;
    } else if (want_ret) {
        if (want->map_x != got->map_x) { bad = "map_x"; e = want->map_x; g = got->map_x; }
        else if (want->map_y != got->map_y) { bad = "map_y"; e = want->map_y; g = got->map_y; }
        else if (want->side != got->side) { bad = "side (0 = SIDE_EW, 1 = SIDE_NS)"; e = want->side; g = got->side; }
        else if (fabsf(want->distance - got->distance) > 1e-4f) { bad = "distance"; e = want->distance; g = got->distance; }
        else if (fabsf(want->point.x - got->point.x) > 1e-4f) { bad = "point.x"; e = want->point.x; g = got->point.x; }
        else if (fabsf(want->point.y - got->point.y) > 1e-4f) { bad = "point.y"; e = want->point.y; g = got->point.y; }
    }
    if (bad != NULL) {
        printf("  FAIL  %s: %s expected %g, got %g\n", name, bad, e, g);
        fails++;
        return false;
    }
    if (!quiet) {
        printf("  ok    %s\n", name);
    }
    return true;
}

// Same ray through the C function and through yours.
static bool same_as_c(const char *name, bool quiet, const Map *map, Vec2 origin, Vec2 dir) {
    RayHit want, got;
    memset(&want, 0x55, sizeof want);
    memset(&got, 0x55, sizeof got);
    bool wr = cast_ray(map, origin, dir, &want);
    bool gr = call_asm(map, origin, dir, &got);
    return judge(name, quiet, wr, &want, gr, &got);
}

// Your function against numbers worked out by hand. ret false: only the result is compared.
static void literal(const char *name, const Map *map, float ox, float oy, float dx, float dy,
                    bool ret, int map_x, int map_y, Side side, float distance, float px, float py) {
    RayHit want = {distance, {px, py}, map_x, map_y, side};
    RayHit got;
    memset(&got, 0x55, sizeof got);
    bool gr = call_asm(map, (Vec2){ox, oy}, (Vec2){dx, dy}, &got);
    judge(name, false, ret, &want, gr, &got);
}

int main(void) {
    build(&r1, 20, 12, wall_r1);
    build(&r2, 10, 10, wall_r2);
    build(&open_map, 10, 8, wall_open);
    callee_check_failed = 0;

    printf("asm_cast_ray: axis rays in R1 from (2.5, 3.5)  (dir.x or dir.y is exactly 0)\n");
    literal("R1 right (1, 0): tile (10, 3), EW, 7.5", &r1, 2.5f, 3.5f, 1.0f, 0.0f, true, 10, 3, SIDE_EW, 7.5f, 10.0f, 3.5f);
    literal("R1 up (0, -1): tile (2, 0), NS, 2.5", &r1, 2.5f, 3.5f, 0.0f, -1.0f, true, 2, 0, SIDE_NS, 2.5f, 2.5f, 1.0f);
    literal("R1 left (-1, 0): tile (0, 3), EW, 1.5", &r1, 2.5f, 3.5f, -1.0f, 0.0f, true, 0, 3, SIDE_EW, 1.5f, 1.0f, 3.5f);
    literal("R1 down (0, 1): tile (2, 11), NS, 7.5", &r1, 2.5f, 3.5f, 0.0f, 1.0f, true, 2, 11, SIDE_NS, 7.5f, 2.5f, 11.0f);
    same_as_c("R1 right, same as C", false, &r1, (Vec2){2.5f, 3.5f}, (Vec2){1.0f, 0.0f});

    printf("asm_cast_ray: the corner tie (strictly less: side_x < side_y)\n");
    literal("corner tie: R2 from (4.5, 4.5) dir (0.7071, 0.7071): tile (5, 5), EW, 0.7071", &r2, 4.5f, 4.5f,
            0.70710678f, 0.70710678f, true, 5, 5, SIDE_EW, 0.70710678f, 5.0f, 5.0f);
    same_as_c("corner tie, same as C", false, &r2, (Vec2){4.5f, 4.5f}, (Vec2){0.70710678f, 0.70710678f});

    printf("asm_cast_ray: the start on a grid line (floor)\n");
    literal("integer origin (3.0, 3.5) dir (0.6, 0.8): tile (8, 11), NS, 9.375", &r1, 3.0f, 3.5f, 0.6f, 0.8f,
            true, 8, 11, SIDE_NS, 9.375f, 8.625f, 11.0f);
    literal("integer origin (3.0, 3.5) dir (-0.6, 0.8): tile (0, 6), EW, 3.3333", &r1, 3.0f, 3.5f, -0.6f, 0.8f,
            true, 0, 6, SIDE_EW, 3.33333f, 1.0f, 6.16667f);
    literal("just below an integer (2.999, 3.5) dir (0.6, 0.8): tile (8, 11), NS", &r1, 2.999f, 3.5f, 0.6f, 0.8f,
            true, 8, 11, SIDE_NS, 9.375f, 8.624f, 11.0f);
    same_as_c("integer origin (3.0, 3.5) dir (0.6, 0.8), same as C", false, &r1, (Vec2){3.0f, 3.5f}, (Vec2){0.6f, 0.8f});
    same_as_c("integer origin (3.0, 3.5) dir (-0.6, 0.8), same as C", false, &r1, (Vec2){3.0f, 3.5f}, (Vec2){-0.6f, 0.8f});
    same_as_c("integer origin (3.0, 4.0) dir (-0.6, -0.8), same as C", false, &r1, (Vec2){3.0f, 4.0f}, (Vec2){-0.6f, -0.8f});
    same_as_c("integer origin (3.0, 4.0) dir (0.6, -0.8), same as C", false, &r1, (Vec2){3.0f, 4.0f}, (Vec2){0.6f, -0.8f});

    printf("asm_cast_ray: leaving the map, and NULL\n");
    literal("leaves the map: OPEN from (2.5, 3.5) dir (-1, 0) is false", &open_map, 2.5f, 3.5f, -1.0f, 0.0f,
            false, 0, 0, SIDE_EW, 0.0f, 0.0f, 0.0f);
    same_as_c("leaves the map, same as C", false, &open_map, (Vec2){2.5f, 3.5f}, (Vec2){-1.0f, 0.0f});
    check("NULL hit: R1 right still returns true (no store to address 0)",
          call_asm(&r1, (Vec2){2.5f, 3.5f}, (Vec2){1.0f, 0.0f}, NULL) == true);
    check("NULL hit: OPEN left still returns false",
          call_asm(&open_map, (Vec2){2.5f, 3.5f}, (Vec2){-1.0f, 0.0f}, NULL) == false);

    printf("asm_cast_ray: random rays (3 origins x 720 directions, compared with C)\n");
    const Vec2 origins[3] = {{2.5f, 5.5f}, {8.25f, 2.75f}, {15.5f, 9.5f}};
    bool all_ok = true;
    for (int o = 0; o < 3 && all_ok; o++) {
        for (int i = 0; i < 720 && all_ok; i++) {
            float a = (float)i * 0.5f * 3.14159265f / 180.0f;
            Vec2 dir = {cosf(a), sinf(a)};
            char name[96];
            snprintf(name, sizeof name, "random ray: origin (%.2f, %.2f) angle %.1f deg", (double)origins[o].x,
                     (double)origins[o].y, (double)i * 0.5);
            all_ok = same_as_c(name, true, &r1, origins[o], dir);
        }
    }
    if (all_ok) {
        printf("  ok    2160 random rays equal the C results\n");
    }

    check("callee-saved registers kept (x19-x28, d8-d15, sp)", callee_check_failed == 0);

    map_free(&r1);
    map_free(&r2);
    map_free(&open_map);
    return finish();
}
