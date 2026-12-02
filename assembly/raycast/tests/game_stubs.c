// game_stubs.c: do-nothing stand-ins for the window functions, linked into the game TESTS
// only (not into the game). The tests link your C course's library files without main.c and
// window.c; if one of those files mentions a window_* function, these keep the linker happy.
// They are "weak": a real definition, if one is linked, wins.

#include <stdbool.h>
#include <stdint.h>

#include "window.h"

__attribute__((weak)) bool window_open(const char *title, int width, int height, int scale) {
    (void)title; (void)width; (void)height; (void)scale;
    return false;
}

__attribute__((weak)) bool window_frame(const uint32_t *frame) {
    (void)frame;
    return false;
}

__attribute__((weak)) bool window_key_down(Key key) {
    (void)key;
    return false;
}
