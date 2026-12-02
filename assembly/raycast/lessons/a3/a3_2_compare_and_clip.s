// =====================================================================================
//  LESSON A3.2: compares, signed vs unsigned, and clipping
//  Run it:  make a3_2_compare_and_clip          (driver: lessons/a3/x_a3_2_compare_and_clip.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. cmp: a subtraction that only keeps the flags
//  ---------------------------------------------------------------------------------
//
//  A0 used  subs x1, x1, #1 / b.ne  (subtract, set the flags, branch on them).
//  cmp a, b  is  subs  that throws the result away: it only sets the flags for a - b.
//  The branch after it says WHICH comparison you mean:
//
//      C (int: signed)   ARM64      C (unsigned, pointers)   ARM64
//      a == b            b.eq       a == b                   b.eq
//      a != b            b.ne       a != b                   b.ne
//      a <  b            b.lt       a <  b                   b.lo   ("lower")
//      a <= b            b.le       a <= b                   b.ls   ("lower or same")
//      a >  b            b.gt       a >  b                   b.hi   ("higher")
//      a >= b            b.ge       a >= b                   b.hs   ("higher or same")
//
//  Python has only one kind of integer, so there "<" is always the signed one.
//
//  ---------------------------------------------------------------------------------
//  2. WHY TWO KINDS: the same bits, two meanings
//  ---------------------------------------------------------------------------------
//
//  The register does not know if it holds an int or an unsigned. -3 as 32 bits is
//  0xFFFFFFFD: as a signed number that's -3, as an unsigned one 4294967293. So
//
//      cmp  w0, #0         with w0 = -3
//      b.lt ...            taken:      -3 < 0
//      b.lo ...            NOT taken:  4294967293 is not lower than 0
//
//  The rule: x, y, w, h are ints -> b.lt b.le b.gt b.ge. Addresses and sizes -> b.lo b.ls b.hi b.hs.
//
//  ---------------------------------------------------------------------------------
//  3. CLIPPING ONE SIDE: the span [x, x + w) inside [0, limit)
//  ---------------------------------------------------------------------------------
//
//      C                                     Python
//      int start = x < 0 ? 0 : x;            start = max(x, 0)
//      int end = x + w;                      end = min(x + w, limit)
//      if (end > limit) end = limit;
//      int len = end - start;                return max(end - start, 0)
//      return len > 0 ? len : 0;
//
//  In assembly each "if" is a compare and a branch around one instruction:
//
//              cmp   w0, #0
//              b.ge  Lstart_ok           // x >= 0: keep it
//              mov   w0, #0              // else start = 0
//      Lstart_ok:
//
//  (A4 has csel, which does this without a branch.)
//
//  ---------------------------------------------------------------------------------
//  4. int ARGUMENTS: only the w half is yours
//  ---------------------------------------------------------------------------------
//
//  An int arrives in w0..w7. On Apple the upper 32 bits of x0..x7 are UNDEFINED: whatever the
//  caller left there. So:
//    - compare and compute ints with w registers:  cmp w0, #0   (cmp x0, #0 would look at junk)
//    - before an int becomes part of an address, widen it:  sxtw x9, w0  (sign-extend: copies
//      bit 31 into bits 32-63, so -3 stays -3), or use the  w1, sxtw #2  forms of lesson a3_1.
//  Writing a w register clears the upper half, so after  add w9, w0, w2  x9 is clean (but only
//  correct as a 64-bit number if the result is >= 0).
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    b.lo for "x < 0"            no message: negative numbers count as huge, so the driver
//                                would print  is_on_screen(-3, 10) = 1.
//    cmp w0, #64000              error: expected compatible register, symbol or integer in range [0, 4095]
//                                -> a compare immediate is 0..4095. Put the number in a register
//                                first (mov w9, #320 works; 64000 needs movz/movk).
//    clipping the length but not the start
//                                no message: the rectangle starts at x = -10, off the picture,
//                                and the first 10 pixels land at the end of the PREVIOUS row.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a3_2_compare_and_clip.c)
// =====================================================================================

        .text

// Worked example 1. int clamp(int v, int lo, int hi): lo if v < lo, hi if v > hi, else v.
        .global _clamp
        .p2align 2
_clamp:
        cmp     w0, w1
        b.ge    Lcl_not_low             // v >= lo: not too low
        mov     w0, w1                  // v = lo
        ret
Lcl_not_low:
        cmp     w0, w2
        b.le    Lcl_done                // v <= hi: fine as it is
        mov     w0, w2                  // v = hi
Lcl_done:
        ret

// Worked example 2. int is_on_screen(int x, int y): 1 if 0 <= x < 320 and 0 <= y < 200, else 0.
        .global _is_on_screen
        .p2align 2
_is_on_screen:
        cmp     w0, #0
        b.lt    Lon_no                  // signed: x < 0
        cmp     w0, #320
        b.ge    Lon_no
        cmp     w1, #0
        b.lt    Lon_no
        cmp     w1, #200
        b.ge    Lon_no
        mov     w0, #1
        ret
Lon_no:
        mov     w0, #0
        ret

// TODO(you) warm-up 1: int max_int(int a, int b): the bigger one. One cmp, one branch.
//   The driver prints  max_int(-3, 2) = 2   max_int(7, -1) = 7   max_int(-8, -2) = -2
//   Then try the mistake once: use b.hs instead of b.ge and read what max_int(-3, 2) gives.

// TODO(you) warm-up 2: int span_length(int x, int w, int limit): how many of the cells
//   x .. x+w-1 lie inside 0 .. limit-1 (section 3). 0 if none, also for w <= 0.
//   The driver prints  span_length(-10, 30, 320) = 20   (310, 30, 320) = 10   (400, 5, 320) = 0
//                      (5, -5, 320) = 0   (100, 20, 320) = 20
//   This is half of asm_fill_rect's clipping: keep it, you'll want it there.

// Stubs so the driver links before you start (replace each with your function):
        .global _max_int
        .p2align 2
_max_int:
        mov     w0, #0
        ret
        .global _span_length
        .p2align 2
_span_length:
        mov     w0, #0
        ret
