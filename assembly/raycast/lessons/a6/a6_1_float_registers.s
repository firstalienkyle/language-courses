// =====================================================================================
//  LESSON A6.1: the float registers (s0-s31, d0-d31) and float arithmetic
//  Run it:  make a6_1_float_registers           (driver: lessons/a6/x_a6_1_float_registers.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A SECOND SET OF REGISTERS
//  ---------------------------------------------------------------------------------
//
//  Until now you used x0-x30 / w0-w30: integers and pointers. Floating-point numbers live in
//  32 OTHER registers, v0-v31. You see each one through a "window":
//
//      s0 ... s31    the low 32 bits: one float          (C float)
//      d0 ... d31    the low 64 bits: one double         (C double)
//
//  s0 and d0 are the SAME register v0, just two windows. x0 and s0 have nothing to do
//  with each other. (Writing s0 clears the rest of v0.)
//
//      Python                C                         ARM64
//      a = b + c             float a = b + c;          fadd  s0, s1, s2
//      (a Python float       double a = b + c;         fadd  d0, d1, d2
//       is a C double)
//
//  The whole group is the same three-operand shape as add/sub, with an f in front:
//
//      fadd s0, s1, s2      s0 = s1 + s2          fabs  s0, s1    s0 = |s1|
//      fsub s0, s1, s2      s0 = s1 - s2          fneg  s0, s1    s0 = -s1
//      fmul s0, s1, s2      s0 = s1 * s2          fsqrt s0, s1    s0 = square root of s1
//      fdiv s0, s1, s2      s0 = s1 / s2          fmov  s0, s1    s0 = s1 (copy)
//      fmadd s0, s1, s2, s3 s0 = s1 * s2 + s3     (ONE instruction, ONE rounding)
//
//  A float divided by zero does not crash: 1.0 / 0.0 is inf (C course M5). No trap, no flag
//  you must check.
//
//  fmadd is "fused": the product is not rounded before the add, so the result can differ in
//  the last bit from fmul + fadd. Clang uses it for  a * b + c  even at -O0, so your
//  assembly and the C course's cast_ray agree best when you use it where C has  a * b + c.
//  (The tests allow 0.0001 of difference for exactly this reason.)
//
//  ---------------------------------------------------------------------------------
//  2. WHERE CONSTANTS COME FROM
//  ---------------------------------------------------------------------------------
//
//  There is no "mov s0, 0.1". Three ways, from simple to general:
//
//    a. fmov s0, #1.0       only for numbers that fit 8 bits: 0.5, 1.0, 2.0, 3.0, 0.25, -1.0 ...
//       fmov s0, wzr        zero (copies the bits of wzr, which are 0)
//    b. from memory: a .float in a const section, loaded like A1's strings:
//           .section __TEXT,__const
//           Lc:  .float 0.1
//           adrp x9, Lc@PAGE
//           ldr  s0, [x9, Lc@PAGEOFF]
//    c. from its BITS, built in an integer register (A1's movz/movk) and copied over:
//           1e30 as a float is the 32 bits 0x7149F2CA
//           movz w9, #0xF2CA
//           movk w9, #0x7149, lsl #16
//           fmov s0, w9          copies the BITS (no conversion): the number 0x7149F2CA
//                                would NOT become 1.9e9, it becomes 1e30
//
//  Not the same thing: scvtf s0, w9 converts the VALUE (lesson a6_2).
//
//  ---------------------------------------------------------------------------------
//  3. ARGUMENTS AND THE RESULT
//  ---------------------------------------------------------------------------------
//
//  Float arguments go in s0, s1, s2 ... (s0-s7), the result comes back in s0. Integer and
//  pointer arguments keep using x0, w0 ...: the two lists are counted SEPARATELY (lesson
//  a6_3). A function that calls nothing and uses only s0-s7 and s16-s31 needs no frame:
//  those are scratch, like x9-x15.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    fmov s0, #0.1                 (a constant that doesn't fit 8 bits)
//        error: expected compatible register or floating-point constant
//        -> section 2, way b or c.
//    fadd s0, w1, s2               (an integer register in a float instruction)
//        error: invalid operand for instruction
//    fadd d0, s1, s2               (a double and floats in one instruction)
//        error: invalid operand for instruction
//        -> all operands the same size: all s or all d. (fcvt d0, s1 widens a float.)
//    returning the result in w0    no message: the caller reads s0, so the driver prints
//                                  whatever s0 held before (often your first argument).
//    ldr s0, [x9] on a .double     no message: you read the first half of a 64-bit number,
//                                  and the driver prints a tiny garbage number.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a6_1_float_registers.c)
// =====================================================================================

        .section __TEXT,__const
        .p2align 2
Ltenth: .float  0.1

        .text

// Worked example 1. float hypot2(float a, float b): sqrt(a*a + b*b).
// fmul, then fmadd (s1 * s1 + s2 in one go), then fsqrt.
        .global _hypot2
        .p2align 2
_hypot2:
        fmul    s2, s0, s0              // s2 = a * a
        fmadd   s2, s1, s1, s2          // s2 = b * b + s2
        fsqrt   s0, s2                  // the result goes in s0
        ret

// Worked example 2. float tenth(void): 0.1, loaded from memory (way b).
        .global _tenth
        .p2align 2
_tenth:
        adrp    x9, Ltenth@PAGE
        ldr     s0, [x9, Ltenth@PAGEOFF]
        ret

// Worked example 3. float big(void): 1e30, built from its bits (way c).
        .global _big
        .p2align 2
_big:
        movz    w9, #0xF2CA
        movk    w9, #0x7149, lsl #16
        fmov    s0, w9
        ret

// TODO(you) warm-up 1: float half(float v): v / 2, with  fmov s1, #0.5  and fmul.
//   The driver prints half(3.0) = 1.500

// TODO(you) warm-up 2: float dist2(float x0, float y0, float x1, float y1): the distance
//   between two points: sqrt((x1-x0)^2 + (y1-y0)^2). Arguments arrive in s0, s1, s2, s3.
//   fsub twice, then like hypot2. The driver prints dist2(0, 0, 3, 4) = 5.000

// TODO(you) warm-up 3: float inv_abs(float v): |1 / v| (the "delta" of the ray caster).
//   Put 1.0 in a register (fmov s1, #1.0), fdiv, fabs. The driver prints
//   inv_abs(-0.25) = 4.000  and  inv_abs(0) = inf  (no crash: it divides by zero).

// Stubs so the driver links before you start (replace each with your function):
        .global _half
        .p2align 2
_half:
        ret
        .global _dist2
        .p2align 2
_dist2:
        ret
        .global _inv_abs
        .p2align 2
_inv_abs:
        ret
