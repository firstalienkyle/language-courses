// tests/m6/test_render_frame.c: checks render_frame in render.c (M6: flat colours).
// Run with `make test`. M7 shades the colours, so from M7 on tests/m7 checks render_frame.
// retired-by: shade_color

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
// OPEN: like R1's border, but row 3 is open at column 0: a ray going left leaves the map.
static const char OPEN[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "...................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#.P................#",
    "####################",
};

static Map map;
static uint32_t other[WIDTH * HEIGHT];

int main(void) {
    section("render_frame (map R1, player at (2.5, 5.5) facing the wall at x 10)");
    map_load_text(&map, R1);
    Player p = { { 2.5f, 5.5f }, 0.0f };
    clear(0);
    fill_buffer(other, 0);
    render_frame(other, &map, &p);
    check("(160, 0) is ceiling", at(other, 160, 0) == COLOR_CEILING);
    check("(160, 199) is ground", at(other, 160, 199) == COLOR_GROUND);
    check("(160, 100) is wall", at(other, 160, 100) == COLOR_WALL_3D);
    check("the wall is 32 pixels tall: rows 84 to 115", at(other, 160, 84) == COLOR_WALL_3D && at(other, 160, 115) == COLOR_WALL_3D);
    check("(160, 83) is ceiling, (160, 116) is ground", at(other, 160, 83) == COLOR_CEILING && at(other, 160, 116) == COLOR_GROUND);
    check("column 160 has exactly 32 wall pixels", count_in_column(other, 160, COLOR_WALL_3D) == 32);
    int left = count_in_column(other, 60, COLOR_WALL_3D), right = count_in_column(other, 260, COLOR_WALL_3D);
    check("fisheye fixed: column 60 also has 32 (+-1) wall pixels", left >= 31 && left <= 33);
    check("fisheye fixed: column 260 also has 32 (+-1) wall pixels", right >= 31 && right <= 33);
    check("render_frame drew into buf, not into pixels", count_color(pixels, COLOR_CEILING) == 0);

    section("render_frame: a column with no wall (map OPEN, facing the gap)");
    map_load_text(&map, OPEN);
    p = (Player){ { 2.5f, 3.5f }, PI };
    fill_buffer(other, 0);
    render_frame(other, &map, &p);
    check("column 160 has no wall pixels", count_in_column(other, 160, COLOR_WALL_3D) == 0);
    check("... (160, 100) is ground, (160, 99) is ceiling", at(other, 160, 100) == COLOR_GROUND && at(other, 160, 99) == COLOR_CEILING);
    return finish();
}
