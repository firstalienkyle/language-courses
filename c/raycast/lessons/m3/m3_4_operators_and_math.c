// =====================================================================================
//  LESSON M3.4: operator precedence, math.h, walking the way you face
//  Run it:  make m3_4_operators_and_math          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. PRECEDENCE: which operator goes first
//  ---------------------------------------------------------------------------------
//
//      first   ! - (unary)  (type)       !x   -x   (int)x
//              * / %
//              + -
//              < <= > >=
//              == !=
//              &  (bits, M7)
//              &&
//              ||
//              ?:
//      last    = += -= ...
//
//  Same order as Python for arithmetic and comparisons. Two differences that bite:
//    - & is BELOW == in C:  x & 1 == 0  means  x & (1 == 0)  (clang warns).
//    - ! is ABOVE == :  !x == y  means  (!x) == y  (clang warns).
//  When in doubt, add parentheses. They cost nothing and say what you mean.
//
//  ---------------------------------------------------------------------------------
//  2. math.h
//  ---------------------------------------------------------------------------------
//
//      #include <math.h>                   |   import math
//      float c = cosf(angle);              |   c = math.cos(angle)
//      float s = sinf(angle);              |   s = math.sin(angle)
//      float d = floorf(-0.5f);            |   d = math.floor(-0.5)     # -1.0
//      float a = fabsf(-2.0f);             |   a = abs(-2.0)
//
//  The f at the end is the float version (cosf, sinf, floorf, fabsf). cos, sin, floor
//  without the f take and return double.
//
//  Angles are in RADIANS: a full turn is 2 * PI (about 6.28), not 360.
//      radians = degrees * PI / 180          90 degrees = PI / 2 = 1.5708
//
//  ---------------------------------------------------------------------------------
//  3. WALKING THE WAY YOU FACE
//  ---------------------------------------------------------------------------------
//
//  A player facing `angle` who walks `step` units moves by (cos angle, sin angle) * step:
//
//      x += cosf(angle) * step;
//      y += sinf(angle) * step;
//
//  ON SCREEN, y GROWS DOWNWARDS. So angle 0 faces right (+x), and a growing angle turns
//  CLOCKWISE on screen: 90 degrees (PI/2) faces DOWN.
//
//                 270 deg (3PI/2), up, -y
//                          |
//      180 deg (PI) -------+-------> 0 deg, right, +x
//                          |
//                          v  90 deg (PI/2), down, +y
//
//  Sideways (to the right of the way you face) is the direction turned 90 degrees
//  clockwise: (-sin angle, cos angle). At angle 0 that is (0, 1): down the screen, which is
//  indeed to your right when you face right.
//
//  ---------------------------------------------------------------------------------
//  4. floorf vs (int) FOR NEGATIVE NUMBERS
//  ---------------------------------------------------------------------------------
//
//  Which tile is the point x = -0.5 in? Tile -1 (outside the map). But:
//      (int)-0.5f          ->  0     (cuts towards zero: WRONG tile, inside the map!)
//      (int)floorf(-0.5f)  -> -1     (rounds down: right)
//  For positive numbers both give the same answer. Use floorf for "which tile".
//
//  -0.00: a tiny negative number like -0.0000001 printed with %.2f shows as -0.00. That is
//  just rounding error from cos/sin (cos(PI/2) is not exactly 0 in floats). It's harmless.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                       clang says
//    -----------------------------   ------------------------------------------------------
//    sin(a) without <math.h>         error: call to undeclared library function 'sin' with
//                                    type 'double (double)'; ISO C99 and later do not
//                                    support implicit function declarations
//    if (x & 1 == 0)                 warning: & has lower precedence than ==; == will be
//                                    evaluated first [-Wparentheses]
//    if (c == '.' || 'P')            warning: use of logical '||' with constant operand
//                                    [-Wconstant-logical-operand]
//                                    ('P' alone is "not zero", so this is ALWAYS true.
//                                    Write c == '.' || c == 'P'.)
//    if (!x == y)                    warning: logical not is only applied to the left hand
//                                    side of this comparison [-Wlogical-not-parentheses]
//    cosf(90)   (meant degrees)      NO MESSAGE: it's cos of 90 radians. Convert first.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <math.h>
#include <stdio.h>

#define PI 3.14159265f

static void precedence_demo(void) {
    printf("2 + 3 * 4   = %d\n", 2 + 3 * 4);
    printf("(2 + 3) * 4 = %d\n", (2 + 3) * 4);
    printf("10 - 4 - 3  = %d\n", 10 - 4 - 3);       // left to right: (10 - 4) - 3
    printf("7 / 2 * 2   = %d\n", 7 / 2 * 2);        // (7 / 2) * 2 = 3 * 2
}

// Three walks of 2 units from (0, 0), at 0, 45 and 90 degrees.
static void walk_demo(void) {
    float degrees[3] = { 0.0f, 45.0f, 90.0f };
    for (int i = 0; i < 3; i++) {
        float angle = degrees[i] * PI / 180.0f;
        float x = 0.0f, y = 0.0f;
        x += cosf(angle) * 2.0f;
        y += sinf(angle) * 2.0f;
        printf("walk 2 at %2.0f degrees: (%.2f, %.2f)\n", degrees[i], x, y);
    }
}

static void floor_vs_cast(void) {
    printf("2.7:  (int) %d, floorf %d\n", (int)2.7f, (int)floorf(2.7f));
    printf("-0.5: (int) %d, floorf %d\n", (int)-0.5f, (int)floorf(-0.5f));
}

int main(void) {
    // ---- Worked examples ----
    precedence_demo();
    walk_demo();
    floor_vs_cast();

    // ---- Your turn ----

    // TODO(you) 1: from (0, 0), walk 1 unit at 0, 90, 180 and 270 degrees (each walk starts
    //              again at (0, 0)) and print the end points with %.2f:
    //                  (1.00, 0.00)
    //                  (-0.00, 1.00)
    //                  (-1.00, -0.00)
    //                  (0.00, -1.00)
    //              (section 4 explains the -0.00)

    // TODO(you) 2: print the tile under the point (2.7, 3.2) and under (-0.5, 1.0), using
    //              floorf and a cast to int:
    //                  tile (2, 3)
    //                  tile (-1, 1)

    // TODO(you) 3: the three lines below are wrong. Remove the // and fix each one by
    //              adding parentheses (don't change anything else), so they print:
    //                  20
    //                  bit 2 is set
    //                  count is not zero
    int flags = 6;
    int count = 3;
    (void)flags; (void)count;           // delete this line when you use them
    // printf("%d\n", 2 + 3 * 4);
    // if (flags & 4 == 4) { printf("bit 2 is set\n"); }
    // if (!count == 0) { printf("count is not zero\n"); }

    return 0;
}

// Expected output when you're done:
//   2 + 3 * 4   = 14
//   (2 + 3) * 4 = 20
//   10 - 4 - 3  = 3
//   7 / 2 * 2   = 6
//   walk 2 at  0 degrees: (2.00, 0.00)
//   walk 2 at 45 degrees: (1.41, 1.41)
//   walk 2 at 90 degrees: (-0.00, 2.00)
//   2.7:  (int) 2, floorf 2
//   -0.5: (int) 0, floorf -1
//   (1.00, 0.00)
//   (-0.00, 1.00)
//   (-1.00, -0.00)
//   (0.00, -1.00)
//   tile (2, 3)
//   tile (-1, 1)
//   20
//   bit 2 is set
//   count is not zero
