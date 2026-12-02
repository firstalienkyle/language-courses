// =====================================================================================
//  LESSON A9.1: keeping a BIG function organised: register map, frame diagram, local labels
//  Run it:  make a9_1_big_functions            (driver: lessons/a9/x_a9_1_big_functions.c)
// =====================================================================================
//
//  Your asm_render_frame is about 150 lines and calls ten functions. Nothing in this lesson
//  is a new instruction: A1 taught frames, A2 the saved registers, A6 floats in calls. What is
//  new is HOW TO PLAN so that 150 lines stay readable and correct.
//
//  ---------------------------------------------------------------------------------
//  1. PLAN ON PAPER FIRST: THE REGISTER MAP
//  ---------------------------------------------------------------------------------
//
//  In C and Python the compiler / interpreter keeps your variables. In assembly YOU decide where
//  each variable lives, for the whole function, and write it down. A variable that is still
//  needed after a `bl` must be in a CALLEE-SAVED register (x19-x28, d8-d15), or in the frame.
//
//      Python                          C                              ARM64 register map (a comment!)
//      def sum_cos(a, n):              float sum_cos(const float *a,  //  x19  a  (the pointer, moves on)
//          total = 0.0                                int n) {        //  w20  n  (counts down)
//          for v in a[:n]:                 float total = 0;           //  s8   total (d8 saved!)
//              total += cos(v)             for (...) total += cosf(*a++);
//          return total                    return total; }
//
//  Why s8 and not s16? cosf is a C function: it may use s0-s7 and s16-s31 freely. Only d8-d15
//  come back unchanged (lesson a6_3 section 1). The map is a comment at the top of the function:
//  you will read it 20 times while typing.
//
//  ---------------------------------------------------------------------------------
//  2. THE FRAME DIAGRAM AND THE MIRRORED PROLOGUE / EPILOGUE
//  ---------------------------------------------------------------------------------
//
//  Draw the stack frame, lowest address (sp) first, and give every slot a number:
//
//      sp + 0    x29, x30           (A1: the frame record, always first)
//      sp + 16   x19, x20           (the callee-saved x registers you use)
//      sp + 32   d8                 (the callee-saved FLOAT register you use: 8 bytes)
//      sp + 40   (padding)          total 40 -> rounded UP to 48: sp must stay a multiple of 16
//
//  The prologue stores slot by slot, the epilogue loads the same slots in the opposite order
//  ("mirror images"). Names for the offsets make that checkable:
//
//      .equ    F_X19, 16                  stp x19, x20, [sp, #F_X19]
//      .equ    F_D8,  32                  str d8, [sp, #F_D8]
//
//  A local variable that lives in memory (a struct you pass by address) gets a slot too:
//
//      C:  RayHit hit;  make(&hit);          ARM64:  add x0, sp, #F_HIT      // x0 = &hit
//                                                    bl  _make
//
//  Calling a C function that returns a Vec2: the result comes back in s0 and s1 (A6). Passing
//  one: in s0, s1 as well.  Python has no frame to draw (the interpreter keeps every local in
//  a dict for you); here the frame IS that dict, and you manage it by hand.
//
//  ---------------------------------------------------------------------------------
//  3. LOCAL LABELS: L-prefixed names, or numbers
//  ---------------------------------------------------------------------------------
//
//  A label starting with L stays inside the .o file (A2): nm doesn't show it. Two functions of
//  one file must not use the same name, so every label begins with the function's initials
//  (Lsc_loop, Lsc_done). The alternative is a NUMERIC label: reusable, as many "1:" as you like.
//
//      Lsc_loop:  ...                           1:  ldr s0, [x19], #4
//                 subs w20, w20, #1                 bl  _cosf
//                 b.ne Lsc_loop                     fadd s8, s8, s0
//                                                   subs w20, w20, #1
//                                                   b.ne 1b          // "1 backward": the nearest 1: above
//
//      b.le 2f      "2 forward": the nearest 2: BELOW this line.       2:
//
//  b/b.cond/cbz all accept them. They are never in nm, you can reuse 1: and 2: in the next loop.
//  Use names for the labels people must find (Lsc_done), numbers for tiny loops.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    total kept in s16 over  bl _cosf   no message: the sum is wrong, sometimes only a little,
//                                       because cosf is free to overwrite s16. Use s8-s15.
//    stp x29, x30, [sp, #-40]!          (a 24-byte struct + 16 = 40: not rounded up to 48)
//        no assembler message. At the first  bl  that touches the stack the program dies:
//        "zsh: bus error  ./a9_1_big_functions", exit status 138 (a misaligned sp: A1).
//    b 1b   with the 1: label BELOW it  (or  b 1f  with nothing below)
//        error: directional label undefined
//    the same label twice in a file     Lloop: ... Lloop: ...
//        error: symbol 'Lloop' is already defined
//    an epilogue that doesn't mirror the prologue (ldp x19, x20 from the wrong slot, or a
//        different #size): ret jumps to garbage. In lldb  bt  shows a nonsense address.
//    str s8, [sp, #32] to save a callee-saved float: it saves only 32 of the 64 bits. It happens
//        to work for floats (the upper half is not used by C) but the rule says d8: write d8.
//    .equ F_HIT, 16 AFTER the add that uses it  (add x0, sp, #F_HIT):
//        error: expected compatible register, symbol or integer in range [0, 4095]
//
// =====================================================================================
//  THE CODE (C calls these: see x_a9_1_big_functions.c)
// =====================================================================================

        .equ    F_X19, 16               // _sum_cos frame (48 bytes)
        .equ    F_D8,  32

        .equ    RH_MAP_X, 12            // the driver's Hit: distance 0, px 4, py 8, map_x 12, map_y 16,
        .equ    RH_MAP_Y, 16            // side 20: 24 bytes (the same shape as the game's RayHit)
        .equ    HS_HIT,   16            // _hit_sum frame: x29/x30 at 0, the Hit at 16..39, 48 in all

        .text

// Worked example 1. float sum_cos(const float *a, int n): the sum of cosf(a[i]), a bl in a loop.
// Register map:  x19 = a (moves on)   w20 = n (counts down)   s8 = total (saved as d8)
        .global _sum_cos
        .p2align 2
_sum_cos:
        stp     x29, x30, [sp, #-48]!
        mov     x29, sp
        stp     x19, x20, [sp, #F_X19]
        str     d8, [sp, #F_D8]
        mov     x19, x0                 // a
        mov     w20, w1                 // n (an int: only w1 is valid)
        movi    d8, #0                  // total = 0.0
        cmp     w20, #0
        b.le    Lsc_done                // n <= 0: nothing to add
Lsc_loop:
        ldr     s0, [x19], #4           // s0 = *a++
        bl      _cosf                   // s0 = cosf(s0); x19, w20, s8 survive
        fadd    s8, s8, s0
        subs    w20, w20, #1
        b.ne    Lsc_loop
Lsc_done:
        fmov    s0, s8                  // the result
        ldr     d8, [sp, #F_D8]         // the epilogue: the prologue backwards
        ldp     x19, x20, [sp, #F_X19]
        ldp     x29, x30, [sp], #48
        ret

// Worked example 2. int hit_sum(void (*make)(Hit *)): a LOCAL struct. make(&hit) fills it;
// return hit.map_x + hit.map_y. The struct lives in the frame: its address is  sp + HS_HIT.
// No callee-saved register is needed (nothing must survive a call but the stack itself).
        .global _hit_sum
        .p2align 2
_hit_sum:
        stp     x29, x30, [sp, #-48]!   // 16 + 24 = 40, rounded up to 48
        mov     x29, sp
        mov     x9, x0                  // make
        add     x0, sp, #HS_HIT         // the argument: &hit
        blr     x9                      // make(&hit)
        ldr     w9, [sp, #HS_HIT + RH_MAP_X]
        ldr     w10, [sp, #HS_HIT + RH_MAP_Y]
        add     w0, w9, w10
        ldp     x29, x30, [sp], #48
        ret

// TODO(you) warm-up 1: float sum_sin_cos(const float *a, int n): the sum over i of
//   (sinf(a[i]) + cosf(a[i])). Like sum_cos, with two calls per round, and the loop labels
//   NUMERIC (section 3): 1: and b.ne 1b for the loop, b.le 2f and 2: for the "n <= 0" exit.
//   Write the register map and the frame diagram as comments first. a[i] must still be there
//   for the second call: keep it in s9 (saved as d9, so the frame gets one more slot; the
//   total of 16 + 16 + 16 is 48 again, or lay it out as you like, as long as it is a multiple of 16).
//   The driver prints  {0, 0}: 2.000   {1, 2}: 1.875   n = 0: 0.000

// TODO(you) warm-up 2: int hit_tiles(void (*make)(Hit *)): like hit_sum, but returns
//   map_x * 10 + map_y. Copy hit_sum's frame (a 24-byte local, 48 in all) and change the
//   arithmetic: mov w11, #10 / madd.  The driver's make writes (3, 4): it prints 34.

// Stubs so the driver links before you start (replace each with your function):
        .global _sum_sin_cos
        .p2align 2
_sum_sin_cos:
        ret
        .global _hit_tiles
        .p2align 2
_hit_tiles:
        ret
