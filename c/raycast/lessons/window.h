// window.h: the only doorway between your C code and macOS.
//
// You don't need to know how window.c works yet (you'll rewrite it yourself in M12).
// You only need these three functions and the Key list.

#ifndef WINDOW_H   // "include guard": stops this file being pasted in twice (explained in M4)
#define WINDOW_H

#include <stdbool.h>   // bool, true, false
#include <stdint.h>    // uint32_t: an unsigned integer that is exactly 32 bits

// Keys the game can ask about. An enum gives names to the numbers 0, 1, 2, ...
typedef enum {
    KEY_W, KEY_A, KEY_S, KEY_D,
    KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT,
    KEY_SPACE, KEY_TAB, KEY_M, KEY_ESCAPE, KEY_F12,
    KEY_O, KEY_N, KEY_Q, KEY_E,
    KEY_COUNT         // not a key: it equals the number of keys above
} Key;

// Opens a window that shows a width x height image, each pixel drawn as a
// scale x scale block. Returns false if the window couldn't be created.
bool window_open(const char *title, int width, int height, int scale);

// Shows `pixels` (width * height colours, row by row, each 0x00RRGGBB),
// handles keyboard and mouse events, and waits so the game runs at about 60 fps.
// Returns false once the window has been closed.
bool window_frame(const uint32_t *pixels);

// true while `key` is held down.
bool window_key_down(Key key);

#endif
