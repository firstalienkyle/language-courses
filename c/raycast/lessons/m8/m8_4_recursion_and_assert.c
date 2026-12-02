// =====================================================================================
//  LESSON M8.4: recursion (flood fill) and assert
//  Run it:  make m8_4_recursion_and_assert          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A FUNCTION THAT CALLS ITSELF
//  ---------------------------------------------------------------------------------
//
//  Exactly as in Python. Every call gets its OWN copy of the parameters and locals, stacked
//  on top of the caller's (the "call stack"). Two rules:
//    1. the BASE CASE first: the input small enough to answer without recursing
//    2. every recursive call must get closer to a base case
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      def fact(n):                            int fact(int n) {
//          if n <= 1: return 1                     if (n <= 1) return 1;
//          return n * fact(n - 1)                  return n * fact(n - 1);
//                                              }
//
//  The stack is limited (about 8 MB). A recursion that never stops, or goes millions deep,
//  overflows it. Python stops at 1000 calls with RecursionError; C just crashes (ASan says
//  stack-overflow). Your map check recurses at most once per tile: 64 x 64 = 4096 deep, fine.
//
//  ---------------------------------------------------------------------------------
//  2. FLOOD FILL: "paint everything connected to here"
//  ---------------------------------------------------------------------------------
//
//      fill(x, y):
//          if (x, y) is a wall or already painted: stop          <- base cases
//          paint (x, y)                                         <- BEFORE recursing!
//          fill the four neighbours (x+1, y) (x-1, y) (x, y+1) (x, y-1)
//
//  Painting before recursing matters: otherwise (x, y) asks its neighbour, the neighbour asks
//  (x, y) back, and so on forever.
//
//  M8 uses it to check a map: starting at P, can the fill reach a floor tile on the map's
//  border? Then the player could walk off the edge, and the map is "not closed".
//
//  ---------------------------------------------------------------------------------
//  3. assert: stop if one of YOUR assumptions is false
//  ---------------------------------------------------------------------------------
//
//      #include <assert.h>
//      assert(map != NULL);     if false: prints the condition, file, line, and stops
//
//  For PROGRAMMER mistakes ("this can't happen if my code is right"), not for bad input:
//  a broken map file is the user's mistake and gets an error code; map_get being called with
//  a NULL map is a bug in your code and gets an assert. Building with -DNDEBUG removes all
//  asserts (release builds).
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    no base case:  int down(int n) { return down(n - 1) + 1; }
//        warning: all paths through this function will call itself [-Winfinite-recursion]
//        and at run time:  ERROR: AddressSanitizer: stack-overflow on address ...
//    painting after recursing (or not at all): the same stack-overflow (no warning this time)
//    assert without #include <assert.h>:
//        error: call to undeclared function 'assert'; ISO C99 and later do not support
//        implicit function declarations
//    a failing assert:
//        Assertion failed: (n >= 0), function sum_to, file m8_4_recursion_and_assert.c, line NN.
//        (and make reports Error 134: the program was stopped by abort())
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <assert.h>
#include <stdio.h>

#define GW 7
#define GH 5

static char grid[GH][GW + 1] = {
    "#######",
    "#..#..#",
    "#..#..#",
    "#..####",
    "#######",
};

// Paints the '.' cells connected to (x, y) with '~'. Returns how many it painted.
static int fill_room(int x, int y) {
    if (x < 0 || y < 0 || x >= GW || y >= GH) return 0;    // off the grid
    if (grid[y][x] != '.') return 0;                       // a wall, or painted already
    grid[y][x] = '~';                                      // paint FIRST
    return 1 + fill_room(x + 1, y) + fill_room(x - 1, y) + fill_room(x, y + 1) + fill_room(x, y - 1);
}

static void print_grid(void) {
    for (int y = 0; y < GH; y++) {
        printf("%s\n", grid[y]);
    }
}

// TODO(you) warm-up 1: int sum_to(int n): 0 + 1 + ... + n, recursively (no loop).

int main(void) {
    // ---- Worked example ----
    printf("painted %d\n", fill_room(1, 1));
    print_grid();

    // ---- Your turn ----

    // TODO(you) warm-up 1: print   sum_to(100) = 5050

    // TODO(you) warm-up 2: the grid still has one unpainted room. Paint it from (5, 1) and
    //   print its size:   room size: 4

    // TODO(you) warm-up 3: add  assert(n >= 0);  as the first line of sum_to. Call
    //   sum_to(-1) once, read the message, then delete that call.

    return 0;
}

// Expected output when you're done:
//   painted 6
//   #######
//   #~~#..#
//   #~~#..#
//   #~~####
//   #######
//   sum_to(100) = 5050
//   room size: 4
