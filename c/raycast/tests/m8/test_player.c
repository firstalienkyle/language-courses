// tests/m8/test_player.c: the player checks of M5, on a heap map (M8).
// Run with `make test` (or `make test-m4`).

#include "map.h"
#include "player.h"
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
static Map map;
static Player player;

static void set_player(float x, float y, float angle) {
    player.pos.x = x;
    player.pos.y = y;
    player.angle = angle;
}

static bool player_at(float x, float y) {
    return near(player.pos.x, x, 1e-4) && near(player.pos.y, y, 1e-4);
}

int main(void) {
    section("player_update (map T1)");
    load_test_map(&map, T1, 12);
    set_player(2.5f, 3.5f, 0.0f);
    bool blocked = player_update(&player, &map, (PlayerInput){ 1, 0, 0 }, 0.1f);
    check("forward at angle 0 for 0.1 s: (2.8, 3.5)", player_at(2.8f, 3.5f));
    check("... and it returns false (nothing blocked)", blocked == false);
    set_player(2.5f, 3.5f, 0.0f);
    player_update(&player, &map, (PlayerInput){ 0, 1, 0 }, 0.1f);
    check("strafe right is +y at angle 0: (2.5, 3.8)", player_at(2.5f, 3.8f));
    set_player(5.5f, 5.5f, PI / 2);
    player_update(&player, &map, (PlayerInput){ 1, 0, 0 }, 0.1f);
    check("forward at 90 degrees goes down the screen: (5.5, 5.8)", player_at(5.5f, 5.8f));
    set_player(5.5f, 5.5f, 0.0f);
    player_update(&player, &map, (PlayerInput){ 0, 0, 1 }, 0.2f);
    check("turn right for 0.2 s: angle 0.5", near(player.angle, 0.5, 1e-4));
    set_player(5.5f, 5.5f, 6.2f);
    player_update(&player, &map, (PlayerInput){ 0, 0, 1 }, 0.1f);
    check("wraps past 2 pi: 6.2 + 0.25 -> 0.1668", near(player.angle, 0.1668, 1e-3));
    set_player(5.5f, 5.5f, 0.1f);
    player_update(&player, &map, (PlayerInput){ 0, 0, -1 }, 0.1f);
    check("wraps below 0: 0.1 - 0.25 -> 6.1332", near(player.angle, 6.1332, 1e-3));
    set_player(1.5f, 1.5f, PI);
    blocked = player_update(&player, &map, (PlayerInput){ 1, 0, 0 }, 0.2f);
    check("wall blocks: stays at (1.5, 1.5)", player_at(1.5f, 1.5f));
    check("... and it returns true", blocked == true);
    set_player(2.5f, 3.5f, 1.0f);
    player_update(&player, &map, (PlayerInput){ 1, 1, 1 }, 0.0f);
    check("dt 0: no change", player_at(2.5f, 3.5f) && near(player.angle, 1.0, 1e-6));


    section("pointers: only the pointed-to player moves");
    Player a = { { 2.5f, 3.5f }, 0.0f };
    Player b = a;
    player_update(&a, &map, (PlayerInput){ 1, 0, 0 }, 0.1f);
    check("a moved forward to x 2.8", near(a.pos.x, 2.8, 1e-4));
    check("b (a copy made before) is still at x 2.5", b.pos.x == 2.5f);
    map_free(&map);
    return finish();
}
