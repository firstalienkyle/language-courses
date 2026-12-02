// test_color.c (A4): your four colour functions against a simple C answer key, on fixed edge
// cases and on 10000 pseudo-random inputs (the same ones every run).

#include "asm.h"
#include "asm_test.h"

// ---- the answer key (plain C, the same rules as your C course's draw.c / color.c)
static uint32_t ref_rgb(uint8_t r, uint8_t g, uint8_t b) {
    return ((uint32_t)r << 16) | ((uint32_t)g << 8) | b;
}
static uint32_t ref_shade(uint32_t c, uint32_t f) {
    uint32_t r = ((c >> 16) & 0xFF) * f >> 8;
    uint32_t g = ((c >> 8) & 0xFF) * f >> 8;
    uint32_t b = (c & 0xFF) * f >> 8;
    return (r << 16) | (g << 8) | b;
}
static uint8_t ref_byte(uint32_t c, int index) {
    return (uint8_t)(c >> (8 * index));   // little-endian: memory index 0 = lowest byte
}
static uint32_t ref_add_sat(uint32_t a, uint32_t b) {
    uint32_t out = 0;
    for (int shift = 0; shift <= 16; shift += 8) {
        uint32_t s = ((a >> shift) & 0xFF) + ((b >> shift) & 0xFF);
        out |= (s > 255 ? 255 : s) << shift;
    }
    return out;
}

// xorshift32: a tiny pseudo-random generator with a fixed start, so every run is the same.
static uint32_t state = 0x12345678;
static uint32_t next_random(void) {
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    return state;
}

int main(void) {
    printf("asm_rgb\n");
    check_u32("rgb(0, 0, 0)", 0x000000, asm_rgb(0, 0, 0));
    check_u32("rgb(255, 255, 255)", 0xFFFFFF, asm_rgb(255, 255, 255));
    check_u32("rgb(0x12, 0x34, 0x56)", 0x123456, asm_rgb(0x12, 0x34, 0x56));
    check_u32("rgb(255, 0, 0)", 0xFF0000, asm_rgb(255, 0, 0));

    printf("asm_shade_color\n");
    check_u32("shade_color factor 256 (unchanged)", 0x123456, asm_shade_color(0x123456, 256));
    check_u32("shade_color factor 0", 0x000000, asm_shade_color(0x123456, 0));
    check_u32("shade_color(0xFFFFFF, 255)", 0xFEFEFE, asm_shade_color(0xFFFFFF, 255));
    check_u32("shade_color(0x808080, 128)", 0x404040, asm_shade_color(0x808080, 128));
    check_u32("shade_color(0x123456, 1)", 0x000000, asm_shade_color(0x123456, 1));
    check_u32("shade_color(0xFF00FF, 129)", 0x800080, asm_shade_color(0xFF00FF, 129));
    check_u32("shade_color input top byte", 0x123456, asm_shade_color(0xFF123456, 256));

    printf("asm_color_byte\n");
    check_u32("color_byte(0x00112233, 0) (blue first)", 0x33, asm_color_byte(0x00112233, 0));
    check_u32("color_byte(0x00112233, 1)", 0x22, asm_color_byte(0x00112233, 1));
    check_u32("color_byte(0x00112233, 2)", 0x11, asm_color_byte(0x00112233, 2));
    check_u32("color_byte(0x00112233, 3)", 0x00, asm_color_byte(0x00112233, 3));
    check_u32("color_byte(0xAABBCCDD, 3)", 0xAA, asm_color_byte(0xAABBCCDD, 3));

    printf("asm_add_color_sat\n");
    check_u32("add_color_sat(0, 0)", 0x000000, asm_add_color_sat(0, 0));
    check_u32("add_color_sat(0xF0F0F0, 0x202020)", 0xFFFFFF, asm_add_color_sat(0xF0F0F0, 0x202020));
    check_u32("add_color_sat only green clamps", 0x20FF20, asm_add_color_sat(0x10F010, 0x101010));
    check_u32("add_color_sat(0x7F7F7F, 0x808080)", 0xFFFFFF, asm_add_color_sat(0x7F7F7F, 0x808080));
    check_u32("add_color_sat input top byte", 0x000000, asm_add_color_sat(0xFF000000, 0));

    printf("10000 random inputs\n");
    // Each function reports only its FIRST wrong answer, with the inputs that caused it.
    int bad_rgb = 0, bad_shade = 0, bad_byte = 0, bad_add = 0;
    for (int i = 0; i < 10000; i++) {
        uint32_t a = next_random(), b = next_random(), f = next_random() % 257;
        uint8_t r = (uint8_t)a, g = (uint8_t)(a >> 8), bl = (uint8_t)(a >> 16);
        int index = (int)(b & 3);
        if (!bad_rgb && asm_rgb(r, g, bl) != ref_rgb(r, g, bl)) {
            printf("  FAIL  rgb(0x%02X, 0x%02X, 0x%02X): expected 0x%06X, got 0x%08X\n",
                   r, g, bl, ref_rgb(r, g, bl), asm_rgb(r, g, bl));
            bad_rgb = 1;
        }
        if (!bad_shade && asm_shade_color(a, f) != ref_shade(a, f)) {
            printf("  FAIL  shade_color(0x%08X, %u): expected 0x%06X, got 0x%08X\n",
                   a, f, ref_shade(a, f), asm_shade_color(a, f));
            bad_shade = 1;
        }
        if (!bad_byte && asm_color_byte(a, index) != ref_byte(a, index)) {
            printf("  FAIL  color_byte(0x%08X, %d): expected 0x%02X, got 0x%02X\n",
                   a, index, ref_byte(a, index), asm_color_byte(a, index));
            bad_byte = 1;
        }
        if (!bad_add && asm_add_color_sat(a, b) != ref_add_sat(a, b)) {
            printf("  FAIL  add_color_sat(0x%08X, 0x%08X): expected 0x%06X, got 0x%08X\n",
                   a, b, ref_add_sat(a, b), asm_add_color_sat(a, b));
            bad_add = 1;
        }
    }
    check("rgb random", !bad_rgb);
    check("shade_color random", !bad_shade);
    check("color_byte random", !bad_byte);
    check("add_color_sat random", !bad_add);
    return finish();
}
