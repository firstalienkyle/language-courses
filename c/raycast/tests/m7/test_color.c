// tests/m7/test_color.c: checks color.c (M7: bits, wrap-around, the union).
// Run with `make test` (or `make test-m7`).

#include "color.h"
#include "test_util.h"

int main(void) {
    section("color_r, color_g, color_b");
    check("color_r(0x123456) -> 0x12", color_r(0x123456) == 0x12);
    check("color_g(0x123456) -> 0x34", color_g(0x123456) == 0x34);
    check("color_b(0x123456) -> 0x56", color_b(0x123456) == 0x56);
    check("color_r(0xFF000000) -> 0 (ignores the top byte)", color_r(0xFF000000) == 0);

    section("shade_color");
    check("factor 256 gives the colour back: 0xFF8040", shade_color(0xFF8040, 256) == 0xFF8040);
    check("factor 128 halves: 0xFF8040 -> 0x7F4020", shade_color(0xFF8040, 128) == 0x7F4020);
    check("factor 0 is black", shade_color(0xFF8040, 0) == 0);
    check("factor 255 on white: 0xFEFEFE", shade_color(0xFFFFFF, 255) == 0xFEFEFE);
    check("the top byte is cleared: 0xAB123456 -> 0x123456", shade_color(0xAB123456, 256) == 0x123456);

    section("invert_color");
    check("black -> white", invert_color(0x000000) == 0xFFFFFF);
    check("0x123456 -> 0xEDCBA9", invert_color(0x123456) == 0xEDCBA9);
    check("twice gives it back: 0xABCDEF", invert_color(invert_color(0xABCDEF)) == 0xABCDEF);
    check("the top byte stays 0: 0xFF000000 -> 0xFFFFFF", invert_color(0xFF000000) == 0xFFFFFF);

    section("add_color_sat");
    check("0x10FF80 + 0x10FF80 -> 0x20FFFF", add_color_sat(0x10FF80, 0x10FF80) == 0x20FFFF);
    check("200 + 100 red is 255, not 44: 0xFF0000", add_color_sat(0xC80000, 0x640000) == 0xFF0000);
    check("0 + 0x123456 -> 0x123456", add_color_sat(0, 0x123456) == 0x123456);

    section("ColorBytes and color_byte (this Mac is little-endian)");
    check("sizeof(ColorBytes) is 4", sizeof(ColorBytes) == 4);
    check("byte 0 of 0x00112233 is 0x33 (the lowest byte comes first)", color_byte(0x00112233, 0) == 0x33);
    check("byte 1 is 0x22", color_byte(0x00112233, 1) == 0x22);
    check("byte 2 is 0x11", color_byte(0x00112233, 2) == 0x11);
    check("byte 3 is 0x00", color_byte(0x00112233, 3) == 0x00);
    return finish();
}
