// =====================================================================================
//  LESSON M5.3: math.h, radians, unit vectors, and how exact a float is
//  Run it:  make m5_3_trig_and_floats          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. RADIANS AND THE UNIT CIRCLE
//  ---------------------------------------------------------------------------------
//
//  C's sinf/cosf take RADIANS: a full turn is 2 PI (about 6.2832), not 360.
//      radians = degrees * PI / 180         (your DEG_TO_RAD from M4)
//
//  For an angle a, the point (cos a, sin a) lies on a circle of radius 1. That's a
//  DIRECTION of length 1, a "unit vector". On our screen y grows DOWNWARDS, so a growing
//  angle turns clockwise:
//
//                     a = 3 PI / 2  (0, -1)  up
//                              |
//      a = PI  (-1, 0) --------+-------- (1, 0)  a = 0  right
//                              |
//                     a = PI / 2  (0, 1)  down
//
//  Walking "distance d in direction a" = start + (cos a, sin a) * d. A ray in M5 is
//  exactly this: point(t) = origin + dir * t, where t is how far along the ray you are.
//
//      math.h function    what                          Python
//      ----------------   ----------------------------  --------------------
//      sinf, cosf         sine, cosine of a float       math.sin, math.cos
//      sqrtf              square root                   math.sqrt
//      fabsf              absolute value of a float     abs (C's abs is for ints only!)
//      floorf             round down                    math.floor
//      atan2f(y, x)       the angle of the point (x, y) math.atan2
//
//  The f at the end = the float version. sin, cos, sqrt (no f) take and return double.
//
//  ---------------------------------------------------------------------------------
//  2. HOW EXACT IS A FLOAT?
//  ---------------------------------------------------------------------------------
//
//  A float has 32 bits and keeps about 7 significant digits. A double (64 bits) keeps
//  about 16. Python's float IS C's double.
//
//      (float)16777217    ->  16777216.0      (the 8th digit is lost)
//      (float)1700000001  ->  1700000000.0    (why M2 kept seconds in a double)
//      0.1 + 0.2 == 0.3   ->  false, even in double (and in Python: 0.30000000000000004)
//      1.0f / 0.0f        ->  inf             (no crash: a special "infinity" value)
//      0.0f / 0.0f        ->  nan             ("not a number"; nan == nan is false!)
//
//  Rule: never compare floats with ==. Ask "are they NEAR each other?":
//      fabsf(a - b) < 1e-6f
//  That's what every test in tests/ does with its near() helper.
//
//  The DDA in M5 meets inf on purpose: a ray straight to the right has dir.y == 0, so
//  "how far until the next horizontal grid line" is 1 / 0 = never. M5 uses a huge number
//  (1e30) there instead of dividing by zero.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                clang says
//    -------------------------------------    -------------------------------------------
//    abs(x)   with float x                    warning: using integer absolute value
//                                             function 'abs' when argument is of floating
//                                             point type [-Wabsolute-value]
//                 (abs(-1.5f) would be 1: the .5 is thrown away. Use fabsf.)
//
//    float f = 0.3f; ... f == 0.3             warning: floating-point comparison is always
//                                             false; constant cannot be represented exactly
//                                             in type 'float' [-Wliteral-range]
//                 (0.3 is a double. f is the float closest to 0.3, which is a different
//                  number from the double closest to 0.3.)
//
//    0.1 + 0.2 == 0.3                         no message at all: it just prints 0 (false)
//
//    sqrt(d) without #include <math.h>        error: call to undeclared library function
//                                             'sqrt' with type 'double (double)'; ISO C99 and
//                                             later do not support implicit function
//                                             declarations
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <math.h>
#include <stdbool.h>
#include <stdio.h>

#define PI 3.14159265f
#define DEG_TO_RAD(deg) ((deg) * PI / 180.0f)

static void unit_vector_demo(void) {
    float a = DEG_TO_RAD(30.0f);
    float dx = cosf(a), dy = sinf(a);
    printf("30 degrees -> (%.3f, %.3f), length %.3f\n", dx, dy, sqrtf(dx * dx + dy * dy));
    printf("the angle of (0, 1) is %.4f radians\n", atan2f(1.0f, 0.0f));
}

static void precision_demo(void) {
    printf("(float)16777217 = %.1f\n", (float)16777217);
    printf("(float)1700000001 = %.1f\n", (float)1700000001);
    float zero = 0.0f;
    printf("1 / 0 = %f, 0 / 0 = %f\n", 1.0f / zero, zero / zero);
}

// true if a and b differ by at most eps.
static bool near(double a, double b, double eps) {
    return fabs(a - b) <= eps;
}

int main(void) {
    // ---- Worked examples ----
    unit_vector_demo();
    precision_demo();
    printf("near(1.0000001, 1.0, 1e-6): %s\n", near(1.0000001, 1.0, 1e-6) ? "yes" : "no");

    // ---- Your turn ----

    // TODO(you) warm-up 1: the distance between (1, 2) and (4, 6) with sqrtf, printed
    //                      with %.3f:   distance 5.000

    // TODO(you) warm-up 2: 0, 90, 180 and 360 degrees in radians, on one line, %.4f each:
    //                      0.0000 1.5708 3.1416 6.2832

    // TODO(you) warm-up 3: print whether 0.1 + 0.2 == 0.3 and whether near(0.1 + 0.2, 0.3,
    //                      1e-9), using the ternary ? : from M2:
    //                      equal: no
    //                      near: yes

    return 0;
}

// Expected output when you're done:
//   30 degrees -> (0.866, 0.500), length 1.000
//   the angle of (0, 1) is 1.5708 radians
//   (float)16777217 = 16777216.0
//   (float)1700000001 = 1700000000.0
//   1 / 0 = inf, 0 / 0 = nan
//   near(1.0000001, 1.0, 1e-6): yes
//   distance 5.000
//   0.0000 1.5708 3.1416 6.2832
//   equal: no
//   near: yes
