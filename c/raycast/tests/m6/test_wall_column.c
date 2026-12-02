// tests/m6/test_wall_column.c: checks draw_wall_column in draw.c (M6). Run with `make test`.
// It draws into its own buffer `other`, so it can also check that the global pixels stay untouched.

#include "draw.h"
#include "test_util.h"

static uint32_t other[WIDTH * HEIGHT];

int main(void) {
    const uint32_t c = 0xABCDEF;
    clear(0);

    section("draw_wall_column: the slice is centred");
    fill_buffer(other, 0);
    draw_wall_column(other, 10, 100, c);
    check("x 10, height 100: 100 pixels", count_color(other, c) == 100);
    check("... rows 50 to 149 of column 10", at(other, 10, 50) == c && at(other, 10, 149) == c);
    check("... (10, 49) and (10, 150) untouched", at(other, 10, 49) == 0 && at(other, 10, 150) == 0);
    check("... column 11 untouched", at(other, 11, 100) == 0);
    fill_buffer(other, 0);
    draw_wall_column(other, 10, 101, c);
    check("odd height 101: rows 49 to 149, 101 pixels", count_color(other, c) == 101 && at(other, 10, 49) == c && at(other, 10, 149) == c);

    section("draw_wall_column: clipping (watch for a sanitizer report)");
    fill_buffer(other, 0);
    draw_wall_column(other, 10, 1000, c);
    check("taller than the screen (1000): exactly 200 pixels", count_color(other, c) == 200);
    fill_buffer(other, 0);
    draw_wall_column(other, 10, 0, c);
    draw_wall_column(other, 10, -5, c);
    check("height 0 and -5: nothing", count_color(other, c) == 0);
    draw_wall_column(other, -1, 100, c);
    draw_wall_column(other, 320, 100, c);
    check("x -1 and x 320: nothing", count_color(other, c) == 0);
    draw_wall_column(other, 0, 200, c);
    check("x 0, height 200: the whole first column", count_color(other, c) == 200 && at(other, 0, 0) == c && at(other, 0, 199) == c);
    fill_buffer(other, 0);
    draw_wall_column(other, 319, 200, c);
    check("x 319: the last column, down to (319, 199)", at(other, 319, 199) == c && at(other, 319, 0) == c);
    check("draws into buf, not into pixels", count_color(pixels, c) == 0);
    return finish();
}
