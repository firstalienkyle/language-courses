// =====================================================================================
//  LESSON A9.2: measuring honestly: median, -O0 vs -O2, the 16.7 ms budget
//  Run it:  make a9_2_measuring               (driver: lessons/a9/x_a9_2_measuring.c)
// =====================================================================================
//
//  The driver also links your C course's library, so it can time your C clear()
//  against your lessons/clear.s (A3) and your lessons/sum.s (A0). Whatever you haven't
//  written yet prints "not written yet": the lesson runs at any time. (Run it after
//  steps A0 and A3 for the full picture.)
//
//  You already timed things in A5 and A8 (timespec_get around a call; best of N). A9 adds
//  four rules of honest measuring, and make bench (step 8 of the guide) follows them.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT TO MEASURE AND HOW
//  ---------------------------------------------------------------------------------
//
//      Python                       C (time.h)                          ARM64
//      t0 = perf_counter()          timespec_get(&t0, TIME_UTC);        (nothing: assembly has no
//      f(); t1 = perf_counter()     f(); timespec_get(&t1, TIME_UTC);   clock worth using: you time
//      timeit.repeat(f, number=N)   ms = (t1 - t0) in milliseconds      your function from C)
//
//  Four rules:
//    1. THROW THE FIRST CALL AWAY. It runs with a cold cache and a sleeping CPU.
//    2. REPEAT, and take the MEDIAN (the middle value of the sorted times), not the mean (one
//       slow outlier wrecks a mean) and not the best (a lucky run flatters you). A8 used the
//       best because it only compared three versions; A9 wants "how long does a frame really
//       take", and that is the typical run.
//    3. USE THE RESULT. If nothing reads what the work produced, an optimising compiler may
//       delete the work: the clock then says 0.000 ms. The driver adds every result to a
//       global `sink` and prints it. (At -O0 nothing is deleted; make bench builds C at -O2.)
//    4. SAME WORK, SAME BUILD. Compare like with like: the "C" in the game is -O0 plus the
//       sanitizers (slow on purpose: they check every access); a real C program is -O2.
//       A8's "NEON is 100x faster than C" compared your assembly with a sanitized -O0 loop:
//       most of that was the build, not the vectors. make bench builds the C course a second time
//       at -O2 without sanitizers, so you can see how big that part is.
//
//  ---------------------------------------------------------------------------------
//  2. THE BUDGET
//  ---------------------------------------------------------------------------------
//
//  A game at 60 frames per second has  1000 ms / 60 = 16.7 ms  per frame for EVERYTHING
//  (input, 3D, HUD, the window). So a number in milliseconds only means something next to
//  that: 0.2 ms is 1.2 % of a frame; 20 ms is too slow.
//
//      fraction of a frame = ms / 16.7          frames per second at most = 1000 / ms
//
//  ---------------------------------------------------------------------------------
//  3. WHAT NOT TO CONCLUDE
//  ---------------------------------------------------------------------------------
//
//    "My assembly is 40x faster": faster than WHAT build? (rule 4). And of how much of the frame?
//    A function that is 40x faster but only 2 % of the frame saves 2 %.
//    One run is a number, not a result: run the driver twice. If the two medians differ by more
//    than 10-20 %, something else on the computer was busy; close it and run again.
//    A measurement says WHERE the time goes only when you measure the parts: make bench's
//    ASM line includes the C helpers asm_render_frame calls (cosf, wall_shade, ...): they get
//    faster at -O2 too, so the ASM number changes between the two runs although your .s didn't.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    timing with the first call included    the first of the 8 timings is much bigger (the driver
//                                           prints it as "first call (thrown away)").
//    a loop whose result nobody uses        no message at all: -O2 deletes it, 0.000 ms.
//    sum_pairs on an ODD n                  no message: it reads one long past the array; the
//                                           sum is wrong (it adds a neighbour in memory).
//    comparing a time in ms with one in ns  1 ms = 1,000,000 ns: print units next to numbers.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a9_2_measuring.c)
// =====================================================================================

        .text

// Worked example. long sum_pairs(const long *arr, long n): the A0 sum, two longs per round
// with ldp. n must be even (like the stp loop of A3).
        .global _sum_pairs
        .p2align 2
_sum_pairs:
        mov     x2, #0                  // total
        lsr     x1, x1, #1              // rounds = n / 2
        cbz     x1, Lsp_done
Lsp_loop:
        ldp     x3, x4, [x0], #16       // two longs, then arr += 16 bytes
        add     x2, x2, x3
        add     x2, x2, x4
        subs    x1, x1, #1
        b.ne    Lsp_loop
Lsp_done:
        mov     x0, x2
        ret

// TODO(you) warm-up 1: long sum_four(const long *arr, long n): the same sum, FOUR longs per
//   round (two ldp, lesson a7: unrolling); n is a multiple of 4. Then run the driver three times
//   and paste the median lines of the 1,000,000-element test here as a comment, e.g.
//       // C loop 1.8 ms   sum_array 0.4 ms   sum_pairs 0.3 ms   sum_four 0.3 ms
//   and write ONE sentence: which one is fastest, and is it 4x faster than the one-at-a-time loop?
//   (It will not be: the loop is limited by memory and by the add chain, not by the loop counter.
//   Say in your sentence what you see.)
//   The driver checks each sum against the right one (first line of the output): (right) or (WRONG).

// TODO(you) warm-up 2: a comment, in this file, of two calculations from the output of the
//   second part of the driver (clear: 64000 pixels):
//       (a) what fraction of a 60 fps frame (16.7 ms) is one C clear(), and one asm_clear()?
//       (b) the highest frame rate each would allow if clear were ALL there is (1000 / ms)?
//   Use the median ms/frame the driver prints (the driver prints (a) too: check yours against it).

// Stub so the driver links before you start (replace it with your function):
        .global _sum_four
        .p2align 2
_sum_four:
        mov     x0, #0
        ret
