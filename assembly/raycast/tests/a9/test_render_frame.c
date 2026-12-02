// test_render_frame.c (A9): your asm_draw_floor_ceiling, asm_draw_crosshair and asm_render_frame
// against the C functions of your C course (M7, M9, M11).
//
// Whole pictures are compared pixel by pixel (the message names the first wrong pixel: column =
// x). Each picture has one guard row above and below, so a store outside the 320 x 200 picture
// is caught. The frames are drawn on three maps with several poses:
//     R1    20 x 12, a wall all around and a wall column at x = 10
//     ROOM  12 x 10, a wall all around and a pillar at (6, 5)
//     OPEN  10 x 8, a wall all around but the tile (0, 3) is open (rays can leave the map)
// each one flat (no textures: render_set_textures(NULL)) and textured (a set {"brick", "stone"},
// two different 8 x 8 gradients). The pose (9.9, 3.5, 0) stands 0.1 from the wall column of R1:
// the line height hits MAX_LINE_HEIGHT. (5.9, 5.5, 0) does the same on the pillar of ROOM.
//
// Your asm_render_frame is called through call_checked (tests/callee_check.s): at the end, one line
// tells if x19-x28, d8-d15 or sp were changed by any of the frames.
// With C milestone M11 (HAS_SPRITES) the depth buffer is compared too.

#include <stdio.h>
#include <string.h>

#include "asm.h"
#include "asm_test.h"
#include "color.h"
#include "draw.h"
#include "image.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "renderer.h"
#include "vec2.h"

typedef void (*AnyFn)(void);
void call_dirty(AnyFn fn, unsigned mask, long a, long b, long c, long d, long e, long f);
long call_checked(AnyFn fn, long a, long b, long c);
extern int callee_check_failed;

#define COLS 320
#define ROWS 200
#define TOTAL (COLS * (ROWS + 2))   // picture + a guard row above and below
#define JUNK 0x5A5A5A5Au

static uint32_t want[TOTAL];
static uint32_t got[TOTAL];

static uint32_t pixel(int x, int y) {
    return got[COLS + y * COLS + x];
}

// ---- floor and ceiling, crosshair
static void floor_case(const char *name, uint32_t ceiling, uint32_t ground) {
    memset(want, 0x5A, sizeof want);
    memset(got, 0x5A, sizeof got);
    draw_floor_ceiling(want + COLS, ceiling, ground);
    // mask 0b110: the two colours get a dirty upper half.
    call_dirty((AnyFn)asm_draw_floor_ceiling, 0x6, (long)(got + COLS), (long)ceiling, (long)ground, 0, 0, 0);
    buffers_equal(name, want, got, TOTAL);
}

static void fill_all(uint32_t *buf, uint32_t v) {
    for (int i = 0; i < TOTAL; i++) {
        buf[i] = v;
    }
}

static void crosshair_case(void) {
    fill_all(want, 0x102030);
    fill_all(got, 0x102030);
    draw_crosshair(want + COLS);
    asm_draw_crosshair(got + COLS);
    buffers_equal("crosshair on 0x102030", want, got, TOTAL);
    int inverted = 0;
    for (int i = 0; i < TOTAL; i++) {
        if (got[i] != 0x102030u) {
            inverted++;
        }
    }
    check_long("crosshair changes exactly 9 pixels", 9, inverted);
    check_u32("crosshair centre (160, 100) inverted once", 0xEFDFCFu, pixel(160, 100));
    check_u32("crosshair (158, 100)", 0xEFDFCFu, pixel(158, 100));
    check_u32("crosshair (160, 102)", 0xEFDFCFu, pixel(160, 102));
    check_u32("crosshair (163, 100) untouched", 0x102030u, pixel(163, 100));
}

// ---- the maps
static Map r1, room, open_map;

static bool wall_r1(int x, int y) { return x == 0 || y == 0 || x == 19 || y == 11 || x == 10; }
static bool wall_room(int x, int y) { return x == 0 || y == 0 || x == 11 || y == 9 || (x == 6 && y == 5); }
static bool wall_open(int x, int y) { return (x == 0 && y != 3) || y == 0 || x == 9 || y == 7; }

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

// ---- the textures: two 8 x 8 gradients
static uint32_t px_brick[64], px_stone[64];
static Texture items2[2];
static Texture items1[1];
static TextureSet set2 = {items2, 2};   // "brick", "stone"
static TextureSet set1 = {items1, 1};   // only "brick": N/S faces fall back to items[0]

static void make_set(Texture *tex, const char *name, uint32_t *px, bool second) {
    for (int r = 0; r < 8; r++) {
        for (int c = 0; c < 8; c++) {
            px[r * 8 + c] = second ? (((uint32_t)(255 - c * 32) << 16) | ((uint32_t)(r * 32) << 8) | 0x20u)
                                   : (((uint32_t)(r * 32) << 16) | ((uint32_t)(c * 32) << 8) | 0x40u);
        }
    }
    tex->width = 8;
    tex->height = 8;
    tex->pixels = px;
    texture_set_name(tex, name);
}

// ---- whole frames
#if HAS_SPRITES
static bool depth_all_ok = true;
static float depth_c[WIDTH];
#endif

static void frame(const char *name, const Map *map, float x, float y, float angle) {
    Player p = {{x, y}, angle};
    memset(want, 0x5A, sizeof want);
    memset(got, 0x5A, sizeof got);
    renderer = &renderer_c;
    render_frame(want + COLS, map, &p);
#if HAS_SPRITES
    memcpy(depth_c, depth_buffer, sizeof depth_c);
    memset(depth_buffer, 0x55, sizeof depth_c);   // so a column you forget to store shows up
#endif
    call_checked((AnyFn)asm_render_frame, (long)(got + COLS), (long)map, (long)&p);
    buffers_equal(name, want, got, TOTAL);
#if HAS_SPRITES
    if (memcmp(depth_c, depth_buffer, sizeof depth_c) != 0) {
        depth_all_ok = false;
        for (int i = 0; i < WIDTH; i++) {
            if (memcmp(&depth_c[i], &depth_buffer[i], sizeof(float)) != 0) {
                printf("        (depth_buffer[%d] differs in this frame: expected %g, got %g)\n", i, (double)depth_c[i],
                       (double)depth_buffer[i]);
                break;
            }
        }
    }
#endif
}

static void frame_both(const char *map_name, const Map *map, int pose, float x, float y, float angle) {
    char name[96];
    render_set_textures(NULL);
    snprintf(name, sizeof name, "frame %s pose %d (%g, %g, %g) flat", map_name, pose, (double)x, (double)y, (double)angle);
    frame(name, map, x, y, angle);
    render_set_textures(&set2);
    snprintf(name, sizeof name, "frame %s pose %d (%g, %g, %g) textured", map_name, pose, (double)x, (double)y, (double)angle);
    frame(name, map, x, y, angle);
    render_set_textures(NULL);
}

int main(void) {
    renderer = &renderer_c;
    build(&r1, 20, 12, wall_r1);
    build(&room, 12, 10, wall_room);
    build(&open_map, 10, 8, wall_open);
    make_set(&items2[0], "brick", px_brick, false);
    make_set(&items2[1], "stone", px_stone, true);
    make_set(&items1[0], "brick", px_brick, false);

    printf("asm_draw_floor_ceiling\n");
    floor_case("floor/ceiling 0x406080 / 0x806040", 0x406080, 0x806040);
    floor_case("floor/ceiling with the game's colours", COLOR_CEILING, COLOR_GROUND);
    printf("asm_draw_crosshair\n");
    crosshair_case();

    printf("asm_render_frame: whole frames (64000 pixels each)\n");
    const float poses[7][3] = {
        {2.5f, 5.5f, 0.0f},
        {2.5f, 3.5f, 1.5707964f},     // pi / 2
        {8.25f, 2.75f, 1.234f},
        {1.2f, 1.2f, -0.7f},
        {9.9f, 3.5f, 0.0f},           // R1: 0.1 from the wall column (MAX_LINE_HEIGHT)
        {5.0f, 2.5f, 3.1415927f},     // pi: on a grid line, looking along it
        {5.9f, 5.5f, 0.0f},           // ROOM: 0.1 from the pillar (MAX_LINE_HEIGHT)
    };
    for (int i = 0; i < 7; i++) {
        frame_both("R1", &r1, i, poses[i][0], poses[i][1], poses[i][2]);
    }
    for (int i = 0; i < 7; i++) {
        frame_both("ROOM", &room, i, poses[i][0], poses[i][1], poses[i][2]);
    }
    frame_both("OPEN", &open_map, 0, 2.5f, 3.5f, 3.1415927f);   // looking at the gap: rays leave the map
    frame_both("OPEN", &open_map, 1, 5.5f, 3.5f, 3.0f);

    printf("asm_render_frame: textures\n");
    {
        Player p = {{2.5f, 5.5f}, 0.0f};
        // flat after textured: the same pose, textured first, then back to flat
        render_set_textures(NULL);
        renderer = &renderer_c;
        memset(want, 0x5A, sizeof want);
        render_frame(want + COLS, &r1, &p);
        render_set_textures(&set2);
        memset(got, 0x5A, sizeof got);
        asm_render_frame(got + COLS, &r1, &p);
        render_set_textures(NULL);
        memset(got, 0x5A, sizeof got);
        asm_render_frame(got + COLS, &r1, &p);
        buffers_equal("flat after textured", want, got, TOTAL);

        // stone fallback: a set with only "brick": the N/S faces use items[0]
        render_set_textures(&set1);
        memset(want, 0x5A, sizeof want);
        render_frame(want + COLS, &room, &(Player){{8.25f, 2.75f}, 1.234f});
        memset(got, 0x5A, sizeof got);
        asm_render_frame(got + COLS, &room, &(Player){{8.25f, 2.75f}, 1.234f});
        buffers_equal("stone fallback (set without \"stone\")", want, got, TOTAL);
        render_set_textures(NULL);
    }

    printf("asm_render_frame: depth buffer\n");
#if HAS_SPRITES
    check("depth buffer identical in every frame above", depth_all_ok);
    {
        Player p = {{2.5f, 5.5f}, 0.0f};
        memset(depth_buffer, 0x55, sizeof(float) * WIDTH);
        asm_render_frame(got + COLS, &r1, &p);
        check_float("depth buffer[160] is the wall distance 7.5", 7.5f, depth_buffer[160], 0.01f);
        Player q = {{2.5f, 3.5f}, 3.1415927f};
        memset(depth_buffer, 0x55, sizeof(float) * WIDTH);
        asm_render_frame(got + COLS, &open_map, &q);
        check("depth buffer[160] is 1e30 when the ray leaves the map", depth_buffer[160] >= 1e29f);
    }
#else
    printf("  (skipped: no sprites in your C course, so no depth_buffer: that is C milestone M11)\n");
#endif

    printf("asm_render_frame: registers\n");
    if (callee_check_failed == 0) {
        printf("  ok    callee-saved registers kept (x19-x28, d8-d15, sp)\n");
    } else {
        printf("  FAIL  callee-saved registers kept: %s%s%s changed by asm_render_frame\n",
               (callee_check_failed & 1) ? "an x register (x19-x28) " : "",
               (callee_check_failed & 2) ? "a d register (d8-d15) " : "",
               (callee_check_failed & 4) ? "sp " : "");
        fails++;
    }

    map_free(&r1);
    map_free(&room);
    map_free(&open_map);
    return finish();
}
