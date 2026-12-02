// =====================================================================================
//  LESSON M1.4: a 2D picture stored in a 1D array
//  Run it:  make m1_4_grid           (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  This lesson is a practice version of your real task in draw.c, but with characters
//  you can see in the terminal instead of pixels in a window.
//
//  ---------------------------------------------------------------------------------
//  1. HOW THE SCREEN IS STORED
//  ---------------------------------------------------------------------------------
//
//  The game's picture is 320 x 200 pixels, stored as ONE long array of 64,000 colours:
//  row 0 first, then row 1, and so on.
//
//      index:    0     1   ...   319  |  320   321  ...   639  |  640  ...
//      pixel:  (0,0) (1,0) ... (319,0) | (0,1) (1,1) ... (319,1) | (0,2) ...
//              \_______ row 0 ________/ \_______ row 1 _________/
//
//  To find (x, y): skip y complete rows of WIDTH pixels, then move x along:
//
//      index = y * WIDTH + x
//
//  Example: (5, 2) on a 320-wide screen -> 2 * 320 + 5 = 645.
//
//  This lesson uses a tiny screen, W = 8 wide and H = 4 tall:
//
//      x:   0 1 2 3 4 5 6 7
//    y=0    0 1 2 3 4 5 6 7         the numbers are the array indexes
//    y=1    8 9 ...       15
//    y=2   16 ...         23
//    y=3   24 ...         31
//
//  ---------------------------------------------------------------------------------
//  2. WHY YOU MUST CHECK THE EDGES
//  ---------------------------------------------------------------------------------
//
//  What if someone asks for (8, 0), one step past the right edge?
//  index = 0 * 8 + 8 = 8, which is (0, 1): the start of the NEXT row.
//  So a point off the right edge silently appears on the left of the next row.
//  And (0, 4) gives index 32: past the end of the array, into other memory.
//
//  So before writing, check:  0 <= x < W   and   0 <= y < H.
//  In C (no chained comparisons):  x >= 0 && x < W && y >= 0 && y < H
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

#define W 8
#define H 4

char screen[W * H];   // 32 characters

// Provided: prints the screen as 4 lines of 8 characters.
void print_screen(void) {
    for (int y = 0; y < H; y++) {
        for (int x = 0; x < W; x++) {
            printf("%c", screen[y * W + x]);
        }
        printf("\n");
    }
    printf("\n");
}

// Worked example: fill every cell. One loop is enough: the array is one long row.
void fill_all(char c) {
    for (int i = 0; i < W * H; i++) {
        screen[i] = c;
    }
}

// Worked example: fill only the top row (y = 0).
void fill_top_row(char c) {
    for (int x = 0; x < W; x++) {
        screen[0 * W + x] = c;
    }
}

// TODO(you) 1: set the cell at (x, y) to c, but ONLY if (x, y) is on the screen.
//   How to approach it:
//     - write the if from section 2
//     - inside it, compute the index (section 1) and store c there
void set_cell(int x, int y, char c) {
    (void)x; (void)y; (void)c;   // delete this line when you write the body
}

// TODO(you) 2: draw a vertical line at column x, from the top row to the bottom row.
//   How to approach it: one loop over y, calling your set_cell for each (x, y).
void fill_column(int x, char c) {
    (void)x; (void)c;            // delete this line when you write the body
}

int main(void) {
    fill_all('.');
    fill_top_row('#');
    print_screen();

    fill_all('.');
    set_cell(0, 0, 'A');
    set_cell(7, 3, 'B');
    set_cell(3, 1, 'C');
    set_cell(8, 0, 'X');    // off the right edge: must NOT appear anywhere
    set_cell(-1, 2, 'X');   // off the left edge: must NOT appear anywhere
    set_cell(0, 4, 'X');    // below the bottom: must NOT appear (and must not crash)
    print_screen();

    fill_all('.');
    fill_column(2, '|');
    print_screen();
    return 0;
}

// Expected output when you're done:
//   ########
//   ........
//   ........
//   ........
//
//   A.......
//   ...C....
//   ........
//   .......B
//
//   ..|.....
//   ..|.....
//   ..|.....
//   ..|.....
//
// If an X appears, or the sanitizer prints an error, a check is missing in set_cell.
