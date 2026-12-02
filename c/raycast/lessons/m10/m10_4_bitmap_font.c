// =====================================================================================
//  LESSON M10.4: drawing text with a bitmap font
//  Run it:  make m10_4_bitmap_font          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A LETTER IS A SMALL GRID OF ON/OFF PIXELS
//  ---------------------------------------------------------------------------------
//
//  M10's font (font.c, written for you) stores each character as 7 bytes, one per row.
//  Only the lowest 5 bits of each byte are used; bit 4 is the LEFTMOST column:
//
//      'T':  0x1F   1 1 1 1 1    # # # # #
//            0x04   0 0 1 0 0    . . # . .
//            0x04   0 0 1 0 0    . . # . .       column:  0 1 2 3 4
//            ...                                 bit:     4 3 2 1 0
//
//  Is pixel (col, row) on?    (rows[row] >> (4 - col)) & 1      (lesson m7_1: shift, mask)
//
//  Drawing a character at (x, y): for every row and column whose bit is 1, set pixel
//  (x + col, y + row). Characters are 5 wide, plus 1 empty column between them: the next
//  character starts 6 pixels to the right.
//
//  At the screen edge, skip the pixels that are outside (as put_pixel does): a character at
//  x = 318 shows only its first two columns.
//
// =====================================================================================
//  THE CODE (it prints with # and . to the terminal instead of drawing pixels)
// =====================================================================================

#include <stdint.h>
#include <stdio.h>

// A 3-letter mini font, the same format as font.c.
static const uint8_t GLYPH_H[7] = { 0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11 };
static const uint8_t GLYPH_I[7] = { 0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E };
static const uint8_t GLYPH_T[7] = { 0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04 };

// Prints one glyph as 7 lines of # and .
static void print_glyph(const uint8_t rows[7]) {
    for (int row = 0; row < 7; row++) {
        for (int col = 0; col < 5; col++) {
            putchar(((rows[row] >> (4 - col)) & 1u) ? '#' : '.');
        }
        putchar('\n');
    }
}

// TODO(you) warm-up: void print_word(const uint8_t *const glyphs[], int count): prints the
//   glyphs NEXT TO EACH OTHER, one empty column ('.') between them: for each row, every glyph's
//   5 columns, then a '.', then the next glyph ... then a newline.

int main(void) {
    // ---- Worked example ----
    print_glyph(GLYPH_T);

    // ---- Your turn ----
    // TODO(you) warm-up: const uint8_t *const word[] = { GLYPH_H, GLYPH_I };  print_word(word, 2);
    //   #...#..###..
    //   #...#...#...
    //   #...#...#...
    //   #####...#...
    //   #...#...#...
    //   #...#...#...
    //   #...#..###..
    //   (each line: 5 + 1 + 5 + 1 = 12 characters)
    (void)GLYPH_H;
    (void)GLYPH_I;
    return 0;
}

// Expected output when you're done:
//   #####
//   ..#..
//   ..#..
//   ..#..
//   ..#..
//   ..#..
//   ..#..
//   (then the 7 lines of HI above)
