// =====================================================================================
//  LESSON M1.3: arrays and functions
//  Run it:  make m1_3_arrays         (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. ARRAYS
//  ---------------------------------------------------------------------------------
//
//  An array is a FIXED number of values of ONE type, stored one after another in memory.
//  Like a Python list, but it can't grow and holds only one type.
//
//      int scores[5] = { 12, 40, 7, 33, 25 };     |   scores = [12, 40, 7, 33, 25]
//      int first = scores[0];                     |   first = scores[0]
//      scores[2] = 9;                             |   scores[2] = 9
//
//  Looping over it: you must know the length yourself.
//
//      for (int i = 0; i < 5; i++) {              |   for s in scores:
//          printf("%d\n", scores[i]);             |       print(s)
//      }                                          |
//
//  That's why programs keep the length in a #define:
//
//      #define COUNT 5
//      int scores[COUNT];
//      for (int i = 0; i < COUNT; i++) ...
//
//  DIFFERENCES FROM PYTHON LISTS. The last row is the most important fact about C:
//
//      Python list                 C array
//      -------------------------   ----------------------------------------------
//      len(a)                      doesn't exist; you keep track of the length
//      a.append(x)                 impossible; the size is fixed
//      a[-1] is the last element   a[-1] is a BUG: memory just before the array
//      a[99] -> IndexError         a[99] -> NO ERROR: reads/writes whatever memory is there
//
//  C does not check indexes. Writing past the end silently damages other data. This
//  course always builds with "sanitizers" switched on, which DO check and stop the
//  program with a report like:
//
//      runtime error: index 10 out of bounds for type 'int[10]'
//    or
//      ERROR: AddressSanitizer: global-buffer-overflow ... WRITE of size 4 ... draw.c:23
//
//  Both mean: something wrote outside an array, at the file and line shown.
//
//  ---------------------------------------------------------------------------------
//  2. FUNCTIONS
//  ---------------------------------------------------------------------------------
//
//      int add(int a, int b) {        |   def add(a, b):
//          return a + b;              |       return a + b
//      }                              |
//
//      void say_hi(void) {            |   def say_hi():
//          printf("hi\n");            |       print("hi")
//      }                              |
//
//    - The type BEFORE the name is what it returns. void = returns nothing.
//    - Every parameter has a type. (void) in the brackets = takes nothing.
//    - Calling looks like Python:   int total = add(2, 3);   say_hi();
//
//  C READS TOP TO BOTTOM. A function must appear above the code that calls it.
//  Otherwise:  "call to undeclared function 'add'".
//  Or put a DECLARATION (prototype) near the top: just the first line with a ;
//
//      int add(int a, int b);         "add exists; its body comes later"
//
//  Header files (.h, like draw.h) are lists of these declarations, so other files can
//  call the functions.
//
//  ARGUMENTS ARE COPIES. If a function changes its parameter, the caller's variable
//  doesn't change. (In M5, pointers show how a function can change your variable.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

#define COUNT 5

// Worked example: takes an int, returns an int.
int square(int n) {
    return n * n;
}

// Worked example: arguments are copies.
void try_to_change(int value) {
    value = 999;   // changes only this function's copy
    printf("inside the function, value is %d\n", value);
}

// TODO(you) 3: write a function    int biggest(int a, int b)
//              that returns whichever of a and b is larger. Write it HERE, above main.

int main(void) {
    int scores[COUNT] = { 12, 40, 7, 33, 25 };

    // ---- Worked examples ----
    printf("first score: %d\n", scores[0]);
    scores[2] = 9;
    printf("third score is now: %d\n", scores[2]);
    printf("5 squared: %d\n", square(5));

    int mine = 1;
    try_to_change(mine);
    printf("mine is still %d\n", mine);

    // ---- Your turn ----

    // TODO(you) 1: add up all COUNT scores with a for loop and print:   total: 119
    //              (Make a variable  int total = 0;  before the loop, then  total += ...)

    // TODO(you) 2: find the highest score with a loop and print:   highest: 40
    //              (Start with  int best = scores[0];  and replace it when you find bigger.)

    // TODO(you) 4: once biggest() exists, print:   biggest(3, 8) = 8

    return 0;
}

// Expected output when you're done:
//   first score: 12
//   third score is now: 9
//   5 squared: 25
//   inside the function, value is 999
//   mine is still 1
//   total: 119
//   highest: 40
//   biggest(3, 8) = 8
