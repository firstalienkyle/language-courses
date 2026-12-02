// tests/m2/test_game.c: checks game.c for M2 (the moving square), without opening a window.
// Run with `make test` (or `make test-m2`). The order matters: delta_time and
// key_pressed_edge remember earlier calls, so the checks below call them in a fixed order.

#include "draw.h"
#include "game.h"
#include "test_util.h"

static struct timespec ts(long sec, long nsec) {
    struct timespec t;
    t.tv_sec = sec;
    t.tv_nsec = nsec;
    return t;
}

int main(void) {
    section("seconds_between");
    check("0.25 s", near(seconds_between(ts(100, 0), ts(100, 250000000)), 0.25, 1e-9));
    check("borrow: {1, 500000000} -> {2, 0} is 0.5 s", near(seconds_between(ts(1, 500000000), ts(2, 0)), 0.5, 1e-9));
    check("large tv_sec", near(seconds_between(ts(1700000000, 999999999), ts(1700000001, 16666666)), 0.016666667, 1e-6));

    section("delta_time (called in this order)");
    check("first call is 0", delta_time(ts(10, 0)) == 0.0f);
    check("16 ms later: 0.016", near(delta_time(ts(10, 16000000)), 0.016, 1e-6));
    check("2 s later: clamped to MAX_DT", near(delta_time(ts(12, 16000000)), MAX_DT, 1e-6));
    check("clock went backwards: 0", delta_time(ts(11, 0)) == 0.0f);

    section("input_axis");
    check("(false, false) -> 0", input_axis(false, false) == 0);
    check("(true, false) -> -1", input_axis(true, false) == -1);
    check("(false, true) -> 1", input_axis(false, true) == 1);
    check("(true, true) -> 0", input_axis(true, true) == 0);

    section("key_pressed_edge (called in this order)");
    check("press", key_pressed_edge(KEY_SPACE, true) == true);
    check("held", key_pressed_edge(KEY_SPACE, true) == false);
    check("other key independent", key_pressed_edge(KEY_M, true) == true);
    check("release", key_pressed_edge(KEY_SPACE, false) == false);
    check("press again", key_pressed_edge(KEY_SPACE, true) == true);

    section("square_update");
    square_x = 100.0f;
    square_y = 100.0f;
    square_update(0.5f, 1, 0);
    check("0.5 s right: x 160", near(square_x, 160.0, 1e-4) && near(square_y, 100.0, 1e-4));
    square_update(0.25f, 0, -1);
    check("0.25 s up: y 70", near(square_x, 160.0, 1e-4) && near(square_y, 70.0, 1e-4));
    square_x = 0.0f;
    for (int i = 0; i < 60; i++) square_update(1 / 60.0f, 1, 0);
    float after60 = square_x;
    square_x = 0.0f;
    for (int i = 0; i < 30; i++) square_update(1 / 30.0f, 1, 0);
    float after30 = square_x;
    check("60 steps of 1/60 s: 120 px", near(after60, 120.0, 0.01));
    check("30 steps of 1/30 s: 120 px", near(after30, 120.0, 0.01));
    square_x = 290.0f;
    square_update(0.1f, 1, 0);
    check("stops exactly at the right edge (x = 300)", square_x == 300.0f);
    square_x = 5.0f;
    square_update(0.1f, -1, 0);
    check("stops exactly at the left edge (x = 0)", square_x == 0.0f);
    square_y = 175.0f;
    square_update(0.1f, 0, 1);
    check("stops exactly at the bottom edge (y = 180)", square_y == 180.0f);

    section("palette_color");
    check("0 white 0xFFFFFF", palette_color(0) == 0xFFFFFF);
    check("1 yellow 0xFFFF00", palette_color(1) == 0xFFFF00);
    check("2 cyan 0x00FFFF", palette_color(2) == 0x00FFFF);
    check("3 green 0x00FF00", palette_color(3) == 0x00FF00);
    check("4 magenta 0xFF00FF", palette_color(4) == 0xFF00FF);
    check("-1 magenta 0xFF00FF", palette_color(-1) == 0xFF00FF);

    return finish();
}
