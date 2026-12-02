// =====================================================================================
//  LESSON M1.5: reading compiler errors (by making them on purpose)
//  Run it:  make m1_5_mistakes       (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  clang reports problems like this:
//
//      lessons/m1/m1_5_mistakes.c:58:15: error: expected ';' at end of declaration
//      ^ file                  ^line ^column  ^ what's wrong
//
//    - "error" = the program can't be built.
//    - "warning" = it can be built, but something is probably wrong. Treat warnings as bugs.
//    - FIX THE FIRST ONE FIRST. Later errors are often caused by the first.
//
//  The most common beginner mistakes and their EXACT messages:
//
//    you wrote                            clang says
//    ---------------------------------    -------------------------------------------------
//    int x = 5         (no ;)             error: expected ';' at end of declaration
//    y = 3;            (no "int y")       error: use of undeclared identifier 'y'
//    if x > 5 {                           error: expected '(' after 'if'
//    for i in range(10)                   error: expected '(' after 'for'
//    elif (x)                             error: call to undeclared function 'elif'
//    if (x = 5)                           warning: using the result of an assignment as a
//                                                  condition without parentheses
//    printf without #include <stdio.h>    error: call to undeclared library function 'printf'
//    calling a function written below     error: call to undeclared function 'foo'
//    f(1) when f takes two arguments      error: too few arguments to function call,
//                                                expected 2, have 1
//    printf("%d", 3.5)                    warning: format specifies type 'int' but the
//                                                  argument has type 'double'
//    a variable you never use             warning: unused variable 'x'
//    'hello' (single quotes for text)     warning: multi-character character constant
//    uint8_t v = 300;                     warning: implicit conversion ... changes value
//                                                  from 300 to 44
//
//  And at RUN time, from the sanitizers:
//
//    writing past the end of an array     runtime error: index 10 out of bounds ...
//                                         or  AddressSanitizer: global-buffer-overflow
//
// =====================================================================================
//  YOUR TURN: break it on purpose
// =====================================================================================
//
//  This program works as it is. Run it once. Then for each MISTAKE below:
//    1. remove the // at the start of the BROKEN line, and put // in front of the GOOD line
//    2. run  make m1_5_mistakes  and read the message: which line, which column, what?
//    3. undo it before trying the next one
//
//  You don't have to write anything new here. The point is to recognise each message, so
//  that when it happens in your own code you know at once what it means.

#include <stdio.h>
#include <stdint.h>

int add(int a, int b) {
    return a + b;
}

int main(void) {
    // MISTAKE 1: a missing semicolon
    int x = 5;          // GOOD
//  int x = 5           // BROKEN

    // MISTAKE 2: Python-style if
    if (x > 3) {        // GOOD
//  if x > 3 {          // BROKEN
        printf("x is big\n");
    }

    // MISTAKE 3: = instead of ==
    if (x == 5) {       // GOOD
//  if (x = 5) {        // BROKEN
        printf("x is five\n");
    }

    // MISTAKE 4: wrong number of arguments
    printf("%d\n", add(2, 3));      // GOOD
//  printf("%d\n", add(2));         // BROKEN

    // MISTAKE 5: wrong placeholder
    printf("%f\n", 2.5);            // GOOD
//  printf("%d\n", 2.5);            // BROKEN

    // MISTAKE 6: a value that doesn't fit
    uint8_t v = 200;                // GOOD
//  uint8_t v = 300;                // BROKEN
    printf("v = %d\n", v);

    // MISTAKE 7 (a run-time one): writing past the end of an array
    int small[3] = { 0, 0, 0 };
    int i = 2;                      // GOOD
//  int i = 3;                      // BROKEN: compiles fine, the sanitizer stops it when it runs
    small[i] = 1;
    printf("small[%d] = %d\n", i, small[i]);

    return 0;
}

// Expected output (with all the GOOD lines):
//   x is big
//   x is five
//   5
//   2.500000
//   v = 200
//   small[2] = 1
