// =====================================================================================
//  LESSON M3.2: 2D arrays, arrays of strings, const, #define
//  Run it:  make m3_2_grids_const_define          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. 2D ARRAYS: rows of columns
//  ---------------------------------------------------------------------------------
//
//      int grid[3][4];          3 rows, each of 4 ints.     Python: [[0]*4 for _ in range(3)]
//      grid[y][x] = 7;          ROW FIRST, then column.     Python: grid[y][x] = 7
//
//      int grid[2][3] = {        each { } is one row
//          { 1, 2, 3 },
//          { 4, 5, 6 },
//      };
//
//  In memory it is ONE long row, row after row, exactly like M1's pixels array:
//
//      grid[0][0] grid[0][1] grid[0][2] grid[1][0] grid[1][1] grid[1][2]
//      +---------+---------+---------+---------+---------+---------+
//      |    1    |    2    |    3    |    4    |    5    |    6    |
//      +---------+---------+---------+---------+---------+---------+
//      index:  0         1         2         3         4         5      = y * 3 + x
//
//  So grid[y][x] is the same box as index y * W + x. C just does the sum for you.
//
//  ---------------------------------------------------------------------------------
//  2. AN ARRAY OF STRINGS = a 2D char array
//  ---------------------------------------------------------------------------------
//
//      const char rows[3][6] = {      3 strings, each up to 5 letters + '\0'
//          "#####",
//          "#P..#",
//          "#####",
//      };
//      rows[1]        the string "#P..#"
//      rows[1][1]     the char 'P'
//
//  The inner size (6) must leave room for the '\0'. This is how your level is stored in M3.
//
//  Passing it to a function: write the parameter with the same sizes:
//      void show(const char rows[3][6])
//
//  ---------------------------------------------------------------------------------
//  3. const: "this may not change"
//  ---------------------------------------------------------------------------------
//
//      const float step = 0.5f;       step can be read but never assigned again
//
//  Python only has a naming habit (STEP = 0.5 means "please don't change it"). In C, the
//  COMPILER refuses: trying to change a const is an error. Use it for values that must not
//  change, and for parameters a function only reads (const char text[]).
//
//  ---------------------------------------------------------------------------------
//  4. #define: a name the preprocessor replaces before compiling
//  ---------------------------------------------------------------------------------
//
//      #define MAP_W 20          NO = and NO ;  (it's a search-and-replace, not code)
//      int row[MAP_W];           the compiler sees: int row[20];
//
//  When to use which:
//    - #define for sizes of arrays and fixed settings used everywhere (MAP_W, TILE_PX).
//    - const for a value with a type inside a function (const float step = ...).
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                            clang says
//    ---------------------------------    -------------------------------------------------
//    #define MAP_W 20;                    error: unexpected ';' before ']'
//    int a[MAP_W];                        (reported where MAP_W is USED, not at the #define)
//    const int x = 1; x = 2;              error: cannot assign to variable 'x' with
//                                         const-qualified type 'const int'
//    grid[1,2]   (Python habit)           warning: left operand of comma operator has no
//                                         effect [-Wunused-value]   (it means grid[2]!)
//    grid[0][4] in an int grid[3][4]      at run time: runtime error: index 4 out of bounds
//                                         for type 'int[4]'
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

#define DEMO_H 3
#define DEMO_W 5

static const char demo_map[DEMO_H][DEMO_W + 1] = {
    "#####",
    "#P..#",
    "#####",
};

// Prints a small int grid, row by row.
static void print_grid(void) {
    int grid[2][3] = {
        { 1, 2, 3 },
        { 4, 5, 6 },
    };
    for (int y = 0; y < 2; y++) {
        for (int x = 0; x < 3; x++) {
            printf(x == 0 ? "%d" : " %d", grid[y][x]);    // a space BETWEEN numbers
        }
        printf("\n");
    }
}

// Counts the '#' in a map passed as a 2D char array.
static int count_walls(const char rows[DEMO_H][DEMO_W + 1]) {
    int walls = 0;
    for (int y = 0; y < DEMO_H; y++) {
        for (int x = 0; x < DEMO_W; x++) {
            if (rows[y][x] == '#') {
                walls++;
            }
        }
    }
    return walls;
}

// Finds the P and prints where it is.
static void find_P(const char rows[DEMO_H][DEMO_W + 1]) {
    for (int y = 0; y < DEMO_H; y++) {
        for (int x = 0; x < DEMO_W; x++) {
            if (rows[y][x] == 'P') {
                printf("P at (%d, %d)\n", x, y);
            }
        }
    }
}

int main(void) {
    // ---- Worked examples ----
    print_grid();
    printf("walls: %d\n", count_walls(demo_map));
    find_P(demo_map);

    // ---- Your turn ----

    // TODO(you) 1: make  int table[3][3];  fill it in a double loop with (y + 1) * (x + 1),
    //              then print it, one row per line:
    //                  1 2 3
    //                  2 4 6
    //                  3 6 9
    //              (a space after each number is fine)

    // TODO(you) 2: count the floor tiles '.' in this level and print the count:
    //                  const char level[4][7] = { "######", "#..P.#", "#.##.#", "######" };
    //                  floor tiles: 5

    // TODO(you) 3: at the top of the file add  #define SIZE 5 ; here in main write
    //                  const char WALL = '#';
    //                  const char FLOOR = '.';
    //              and print a SIZE x SIZE box: walls on the edges, floor inside:
    //                  #####
    //                  #...#
    //                  #...#
    //                  #...#
    //                  #####
    //              Then try  WALL = 'X';  once, read the error, and delete the line again.

    return 0;
}

// Expected output when you're done:
//   1 2 3
//   4 5 6
//   walls: 12
//   P at (1, 1)
//   1 2 3
//   2 4 6
//   3 6 9
//   floor tiles: 5
//   #####
//   #...#
//   #...#
//   #...#
//   #####
