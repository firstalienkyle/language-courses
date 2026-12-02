// =====================================================================================
//  LESSON R4.1: f64 in depth: methods, special values, tolerance, `rem_euclid`
//  Run it:  cargo run --example r4_1_floats
// =====================================================================================
//
//  The ray caster is all floating point: angles, directions, distances, grid lines.
//  You already met f64 in R1 and R2 (r1_2 showed `as` casts and NaN -> 0; R2 used
//  `.cos()` and `.sin()` without explaining them). Today: the tools you need, and
//  the traps that are specific to floats.
//
//  ---------------------------------------------------------------------------------
//  1. MATHS FUNCTIONS ARE METHODS
//  ---------------------------------------------------------------------------------
//
//      Python                    C (#include <math.h>, link with -lm)   Rust
//      -----------------------   ------------------------------------   ---------------------
//      math.sqrt(x)              sqrt(x)                                x.sqrt()
//      math.sin(a)               sin(a)                                 a.sin()
//      math.atan2(y, x)          atan2(y, x)                            y.atan2(x)
//      abs(v)                    fabs(v)                                v.abs()
//      math.floor(v)             floor(v)                               v.floor()
//      math.hypot(a, b)          hypot(a, b)                            a.hypot(b)
//      x ** 3                    pow(x, 3)                              x.powi(3)   (integer power)
//      min(a, b), max(a, b)      fmin(a, b), fmax(a, b)                 a.min(b), a.max(b)
//      max(lo, min(v, hi))       (you write it)                         v.clamp(lo, hi)
//      math.degrees(a)           a * 180 / M_PI                         a.to_degrees()
//      a % TAU  (never < 0!)     fmod(a, TAU)  (can be < 0)            a.rem_euclid(TAU)
//
//  No import, no `math.h`: they are methods of the type f64, so you call them with a
//  dot, like `.len()` on a Vec. The constants live in std::f64::consts:
//
//      use std::f64::consts::{PI, TAU, FRAC_PI_2};     // 3.14159..., 6.28318..., 1.5707...
//
//  `atan2(y, x)` is "the angle of the arrow (x, y)", the opposite of (cos, sin).
//  `hypot(a, b)` is sqrt(a*a + b*b) without overflow in the middle. You will use
//  `sqrt` or `hypot` for Vec2::length.
//
//  f64 or f32? f64 is 64 bits (about 15 digits), f32 is 32 bits (about 7). This
//  course uses f64 everywhere. Rust never mixes them behind your back: f32 + f64 is
//  an error (E0308), the same wall as i32 + i64 in r1_2.
//
//  ---------------------------------------------------------------------------------
//  2. FLOATS HAVE SPECIAL VALUES (IEEE 754, same as C; Python hides them)
//  ---------------------------------------------------------------------------------
//
//      expression                 Python            C (double)     Rust (f64)
//      ------------------------   ---------------   ------------   ----------------------
//      1.0 / 0.0                  ZeroDivisionError inf            inf   (f64::INFINITY)
//      0.0 / 0.0                  ZeroDivisionError nan            NaN   (f64::NAN)
//      (-1.0).sqrt()              ValueError        nan            NaN
//      1 / 0  (integers)          ZeroDivisionError undefined      PANIC: attempt to divide by zero
//
//  A float divide by zero does NOT crash in Rust. It gives inf. This is on purpose
//  and the DDA code needs it: a ray going exactly east has dir.y == 0.0, so
//  1.0 / dir.y is inf, which means "this ray never crosses a horizontal grid line".
//  And inf behaves well: inf > 5.0 is true, so `min(side_x, inf)` is side_x.
//
//  NaN is the dangerous one. It spreads (NaN + 1.0 is NaN) and it is not equal to
//  anything, itself included:  f64::NAN == f64::NAN  is FALSE. Test with .is_nan().
//  Every comparison with NaN is false (NaN < 1.0 and NaN > 1.0 are both false), so an
//  `if` on a NaN silently takes the else branch. Where can NaN come from?
//  0.0 * inf, inf - inf, 0.0 / 0.0. Keep that in mind in cast_ray.
//
//  Float -> integer with `as`: r1_2 told you it cuts toward zero and saturates
//  (1e20 as i32 is i32::MAX, NaN as i32 is 0). That is why column_span can clamp in
//  f64 first or after, and never overflow. In C the same cast is undefined behaviour.
//
//  ---------------------------------------------------------------------------------
//  3. DON'T COMPARE FLOATS WITH ==
//  ---------------------------------------------------------------------------------
//
//      0.1 + 0.2 == 0.3     is false in Python, C and Rust: the sum is 0.30000000000000004.
//
//  Decimal fractions like 0.1 have no exact binary form. Compare with a TOLERANCE:
//
//      fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }
//
//  The tests of this step use exactly this helper. Some values ARE exact: halves,
//  quarters and whole numbers (0.5, 1.5, 2.75) are exact in binary, so assert_eq! is
//  fine for them. That is why the ray tests you write in TODO-7 use maps where the
//  numbers are all multiples of 0.25.
//
//  ---------------------------------------------------------------------------------
//  4. `%` IS NOT "WRAP INTO RANGE" FOR NEGATIVES: use rem_euclid
//  ---------------------------------------------------------------------------------
//
//      -0.5 % TAU       Python: 5.78...   (result has the sign of the divisor: what you want)
//                       C fmod: -0.5      (sign of the dividend)
//                       Rust %: -0.5      (same as C)
//      (-0.5).rem_euclid(TAU)  Rust: 5.78...   (always in 0 <= r < TAU)
//
//  In R2 you wrote two `while` loops in Player::turn to bring the angle into
//  0..TAU. `rem_euclid` does it in one call, for any angle, even 1e9 radians.
//  Same method on integers: (-1i32).rem_euclid(5) is 4.
//
//  ---------------------------------------------------------------------------------
//  5. THE MISTAKES YOU WILL MEET (real messages, trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) A method on a bare number literal:   let x = 2.sqrt();
//          error[E0689]: can't call method `sqrt` on ambiguous numeric type `{integer}`
//          help: you must specify a concrete type for this numeric value, like `i32`
//      `2` is an integer literal, and integers have no sqrt. Write 2.0_f64.sqrt() or
//      `let x: f64 = 2.0; x.sqrt()`.
//  (b) Calling it like C:   sqrt(x)
//          error[E0425]: cannot find function `sqrt` in this scope
//          help: use the `.` operator to call the method `sqrt` on `f64`
//  (c) A float times an integer literal:   let y = x * 2;     (x: f64)
//          error[E0277]: cannot multiply `f64` by `{integer}`
//            |     let y = x * 2;
//            |               ^ no implementation for `f64 * {integer}`
//          help: consider using a floating-point literal by writing it with `.0`
//      Python and C convert silently. Rust wants `2.0`. (Same wall as r1_2.)
//  (d) Comparing with ==:   assert_eq!(0.1 + 0.2, 0.3);
//          thread 'main' panicked at ...: assertion `left == right` failed
//            left: 0.30000000000000004
//           right: 0.3
//      It compiles, it fails when it runs. Use close().
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// Eight points on a circle of radius 2: methods and constants at work.
// (Tiny negative results print as "-0.00": the real value is about -4e-16. Not a bug.)
fn example_circle_points() {
    let r = 2.0;
    for i in 0..8 {
        let angle = TAU * i as f64 / 8.0;
        let (x, y) = (r * angle.cos(), r * angle.sin());
        println!("angle {:6.1} deg: ({:5.2}, {:5.2})", angle.to_degrees(), x, y);
    }
}

// hypot and sqrt give the same length here; hypot is safe for huge values.
fn example_distance() {
    let (dx, dy) = (3.0_f64, 4.0_f64);
    println!("sqrt: {}", (dx * dx + dy * dy).sqrt());
    println!("hypot: {}", dx.hypot(dy));
    println!("clamp: {} {}", 7.5_f64.clamp(0.0, 5.0), (-2.0_f64).clamp(0.0, 5.0));
    println!("close(0.1 + 0.2, 0.3): {}", close(0.1 + 0.2, 0.3));
}

// The special values. Read the lines, then run: no panic anywhere.
fn example_specials() {
    let zero = 0.0_f64; // a variable, so the compiler doesn't refuse the division
    let inf = 1.0 / zero;
    let nan = zero / zero;
    println!("1/0 = {}   -1/0 = {}", inf, -1.0 / zero);
    println!("0/0 = {}   nan == nan: {}   nan.is_nan(): {}", nan, nan == nan, nan.is_nan());
    println!("inf > 1e300: {}   5.0.min(inf) = {}", inf > 1e300, 5.0_f64.min(inf));
    println!("inf.is_finite(): {}", inf.is_finite());
}

// % against rem_euclid for a negative angle.
fn example_wrap() {
    let a = -0.5_f64;
    println!("-0.5 % TAU          = {:.4}", a % TAU);
    println!("-0.5 rem_euclid TAU = {:.4}", a.rem_euclid(TAU));
    println!("7.0 rem_euclid TAU  = {:.4}", 7.0_f64.rem_euclid(TAU));
    println!("(-1i32).rem_euclid(5) = {}", (-1i32).rem_euclid(5));
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write
//     fn polar(angle: f64, r: f64) -> (f64, f64)
//   the point at distance r from the origin in the direction `angle`: (r cos, r sin).
//   In warmup_1 print it for (FRAC_PI_2, 2.0) with {:.2}, then for (PI, 1.0).
//   Expected:   (0.00, 2.00)
//               (-1.00, 0.00)

fn warmup_1() {
    let _ = (FRAC_PI_2, PI); // remove this line when you use them
}

// TODO(you) W2: PREDICT first, write your guess on paper, then print each on its own
//   line with {} (not {:?}), and compare:
//       1.0 / 0.0          (f64)
//       (-1.0_f64).sqrt()
//       f64::NAN as i32
//       1e20 as i32
//       (-3.0_f64).rem_euclid(2.0)
//   Expected:   inf
//               NaN
//               0
//               2147483647
//               1
//   (Hint for the last one: -3 = 2 * (-2) + 1. Division ROUNDED DOWN, remainder >= 0.)

fn warmup_2() {}

fn main() {
    example_circle_points();
    example_distance();
    example_specials();
    example_wrap();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    angle    0.0 deg: ( 2.00,  0.00)
//    angle   45.0 deg: ( 1.41,  1.41)
//    angle   90.0 deg: ( 0.00,  2.00)
//    angle  135.0 deg: (-1.41,  1.41)
//    angle  180.0 deg: (-2.00,  0.00)
//    angle  225.0 deg: (-1.41, -1.41)
//    angle  270.0 deg: (-0.00, -2.00)
//    angle  315.0 deg: ( 1.41, -1.41)
//    sqrt: 5
//    hypot: 5
//    clamp: 5 0
//    close(0.1 + 0.2, 0.3): true
//    1/0 = inf   -1/0 = -inf
//    0/0 = NaN   nan == nan: false   nan.is_nan(): true
//    inf > 1e300: true   5.0.min(inf) = 5
//    inf.is_finite(): false
//    -0.5 % TAU          = -0.5000
//    -0.5 rem_euclid TAU = 5.7832
//    7.0 rem_euclid TAU  = 0.7168
//    (-1i32).rem_euclid(5) = 4
//    (0.00, 2.00)
//    (-1.00, 0.00)
//    inf
//    NaN
//    0
//    2147483647
//    1
// =====================================================================================
