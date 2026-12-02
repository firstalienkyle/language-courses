// tests/m5/test_map.c: checks map.c (M5: the same checks as M4, through a Map pointer).
// Run with `make test` (or `make test-m4`).
// retired-by: map_load_file

#include <string.h>
#include "map.h"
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
// T2: like T1, but row 3 starts with '.': column 0 is open there.
static const char T2[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "..P................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};
// SHORT: row 5 is one character shorter.
static const char SHORT[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "#.P................#",
    "#..................#",
    "#.................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};
// BADCHAR: an X at (5, 5).
static const char BADCHAR[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "#.P................#",
    "#..................#",
    "#....X.............#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};
// NOSTART: no P at all.
static const char NOSTART[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};
// TWOSTARTS: a second P at (10, 6).
static const char TWOSTARTS[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "#.P................#",
    "#..................#",
    "#..................#",
    "#.........P........#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};

static Map map;   // the test's own map; every call gets its address &map

int main(void) {
    section("text_length");
    check("\"\" -> 0", text_length("", 21) == 0);
    check("\"#\" -> 1", text_length("#", 21) == 1);
    check("20 '#' -> 20", text_length(T1[0], 21) == 20);
    const char abc[4] = { 'a', 'b', '\0', 'c' };
    check("{'a','b','\\0','c'} -> 2", text_length(abc, 4) == 2);
    const char five[5] = { 'x', 'x', 'x', 'x', 'x' };
    check("five 'x' with no '\\0', max 5 -> 5 (stops at max)", text_length(five, 5) == 5);

    section("map_load_text and map_get (map T1)");
    check("T1 loads: MAP_OK", map_load_text(&map, T1) == MAP_OK);
    check("map.width 20, map.height 12", map.width == 20 && map.height == 12);
    check("start is the centre of the P tile (2.5, 3.5)", near(map.start.x, 2.5, 1e-6) && near(map.start.y, 3.5, 1e-6));
    check("(0, 0) is a wall", map_get(&map, 0, 0) == TILE_WALL);
    check("P is floor: (2, 3)", map_get(&map, 2, 3) == TILE_FLOOR);
    check("(5, 5) is floor", map_get(&map, 5, 5) == TILE_FLOOR);
    check("(19, 11) is a wall", map_get(&map, 19, 11) == TILE_WALL);
    check("outside is wall: (-1, 5)", map_get(&map, -1, 5) == TILE_WALL);
    check("outside is wall: (20, 0)", map_get(&map, 20, 0) == TILE_WALL);
    check("outside is wall: (5, 12)", map_get(&map, 5, 12) == TILE_WALL);
    check("TILE_FLOOR is 0", TILE_FLOOR == 0);

    section("map_load_text errors");
    check("a short row: MAP_ERR_ROW_LENGTH", map_load_text(&map, SHORT) == MAP_ERR_ROW_LENGTH);
    char grid[MAP_H][MAP_W + 1];
    memcpy(grid, T1, sizeof grid);
    grid[5][MAP_W] = '#';   // row 5 now has 21 '#'-or-'.' characters and no '\0'
    check("unterminated row: MAP_ERR_ROW_LENGTH", map_load_text(&map, (const char (*)[MAP_W + 1])grid) == MAP_ERR_ROW_LENGTH);
    check("an X: MAP_ERR_BAD_CHAR", map_load_text(&map, BADCHAR) == MAP_ERR_BAD_CHAR);
    check("no P: MAP_ERR_NO_START", map_load_text(&map, NOSTART) == MAP_ERR_NO_START);
    check("two P: MAP_ERR_MANY_STARTS", map_load_text(&map, TWOSTARTS) == MAP_ERR_MANY_STARTS);

    section("map_is_wall (map T2)");
    check("T2 loads", map_load_text(&map, T2) == MAP_OK);
    check("(2.5, 3.5) is floor", map_is_wall(&map, 2.5f, 3.5f) == false);
    check("(0.5, 0.5) is a wall", map_is_wall(&map, 0.5f, 0.5f) == true);
    check("(0.5, 3.5) is floor (the gap)", map_is_wall(&map, 0.5f, 3.5f) == false);
    check("left of the map is wall: (-0.5, 3.5)", map_is_wall(&map, -0.5f, 3.5f) == true);

    section("map.h is a proper module");
    check("Map still holds a Vec2 start (map.h includes vec2.h)", sizeof(map.start) == sizeof(Vec2));
    return finish();
}
