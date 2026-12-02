// test_layout.c (A6): the struct offsets you wrote in lessons/raycast.inc against the real
// offsetof / sizeof of your C course's structs.
//
// The numbers come out of tests/a6/layout_table.s, which only includes raycast.inc and lists
// the 16 names. A line says  "RayHit.point offset  expected 4, got 0"  when your .equ is wrong.
// (All 0 means you haven't replaced the TODO values yet.)

#include <stddef.h>
#include <stdint.h>

#include "asm_test.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "vec2.h"

extern const int32_t asm_layout[];

int main(void) {
    const struct {
        const char *name;
        long expected;
    } table[16] = {
        {"Map.width offset", (long)offsetof(Map, width)},
        {"Map.height offset", (long)offsetof(Map, height)},
        {"Map.tiles offset", (long)offsetof(Map, tiles)},
        {"Vec2.x offset", (long)offsetof(Vec2, x)},
        {"Vec2.y offset", (long)offsetof(Vec2, y)},
        {"Vec2 size", (long)sizeof(Vec2)},
        {"RayHit.distance offset", (long)offsetof(RayHit, distance)},
        {"RayHit.point offset", (long)offsetof(RayHit, point)},
        {"RayHit.map_x offset", (long)offsetof(RayHit, map_x)},
        {"RayHit.map_y offset", (long)offsetof(RayHit, map_y)},
        {"RayHit.side offset", (long)offsetof(RayHit, side)},
        {"RayHit size", (long)sizeof(RayHit)},
        {"Player.pos offset", (long)offsetof(Player, pos)},
        {"Player.angle offset", (long)offsetof(Player, angle)},
        {"TILE_WALL value", (long)TILE_WALL},
        {"SIDE_NS value", (long)SIDE_NS},
    };
    printf("struct offsets of lessons/raycast.inc\n");
    for (int i = 0; i < 16; i++) {
        check_long(table[i].name, table[i].expected, asm_layout[i]);
    }
    return finish();
}
