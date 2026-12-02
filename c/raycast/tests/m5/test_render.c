// tests/m5/test_render.c: checks render.c (M5: the M4 checks through pointers, plus
// draw_rays_topdown). Run with `make test` (or `make test-m5`).
//
// To test the grid:   make clean && make test-m5 EXTRA_CFLAGS=-DSHOW_GRID=1
// (make clean first: the .o files built without the flag would otherwise be reused.)
// retired-by: map_load_file

#include "draw.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "test_util.h"

// T1: a border of walls, floor inside, the player start P at (2, 3).
static const char T1[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "#.P................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};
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
static Player player;

static void set_player(float x, float y, float angle) {
    player.pos.x = x;
    player.pos.y = y;
    player.angle = angle;
}


int main(void) {
    section("palette_color");
    check("0 white 0xFFFFFF", palette_color(0) == 0xFFFFFF);
    check("1 yellow 0xFFFF00", palette_color(1) == 0xFFFF00);
    check("4 magenta 0xFF00FF", palette_color(4) == 0xFF00FF);

    map_load_text(&map, T1);
    section("draw_map_topdown (map T1, player at (2.5, 3.5) facing right)");
    clear(0);
    set_player(2.5f, 3.5f, 0.0f);
    draw_map_topdown(&map, &player, 0xFFFF00);
    check("(8, 8) is a wall tile", at(pixels, 8, 8) == COLOR_WALL);
    check("(88, 88) is a floor tile", at(pixels, 88, 88) == COLOR_FLOOR);
    check("marker at the player: (40, 56)", at(pixels, 40, 56) == 0xFFFF00);
    check("facing line points right: (46, 56)", at(pixels, 46, 56) == 0xFFFF00);
    check("no line downwards: (40, 62) is floor", at(pixels, 40, 62) == COLOR_FLOOR);
    check("the map ends at row 191: (0, 199) untouched", at(pixels, 0, 199) == 0);


#if SHOW_GRID
    section("SHOW_GRID is 1: grid lines on every tile edge");
    check("(16, 40) is on a grid line: COLOR_GRID", at(pixels, 16, 40) == COLOR_GRID);
    check("(88, 32) is on a grid line: COLOR_GRID", at(pixels, 88, 32) == COLOR_GRID);
    check("(88, 88) is inside a tile: COLOR_FLOOR", at(pixels, 88, 88) == COLOR_FLOOR);
    check("the player is drawn on top of the grid: (40, 56)", at(pixels, 40, 56) == 0xFFFF00);
#else
    section("SHOW_GRID is 0: no grid");
    check("(16, 40) is plain floor", at(pixels, 16, 40) == COLOR_FLOOR);
    check("no COLOR_GRID pixel anywhere", count_color(pixels, COLOR_GRID) == 0);
#endif

    section("draw_rays_topdown (map R1, player at (2.5, 3.5) facing right, 1 ray)");
    map_load_text(&map, R1);
    clear(0);
    set_player(2.5f, 3.5f, 0.0f);
    draw_rays_topdown(&map, &player, 1, 0xFFD000);
    check("(100, 56) is on the ray", at(pixels, 100, 56) == 0xFFD000);
    check("the ray stops at the wall: (170, 56) is untouched", at(pixels, 170, 56) == 0);
    check("the ray is 121 pixels long (x 40 to 160)", count_color(pixels, 0xFFD000) == 121);
    clear(0);
    draw_rays_topdown(&map, &player, 32, 0xFFD000);
    check("32 rays: nothing drawn right of the wall at x 160", count_color(pixels, 0xFFD000) > 121 && at(pixels, 170, 56) == 0);
    return finish();
}
