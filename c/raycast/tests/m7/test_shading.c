// tests/m7/test_shading.c: checks the M7 parts of render.c: wall_shade, draw_floor_ceiling,
// draw_crosshair, tint_screen, and render_frame with shading. Run with `make test`.
// retired-by: map_load_file

#include "color.h"
#include "draw.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "test_util.h"

// R1: a border, and a full wall in column 10 (rows 1 to 10).
static const char R1[MAP_H][MAP_W + 1] = {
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

static Map map;
static uint32_t other[WIDTH * HEIGHT];

static bool row_all(const uint32_t *buf, int y, uint32_t color) {
    for (int x = 0; x < WIDTH; x++) {
        if (buf[y * WIDTH + x] != color) return false;
    }
    return true;
}

int main(void) {
    section("wall_shade");
    check("0.5, EW -> 256 (never brighter than the colour)", wall_shade(0.5f, SIDE_EW) == 256);
    check("1, EW -> 256", wall_shade(1.0f, SIDE_EW) == 256);
    check("2, EW -> 128", wall_shade(2.0f, SIDE_EW) == 128);
    check("4, EW -> 64", wall_shade(4.0f, SIDE_EW) == 64);
    check("100, EW -> 32 (SHADE_MIN: never fully black)", wall_shade(100.0f, SIDE_EW) == SHADE_MIN);
    check("2, NS -> 96 (N/S faces 3/4 as bright)", wall_shade(2.0f, SIDE_NS) == 96);
    check("100, NS -> 24", wall_shade(100.0f, SIDE_NS) == 24);

    section("draw_floor_ceiling");
    fill_buffer(other, 0);
    draw_floor_ceiling(other, 0x406080, 0x806040);
    check("(5, 0): the ceiling colour at full brightness", at(other, 5, 0) == 0x406080);
    check("(5, 199): the ground colour at full brightness", at(other, 5, 199) == 0x806040);
    check("(5, 99): ceiling, nearly black (factor 2)", at(other, 5, 99) == shade_color(0x406080, 2));
    check("(5, 100): ground, nearly black (factor 2)", at(other, 5, 100) == shade_color(0x806040, 2));
    check("the whole of row 50 is the ceiling at factor 128", row_all(other, 50, shade_color(0x406080, 128)));

    section("draw_crosshair");
    fill_buffer(other, 0x102030);
    draw_crosshair(other);
    check("the centre (160, 100) is inverted", at(other, 160, 100) == 0xEFDFCF);
    check("the arm ends (158, 100) (162, 100) (160, 98) (160, 102) are inverted",
          at(other, 158, 100) == 0xEFDFCF && at(other, 162, 100) == 0xEFDFCF &&
          at(other, 160, 98) == 0xEFDFCF && at(other, 160, 102) == 0xEFDFCF);
    check("(163, 100) and (161, 101) are not", at(other, 163, 100) == 0x102030 && at(other, 161, 101) == 0x102030);
    check("exactly 9 pixels inverted (the centre only once)", count_color(other, 0xEFDFCF) == 9);

    section("tint_screen");
    fill_buffer(other, 0x808080);
    tint_screen(other, 0x300000);
    check("every pixel 0x808080 + 0x300000 -> 0xB08080", count_color(other, 0xB08080) == WIDTH * HEIGHT);

    section("render_frame with shading (map R1, player at (2.5, 5.5) facing the wall at x 10)");
    map_load_text(&map, R1);
    Player p = { { 2.5f, 5.5f }, 0.0f };
    clear(0);
    fill_buffer(other, 0);
    render_frame(other, &map, &p);
    uint32_t wall = shade_color(COLOR_WALL_3D, wall_shade(7.5f, SIDE_EW));
    check("(160, 84) is the wall, shaded for distance 7.5", at(other, 160, 84) == wall);
    check("(160, 83) is the ceiling, shaded (factor 43)", at(other, 160, 83) == shade_color(COLOR_CEILING, 43));
    check("(160, 0) is the ceiling at full brightness", at(other, 160, 0) == COLOR_CEILING);
    check("(160, 100) is the crosshair: the wall inverted", at(other, 160, 100) == invert_color(wall));
    check("column 160: 27 plain wall pixels (32 minus the crosshair's 5)", count_in_column(other, 160, wall) == 27);
    int left = count_in_column(other, 60, wall), right = count_in_column(other, 260, wall);
    check("columns 60 and 260: 32 (+-1) wall pixels each", left >= 31 && left <= 33 && right >= 31 && right <= 33);
    check("render_frame drew into buf, not into pixels", count_color(pixels, COLOR_CEILING) == 0);
    return finish();
}
