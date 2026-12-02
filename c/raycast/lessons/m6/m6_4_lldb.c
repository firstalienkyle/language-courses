// =====================================================================================
//  LESSON M6.4: lldb, the debugger: stop a program and look inside
//  Run it:  make m6_4_lldb          (inside ~/Desktop/code/c/raycast)
//  Debug:   lldb .build/m6_4_lldb
// =====================================================================================
//
//  printf debugging works, but you have to guess what to print, rebuild, and run again.
//  A debugger stops the program WHERE you say and lets you look at ANY variable, step one
//  line at a time, and see who called whom. lldb comes with the Command Line Tools.
//  (Our builds use -g, which puts the line numbers and variable names into the program.)
//
//  ---------------------------------------------------------------------------------
//  1. THE COMMANDS YOU NEED
//  ---------------------------------------------------------------------------------
//
//      lldb .build/m6_4_lldb        start lldb with the program (it doesn't run yet)
//      b column_sum                 breakpoint: stop when column_sum is entered
//      b m6_4_lldb.c:70             breakpoint: stop at line 70 of this file
//      run                          start the program (it runs until a breakpoint)
//      v                            show all local variables  (short for frame variable)
//      p total                      print one thing: a variable ...
//      p p - grid                   ... or any C expression: here, p's index in grid
//      p *p                         ... the int p points at
//      n                            next: run one line (calls are run in one go)
//      s                            step: run one line, but go INTO a function call
//      finish                       run to the end of this function, back to the caller
//      c                            continue until the next breakpoint (or the end)
//      bt                           backtrace: which function called which, to get here
//      watchpoint set variable total    stop every time total changes (then c, c, c ...)
//      breakpoint modify -c 'y == 2' 1  make breakpoint 1 stop only when y == 2
//      breakpoint delete            remove all breakpoints
//      q                            quit lldb (answer Y if it asks)
//
//  What it looks like (your addresses will differ):
//
//      (lldb) b column_sum
//      Breakpoint 1: where = m6_4_lldb`column_sum + 28 at m6_4_lldb.c:71:9, address = ...
//      (lldb) run
//      Process 12345 stopped
//      * thread #1, ..., stop reason = breakpoint 1.1
//          frame #0: ... m6_4_lldb`column_sum(grid=0x..., w=4, h=3, col=2) at m6_4_lldb.c:71:9
//      (lldb) p w
//      (int) 4
//      (lldb) n
//      (lldb) p p - grid
//      (long) 2
//
//  If lldb says "error: process exited with status -1 (attach failed ...)" the first time,
//  macOS is asking for permission: look for a dialog ("Developer Tools Access") and allow it.
//
//  ---------------------------------------------------------------------------------
//  2. HOW TO HUNT A BUG
//  ---------------------------------------------------------------------------------
//
//    1. Know what the RIGHT values are (on paper) before you start.
//    2. Stop at the start of the suspicious function. Look at the parameters: right?
//    3. Step with n and print the values that change. The first line where a value
//       differs from your paper is where the bug is.
//
//  column_sum below has a planted bug: it should add up column 2 of the top three rows of
//  the grid in main (3 + 7 + 5 = 15), but the program prints something else.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

// Adds up column col of a w x h grid of ints stored in one row (lesson m6_1).
static int column_sum(const int *grid, int w, int h, int col) {
    int total = 0;
    const int *p = grid + col;
    for (int y = 0; y < h; y++) {
        total += *p;
        p += w + 1;          // BUG (planted): find it with lldb, don't just read it
    }
    return total;
}

int main(void) {
    // A 4 x 4 grid; column_sum looks at the top 3 rows only (h = 3):
    //   1 2 3 4
    //   5 6 7 8         (stored 1D: indexes 0, 1, 2, 3, then the next row 4, 5, 6, 7, ...)
    //   9 0 5 1
    //   2 2 2 2
    const int grid[16] = { 1, 2, 3, 4,
                           5, 6, 7, 8,
                           9, 0, 5, 1,
                           2, 2, 2, 2 };

    // ---- Worked example (with the bug) ----
    printf("column 2 sum: %d\n", column_sum(grid, 4, 3, 2));

    // ---- Your turn ----
    // TODO(you) warm-up: what SHOULD column 2 sum to? (3 + 7 + 5.) Then:
    //   lldb .build/m6_4_lldb
    //   b column_sum
    //   run
    //   then repeat  n  and  p p - grid  : write down the index p is at in each round.
    //   Right: 2, 6, 10. What do you see? Which line makes it wrong? Fix it, quit lldb,
    //   make m6_4_lldb again:   column 2 sum: 15
    //   Write the indexes you saw here:

    return 0;
}

// Expected output when you're done:
//   column 2 sum: 15
// (Before the fix it prints a different number.)
