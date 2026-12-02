// tests/m5/test_ray.c: checks cast_ray (M5). Run with `make test` (or `make test-m5`).
// Every ray here starts at a tile centre, so you can check each answer on squared paper.
// retired-by: map_load_file

#include "map.h"
#include "ray.h"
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
// R2: a border and one wall tile at (5, 5).
static const char R2[MAP_H][MAP_W + 1] = {
    "####################",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#....#.............#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#.P................#",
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

static bool hit_is(RayHit h, int tx, int ty, Side side, float distance) {
    return h.map_x == tx && h.map_y == ty && h.side == side && near(h.distance, distance, 1e-4);
}

int main(void) {
    RayHit h;
    bool got;

    section("cast_ray along the axes (map R1, from (2.5, 3.5))");
    map_load_text(&map, R1);
    got = cast_ray(&map, vec2(2.5f, 3.5f), vec2(1.0f, 0.0f), &h);
    check("right: returns true (a wall)", got == true);
    check("right: tile (10, 3), SIDE_EW, distance 7.5", hit_is(h, 10, 3, SIDE_EW, 7.5f));
    check("right: the point is (10.0, 3.5)", near(h.point.x, 10.0, 1e-4) && near(h.point.y, 3.5, 1e-4));
    got = cast_ray(&map, vec2(2.5f, 3.5f), vec2(-1.0f, 0.0f), &h);
    check("left: tile (0, 3), SIDE_EW, distance 1.5", got && hit_is(h, 0, 3, SIDE_EW, 1.5f));
    check("left: the point is (1.0, 3.5)", near(h.point.x, 1.0, 1e-4) && near(h.point.y, 3.5, 1e-4));
    got = cast_ray(&map, vec2(2.5f, 3.5f), vec2(0.0f, -1.0f), &h);
    check("up: tile (2, 0), SIDE_NS, distance 2.5", got && hit_is(h, 2, 0, SIDE_NS, 2.5f));
    check("up: the point is (2.5, 1.0)", near(h.point.x, 2.5, 1e-4) && near(h.point.y, 1.0, 1e-4));
    got = cast_ray(&map, vec2(2.5f, 3.5f), vec2(0.0f, 1.0f), &h);
    check("down: tile (2, 11), SIDE_NS, distance 7.5", got && hit_is(h, 2, 11, SIDE_NS, 7.5f));

    section("cast_ray at an angle (map R1)");
    // from (2.5, 3.5) along (0.6, -0.8): the trace of lesson m5_4
    got = cast_ray(&map, vec2(2.5f, 3.5f), vec2(0.6f, -0.8f), &h);
    check("(0.6, -0.8): hits the top border at tile (4, 0), SIDE_NS", got && h.map_x == 4 && h.map_y == 0 && h.side == SIDE_NS);
    check("(0.6, -0.8): distance 3.125 (= 2.5 / 0.8)", near(h.distance, 3.125, 1e-4));

    section("the corner tie (map R2)");
    map_load_text(&map, R2);
    got = cast_ray(&map, vec2(4.5f, 4.5f), vec2(0.70710678f, 0.70710678f), &h);
    check("from (4.5, 4.5) diagonally: tile (5, 5)", got && h.map_x == 5 && h.map_y == 5);
    check("... SIDE_EW and distance 0.7071 (y stepped first on the tie)", h.side == SIDE_EW && near(h.distance, 0.70710678, 1e-4));

    section("leaving the map, and a NULL hit");
    map_load_text(&map, OPEN);
    got = cast_ray(&map, vec2(2.5f, 3.5f), vec2(-1.0f, 0.0f), &h);
    check("a ray out through the gap returns false", got == false);
    check("... and stops at the first tile outside: (-1, 3)", h.map_x == -1 && h.map_y == 3);
    map_load_text(&map, R1);
    check("hit may be NULL: still returns true", cast_ray(&map, vec2(2.5f, 3.5f), vec2(1.0f, 0.0f), NULL) == true);
    return finish();
}
