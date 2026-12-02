// tests/m9/test_textured.c: checks draw_textured_column, texture_column and textured render_frame
// (M9). Run with `make test` (or `make test-m9`).

#include "color.h"
#include "draw.h"
#include "image.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "test_util.h"
#include "../m8/map_fixture.h"

#define A 0x110000
#define B 0x220000
#define C 0x330000
#define D 0x440000

static const char *const R1[] = {
    "####################",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.....P...#........#",
    "####################",
};

static uint32_t other[WIDTH * HEIGHT];
static Map map;

int main(void) {
    uint32_t abcd[4] = { A, B, C, D };                 // a 1 x 4 texture: one column, 4 rows
    Texture tall = { "abcd", 1, 4, abcd };

    section("draw_textured_column (a 1 x 4 texture A B C D)");
    fill_buffer(other, 0);
    draw_textured_column(other, 0, 200, &tall, 0, 256);
    check("height 200: rows 0-49 A, 50-99 B", at(other, 0, 0) == A && at(other, 0, 49) == A && at(other, 0, 50) == B && at(other, 0, 99) == B);
    check("... rows 100-149 C, 150-199 D", at(other, 0, 100) == C && at(other, 0, 149) == C && at(other, 0, 150) == D && at(other, 0, 199) == D);
    fill_buffer(other, 0);
    draw_textured_column(other, 0, 400, &tall, 0, 256);
    check("taller than the screen (400): rows 0-99 B, 100-199 C (the top is at -100)",
          at(other, 0, 0) == B && at(other, 0, 99) == B && at(other, 0, 100) == C && at(other, 0, 199) == C);
    fill_buffer(other, 0);
    draw_textured_column(other, 0, 100, &tall, 0, 256);
    check("height 100: (0, 49) untouched, (0, 50) A, (0, 149) D",
          at(other, 0, 49) == 0 && at(other, 0, 50) == A && at(other, 0, 149) == D);
    fill_buffer(other, 0);
    draw_textured_column(other, 0, 200, &tall, 0, 128);
    check("factor 128: row 0 is A shaded to 128", at(other, 0, 0) == shade_color(A, 128));
    fill_buffer(other, 0);
    draw_textured_column(other, 7, 200, &tall, 5, 256);
    check("tex_x 5 on a 1-wide texture is clamped to 0 (no sanitizer report)", at(other, 7, 0) == A && at(other, 7, 199) == D);
    fill_buffer(other, 0);
    draw_textured_column(other, -1, 200, &tall, 0, 256);
    draw_textured_column(other, 320, 200, &tall, 0, 256);
    check("x -1 and x 320: nothing", count_color(other, 0) == WIDTH * HEIGHT);

    section("texture_column (texture 64 wide)");
    RayHit h = { 7.5f, { 10.0f, 3.25f }, 10, 3, SIDE_EW };
    check("EW face at y 3.25, looking east (dir.x > 0): mirrored -> 47", texture_column(&h, vec2(1, 0), 64) == 47);
    check("... looking west: 16", texture_column(&h, vec2(-1, 0), 64) == 16);
    h = (RayHit){ 2.5f, { 2.75f, 1.0f }, 2, 0, SIDE_NS };
    check("NS face at x 2.75, looking north (dir.y < 0): mirrored -> 15", texture_column(&h, vec2(0, -1), 64) == 15);
    check("... looking south: 48", texture_column(&h, vec2(0, 1), 64) == 48);

    section("render_frame with textures (solid 8 x 8 brick and stone)");
    static uint32_t brick_px[64], stone_px[64];
    for (int i = 0; i < 64; i++) {
        brick_px[i] = 0x804020;
        stone_px[i] = 0x606060;
    }
    Texture items[2] = { { "brick", 8, 8, brick_px }, { "stone", 8, 8, stone_px } };
    TextureSet set = { items, 2 };
    load_test_map(&map, R1, 12);
    Player p = { { 2.5f, 5.5f }, 0.0f };
    render_set_textures(&set);
    fill_buffer(other, 0);
    render_frame(other, &map, &p);
    check("(160, 90): brick, shaded for distance 7.5", at(other, 160, 90) == shade_color(0x804020, wall_shade(7.5f, SIDE_EW)));
    render_set_textures(NULL);
    fill_buffer(other, 0);
    render_frame(other, &map, &p);
    check("render_set_textures(NULL): the flat M7 colour again",
          at(other, 160, 90) == shade_color(COLOR_WALL_3D, wall_shade(7.5f, SIDE_EW)));
    map_free(&map);
    return finish();
}
