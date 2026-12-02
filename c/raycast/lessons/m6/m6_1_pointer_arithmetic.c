// =====================================================================================
//  LESSON M6.1: pointer arithmetic: walking through memory with a pointer
//  Run it:  make m6_1_pointer_arithmetic          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. p + 1 MOVES ONE ELEMENT, NOT ONE BYTE
//  ---------------------------------------------------------------------------------
//
//      uint32_t a[4];          each element is 4 bytes
//      uint32_t *p = a;        p points at a[0]
//
//      address:   1000      1004      1008      1012      1016
//                 +---------+---------+---------+---------+
//                 |  a[0]   |  a[1]   |  a[2]   |  a[3]   |   (nothing of ours here)
//                 +---------+---------+---------+---------+
//                 ^ p       ^ p + 1   ^ p + 2   ^ p + 3   ^ p + 4 = "one past the end"
//
//  C knows p points at uint32_t, so p + 1 is 4 bytes further, the NEXT element. So:
//
//      *(p + 2)   is exactly   p[2]        (indexing IS pointer arithmetic underneath)
//      p++        moves p to the next element
//      end - p    how many elements are between them (an int-like number)
//
//  "One past the end" (p + 4 here) may be COMPUTED and COMPARED, but never read or written.
//  It's the stop sign of a pointer loop:
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      for v in a:                             for (const int *p = a; p < a + n; p++) {
//          total += v                              total += *p;
//                                              }
//
//  ---------------------------------------------------------------------------------
//  2. A 2D GRID STORED IN 1D: walking a COLUMN with a stride
//  ---------------------------------------------------------------------------------
//
//  Your pixels are WIDTH * HEIGHT colours in one row (M1): pixel (x, y) is at y * WIDTH + x.
//  A small 4 x 3 grid looks like this in memory:
//
//      the picture:            in memory (one long row):
//        x: 0 1 2 3
//      y=0  a b c d            a b c d e f g h i j k l
//      y=1  e f g h            0 1 2 3 4 5 6 7 8 9 ...      index = y * 4 + x
//      y=2  i j k l                ^       ^       ^
//                                  c       g       k        column 2: every 4th element
//
//  To walk DOWN column 2: start at index 2, then jump 4 (one row) at a time:
//      char *p = grid + 2;          p points at c
//      p += 4;                      now at g
//      p += 4;                      now at k
//  In M6 your draw_wall_column walks down a column of the screen the same way, with
//  p += WIDTH. That's the whole 3D view: 320 columns, each a pointer walking down.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    one step too far (i <= 12 in a grid of 12), at run time:
//        ERROR: AddressSanitizer: global-buffer-overflow on address 0x000104ba40d0 ...
//        WRITE of size 4 at 0x000104ba40d0 thread T0
//            #0 0x000104b9c8ac in main v1.c:2           <- the file and line of the write
//        0x000104ba40d0 is located 0 bytes after global variable 'grid' defined in 'v1.c'
//        ... of size 48
//    Read it bottom-up: "0 bytes after 'grid'" = you wrote just past its end; "#0 ... :2" =
//    on line 2. "WRITE of size 4" = an int or uint32_t was written. (Without the sanitizer
//    this silently overwrites whatever lives next in memory.)
//
//    *p++ vs (*p)++   (no message: both are legal, they do different things)
//        int x = *p++;     reads *p, THEN moves p to the next element  (x = 10, p at 20)
//        int y = (*q)++;   reads *q, then adds 1 to THE ELEMENT; q doesn't move
//                                                                    (y = 10, b[0] = 11)
//    When in doubt, write two lines:  x = *p;  p++;
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

#define GW 4
#define GH 3

// Adds up n ints, using a pointer instead of an index.
static int sum_with_pointer(const int *a, int n) {
    int total = 0;
    for (const int *p = a; p < a + n; p++) {
        total += *p;
    }
    return total;
}

// Prints column col of a GW x GH char grid stored in one row, top to bottom.
static void print_column(const char *grid, int col) {
    const char *p = grid + col;              // row 0 of that column
    for (int y = 0; y < GH; y++) {
        printf("%c", *p);
        p += GW;                             // one row down
    }
    printf("\n");
}

int main(void) {
    // ---- Worked examples ----
    int nums[5] = { 3, 1, 4, 1, 5 };
    printf("sum: %d\n", sum_with_pointer(nums, 5));

    int *p = nums;
    printf("*(p + 2) = %d, p[2] = %d\n", *(p + 2), p[2]);
    int *end = nums + 5;
    printf("elements between p and end: %d\n", (int)(end - p));

    const char letters[GW * GH] = { 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l' };
    printf("column 2: ");
    print_column(letters, 2);

    // ---- Your turn ----

    // TODO(you) warm-up 1: int a[10];  fill it with 0 ... 9 using ONLY a pointer (no a[i]
    //   anywhere), then print it with a second pointer loop:
    //   0 1 2 3 4 5 6 7 8 9

    // TODO(you) warm-up 2: print every third element of a, with  q += 3  while  q < a + 10:
    //   0 3 6 9

    // TODO(you) warm-up 3: char g[GW * GH]; fill it all with '.', then set column 2 to 'X'
    //   by walking down it with a pointer and p += GW. Print the grid row by row:
    //   ..X.
    //   ..X.
    //   ..X.
    //   Then, as an experiment, let the column walk go ONE row too far (y <= GH) and read the
    //   sanitizer's report (it's a local array, so it says stack-buffer-overflow). Undo.

    return 0;
}

// Expected output when you're done:
//   sum: 14
//   *(p + 2) = 4, p[2] = 4
//   elements between p and end: 5
//   column 2: cgk
//   0 1 2 3 4 5 6 7 8 9
//   0 3 6 9
//   ..X.
//   ..X.
//   ..X.
