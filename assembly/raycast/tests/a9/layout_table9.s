// layout_table9.s: turns the six texture offsets of YOUR lessons/raycast.inc into a table that
// test_layout9.c compares with the real offsetof/sizeof of the C structs. Written for you.
// C sees it as:   extern const int32_t asm_layout9[];   (6 numbers, in this order)

        .include "raycast.inc"

        .section __TEXT,__const
        .p2align 2
        .global _asm_layout9
_asm_layout9:
        .word   TEXTURE_WIDTH, TEXTURE_HEIGHT, TEXTURE_PIXELS, TEXTURE_SIZE
        .word   TEXSET_ITEMS, TEXSET_COUNT
