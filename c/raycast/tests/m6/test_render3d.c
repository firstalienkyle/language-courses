// tests/m6/test_render3d.c: checks wall_line_height in render.c (M6).
// Run with `make test`. Watch for sanitizer reports: these checks use distance 0 on purpose.

#include "render.h"
#include "test_util.h"

int main(void) {
    section("wall_line_height");
    check("1.0 -> 240", wall_line_height(1.0f) == 240);
    check("2.0 -> 120", wall_line_height(2.0f) == 120);
    check("0.5 -> 480", wall_line_height(0.5f) == 480);
    check("7.5 -> 32", wall_line_height(7.5f) == 32);
    check("1000 -> 0", wall_line_height(1000.0f) == 0);
    check("0.1 -> 1600 (MAX_LINE_HEIGHT)", wall_line_height(0.1f) == MAX_LINE_HEIGHT);
    check("distance 0 is capped: 1600", wall_line_height(0.0f) == MAX_LINE_HEIGHT);
    check("a negative distance is capped too: 1600", wall_line_height(-1.0f) == MAX_LINE_HEIGHT);

    return finish();
}
