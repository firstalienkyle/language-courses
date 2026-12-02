// tests/m8/test_sliding.c: the sliding checks of M7, on a heap map (M8).
// (so you slide along walls), and you stay PLAYER_RADIUS away from them. Run with `make test`.

#include "map.h"
#include "player.h"
#include "test_util.h"
#include "map_fixture.h"

// T1: a border of walls, floor inside.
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

int main(void) {
    load_test_map(&map, T1, 12);

    section("player_update: sliding and the radius (map T1)");
    check("PLAYER_RADIUS is 0.2", near(PLAYER_RADIUS, 0.2, 1e-6));

    Player p = { { 2.5f, 3.5f }, 0.0f };
    bool blocked = player_update(&p, &map, (PlayerInput){ 1, 0, 0 }, 0.1f);
    check("a free move is unchanged: (2.8, 3.5), returns false",
          near(p.pos.x, 2.8, 1e-4) && near(p.pos.y, 3.5, 1e-4) && blocked == false);

    p = (Player){ { 2.5f, 1.3f }, -PI / 4 };
    blocked = player_update(&p, &map, (PlayerInput){ 1, 0, 0 }, 0.1f);
    check("north-east into the north wall: x still moves to 2.7121", near(p.pos.x, 2.7121, 1e-3));
    check("... y stays 1.3 (slides along the wall)", p.pos.y == 1.3f);
    check("... and it returns true (something was in the way)", blocked == true);

    p = (Player){ { 3.5f, 5.5f }, PI };
    for (int i = 0; i < 20; i++) {
        player_update(&p, &map, (PlayerInput){ 1, 0, 0 }, 0.1f);
    }
    check("walking west into the wall for 2 s: stops at least the radius away (x >= 1.2)", p.pos.x >= 1.2f);
    check("... and not far from it (x < 1.5)", p.pos.x < 1.5f);
    check("... y unchanged", near(p.pos.y, 5.5, 1e-4));
    map_free(&map);
    return finish();
}
