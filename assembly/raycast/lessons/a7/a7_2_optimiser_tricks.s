// =====================================================================================
//  LESSON A7.2: what -O2 does (and which trick you will copy)
//  Run it:  make a7_2_optimiser_tricks     (driver: lessons/a7/x_a7_2_optimiser_tricks.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE IDEA: the same C, fewer and wider instructions
//  ---------------------------------------------------------------------------------
//
//  In a7_1 you saw -O0 (every variable on the stack) against -O2 (5 instructions instead of
//  20). The optimiser does about six different things. You will meet each one in a listing
//  sooner or later, so here they are, each with a snippet clang really wrote for a tiny C
//  function (trimmed: the boring lines are taken out).
//
//  A) REGISTERS INSTEAD OF THE STACK. At -O0 the variable n lives in [sp, #8] and is loaded
//     again at every use. At -O2 it lives in a register for its whole life. You always did
//     this by hand. (a7_1 showed it.)
//
//  B) INLINING. A call to a small function is replaced by the function's body. In Python,
//     calling a function costs time; in C at -O2, small functions often cost NOTHING: rgb(r, g, b)
//     is three instructions, so clang writes those three where the call was. Afterwards the
//     function may have no caller left, and a debugger or nm can no longer find it. (-O0 never inlines.)
//
//  C) STRENGTH REDUCTION: a cheap operation instead of an expensive one. C:  y * 320
//     -O0:  mov w9, #320 ; mul ...         -O2:  two instructions, no mul:
//
//         add     w8, w0, w0, lsl #2       w8 = y + y*4  = y * 5
//         lsl     w0, w8, #6               w0 = y * 5 * 64 = y * 320
//
//     (A multiply was a few cycles; a shift is one. That is also why you do x * 4 as  lsl #2.)
//
//  D) UNROLLING. The loop does 2, 4, 8 elements per round, so the loop's own instructions
//     (counter, compare, branch) run less often. The price: n might not be a multiple of the
//     round size, so clang adds a TAIL loop for the leftover elements. Always. Section 3.
//
//  E) WIDE (VECTOR) STORES. A q register is 16 bytes wide: four pixels at once. This is
//     "SIMD"; A8 teaches vector registers properly. For this step you need only three lines:
//
//         dup     v0.4s, w2                copy the 32-bit colour in w2 into all FOUR slots of v0
//         stp     q0, q0, [x0], #32        store 16 + 16 bytes = 8 pixels, then x0 += 32
//         str     w2, [x0], #4             (the scalar store you know, for the tail)
//
//     Here is clang's -O2 for  void fill32(unsigned *p, long n, unsigned v)  { p[i] = v ... }:
//
//         dup.4s  v0, w2                   (clang writes v0.4s as "dup.4s v0": same instruction)
//     loop:
//         stp     q0, q0, [x9, #-32]       two stores of 32 bytes each,
//         stp     q0, q0, [x9], #64        so 16 pixels per round: clang unrolled TWICE on top
//         subs    x10, x10, #16
//         b.ne    loop
//     ... and after the loop, tails: a 4-pixel loop with  str q0, [x10], #16 , then a 1-pixel
//     loop with  str w2, [x8], #4.
//
//     That is the plan for asm_clear: 8 pixels per round, no tail. 64000 / 8 = 8000 rounds.
//
//  F) csel INSTEAD OF BRANCHES (A4, A5): you did it yourself: clamp255 in a7_1.
//
//  WHY -O2 CODE IS HARD TO STEP THROUGH IN lldb: lines of C are mixed, a variable may live in a
//  register for only part of the function, and half of the code is the unrolled/tail versions.
//  That is why you debug at -O0 and measure at -O2 (A9).
//
//  Your own code is not -O2 and not -O0: it is what you decided. The skill of this step is
//  taking ONE idea (E: wider stores) and typing it yourself, with its tail.
//
//  ---------------------------------------------------------------------------------
//  2. WORKED EXAMPLE 1: times320 without a multiply
//  ---------------------------------------------------------------------------------
//
//  320 = 256 + 64, so  y * 320 = (y << 8) + (y << 6). Two shifts and one add: the add takes
//  a shifted register for free (A0), so it is two instructions:

        .text

// unsigned times320_ex(unsigned y) = y * 320
        .global _times320_ex
        .p2align 2
_times320_ex:
        lsl     w1, w0, #8              // y * 256
        add     w0, w1, w0, lsl #6      // + y * 64
        ret

//  ---------------------------------------------------------------------------------
//  3. WORKED EXAMPLE 2: unrolling by 4, with its tail
//  ---------------------------------------------------------------------------------
//
//  C:   long total = 0;  for (i = 0; i < n; i++) total += p[i];
//  Unrolled by 4: n / 4 rounds that add FOUR elements, then n % 4 single rounds (the tail).
//
//      rounds = n >> 2           (lsr #2: divide by 4)
//      left   = n & 3            (and #3: the remainder of n / 4. Works because 4 is a power of 2)

// long sum4(const long *p, long n)
        .global _sum4
        .p2align 2
_sum4:
        mov     x2, #0                  // total
        lsr     x3, x1, #2              // rounds of 4
        cbz     x3, Lsum4_tail          // fewer than 4 elements: only the tail
Lsum4_quad:
        ldp     x4, x5, [x0], #16       // p[0], p[1]; p += 2 longs
        ldp     x6, x7, [x0], #16       // p[2], p[3]; p += 2 longs
        add     x2, x2, x4
        add     x2, x2, x5
        add     x2, x2, x6
        add     x2, x2, x7
        subs    x3, x3, #1
        b.ne    Lsum4_quad
Lsum4_tail:
        and     x3, x1, #3              // 0..3 elements left over
        cbz     x3, Lsum4_done
Lsum4_one:
        ldr     x4, [x0], #8
        add     x2, x2, x4
        subs    x3, x3, #1
        b.ne    Lsum4_one
Lsum4_done:
        mov     x0, x2
        ret

//  ---------------------------------------------------------------------------------
//  4. WORKED EXAMPLE 3: fill32, eight pixels per round (the shape of your asm_clear)
//  ---------------------------------------------------------------------------------
//
//  Same idea with a vector store and the tail of section 3. This is the loop of E above,
//  without clang's extra unrolling: 8 pixels = 32 bytes per round.

// void fill32(uint32_t *p, long n, uint32_t v): p[0..n-1] = v, any n >= 0
        .global _fill32
        .p2align 2
_fill32:
        dup     v0.4s, w2               // v0 = v v v v
        lsr     x3, x1, #3              // rounds of 8 pixels
        cbz     x3, Lf32_tail
Lf32_wide:
        stp     q0, q0, [x0], #32       // 8 pixels, p += 8 pixels (32 bytes)
        subs    x3, x3, #1
        b.ne    Lf32_wide
Lf32_tail:
        and     x3, x1, #7              // 0..7 pixels left
        cbz     x3, Lf32_done
Lf32_one:
        str     w2, [x0], #4
        subs    x3, x3, #1
        b.ne    Lf32_one
Lf32_done:
        ret

//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES (the driver runs each of them)
//  ---------------------------------------------------------------------------------
//
//    unrolling without a tail          no message. The function is right for n = 4, 8, 12, ... and
//                                      silently skips the last n % 4 elements for every other n.
//                                      The driver: broken_sum4 with n = 6 adds only 4 numbers.
//    stp q0, q0, [x0], #16             (stores 32 bytes but moves the pointer only 16)
//                                      no message: the pointer advances half as far as the stores
//                                      reach, so each round overwrites half of the last one, and
//                                      the rounds (counted for 8 pixels each) run out before the
//                                      buffer's end: n = 16 writes only 12 pixels.
//                                      The driver shows the picture: broken_fill32.
//    stp q0, q0, [x0], #2000           the post-index must be a multiple of 16 and at most 1008:
//        error: index must be a multiple of 16 in range [-1024, 1008].
//    stp q0, [x0], #32                 (stp takes TWO registers)
//        error: invalid operand for instruction
//    dup v0.4s, x2                     (dup of a 32-bit lane takes a w register)
//        error: invalid operand for instruction
//    using v8 (or d8) without saving it    d8-d15 are callee-saved (A2: "the low 64 bits"), just
//                                      like x19-x28. v0-v7 and v16-v31 are free to use.
//                                      No error at build time: the caller's d8 is simply destroyed.
//                                      tests/test_rewrite.c catches it: "x19-x28, d8-d15 preserved".
//                                      The driver does the same check on broken_uses_v8.
//
//  Two small functions for the driver's demos (do not edit them):

// void uses_v0(void)       harmless: v0 is a scratch register
        .global _uses_v0
        .p2align 2
_uses_v0:
        movi    v0.4s, #0
        ret

// void broken_uses_v8(void)    destroys the caller's d8
        .global _broken_uses_v8
        .p2align 2
_broken_uses_v8:
        movi    v8.4s, #0
        ret

// int d8_survives(void (*fn)(void)): puts a known number in d8, calls fn, 1 if d8 is unchanged
        .global _d8_survives
        .p2align 2
_d8_survives:
        stp     x29, x30, [sp, #-32]!
        mov     x29, sp
        str     d8, [sp, #16]           // our own caller's d8: given back at the end
        mov     x9, #0x5A5A
        fmov    d8, x9
        blr     x0
        fmov    x10, d8
        mov     x9, #0x5A5A
        cmp     x10, x9
        cset    w0, eq
        ldr     d8, [sp, #16]
        ldp     x29, x30, [sp], #32
        ret

// The two broken functions, for the driver.

// long broken_sum4(const long *p, long n): sum4 WITHOUT the tail
        .global _broken_sum4
        .p2align 2
_broken_sum4:
        mov     x2, #0
        lsr     x3, x1, #2
        cbz     x3, Lbs4_done
Lbs4_quad:
        ldp     x4, x5, [x0], #16
        ldp     x6, x7, [x0], #16
        add     x2, x2, x4
        add     x2, x2, x5
        add     x2, x2, x6
        add     x2, x2, x7
        subs    x3, x3, #1
        b.ne    Lbs4_quad
Lbs4_done:
        mov     x0, x2
        ret

// void broken_fill32(uint32_t *p, long n, uint32_t v): 8 pixels stored, 4 pixels moved
        .global _broken_fill32
        .p2align 2
_broken_fill32:
        dup     v0.4s, w2
        lsr     x3, x1, #3
        cbz     x3, Lbf32_done
Lbf32_wide:
        stp     q0, q0, [x0], #16
        subs    x3, x3, #1
        b.ne    Lbf32_wide
Lbf32_done:
        ret

//  ---------------------------------------------------------------------------------
//  6. WARM-UPS
//  ---------------------------------------------------------------------------------
//
// TODO(you) warm-up 1: the comparison table of YOUR A3-A6 functions. Count the instructions
//   of the C course's version at -O0 and at -O2 (clang compiles it again each time):
//
//       mkdir -p .build/cmp
//       clang -O0 -std=c17 -I../../c/raycast/lessons -c ../../c/raycast/lessons/draw.c -o .build/cmp/draw.O0.o
//       clang -O2 -std=c17 -I../../c/raycast/lessons -c ../../c/raycast/lessons/draw.c -o .build/cmp/draw.O2.o
//       objdump -d --no-show-raw-insn --disassemble-symbols=_clear .build/cmp/draw.O2.o | grep -cE '^ +[0-9a-f]+:'
//
//   and for yours:   make count FN=asm_clear
//   Do the same for fill_rect (draw.c), rgb and shade_color (the C file where YOU put them),
//   and cast_ray (the ray C file). Also open  make listing SRC=draw  and look at clear.
//   Fill in (the driver does not check this table; Claude reads it in the review):
//
//     function         yours (asm)    clang -O0    clang -O2
//     clear            ____           ____         ____
//     fill_rect        ____           ____         ____
//     rgb              ____           ____         ____
//     shade_color      ____           ____         ____
//     cast_ray         ____           ____         ____
//
//   Then ONE sentence: where is -O2 shorter than you, and where are you shorter than -O2?
//   (Careful: -O2 may inline rgb into callers: then its own copy is tiny or the symbol is gone.)
//
// TODO(you) warm-up 2: unsigned times320_you(unsigned y) = y * 320 WITHOUT mul: shifts and adds
//   only (worked example 1 is one way; try the other one: y * 5, then shift by 6). 7 -> 2240.
//   The driver tests 2000 values and prints "times320_you ok".
//
// Stub so the driver links (replace its body):
        .global _times320_you
        .p2align 2
_times320_you:
        ret
