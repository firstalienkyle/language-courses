// tests/m8/test_render.c: the top-down drawing checks of M5, on a heap map (M8).
// draw_rays_topdown). Run with `make test` (or `make test-m5`).
//
// To test the grid:   make clean && make test-m5 EXTRA_CFLAGS=-DSHOW_GRID=1
// (make clean first: the .o files built without the flag would otherwise be reused.)

#include "draw.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "test_util.h"
#include "map_fixture.h"

// T1: a border of walls, floor inside, the player start P at (2, 3).
static const char *const T1[] = {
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

    load_test_map(&map, T1, 12);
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
    load_test_map(&map, R1, 12);
    clear(0);
    set_player(2.5f, 3.5f, 0.0f);
    draw_rays_topdown(&map, &player, 1, 0xFFD000);
    check("(100, 56) is on the ray", at(pixels, 100, 56) == 0xFFD000);
    check("the ray stops at the wall: (170, 56) is untouched", at(pixels, 170, 56) == 0);
    check("the ray is 121 pixels long (x 40 to 160)", count_color(pixels, 0xFFD000) == 121);
    clear(0);
    draw_rays_topdown(&map, &player, 32, 0xFFD000);
    check("32 rays: nothing drawn right of the wall at x 160", count_color(pixels, 0xFFD000) > 121 && at(pixels, 170, 56) == 0);

    section("topdown_tile_px: the biggest whole tile size that fits the screen");
    load_test_map(&map, T1, 12);
    check("20 x 12 -> 16", topdown_tile_px(&map) == 16);
    map_free(&map);
    check("good.txt (8 x 5) -> 40", map_load_file(&map, "tests/maps/good.txt") == MAP_OK && topdown_tile_px(&map) == 40);
    map_free(&map);
    map.width = 64;          // only the size matters to topdown_tile_px
    map.height = 64;
    check("64 x 64 -> 3", topdown_tile_px(&map) == 3);
    map.width = 0;
    map.height = 0;
    map_free(&map);
    return finish();
}
