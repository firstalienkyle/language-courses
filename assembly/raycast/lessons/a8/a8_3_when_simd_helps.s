// =====================================================================================
//  LESSON A8.3: when SIMD helps and when it doesn't: measuring
//  Run it:  make a8_3_when_simd_helps           (driver: lessons/a8/x_a8_3_when_simd_helps.c)
// =====================================================================================
//
//  You can run this lesson at any time. It also links YOUR lessons/shade_neon.s and
//  lessons/color.s when they exist: until asm_shade_pixels is written the NEON line says
//  "not written yet" (or "result DIFFERS" while the file is still the do-nothing stub).
//
//  ---------------------------------------------------------------------------------
//  1. WHEN SIMD HELPS
//  ---------------------------------------------------------------------------------
//
//  One NEON instruction does 4, 8 or 16 lanes of work, but only if the lanes are
//  NEIGHBOURS in memory and get the SAME operation:
//
//      GOOD   a row of pixels (clear, fill_rect rows, the shading in this step)
//             a long array of numbers: sum, copy, scale
//      BAD    a wall column: the pixels of one column are 1280 bytes apart (ROW_BYTES, A5),
//             so there are no 16 neighbouring bytes to load with one ld1
//             a texture lookup: every pixel reads a different, unrelated address (a "gather")
//             a short array: 3 pixels never fill a register, the scalar tail (and the call
//             itself) costs as much as the vector work saved
//
//  Not every gain is 4x either: the numbers still have to come from memory. 64000 pixels =
//  256 KB; they fit in the cache, so the computer is not waiting for RAM here and NEON wins
//  clearly. A loop over data of 100 MB would be limited by RAM speed, and SIMD would help much less.
//
//  ---------------------------------------------------------------------------------
//  2. HOW THE DRIVER MEASURES
//  ---------------------------------------------------------------------------------
//
//  C (since C17):  timespec_get(&t, TIME_UTC)  fills t.tv_sec and t.tv_nsec with the time of day.
//  The driver calls each shader 20 times on 64000 pixels, times every call and prints the BEST
//  (smallest) time: the best run is the one that the other programs on your computer disturbed
//  the least. Three versions run on the same data:
//
//      C         the driver's own loop, compiled like your C course (-O0 and the sanitizers:
//                slow, but exactly what `make run` uses for the "C" renderers)
//      scalar    scalar_shade_pixels below: one pixel per round, no vectors (like clang's output)
//      NEON      your asm_shade_pixels, 4 pixels per round (only when you have written it)
//
//  The expected SHAPE of the numbers (the exact milliseconds depend on your computer):
//
//      C          about 1 ms          (the sanitizers add checks to every access)
//      scalar     about 0.1 ms
//      NEON       clearly smaller than scalar (about 2 to 4 times: the loop does 4 pixels per
//                 round, but loading and storing the pixels still takes its time)
//
//  The second part times two tiny calls, 1 million times each: shading 1 pixel and 3 pixels.
//
//  ---------------------------------------------------------------------------------
//  3. WORKED EXAMPLE: scalar_shade_pixels (the comparison)
//  ---------------------------------------------------------------------------------
//
//  The same job as shade_pixels, one pixel per round with the A4 bit-field instructions,
//  written in the lesson so the comparison needs nothing of yours: below.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    Believing one measurement. A single run can be 2x off (another program ran, the CPU was
//    waking up). That is why the driver takes the best of 20 and why your first call is thrown away.
//    Measuring the wrong thing: a loop the compiler could delete (the result is never used)
//    would "take 0 ms". The driver sums the pixels at the end and prints the sum.
//    Comparing a sanitized -O0 C loop with assembly and calling the result "NEON is 100x
//    faster". Most of that gap is the C build, not SIMD: compare NEON with the SCALAR line.
//    (The A9 lesson measures C at -O2 too.)
//
// =====================================================================================
//  THE CODE (C calls this: see x_a8_3_when_simd_helps.c)
// =====================================================================================

        .text

// Worked example. void scalar_shade_pixels(uint32_t *dst, const uint32_t *src, int count,
// uint32_t factor): dst[i] = shade_color(src[i], factor) for count pixels, one at a time.
        .global _scalar_shade_pixels
        .p2align 2
_scalar_shade_pixels:
        cmp     w2, #0
        b.le    Lscalar_done            // count <= 0: nothing to do
Lscalar_loop:
        ldr     w9, [x1], #4            // one pixel
        mov     w14, #0                 // the result, built channel by channel (top byte stays 0)
        ubfx    w10, w9, #16, #8        // red
        mul     w10, w10, w3
        lsr     w10, w10, #8
        bfi     w14, w10, #16, #8
        ubfx    w10, w9, #8, #8         // green
        mul     w10, w10, w3
        lsr     w10, w10, #8
        bfi     w14, w10, #8, #8
        ubfx    w10, w9, #0, #8         // blue
        mul     w10, w10, w3
        lsr     w10, w10, #8
        bfi     w14, w10, #0, #8
        str     w14, [x0], #4
        subs    w2, w2, #1
        b.ne    Lscalar_loop
Lscalar_done:
        ret

// -------------------------------------------------------------------------------------
// TODO(you) warm-up 1: run  make a8_3_when_simd_helps  and write your numbers here, in this
//   comment, after you finished shade_neon.s (re-run it, the NEON line appears):
//
//       C ______ ms     scalar ______ ms     NEON ______ ms     NEON is ______ x faster than scalar
//
// TODO(you) warm-up 2: the driver's second part prints how long 1 million calls with 1 pixel
//   and with 3 pixels took, scalar and NEON. Write ONE sentence here about why NEON is no
//   faster (maybe slower) for 1 or 3 pixels. Think about what your function does before and
//   after the vector loop (the frame, the factor, the tail):
//
//       ____________________________________________________________________________
