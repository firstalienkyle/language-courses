// =====================================================================================
//  LESSON M2.3: do/while, scope, and static locals (variables that remember)
//  Run it:  make m2_3_loops_and_memory          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. do { } while (...);   the loop that runs at least once
//  ---------------------------------------------------------------------------------
//
//  A while loop checks BEFORE each round, so it may run zero times.
//  A do/while loop checks AFTER each round, so it always runs at least once:
//
//      do {                               |   while True:
//          draw_a_frame();                |       draw_a_frame()
//      } while (window_is_open());        |       if not window_is_open(): break
//
//  Note the ; after the closing ). This is exactly the shape of the game loop in M2: draw
//  a frame, THEN ask window_frame() whether to go on.
//
//  ---------------------------------------------------------------------------------
//  2. SCOPE: where a name exists
//  ---------------------------------------------------------------------------------
//
//  A variable declared inside { } exists only until that }. Python is looser: a variable
//  made inside an if or a for still exists after it. C is strict:
//
//      if (x > 0) {                       |   if x > 0:
//          int inner = 3;                 |       inner = 3
//      }                                  |   print(inner)   # works in Python
//      printf("%d\n", inner);  // ERROR   |
//
//  The loop variable of  for (int i = 0; ...)  exists only inside that loop.
//
//  ---------------------------------------------------------------------------------
//  3. static LOCAL VARIABLES: memory that survives between calls
//  ---------------------------------------------------------------------------------
//
//  A normal local variable is created fresh every time the function runs, and is gone
//  when it returns. Put `static` in front and the variable is created ONCE, when the
//  program starts, and keeps its value from one call to the next:
//
//      int next_ticket(void) {            |   _ticket = 0          # module-level variable
//          static int ticket = 0;         |   def next_ticket():
//          ticket++;                      |       global _ticket
//          return ticket;                 |       _ticket += 1
//      }                                  |       return _ticket
//
//    - The  = 0  runs ONCE (at program start), not on every call.
//    - A static without a value starts at 0 (false, for a bool). A normal local without a
//      value starts as GARBAGE: whatever was in that memory before.
//    - Nobody outside the function can see it: it is still local by name, only its
//      lifetime is the whole program.
//
//  The game uses this for "what was the time last frame?" and "was this key already down
//  last frame?": answers that must survive from one frame to the next.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                            clang says
//    ---------------------------------    -------------------------------------------------
//    } while (x > 0)      (no ;)          error: expected ';' after do/while statement
//    int k; return k + 1;                 warning: variable 'k' is uninitialized when used
//                                         here [-Wuninitialized]
//    using inner after its }              error: use of undeclared identifier 'inner'
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdbool.h>
#include <stdio.h>

// Remembers its counter between calls: 1, 2, 3, ...
static int next_ticket(void) {
    static int ticket = 0;      // set to 0 once, when the program starts
    ticket++;
    return ticket;
}

// The same without static: a new count is made on every call, so it is always 1.
static int calls_without_static(void) {
    int count = 0;              // set to 0 on EVERY call
    count++;
    return count;
}

// Prints the digits of n from the right. With a while loop, n = 0 would print nothing;
// do/while prints the 0, because the body runs once before the check.
static void digits_backwards(int n) {
    printf("digits of %d from the right:", n);
    do {
        printf(" %d", n % 10);  // the last digit
        n = n / 10;             // drop the last digit
    } while (n > 0);
    printf("\n");
}

// ---- Your turn (functions) ----

// TODO(you) 1: write  int next_id(void)  that returns 1 the first time, then 2, then 3, ...
//              (a static counter, like next_ticket).

// TODO(you) 3: write  bool changed(int value)  that returns true when `value` is different
//              from the value it got on the PREVIOUS call. Keep the previous value in a
//              static int last (it starts at 0, so the very first call with 0 would say
//              "no change"). Remember to store the new value before returning.
//              This is the idea behind key_pressed_edge in the game: "is it different from
//              last frame?"

int main(void) {
    // ---- Worked examples ----
    int a = next_ticket();
    int b = next_ticket();
    int c = next_ticket();
    printf("tickets: %d %d %d\n", a, b, c);

    int p = calls_without_static();
    int q = calls_without_static();
    int r = calls_without_static();
    printf("without static: %d %d %d\n", p, q, r);

    digits_backwards(305);
    digits_backwards(0);

    // ---- Your turn ----

    // TODO(you) 1 (continued): call next_id() three times and print:
    //                  ids: 1 2 3
    //              (Store the three results in variables first, like the tickets above.
    //              The order in which C evaluates the arguments of ONE printf is not fixed.)

    // TODO(you) 2: with do/while, print the digits of 4096 from the right, then of 0:
    //                  6 9 0 4
    //                  0
    //              (each digit followed by a space is fine: "6 9 0 4 ")
    //              Write the loop twice, or better: put it in a function of your own.

    // TODO(you) 3 (continued): call changed() with 1, 1, 2, 2, 3 (a loop over an array)
    //              and print yes/no for each, on one line:
    //                  yes no yes no yes

    return 0;
}

// Expected output when you're done:
//   tickets: 1 2 3
//   without static: 1 1 1
//   digits of 305 from the right: 5 0 3
//   digits of 0 from the right: 0
//   ids: 1 2 3
//   6 9 0 4
//   0
//   yes no yes no yes
