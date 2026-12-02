// =====================================================================================
//  LESSON M1.2: operators, if / else, loops
//  Run it:  make m1_2_loops          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. OPERATORS: C vs PYTHON
//  ---------------------------------------------------------------------------------
//
//      meaning                    C                  Python
//      ------------------------   ----------------   ----------------
//      add, subtract, multiply    + - *              + - *
//      divide whole numbers       7 / 2   -> 3       7 // 2  -> 3
//      divide with decimals       7.0 / 2 -> 3.5     7 / 2   -> 3.5
//      remainder                  7 % 2   -> 1       7 % 2   -> 1
//      add to a variable          x += 5;            x += 5
//      add one                    x++;               x += 1
//      subtract one               x--;               x -= 1
//      equal / not equal          ==  !=             ==  !=
//      compare                    <  <=  >  >=       same
//      and / or / not             &&  ||  !          and / or / not
//
//  WHOLE-NUMBER DIVISION. If both sides are whole numbers, C throws the fraction away.
//  C also works left to right, and every step loses its fraction:
//
//      1 / 2 * 255     ->  (1 / 2) = 0,   then 0 * 255 = 0
//      1 * 255 / 2     ->  (1 * 255) = 255, then 255 / 2 = 127
//
//  Rule: MULTIPLY FIRST, DIVIDE LAST. You'll need this for the gradient in draw.c.
//
//  =  vs  ==.   x = 5 STORES 5.   x == 5 ASKS "is x equal to 5?".
//  Writing  if (x = 5)  is a classic bug; clang warns
//  "using the result of an assignment as a condition".
//
//  NO CHAINED COMPARISONS. Python's  0 <= x < 10  must be written as two comparisons:
//
//      if (x >= 0 && x < 10) { ... }
//
//  ---------------------------------------------------------------------------------
//  2. if / else if / else
//  ---------------------------------------------------------------------------------
//
//      if (score >= 50) {                |   if score >= 50:
//          printf("pass\n");             |       print("pass")
//      } else if (score >= 40) {         |   elif score >= 40:
//          printf("close\n");            |       print("close")
//      } else {                          |   else:
//          printf("fail\n");             |       print("fail")
//      }                                 |
//
//    - The condition MUST be in ( ).   if score > 5 {  ->  "expected '(' after 'if'"
//    - It's "else if", two words. C has no elif.  ->  "call to undeclared function 'elif'"
//    - Always use { }, even for one line. Then adding a second line later can't go wrong.
//
//  ---------------------------------------------------------------------------------
//  3. for LOOPS
//  ---------------------------------------------------------------------------------
//
//  Python's range() hides three things that C makes you write out:
//
//      for (int i = 0;   i < 5;            i++) { ... }
//           ^^^^^^^^^    ^^^^^^^^^^^^      ^^^
//           start here   keep going while  after each round
//                        this is true      do this
//
//      Python                          C
//      -----------------------------   ------------------------------------
//      for i in range(5):              for (int i = 0; i < 5; i++)
//      for i in range(2, 10):          for (int i = 2; i < 10; i++)
//      for i in range(10, 0, -2):      for (int i = 10; i > 0; i -= 2)
//
//  A loop inside a loop visits every (x, y) of a grid: this is how you'll visit every pixel.
//
//      for (int y = 0; y < 3; y++) {          for each row ...
//          for (int x = 0; x < 4; x++) {      ... every column in that row
//              ...
//          }
//      }
//
//  ---------------------------------------------------------------------------------
//  4. while LOOPS, break, continue
//  ---------------------------------------------------------------------------------
//
//      int n = 3;                     |   n = 3
//      while (n > 0) {                |   while n > 0:
//          printf("%d\n", n);         |       print(n)
//          n--;                       |       n -= 1
//      }                              |
//
//  Forget the n-- and the loop never ends: press Ctrl+C to stop the program.
//  break (leave the loop) and continue (skip to the next round) work like in Python.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

int main(void) {
    // ---- Worked examples ----

    // A for loop: Python's  for i in range(3): print(i)
    for (int i = 0; i < 3; i++) {
        printf("i = %d\n", i);
    }

    // if / else inside a loop
    for (int t = 18; t <= 22; t += 2) {
        if (t < 20) {
            printf("%d degrees: cold\n", t);
        } else {
            printf("%d degrees: warm\n", t);
        }
    }

    // A loop inside a loop: every (x, y) of a 4 x 2 grid
    for (int y = 0; y < 2; y++) {
        for (int x = 0; x < 4; x++) {
            printf("(%d,%d) ", x, y);
        }
        printf("\n");
    }

    // Multiply first, divide last
    printf("1 / 2 * 255 = %d\n", 1 / 2 * 255);
    printf("1 * 255 / 2 = %d\n", 1 * 255 / 2);

    // ---- Your turn ----

    // TODO(you) 1: a for loop that prints the numbers 0 to 4 and their squares:
    //              0 squared is 0
    //              1 squared is 1   ... up to   4 squared is 16

    // TODO(you) 2: a for loop over 1 to 6 that prints whether each number is even or odd.
    //              Use if / else and the % operator (a number is even if n % 2 == 0):
    //              1 is odd
    //              2 is even   ... up to   6 is even

    // TODO(you) 3: a while loop that counts DOWN from 10 to 0 in steps of 2, on one line:
    //              10 8 6 4 2 0
    //              (printf each number followed by a space; after the loop, printf("\n"))

    return 0;
}

// Expected output when you're done:
//   i = 0
//   i = 1
//   i = 2
//   18 degrees: cold
//   20 degrees: warm
//   22 degrees: warm
//   (0,0) (1,0) (2,0) (3,0)
//   (0,1) (1,1) (2,1) (3,1)
//   1 / 2 * 255 = 0
//   1 * 255 / 2 = 127
//   0 squared is 0
//   1 squared is 1
//   2 squared is 4
//   3 squared is 9
//   4 squared is 16
//   1 is odd
//   2 is even
//   3 is odd
//   4 is even
//   5 is odd
//   6 is even
//   10 8 6 4 2 0
