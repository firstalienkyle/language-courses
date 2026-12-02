// =====================================================================================
//  LESSON A5.2: clamping with csel, and why a wrong guess costs time
//  Run it:  make a5_2_branch_free               (driver: lessons/a5/x_a5_2_branch_free.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. csel AGAIN (lesson a4_3), now for clamping
//  ---------------------------------------------------------------------------------
//
//  A3 clipped with  cmp / b.ge / mov / label: a branch around one instruction. A4 (lesson
//  a4_3) showed csel, "d = cond ? a : b" in one instruction.
//
//  Clamping a value v into lo ... hi is two of them (max, then min):
//
//      C:  if (v < lo) v = lo;          cmp   w0, w1
//          if (v > hi) v = hi;          csel  w0, w0, w1, ge      // v >= lo ? v : lo
//                                       cmp   w0, w2
//                                       csel  w0, w0, w2, le      // v <= hi ? v : hi
//
//  csel only takes REGISTERS. A number goes in a register first (mov w9, #199), or use wzr,
//  the register that always reads 0 (csel w0, w0, wzr, ge  is "v >= 0 ? v : 0").
//  Three more in the same family:
//      cset  w0, lo          w0 = 1 if "lower" else 0     (lesson a5_1)
//      cneg  w0, w1, lt      w0 = -w1 if "less than" else w1 (an absolute value is cmp + cneg)
//      csinc w0, w1, w2, ge  w0 = w1, or w2 + 1 (not w2!): a different thing, easy to mix up
//
//  ---------------------------------------------------------------------------------
//  2. WHY BOTHER: a branch the CPU guesses wrong is slow
//  ---------------------------------------------------------------------------------
//
//  The CPU does not wait for a compare to finish: it GUESSES which way the branch goes and
//  starts on the next instructions already. If the guess was wrong, it throws that work away
//  and starts again: about 10-15 cycles lost on an Apple M-chip. A csel is one instruction
//  that takes about 1 cycle, always.
//
//      the data               branchy clamp                       csel clamp
//      sorted / all in range  the guess is nearly always right    1 cycle each
//      random                 the guess is wrong often            1 cycle each
//
//  At about 3 GHz one cycle is 0.3 ns: a 12-cycle miss is about 4 ns. A frame clamps
//  thousands of numbers, and later (A9) you will measure whole frames. The driver here
//  clamps 10 million numbers each way and times it with timespec_get (the same clock as
//  Python's time.perf_counter: wall time). It runs each version once to warm up the caches,
//  then 5 times, and prints the BEST time.
//
//  The driver is built at -O0 with the sanitizers like every driver, but the clamping
//  loops are your assembly, so that does not slow them. What to expect (the numbers differ
//  per machine):
//
//      random data:   branchy several times slower than csel
//      sorted data:   close (the branches are easy to guess), csel still a bit ahead
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    csel w0, w0, #199, le            (a number inside csel)
//        error: invalid operand for instruction
//        -> mov w9, #199 first, then csel w0, w0, w9, le
//    csel x0, w0, wzr, ge             (x destination, w sources)
//        error: invalid operand for instruction
//        -> every register of one csel has the same width: all w or all x
//    cmp w1, x2                       (a w and an x in one compare)
//        error: expected compatible register, symbol or integer in range [0, 4095]
//    the condition turned round       no message. clamp_reversed below uses  csel w0, w0, wzr, lt
//        (keep v when it is NEGATIVE) and gt for the upper limit: it returns 199 for almost
//        everything. The driver shows it: clamp_reversed(-7), (250), (120). Say the csel
//        as a sentence: "v if v is ... else the limit".
//    csinc where you meant csel       no message: you get lo + 1 instead of lo.
//    cmp on w0 but csel on x0         no message: the upper half of x0 may hold junk
//        from an earlier instruction or from the caller. Use w everywhere for an int.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a5_2_branch_free.c)
// =====================================================================================

        .text

// Worked example 1. void clamp_array_branchy(int *a, long n, int lo, int hi):
// every a[i] becomes min(max(a[i], lo), hi). The A3 way: compare and branch.
//   x0 = a, x1 = n, w2 = lo, w3 = hi
        .global _clamp_array_branchy
        .p2align 2
_clamp_array_branchy:
        cbz     x1, Lb_done
Lb_loop:
        ldr     w9, [x0]
        cmp     w9, w2
        b.ge    Lb_not_low              // v >= lo: no low clamp
        mov     w9, w2                  // v < lo: v = lo
        b       Lb_store
Lb_not_low:
        cmp     w9, w3
        b.le    Lb_store                // v <= hi: keep it
        mov     w9, w3                  // v > hi: v = hi
Lb_store:
        str     w9, [x0], #4
        subs    x1, x1, #1
        b.ne    Lb_loop
Lb_done:
        ret

// Worked example 2. The same function with csel: no branch except the loop's own.
        .global _clamp_array_csel
        .p2align 2
_clamp_array_csel:
        cbz     x1, Lc_done
Lc_loop:
        ldr     w9, [x0]
        cmp     w9, w2
        csel    w9, w9, w2, ge          // v = v >= lo ? v : lo
        cmp     w9, w3
        csel    w9, w9, w3, le          // v = v <= hi ? v : hi
        str     w9, [x0], #4
        subs    x1, x1, #1
        b.ne    Lc_loop
Lc_done:
        ret

// The mistake from section 3: int clamp_reversed(int v), meant to clamp v to 0 ... 199.
        .global _clamp_reversed
        .p2align 2
_clamp_reversed:
        cmp     w0, #0
        csel    w0, w0, wzr, lt         // WRONG: the condition is turned round
        mov     w9, #199
        cmp     w0, w9
        csel    w0, w0, w9, gt          // WRONG too
        ret

// TODO(you) warm-up 1: int clamp_row(int y): y clamped to 0 ... 199 with two csel (the
//   good version of clamp_reversed above). No branch. w0 = y, result in w0. The driver
//   prints -7, 250, 120 and the two edges.

// TODO(you) warm-up 2: int abs_csel(int v): the absolute value. cmp w0, #0 and ONE cneg
//   (it negates when the condition holds). No branch. The driver prints -9, 9, 0, and
//   -2147483647 (which has a positive twin).

// TODO(you) timing run (no code): make a5_2_branch_free, then paste the four numbers
//   (ms for random / sorted data, branchy / csel) into the comment below and say in one
//   sentence which of the two data sets showed the bigger difference, and why.
//
//   MY NUMBERS:
//     random   branchy:  ___ ms    csel:  ___ ms
//     sorted   branchy:  ___ ms    csel:  ___ ms
//   WHY:

// Stubs so the driver links before you start (replace each with your function):
        .global _clamp_row
        .p2align 2
_clamp_row:
        mov     w0, #-12345             // a stub: not a number the driver expects
        ret
        .global _abs_csel
        .p2align 2
_abs_csel:
        mov     w0, #-12345
        ret
