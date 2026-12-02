// =====================================================================================
//  LESSON A8.1: vector registers: one instruction, many numbers
//  Run it:  make a8_1_vector_registers          (driver: lessons/a8/x_a8_1_vector_registers.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. ONE REGISTER, SEVERAL NUMBERS
//  ---------------------------------------------------------------------------------
//
//  The registers x0-x30 hold ONE number each. The vector registers v0-v31 are 128 bits
//  = 16 bytes wide, and an instruction can treat that space as many small numbers. You
//  choose the "arrangement" after the register name. Each small number is called a LANE:
//
//      v0.16b   16 lanes of 1 byte        v0.8h   8 lanes of 2 bytes (h = "half word")
//      v0.4s     4 lanes of 4 bytes       v0.2d   2 lanes of 8 bytes (d = "double word")
//      v0.8b     8 lanes of 1 byte: only the LOW half of the register (8 bytes)
//      v0.4h     4 lanes of 2 bytes: only the low half too
//
//  The same register under other names (A7 showed  q0 = 16 bytes):
//      q0 = all 16 bytes   d0 = low 8   s0 = low 4   h0 = low 2   b0 = low 1
//
//  One instruction works on ALL lanes at once. Here is the idea next to code you know:
//
//      Python                          C                              ARM64
//      [a + b for a, b in zip(x, y)]   for (i = 0; i < 4; i++)        add v0.4s, v1.4s, v2.4s
//      (NumPy:  x + y)                     r[i] = x[i] + y[i];
//
//  "Single Instruction, Multiple Data" = SIMD. NEON is the name of ARM's SIMD. In the
//  game, 4 pixels are 16 bytes = exactly one v register. Memory is little-endian (A4), so
//  byte 0 of the register is the BLUE of pixel 0:
//
//      v0.16b  [ b0 g0 r0 00 | b1 g1 r1 00 | b2 g2 r2 00 | b3 g3 r3 00 ]
//      v0.4s   [    pixel 0  |    pixel 1  |    pixel 2  |    pixel 3  ]
//
//  The vector registers are separate from x0-x30: there is no "w0" inside a v register.
//  The calling rule (A2): v0-v7 and v16-v31 you may change freely; of v8-v15 only the LOW
//  8 bytes (d8-d15) must come back unchanged. This lesson and the game use v0-v7 only.
//
//  ---------------------------------------------------------------------------------
//  2. LOADING AND STORING: ld1 / st1
//  ---------------------------------------------------------------------------------
//
//      ld1  {v0.4s}, [x0]            load 16 bytes from [x0] into v0
//      ld1  {v0.4s}, [x0], #16       the same, then x0 += 16   (post-index, like A0)
//      st1  {v0.4s}, [x0], #16       store 16 bytes, then x0 += 16
//      ld1  {v0.8b}, [x0]            only 8 bytes: the low half of v0 (the upper half becomes 0)
//
//  The arrangement in ld1 only says how the bytes are labelled; all of .16b .8h .4s load
//  the same 16 bytes. The post-index amount must equal the bytes moved: 16 for .16b/.8h/.4s,
//  8 for .8b/.4h. There is NO  [x0, #16]  or  [x0, x1, lsl #2]  form for ld1: add to the
//  pointer first.
//
//  ---------------------------------------------------------------------------------
//  3. FILLING A REGISTER, MOVING ONE LANE, ADDING UP THE LANES
//  ---------------------------------------------------------------------------------
//
//      dup   v1.4s, w1               copy w1 into every 4-byte lane  (v1 = [w1 w1 w1 w1])
//      dup   v1.8h, w1               the low 16 bits of w1 into all 8 lanes
//      mov   w0, v0.s[2]             read lane 2 (of the .4s lanes) into w0
//      mov   v0.s[1], w1             write w1 into lane 1; the other lanes stay as they are
//      umov  w0, v0.h[3]             read a 2-byte (or 1-byte) lane: this form is called umov
//      fmov  s0, w1                  w1 into lane 0, every other bit of v0 becomes 0
//      fmov  w0, s0                  the low 4 bytes of v0 back to w0
//      addv  s0, v1.4s               add all 4 lanes together; the SUM is written to s0
//      smax  v0.4s, v1.4s, v2.4s     per lane: the larger signed number
//      add   v0.4s, v1.4s, v2.4s     per lane: add (same for sub, and, orr, eor, mul ...)
//
//  The sum of lanes of different sizes: addv b0, v0.16b / addv h0, v0.8h / addv s0, v0.4s.
//  The result keeps the lane size, so it wraps like that size too (bytes: after 255).
//
//  ---------------------------------------------------------------------------------
//  4. WORKED EXAMPLES (below; the driver prints their result)
//  ---------------------------------------------------------------------------------
//
//    add4(dst, a, b)       four additions with ONE add: ld1, ld1, add, st1
//    add_bytes(dst, a, b)  the same bytes added as 16 separate bytes (.16b): compare the
//                          answers: the lanes do not talk to each other, there is no carry
//    fill4(p, v, n4)       n4 times 4 cells = v: dup, then a store loop (like lesson a3_1)
//    lane2(p)              reads only lane 2 of 4 numbers
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES (the messages are real)
//  ---------------------------------------------------------------------------------
//
//    umull v0.4s, v1.4s, v2.4h       (lanes of different sizes: the next lesson's multiply
//                                     needs HALF-width inputs)
//        error: invalid operand for instruction
//    add v0.4s, v1.4s, v2.8h         (three registers, two different arrangements)
//        error: invalid operand for instruction
//        -> every operand of an add must use the SAME arrangement. The assembler marks the
//           first operand that doesn't fit (the caret ^ under it).
//    ld1 {v0.4s}, [x0], #8           (loads 16 bytes but moves the pointer by 8)
//        error: invalid operand for instruction
//        -> the number after # must be the bytes loaded: #16 for .4s, .8h, .16b.
//    ld1 {v0.4s}, [x0, #16]          (no offset form)
//        error: invalid operand for instruction
//        -> add x0, x0, #16  first, or use the post-index form.
//    dup v7.8h, x3                   (a 64-bit x register as a source of 8 halfwords)
//        error: invalid operand for instruction
//        -> dup takes a w register for .16b .8h .4s lanes and an x register only for .2d.
//    mov w0, v0.h[0]                 (a 2-byte lane read)
//        error: invalid operand for instruction
//        -> write  umov w0, v0.h[0].
//    add v0.4s on pixels             no message, but the lanes are whole 4-byte numbers:
//        0x00FF00FF + 0x00010001 = 0x01000100 as ONE number: the carry flows from the blue
//        channel into the green channel. With  add v0.16b  every byte is its own lane and
//        wraps at 256 instead. The driver prints both. Always pick the arrangement that
//        matches the SIZE OF THE NUMBERS you are working with.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a8_1_vector_registers.c)
// =====================================================================================

        .text

// Worked example 1. void add4(int *dst, const int *a, const int *b): dst[i] = a[i] + b[i],
// i = 0..3. One add instead of four.
        .global _add4
        .p2align 2
_add4:
        ld1     {v0.4s}, [x1]           // v0 = a[0..3]   (16 bytes)
        ld1     {v1.4s}, [x2]           // v1 = b[0..3]
        add     v0.4s, v0.4s, v1.4s     // four 32-bit additions at once
        st1     {v0.4s}, [x0]           // dst[0..3] = the sums
        ret

// Worked example 2. void add_bytes(uint8_t *dst, const uint8_t *a, const uint8_t *b):
// dst[i] = a[i] + b[i] for 16 bytes: sixteen separate byte lanes (wrap at 256).
        .global _add_bytes
        .p2align 2
_add_bytes:
        ld1     {v0.16b}, [x1]
        ld1     {v1.16b}, [x2]
        add     v0.16b, v0.16b, v1.16b  // .16b: a byte never carries into its neighbour
        st1     {v0.16b}, [x0]
        ret

// Worked example 3. void fill4(uint32_t *p, uint32_t v, int n4): n4 groups of 4 cells = v.
// (With n4 = 0 nothing is written.)
        .global _fill4
        .p2align 2
_fill4:
        cbz     w2, Lf4_done            // n4 == 0: nothing to do
        dup     v0.4s, w1               // v0 = [v v v v]
Lf4_loop:
        st1     {v0.4s}, [x0], #16      // 4 cells, then p += 16 bytes
        subs    w2, w2, #1
        b.ne    Lf4_loop
Lf4_done:
        ret

// Worked example 4. int lane2(const int *p): returns p[2], through a vector lane.
        .global _lane2
        .p2align 2
_lane2:
        ld1     {v0.4s}, [x0]
        mov     w0, v0.s[2]             // lane 2 of the .4s lanes -> w0
        ret

// -------------------------------------------------------------------------------------
// TODO(you) warm-up 1: void max4(int *dst, const int *a, const int *b): dst[i] = the larger
//   of a[i] and b[i], i = 0..3 (signed ints). It is add4 with a different instruction: smax.
//   The driver prints  2 9 -3 8  for {1, 9, -3, 4} and {2, 0, -5, 8}.
//
// TODO(you) warm-up 2: int sum_lanes(const int *p): p[0] + p[1] + p[2] + p[3]. Load the four
//   numbers, then addv s0, v0.4s adds the lanes into s0, then fmov w0, s0 takes it out.
//   The driver prints 10 for {1, 2, 3, 4}.

// Stubs so the driver links before you start (replace each with your function):
        .global _max4
        .p2align 2
_max4:
        ret
        .global _sum_lanes
        .p2align 2
_sum_lanes:
        mov     w0, #0
        ret
