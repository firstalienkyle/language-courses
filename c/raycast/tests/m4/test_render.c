// tests/m4/test_render.c: checks render.c (M4: the M3 drawing checks, now in their own module,
// plus the SHOW_GRID switch). Run with `make test` (or `make test-m4`).
//
// To test the grid:   make clean && make test-m4 EXTRA_CFLAGS=-DSHOW_GRID=1
// (make clean first: the .o files built without the flag would otherwise be reused.)
// needs: RENDER_H

#include "draw.h"
#include "map.h"
#include "player.h"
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

    map_load_text(T1);
    section("draw_map_topdown (map T1, player at (2.5, 3.5) facing right)");
    clear(0);
    set_player(2.5f, 3.5f, 0.0f);
    draw_map_topdown(0xFFFF00);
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
    return finish();
}
