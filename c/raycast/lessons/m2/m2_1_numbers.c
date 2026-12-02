// =====================================================================================
//  LESSON M2.1: float vs int, integer division, casts
//  Run it:  make m2_1_numbers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  In M2 the square moves 120 pixels per SECOND, but the game draws a frame every 1/60 s.
//  So each frame it moves 120 * 0.0167 = 2.0 pixels, sometimes 1.98, sometimes 2.03.
//  Whole numbers can't hold that. This lesson is about numbers with a fraction.
//
//  ---------------------------------------------------------------------------------
//  1. TWO KINDS OF NUMBER WITH A FRACTION
//  ---------------------------------------------------------------------------------
//
//  Python has ONE type for decimals (float, which is 64 bits). C has two:
//
//      C type    size      about how many digits   Python
//      -------   -------   ---------------------   -------------------------
//      float     4 bytes   7                       (none)
//      double    8 bytes   15-16                   float  (Python's float IS a C double)
//
//  The game uses float (smaller, plenty for positions on a 320-pixel screen).
//
//  A number written with a point is a double: 0.1 is a double, 0.1f is a float.
//  Write the f when you mean float, so no conversion happens behind your back:
//
//      float speed = 120.0f;          |   speed = 120.0
//      double exact = 0.1;            |   exact = 0.1
//
//  ---------------------------------------------------------------------------------
//  2. MIXING int AND float
//  ---------------------------------------------------------------------------------
//
//  If one side of + - * / is a float, the int on the other side is converted to float
//  first, and the answer is a float. If BOTH sides are int, the answer is an int and the
//  fraction is thrown away (you saw this in M1: 7 / 2 is 3).
//
//      expression           value     why
//      ------------------   -------   -----------------------------------------------
//      7 / 2                3         int / int -> int, fraction dropped
//      7.0f / 2             3.5f      float / int -> the 2 becomes 2.0f
//      1 / 60               0         !!! a classic: no warning, just 0
//      1.0f / 60            0.0167f
//
//  ---------------------------------------------------------------------------------
//  3. CASTS: CONVERTING ON PURPOSE
//  ---------------------------------------------------------------------------------
//
//  (type)value converts a value. Python: int(x), float(x).
//
//      (int)2.7f     ->  2         (int) CUTS the fraction off: it goes towards zero
//      (int)-2.7f    -> -2         NOT -3! Python's int(-2.7) is also -2, but // and
//                                  math.floor go down to -3. Remember this for M3.
//      (float)7 / 2  ->  3.5f      the cast happens FIRST, then a float division
//      (float)(7 / 2) -> 3.0f      the int division happens first (3), then the cast
//
//  WHY POSITIONS ARE float BUT PIXELS ARE int: the square's position must remember the
//  small steps (150.0, 152.0, 153.98, ...), or 1.98 pixels per frame would add up wrong.
//  But a pixel is a whole cell in the pixels array, so when DRAWING you cast:
//      fill_rect((int)square_x, (int)square_y, ...)
//
//  ---------------------------------------------------------------------------------
//  4. PRINTING DECIMALS
//  ---------------------------------------------------------------------------------
//
//      printf("%f\n", 2.5f);      2.500000     6 digits after the point by default
//      printf("%.2f\n", 2.5f);    2.50         .2 = two digits after the point
//      printf("%.0f\n", 2.5f);    2            no digits (rounded)
//
//  %f works for float and double (a float passed to printf becomes a double).
//  %d is ONLY for int. Mixing them up prints garbage; clang warns (see below).
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                       clang says
//    -----------------------------   ------------------------------------------------------
//    int x = 2.7;                    warning: implicit conversion from 'double' to 'int'
//                                    changes value from 2.7 to 2 [-Wliteral-conversion]
//    printf("%d\n", v); (v float)    warning: format specifies type 'int' but the argument
//                                    has type 'float' [-Wformat]
//    printf("%f\n", 3);              warning: format specifies type 'double' but the
//                                    argument has type 'int' [-Wformat]
//    float step = 1 / 60;            NO MESSAGE. step is 0.0. Write 1.0f / 60.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

// The average of three numbers, once with whole numbers and once with floats.
static void average_int_vs_float(void) {
    int a = 1, b = 2, c = 2;
    int int_average = (a + b + c) / 3;              // 5 / 3 = 1, the .67 is lost
    float float_average = (a + b + c) / 3.0f;       // 5 / 3.0f = 1.6666...
    printf("int average:   %d\n", int_average);
    printf("float average: %.2f\n", float_average);
}

// 60 small steps of 2 pixels end in the same place as one big step of 120.
// This is the idea behind delta time: speed * time, added up every frame.
static void small_steps_vs_one_big(void) {
    float x = 0.0f;
    for (int i = 0; i < 60; i++) {
        x += 2.0f;
    }
    printf("60 steps of 2.0: %.1f\n", x);
    printf("one step of 120: %.1f\n", 120.0f);
}

// (int) cuts towards zero.
static void truncate_demo(void) {
    printf("(int)2.7f  = %d\n", (int)2.7f);
    printf("(int)-2.7f = %d\n", (int)-2.7f);
    printf("(float)7 / 2   = %.1f\n", (float)7 / 2);
    printf("(float)(7 / 2) = %.1f\n", (float)(7 / 2));
}

int main(void) {
    // ---- Worked examples ----
    average_int_vs_float();
    small_steps_vs_one_big();
    truncate_demo();

    // ---- Your turn ----

    // TODO(you) 1: convert 0, 37 and 100 degrees Celsius to Fahrenheit (F = C * 9 / 5 + 32)
    //              and print each with one digit after the point:
    //                  0 C = 32.0 F
    //                  37 C = 98.6 F
    //                  100 C = 212.0 F
    //              Use a float for the result. Careful: 37 * 9 / 5 with ints is 66, not 66.6.
    //              Which single change makes the division a float division?

    // TODO(you) 2: the average of the three numbers 3, 4, 4, printed twice:
    //                  int average: 3
    //                  float average: 3.67
    //              Keep the numbers in int variables. For the second line, use a cast
    //              (look at section 3: where must the cast go?).

    // TODO(you) 3: start with float total = 0.0f; add 0.1f to it ten times in a loop,
    //              then print it with %.7f. You get:
    //                  total = 1.0000001
    //              not 1.0000000. Then write a one-line comment here saying why.
    //              (Hint: 0.1 in binary is like 1/3 in decimal: it never ends, so a float
    //              stores the nearest value it can, and ten small errors add up.)

    return 0;
}

// Expected output when you're done:
//   int average:   1
//   float average: 1.67
//   60 steps of 2.0: 120.0
//   one step of 120: 120.0
//   (int)2.7f  = 2
//   (int)-2.7f = -2
//   (float)7 / 2   = 3.5
//   (float)(7 / 2) = 3.0
//   0 C = 32.0 F
//   37 C = 98.6 F
//   100 C = 212.0 F
//   int average: 3
//   float average: 3.67
//   total = 1.0000001
