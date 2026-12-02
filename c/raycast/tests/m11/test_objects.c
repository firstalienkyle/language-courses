// tests/m11/test_objects.c: checks the M11 map objects ('o') and the depth buffer.
// Run with `make test` (or `make test-m11`). Leak check: make leaks-test_objects

#include <string.h>
#include "map.h"
#include "player.h"
#include "render.h"
#include "test_util.h"
#include "../m8/map_fixture.h"

static const char *const ROOM[] = {
    "########",
    "#P.....#",
    "#..o...#",
    "#....o.#",
    "########",
};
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
static const char *const OPEN[] = {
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
static uint32_t buf[WIDTH * HEIGHT];

int main(void) {
    section("objects in the map ('o')");
    map_init(&map);
    check("map_init: no objects", map.objects == NULL && map.object_count == 0 && map.object_capacity == 0);
    check("a map with two 'o' loads", load_test_map(&map, ROOM, 5) == MAP_OK && map_finish(&map) == MAP_OK);
    check("object_count 2", map.object_count == 2);
    check("objects[0] is the centre of tile (3, 2): (3.5, 2.5)", map.objects != NULL &&
          near(map.objects[0].x, 3.5, 1e-6) && near(map.objects[0].y, 2.5, 1e-6));
    check("objects[1] is (5.5, 3.5)", map.object_count == 2 && near(map.objects[1].x, 5.5, 1e-6) && near(map.objects[1].y, 3.5, 1e-6));
    check("an 'o' tile is floor", map_get(&map, 3, 2) == TILE_FLOOR);
    map_free(&map);
    check("map_free frees the objects too", map.objects == NULL && map.object_count == 0);
    check("the bad-character text mentions o", strstr(map_error_text(MAP_ERR_BAD_CHAR), "o") != NULL);

    section("the depth buffer");
    load_test_map(&map, R1, 12);
    Player p = { { 2.5f, 5.5f }, 0.0f };
    render_frame(buf, &map, &p);
    check("after render_frame: depth_buffer[160] is 7.5 (the wall at x 10)", near(depth_buffer[160], 7.5, 1e-3));
    check("depth_buffer[60] is 7.5 too (perpendicular distance)", near(depth_buffer[60], 7.5, 1e-2));
    load_test_map(&map, OPEN, 12);
    p = (Player){ { 2.5f, 3.5f }, PI };
    render_frame_flat(buf, &map, &p);
    check("facing the gap: depth_buffer[160] is huge (no wall)", depth_buffer[160] >= 1e29f);
    map_free(&map);
    return finish();
}
