// tests/m5/test_draw_line.c: checks draw_line in draw.c (M5). Run with `make test`.

#include "draw.h"
#include "test_util.h"

int main(void) {
    section("draw_line");
    clear(0);
    draw_line(0, 0, 10, 0, 0xFFFFFF);
    check("(0, 0) to (10, 0): 11 pixels (both ends included)", count_color(pixels, 0xFFFFFF) == 11);
    clear(0);
    draw_line(3, 3, 3, 3, 0xFFFFFF);
    check("(3, 3) to (3, 3): exactly 1 pixel", count_color(pixels, 0xFFFFFF) == 1 && at(pixels, 3, 3) == 0xFFFFFF);
    clear(0);
    draw_line(0, 0, 5, 5, 0xFFFFFF);
    check("(0, 0) to (5, 5): 6 pixels, (3, 3) among them", count_color(pixels, 0xFFFFFF) == 6 && at(pixels, 3, 3) == 0xFFFFFF);
    clear(0);
    draw_line(10, 10, 0, 0, 0xFFFFFF);
    check("reversed (10, 10) to (0, 0): 11 pixels, (5, 5) among them", count_color(pixels, 0xFFFFFF) == 11 && at(pixels, 5, 5) == 0xFFFFFF);
    clear(0);
    draw_line(0, 0, 9, 3, 0xFFFFFF);
    check("(0, 0) to (9, 3): 10 pixels, one per column", count_color(pixels, 0xFFFFFF) == 10 && at(pixels, 9, 3) == 0xFFFFFF);
    clear(0);
    draw_line(-10, 100, 330, 100, 0xFFFFFF);
    check("(-10, 100) to (330, 100): clipped to exactly 320 pixels", count_color(pixels, 0xFFFFFF) == 320);
    return finish();
}
