// layout_table.s: turns the struct offsets of YOUR lessons/raycast.inc into a table that
// test_layout.c compares with the real offsetof/sizeof of the C structs. Written for you.
// C sees it as:   extern const int32_t asm_layout[];   (16 numbers, in this order)

        .include "raycast.inc"

        .section __TEXT,__const
        .p2align 2
        .global _asm_layout
_asm_layout:
        .word   MAP_WIDTH, MAP_HEIGHT, MAP_TILES
        .word   VEC2_X, VEC2_Y, VEC2_SIZE
        .word   RAYHIT_DISTANCE, RAYHIT_POINT, RAYHIT_MAP_X, RAYHIT_MAP_Y, RAYHIT_SIDE, RAYHIT_SIZE
        .word   PLAYER_POS, PLAYER_ANGLE
        .word   TILE_WALL, SIDE_NS
