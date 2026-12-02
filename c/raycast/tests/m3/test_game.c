// tests/m3/test_game.c: checks game.c for M3 (the top-down map), without opening a window.
// Run with `make test` (or `make test-m3`).

#include <string.h>
#include "draw.h"
#include "game.h"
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

static struct timespec ts(long sec, long nsec) {
    struct timespec t;
    t.tv_sec = sec;
    t.tv_nsec = nsec;
    return t;
}

static void set_player(float x, float y, float angle) {
    player.pos.x = x;
    player.pos.y = y;
    player.angle = angle;
}

static bool player_at(float x, float y) {
    return near(player.pos.x, x, 1e-4) && near(player.pos.y, y, 1e-4);
}

int main(void) {
    section("the M2 helpers (still in game.c)");
    check("seconds_between borrow", near(seconds_between(ts(1, 500000000), ts(2, 0)), 0.5, 1e-9));
    check("delta_time first call is 0", delta_time(ts(10, 0)) == 0.0f);
    check("delta_time clamped to MAX_DT", near(delta_time(ts(12, 0)), MAX_DT, 1e-6));
    check("input_axis(true, false) -> -1", input_axis(true, false) == -1);
    check("key_pressed_edge press, then held", key_pressed_edge(KEY_SPACE, true) && !key_pressed_edge(KEY_SPACE, true));
    check("palette_color(1) yellow", palette_color(1) == 0xFFFF00);

    section("text_length");
    check("\"\" -> 0", text_length("", 21) == 0);
    check("\"#\" -> 1", text_length("#", 21) == 1);
    check("20 '#' -> 20", text_length(T1[0], 21) == 20);
    const char abc[4] = { 'a', 'b', '\0', 'c' };
    check("{'a','b','\\0','c'} -> 2", text_length(abc, 4) == 2);
    const char five[5] = { 'x', 'x', 'x', 'x', 'x' };
    check("five 'x' with no '\\0', max 5 -> 5 (stops at max)", text_length(five, 5) == 5);

    section("map_load_text and map_get (map T1)");
    check("T1 loads: MAP_OK", map_load_text(T1) == MAP_OK);
    check("map.width 20, map.height 12", map.width == 20 && map.height == 12);
    check("start is the centre of the P tile (2.5, 3.5)", near(map.start.x, 2.5, 1e-6) && near(map.start.y, 3.5, 1e-6));
    check("(0, 0) is a wall", map_get(0, 0) == TILE_WALL);
    check("P is floor: (2, 3)", map_get(2, 3) == TILE_FLOOR);
    check("(5, 5) is floor", map_get(5, 5) == TILE_FLOOR);
    check("(19, 11) is a wall", map_get(19, 11) == TILE_WALL);
    check("outside is wall: (-1, 5)", map_get(-1, 5) == TILE_WALL);
    check("outside is wall: (20, 0)", map_get(20, 0) == TILE_WALL);
    check("outside is wall: (5, 12)", map_get(5, 12) == TILE_WALL);
    check("TILE_FLOOR is 0", TILE_FLOOR == 0);

    section("map_load_text errors");
    check("a short row: MAP_ERR_ROW_LENGTH", map_load_text(SHORT) == MAP_ERR_ROW_LENGTH);
    char grid[MAP_H][MAP_W + 1];
    memcpy(grid, T1, sizeof grid);
    grid[5][MAP_W] = '#';   // row 5 now has 21 '#'-or-'.' characters and no '\0'
    check("unterminated row: MAP_ERR_ROW_LENGTH", map_load_text((const char (*)[MAP_W + 1])grid) == MAP_ERR_ROW_LENGTH);
    check("an X: MAP_ERR_BAD_CHAR", map_load_text(BADCHAR) == MAP_ERR_BAD_CHAR);
    check("no P: MAP_ERR_NO_START", map_load_text(NOSTART) == MAP_ERR_NO_START);
    check("two P: MAP_ERR_MANY_STARTS", map_load_text(TWOSTARTS) == MAP_ERR_MANY_STARTS);

    section("map_is_wall (map T2)");
    check("T2 loads", map_load_text(T2) == MAP_OK);
    check("(2.5, 3.5) is floor", map_is_wall(2.5f, 3.5f) == false);
    check("(0.5, 0.5) is a wall", map_is_wall(0.5f, 0.5f) == true);
    check("(0.5, 3.5) is floor (the gap)", map_is_wall(0.5f, 3.5f) == false);
    check("left of the map is wall: (-0.5, 3.5)", map_is_wall(-0.5f, 3.5f) == true);

    section("player_update (map T1)");
    map_load_text(T1);
    set_player(2.5f, 3.5f, 0.0f);
    bool blocked = player_update((PlayerInput){ 1, 0, 0 }, 0.1f);
    check("forward at angle 0 for 0.1 s: (2.8, 3.5)", player_at(2.8f, 3.5f));
    check("... and it returns false (nothing blocked)", blocked == false);
    set_player(2.5f, 3.5f, 0.0f);
    player_update((PlayerInput){ 0, 1, 0 }, 0.1f);
    check("strafe right is +y at angle 0: (2.5, 3.8)", player_at(2.5f, 3.8f));
    set_player(5.5f, 5.5f, PI / 2);
    player_update((PlayerInput){ 1, 0, 0 }, 0.1f);
    check("forward at 90 degrees goes down the screen: (5.5, 5.8)", player_at(5.5f, 5.8f));
    set_player(5.5f, 5.5f, 0.0f);
    player_update((PlayerInput){ 0, 0, 1 }, 0.2f);
    check("turn right for 0.2 s: angle 0.5", near(player.angle, 0.5, 1e-4));
    set_player(5.5f, 5.5f, 6.2f);
    player_update((PlayerInput){ 0, 0, 1 }, 0.1f);
    check("wraps past 2 pi: 6.2 + 0.25 -> 0.1668", near(player.angle, 0.1668, 1e-3));
    set_player(5.5f, 5.5f, 0.1f);
    player_update((PlayerInput){ 0, 0, -1 }, 0.1f);
    check("wraps below 0: 0.1 - 0.25 -> 6.1332", near(player.angle, 6.1332, 1e-3));
    set_player(1.5f, 1.5f, PI);
    blocked = player_update((PlayerInput){ 1, 0, 0 }, 0.2f);
    check("wall blocks: stays at (1.5, 1.5)", player_at(1.5f, 1.5f));
    check("... and it returns true", blocked == true);
    set_player(2.5f, 3.5f, 1.0f);
    player_update((PlayerInput){ 1, 1, 1 }, 0.0f);
    check("dt 0: no change", player_at(2.5f, 3.5f) && near(player.angle, 1.0, 1e-6));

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

    return finish();
}
