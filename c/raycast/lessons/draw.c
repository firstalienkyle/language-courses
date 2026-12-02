// =====================================================================================
//  draw.c: YOUR FIRST GAME CODE (milestone M1)
// =====================================================================================
//
//  Do the lesson programs m1_1 ... m1_5 first. Then write the four TODO(you) functions
//  below, in order. After each one, run   make test   (inside the raycast folder).
//  When all checks say "ok", run   make run   to see your picture.
//
//  Two more pieces of C you need here:
//
//  ---------------------------------------------------------------------------------
//  HEX NUMBERS AND COLOURS
//  ---------------------------------------------------------------------------------
//
//  0x starts a hexadecimal (base-16) number: digits 0-9, then A=10 ... F=15.
//  0xFF = 15 * 16 + 15 = 255. Two hex digits are exactly one byte (0..255), so a colour
//  is easy to read in hex:
//
//      0x00FF8800
//          ||||'-'-- blue  = 0x00 = 0
//          ||'-'---- green = 0x88 = 136
//          '-'------ red   = 0xFF = 255         -> orange
//
//  rgb(255, 136, 0), below, builds that same number from the three parts.
//
//  ---------------------------------------------------------------------------------
//  VALUES THAT DON'T FIT
//  ---------------------------------------------------------------------------------
//
//  A uint8_t holds 0..255. Put a bigger number in and it WRAPS AROUND: 256 becomes 0,
//  300 becomes 44. For a constant, clang warns you. For a value calculated while the
//  program runs, it can't, so make sure your colour values stay within 0..255.
//
//  A CAST converts a value on purpose:   uint8_t r = (uint8_t)some_int;
//
// =====================================================================================

#include "draw.h"   // quotes = a header from our own folder; < > = from the C library

// The pixel buffer: WIDTH * HEIGHT colours, row by row (lesson m1_4 explains the layout).
// It's a global array: created when the program starts, and it starts out all zeros (black).
uint32_t pixels[WIDTH * HEIGHT];

// Provided: packs three 0..255 values into one 0x00RRGGBB number.
// The << and | operators are explained in M7.
uint32_t rgb(uint8_t r, uint8_t g, uint8_t b) {
    return ((uint32_t)r << 16) | ((uint32_t)g << 8) | (uint32_t)b;
}

// -------------------------------------------------------------------------------------
// TODO(you) 1: put_pixel
//
//   What it must do: store `color` at pixel (x, y), but ONLY if (x, y) is inside the
//   WIDTH x HEIGHT picture. Off-screen points are ignored.
//
//   How to approach it:
//     1. On paper: which x values are inside? Which y values? (WIDTH and HEIGHT are in draw.h.)
//     2. Write one if that checks all four limits.
//     3. Inside it, compute the index of (x, y) and store the colour in pixels[...].
//     4. Delete the (void) line. It only stopped "unused parameter" warnings.
//
//   Check: `make test` shows ok for "sets (5, 7)" and "ignores off-screen points".
//
//   HINT 1 (only read if stuck): this is set_cell from lesson m1_4, with WIDTH/HEIGHT
//          instead of W/H, pixels instead of screen, and a uint32_t colour instead of a char.
//   HINT 2: the shape is
//               if ( <x at least 0> && <x less than WIDTH> && <same for y and HEIGHT> ) {
//                   pixels[ <index> ] = color;
//               }
//   HINT 3: the index is y * WIDTH + x. Use < for the upper limits, not <=: the last
//           column is WIDTH - 1.
// -------------------------------------------------------------------------------------
void put_pixel(int x, int y, uint32_t color) {
    (void)x; (void)y; (void)color;
}

// -------------------------------------------------------------------------------------
// TODO(you) 2: clear
//
//   What it must do: set EVERY pixel to `color`.
//
//   How to approach it:
//     1. How many pixels are there in total?
//     2. You don't need x and y: the array is one long row, so ONE for loop over every
//        index is enough. (Look at fill_all in lesson m1_4.)
//
//   Check: the three "clear" checks show ok.
//
//   HINT 1: valid indexes are 0 ... WIDTH * HEIGHT - 1. Which loop condition stops there?
//   HINT 2: for (int i = 0; i < <number of pixels>; i++) { <set element i> }
// -------------------------------------------------------------------------------------
void clear(uint32_t color) {
    (void)color;
}

// -------------------------------------------------------------------------------------
// TODO(you) 3: fill_gradient
//
//   What it must do: red goes from 0 at the left edge to 255 at the right edge, and blue
//   from 0 at the top edge to 255 at the bottom edge. Green is always 0.
//
//   How to approach it:
//     1. Each pixel's colour depends on WHERE it is, so you need x and y: two loops,
//        y on the outside, x on the inside (lesson m1_2, section 3). Going row by row
//        walks through memory in order, which is faster.
//     2. On paper: at x = 0 red must be 0; at x = WIDTH - 1 (319) red must be 255.
//        Find a formula, then test it with x = 319, remembering that C drops fractions
//        (lesson m1_2, section 1).
//     3. Blue: the same idea with y (0 ... 199).
//     4. Store rgb(red, 0, blue) at (x, y). You can call your own put_pixel.
//
//   Check: the five gradient checks show ok. If only "top-right" and "bottom-right" fail,
//   your edge comes out as 254: look at what you divide by.
//
//   HINT 1: you're scaling a number from 0..319 to 0..255: multiply by 255, divide by 319.
//           In which order?
//   HINT 2: x * 255 / 319 at x = 319 is 81345 / 319 = 255. But 255 / 319 * x is 0 * x = 0.
//           Write 319 as (WIDTH - 1), not as a bare number.
//   HINT 3: for each y from 0 to HEIGHT - 1:
//               for each x from 0 to WIDTH - 1:
//                   red  = x * 255 / (WIDTH - 1)
//                   blue = y * 255 / (HEIGHT - 1)
//                   put_pixel(x, y, rgb(red, 0, blue))
// -------------------------------------------------------------------------------------
void fill_gradient(void) {
}

// -------------------------------------------------------------------------------------
// TODO(you) 4: fill_rect
//
//   What it must do: fill the rectangle with its top-left corner at (x, y), w pixels wide
//   and h pixels tall. Parts outside the picture are skipped. w <= 0 or h <= 0 draws nothing.
//
//   How to approach it:
//     1. On paper, with the test's example fill_rect(10, 20, 5, 3, ...): which columns
//        does it cover? Which rows? How many pixels? (The test expects 15.)
//     2. Two loops, but they START at y and x (not 0) and stop before y + h and x + w.
//        Call the loop variables row and col, so they don't get mixed up with x and y.
//     3. Inside, call put_pixel(col, row, color). It already skips off-screen points, so
//        clipping comes free.
//     4. Think it through: if w is 0, does your inner loop run at all? If h is -3?
//
//   Check: every check shows ok, the last line says "all checks passed", and the
//   sanitizer prints nothing.
//
//   HINT 1: the columns are x, x+1, ..., x+w-1. As a loop: start at x, keep going while < x + w.
//   HINT 2: for (int row = y; row < <end>; row++) {
//               for (int col = x; col < <end>; col++) {
//                   ...
//               }
//           }
// -------------------------------------------------------------------------------------
void fill_rect(int x, int y, int w, int h, uint32_t color) {
    (void)x; (void)y; (void)w; (void)h; (void)color;
}

// =====================================================================================
//  CHECK YOURSELF (we'll go over these after the review)
//    1. pixels has 64,000 elements. Why is sizeof(pixels) 256,000?
//    2. What's wrong with  for (int x = 0; x <= WIDTH; x++)  and what would the sanitizer say?
//    3. Why does  255 / (WIDTH - 1) * x  give no red at all, while  x * 255 / (WIDTH - 1) works?
// =====================================================================================
