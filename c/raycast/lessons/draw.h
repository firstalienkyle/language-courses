// draw.h: drawing into the pixel buffer.
//
// A header file lists what another .c file offers (names and types, no bodies), so any
// file that #includes it can call those functions. You'll write your own headers in M4.

#ifndef DRAW_H
#define DRAW_H

#include <stdint.h>   // uint8_t (0..255), uint32_t (0..4294967295)

// The size of the picture in pixels. #define makes a name the compiler replaces
// with the value before compiling, like a search-and-replace.
#define WIDTH  320
#define HEIGHT 200

// The pixel buffer: WIDTH * HEIGHT colours, stored row by row, top row first.
// Pixel (x, y) lives at pixels[y * WIDTH + x]. Each colour is 0x00RRGGBB.
// "extern" means: this array exists, but it is created in draw.c, not here.
extern uint32_t pixels[WIDTH * HEIGHT];

// Builds a colour from red, green and blue amounts (each 0..255).
uint32_t rgb(uint8_t r, uint8_t g, uint8_t b);

// Sets one pixel. Does nothing if (x, y) is outside the picture.
void put_pixel(int x, int y, uint32_t color);

// Sets every pixel to `color`.
void clear(uint32_t color);

// Red grows from 0 at the left edge to 255 at the right edge.
// Blue grows from 0 at the top edge to 255 at the bottom edge. Green stays 0.
void fill_gradient(void);

// Fills the rectangle with its top-left corner at (x, y), w pixels wide and h tall.
// Only the part inside the picture is drawn. w <= 0 or h <= 0 draws nothing.
void fill_rect(int x, int y, int w, int h, uint32_t color);

#endif
