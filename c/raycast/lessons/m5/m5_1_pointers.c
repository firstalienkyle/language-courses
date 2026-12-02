// =====================================================================================
//  LESSON M5.1: pointers: &, *, NULL, and functions that change their caller's variables
//  Run it:  make m5_1_pointers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  This is the most important lesson of the C course. Go slowly, draw the boxes.
//
//  ---------------------------------------------------------------------------------
//  1. MEMORY IS A LONG ROW OF NUMBERED BOXES
//  ---------------------------------------------------------------------------------
//
//  Every variable lives in some boxes of memory, and every box has a number: its ADDRESS.
//
//      int score = 7;            address:  ...  0x16fdff0a8   0x16fdff0ac  ...
//      int lives = 3;                           +------------+------------+
//                                               |     7      |     3      |
//                                               +------------+------------+
//                                                  score         lives
//
//      &score        "the address of score"          -> 0x16fdff0a8 (a number)
//      int *p;       "p holds the address of an int" (p is a POINTER to int)
//      p = &score;   p now points at score
//      *p            "the box p points at"           -> 7 (reading)
//      *p = 10;      write 10 INTO the box p points at: score is now 10
//
//                 p                                score
//      +----------------+                        +--------+
//      |  0x16fdff0a8   |  ------- points at ---> |   10   |
//      +----------------+                        +--------+
//
//  The two meanings of * (the most confusing thing about pointers, so read it twice):
//      int *p;      in a DECLARATION, * means "p is a pointer"
//      *p = 10;     in an EXPRESSION, * means "follow the pointer to its box"
//
//  printf("%p", (void *)p) prints an address. Yours will differ every run (macOS moves
//  things around on purpose, for security).
//
//  ---------------------------------------------------------------------------------
//  2. WHY YOU NEED THEM: C COPIES ARGUMENTS
//  ---------------------------------------------------------------------------------
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      def add_one(n): n += 1                  void add_one_copy(int n) { n += 1; }
//      x = 1; add_one(x)  -> x is still 1      int x = 1; add_one_copy(x);  -> still 1
//      (ints can't be changed in place)        (n is a COPY of x: changing it changes
//                                               only the copy)
//      def add_one(box): box[0] += 1           void add_one_pointer(int *n) { *n += 1; }
//      box = [1]; add_one(box) -> [2]          add_one_pointer(&x);         -> x is 2
//      (a list is shared, not copied)          (n is a copy of x's ADDRESS; *n is x)
//
//  So: to let a function CHANGE a variable of the caller, pass its address (&x) and write
//  through the pointer (*n = ...). This is how player_update will move YOUR player in M5
//  instead of a global one.
//
//  A function can only return one value. With pointers it can fill in several answers:
//      void divmod(int a, int b, int *q, int *r)    "out-parameters": q and r are answers
//
//  ---------------------------------------------------------------------------------
//  3. NULL: "points nowhere"
//  ---------------------------------------------------------------------------------
//
//      int *p = NULL;        Python: p = None
//      if (p != NULL) { *p = 5; }     ALWAYS check before following a pointer that may be NULL
//
//  Following a NULL pointer crashes the program. NULL comes from <stddef.h> (stdio.h and
//  stdlib.h include it too). A function may ALLOW NULL to mean "I don't want this answer":
//  cast_ray in M5 does exactly that.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                clang says
//    -------------------------------------    -------------------------------------------
//    int *p;  *p = 5;                         warning: variable 'p' is uninitialized when
//                                             used here [-Wuninitialized]
//                 (p points at a random box. Writing there corrupts memory or crashes.)
//
//    add_one_pointer(x);   (forgot the &)     error: incompatible integer to pointer
//                                             conversion passing 'int' to parameter of type
//                                             'int *'; take the address with & [-Wint-conversion]
//
//    int *bad(void) { int v = 3;              warning: address of stack memory associated
//                     return &v; }            with local variable 'v' returned
//                 (v disappears when bad returns: the pointer points at a box that is
//                  re-used for something else. Never return the address of a local.)
//
//    int *p = NULL;  ... *p ...               (at run time, from the sanitizer)
//                                             ERROR: AddressSanitizer: SEGV on unknown
//                                             address 0x000000000000 ...
//                                             Hint: address points to the zero page.
//                 (address 0 = NULL. The line after "#0" in the report is your line.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

static void add_one_copy(int n) {
    n += 1;                     // changes only the copy
    printf("  inside add_one_copy: n = %d\n", n);
}

static void add_one_pointer(int *n) {
    *n += 1;                    // changes the box n points at: the caller's variable
}

// Swaps two ints. Needs both addresses: it changes both.
static void swap(int *a, int *b) {
    int tmp = *a;
    *a = *b;
    *b = tmp;
}

// Two answers through two out-parameters.
static void divmod(int a, int b, int *q, int *r) {
    *q = a / b;
    *r = a % b;
}

// TODO(you) warm-up 1: void triple(int *n): multiplies the caller's int by 3.

// TODO(you) warm-up 2: void min_max(int a, int b, int *lo, int *hi): puts the smaller of
//                      a and b into *lo and the larger into *hi.

// TODO(you) warm-up 3: void maybe_set(int *p, int v): sets *p to v, but does NOTHING if p
//                      is NULL (no crash).

int main(void) {
    // ---- Worked examples ----
    int score = 7;
    int *p = &score;
    printf("score %d, via p %d\n", score, *p);
    *p = 10;
    printf("after *p = 10: score %d\n", score);
    printf("p holds an address, like %p (yours will differ)\n", (void *)p);

    int x = 1;
    add_one_copy(x);
    printf("after add_one_copy: x = %d\n", x);
    add_one_pointer(&x);
    printf("after add_one_pointer: x = %d\n", x);

    int a = 1, b = 2;
    swap(&a, &b);
    printf("swapped: a = %d, b = %d\n", a, b);

    int q, r;
    divmod(17, 5, &q, &r);
    printf("17 / 5 = %d remainder %d\n", q, r);

    // ---- Your turn ----

    // TODO(you) warm-up 1: int n = 7; triple(&n); print   tripled: 21

    // TODO(you) warm-up 2: call min_max(9, 3, &lo, &hi) and print   lo 3 hi 9

    // TODO(you) warm-up 3: int y = 0;  maybe_set(NULL, 4);  maybe_set(&y, 5);
    //                      print   y = 5
    //                      Then, as an experiment, remove the NULL check from maybe_set,
    //                      run it, and read the sanitizer report. Put the check back.

    return 0;
}

// Expected output when you're done (the address line differs every run):
//   score 7, via p 7
//   after *p = 10: score 10
//   p holds an address, like 0x16fdff0a8 (yours will differ)
//     inside add_one_copy: n = 2
//   after add_one_copy: x = 1
//   after add_one_pointer: x = 2
//   swapped: a = 2, b = 1
//   17 / 5 = 3 remainder 2
//   tripled: 21
//   lo 3 hi 9
//   y = 5
