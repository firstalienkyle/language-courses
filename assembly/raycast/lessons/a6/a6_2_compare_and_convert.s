// =====================================================================================
//  LESSON A6.2: comparing floats (fcmp, fcsel) and converting (scvtf, fcvtzs, fcvtms)
//  Run it:  make a6_2_compare_and_convert       (driver: lessons/a6/x_a6_2_compare_and_convert.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. fcmp: THE SAME FLAGS AS cmp
//  ---------------------------------------------------------------------------------
//
//      Python / C              ARM64
//      if a < b: ...           fcmp  s0, s1          sets N Z C V, like cmp (lesson a3_2)
//                              b.mi  Lless           "minus": a < b
//      if a == b               b.eq
//      m = a if a < b else b   fcsel s0, s0, s1, mi  s0 = (a < b) ? s0 : s1   (like csel, a4_3)
//
//  Use b.mi (or b.lt) for "less than", b.gt / b.ge for greater, b.eq / b.ne for equal.
//  The only constant fcmp accepts is zero:  fcmp s0, #0.0.  Anything else goes in a register
//  first (fmov s1, #1.0).
//
//  NaN ("not a number", e.g. 0.0 / 0.0) is neither smaller, equal nor bigger. fcmp then
//  sets the flags to "unordered" (b.vs is taken). b.mi is false for it, b.lt is TRUE for it:
//  the two names differ ONLY there. The ray caster never meets NaN, so use b.mi and keep
//  it for "strictly less".
//
//  ---------------------------------------------------------------------------------
//  2. CONVERTING BETWEEN int AND float
//  ---------------------------------------------------------------------------------
//
//  In C a cast changes the VALUE: (float)3 is 3.0, (int)2.7f is 2. The CPU does that with
//  instructions that change the register kind:
//
//      C                      ARM64              the result
//      (float)n               scvtf s0, w0       int -> float (x0 for a long)
//      (int)v                 fcvtzs w0, s0      toward Zero: cuts the fraction
//      (int)floorf(v)         fcvtms w0, s0      toward Minus infinity: the floor
//      Python: int(v)  = fcvtzs         math.floor(v) = fcvtms
//
//          v         fcvtzs (int)   fcvtms (floor)
//        -2.5           -2              -3
//        -0.5            0              -1
//         2.5            2               2
//         3.0            3               3
//
//  For positive v the two agree. For negative v they do NOT, and a ray caster's coordinates
//  can be anything: the start tile is the FLOOR, so use fcvtms. Do not confuse these with
//  fmov s0, w0 (lesson a6_1), which copies bits and converts nothing.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    fcmp s0, #1.0                 error: expected floating-point constant #0.0
//    fcvtzs w0, w1                 (converting from an integer register)
//        error: invalid operand for instruction
//        -> fcvt... goes float -> int; scvtf goes int -> float.
//    fcsel s0, s1, #0.0, eq        error: unexpected floating point literal
//        -> fcsel takes registers only (like csel).
//    fcvtzs where the floor is needed   no message: the driver shows floor(-0.5) = 0
//        instead of -1 for the "truncating" version.
//    cmp w9, w10 on the bits of two floats   works for positives, WRONG for negatives
//        (the sign is stored apart from the size, so among negative floats a bigger bit
//        pattern means a SMALLER number): the driver shows that less_bits(-1.0, -2.0) = 1.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a6_2_compare_and_convert.c)
// =====================================================================================

        .text

// Worked example 1. int floor_int(float v): the floor.  And its wrong twin trunc_int.
        .global _floor_int
        .p2align 2
_floor_int:
        fcvtms  w0, s0                  // toward minus infinity
        ret

        .global _trunc_int
        .p2align 2
_trunc_int:
        fcvtzs  w0, s0                  // toward zero: wrong for negatives if you wanted floor
        ret

// Worked example 2. float sign_or_zero(float v): 1.0, -1.0 or 0.0. Two fcsel, no branch.
        .global _sign_or_zero
        .p2align 2
_sign_or_zero:
        fmov    s1, #1.0
        fmov    s2, #-1.0
        fmov    s3, wzr                 // 0.0
        fcmp    s0, #0.0                // one compare, its flags used twice
        fcsel   s4, s1, s3, gt          // v > 0 ? 1.0 : 0.0
        fcsel   s0, s2, s4, mi          // v < 0 ? -1.0 : (the line above)
        ret

// Worked example 3. float min_f(float a, float b): the smaller one.
        .global _min_f
        .p2align 2
_min_f:
        fcmp    s0, s1
        fcsel   s0, s0, s1, mi          // a < b ? a : b
        ret

// The mistake from section 3, kept as a function so you can see it:
// int less_bits(float a, float b) compares the BITS as signed integers.
        .global _less_bits
        .p2align 2
_less_bits:
        fmov    w9, s0                  // the bit pattern of a (bits only, no conversion)
        fmov    w10, s1
        cmp     w9, w10
        cset    w0, lt
        ret

// TODO(you) warm-up 1: float maxf(float a, float b): the bigger one (fcmp + fcsel, like
//   min_f). The driver prints maxf(-1, -2) = -1.000   maxf(3, 7) = 7.000

// TODO(you) warm-up 2: float safe_inv(float v): 1e30 if v == 0, else 1 / v. Build 1e30 from
//   its bits (lesson a6_1, way c: 0x7149F2CA), fdiv (it is harmless to divide by zero here),
//   fcmp s0, #0.0, then fcsel with eq. The driver prints
//   safe_inv(0) = 1e+30   safe_inv(4) = 0.250

// TODO(you) warm-up 3: int floor_and_frac(float v, float *frac): returns floor(v) and stores
//   v - floor(v) in *frac. v arrives in s0, the pointer in x0 (separate counting): fcvtms
//   w0 ... then scvtf s1, w0 (back to float), fsub, str s1, [x0]. Careful: w0 is the return
//   value AND x0 the pointer: keep the pointer's use before you overwrite w0 (or copy it to x9).
//   The driver prints  floor_and_frac(-1.25) = -2  0.750

// Stubs so the driver links before you start (replace each with your function):
        .global _maxf
        .p2align 2
_maxf:
        ret
        .global _safe_inv
        .p2align 2
_safe_inv:
        ret
        .global _floor_and_frac
        .p2align 2
_floor_and_frac:
        mov     w0, #0
        ret
