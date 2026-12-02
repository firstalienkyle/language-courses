// tests/m4/test_input.c: checks input.c (M4: the M2 checks, now in their own module).
// Run with `make test` (or `make test-m4`). delta_time and key_pressed_edge remember earlier
// calls, so the checks below call them in a fixed order.
// needs: INPUT_H

#include "input.h"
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
    return finish();
}
