// =====================================================================================
//  LESSON A3.1: filling memory: store loops, two at a time, and pixel (x, y) addresses
//  Run it:  make a3_1_store_loops               (driver: lessons/a3/x_a3_1_store_loops.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A STORE LOOP: str with post-index
//  ---------------------------------------------------------------------------------
//
//  A0 read an array with  ldr x2, [x0], #8  (load, then move the pointer on). Storing is the
//  same with str. A pixel is a uint32_t: 4 bytes, so a w register and a step of 4:
//
//      Python                  C                        ARM64
//      buf[i] = v; i += 1      *p++ = v;                str  w1, [x0], #4
//
//  A counting loop (n = how many are left), like A0's sum:
//
//      Lloop:  str   w2, [x0], #4        // *p = v, then p += 4 bytes
//              subs  x1, x1, #1          // n -= 1, sets the flags
//              b.ne  Lloop               // until n == 0
//
//  ---------------------------------------------------------------------------------
//  2. TWO AT A TIME: stp, and the end-pointer loop
//  ---------------------------------------------------------------------------------
//
//      stp  w2, w2, [x0], #8      stores w2 at [x0] AND at [x0 + 4], then x0 += 8
//
//  Half the loop rounds for the same work (the game clears 64000 pixels every frame). It only
//  works for an EVEN count: with an odd count the last round writes one pixel too many.
//
//  Instead of counting, you can compute where to STOP and compare the pointer with it:
//
//      C:      for (uint32_t *p = buf, *end = buf + n; p < end; p += 2) { p[0] = v; p[1] = v; }
//
//              add   x9, x0, x1, lsl #2  // x9 = end = buf + n * 4   (lsl #2 = times 4)
//      Lloop:  stp   w2, w2, [x0], #8
//              cmp   x0, x9              // compare the pointer with the end (lesson a3_2)
//              b.lo  Lloop               // "lower": addresses are unsigned numbers
//
//  ---------------------------------------------------------------------------------
//  3. ELEMENT i OF AN ARRAY: [base, index, lsl #2]
//  ---------------------------------------------------------------------------------
//
//      C:  v = p[i];   (uint32_t, 4 bytes each)   address = p + i * 4
//
//      ldr  w9, [x0, x1, lsl #2]       x1 is a 64-bit index (long)
//      str  w9, [x0, w1, sxtw #2]      w1 is an int: sxtw first makes it 64-bit, keeping the
//                                      sign (so p[-1] works), then times 4
//
//  The shift must match the element size: #2 for 4-byte elements, #3 for 8 (A0's longs).
//  The same "extended register" form works in add:  add x9, x0, w1, sxtw #2  (x9 = &p[i]).
//  uxtw instead of sxtw: the int is known to be >= 0, so the upper half is just zeros.
//
//  ---------------------------------------------------------------------------------
//  4. PIXEL (x, y): y * width + x with madd
//  ---------------------------------------------------------------------------------
//
//  The picture is stored row by row (C course M1): pixel (x, y) is pixels[y * 320 + x].
//  madd (A2) does the multiply and the add in ONE instruction:
//
//      madd  w9, w3, w1, w2          w9 = w3 * w1 + w2  =  y * width + x
//
//  One row down = 320 pixels = 1280 bytes:  add x9, x9, #1280.
//
//  The game's buffer is the C global  uint32_t pixels[]  in draw.c. You reach it like A1's
//  strings, with adrp + @PAGEOFF; a C name gets a leading underscore:
//
//      adrp  x9, _pixels@PAGE
//      add   x9, x9, _pixels@PAGEOFF      // x9 = &pixels[0]
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    str w1, [x0], #1280             (one row down in a post-index)
//        error: index must be an integer in range [-256, 255].
//        -> the post-index step is small. Use  add x0, x0, #1280  as its own instruction.
//    ldr w0, [x0, x1, lsl #3]        (the shift of 8-byte elements, on 4-byte ones)
//        error: expected 'lsl' or 'sxtx' with optional shift of #0 or #2
//    str w4, [x0, w1, lsl #2]        (an int index without saying how to widen it)
//        error: expected 'uxtw' or 'sxtw' with optional shift of #0 or #2
//    stp loop with an ODD count      no message: one pixel too many is written. The driver
//                                    shows it with fill_pairs(grid, 23, 7).
//    forgetting the  lsl #2          no message: the index is used as a byte count, so every
//                                    cell lands 4x too close to the start.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a3_1_store_loops.c)
// =====================================================================================

        .text

// Worked example 1. void fill_pairs(uint32_t *p, long n, uint32_t v): p[0..n-1] = v.
// Two cells per store, so n must be even (try 23 in the driver output to see why).
        .global _fill_pairs
        .p2align 2
_fill_pairs:
        add     x9, x0, x1, lsl #2      // x9 = end = p + n * 4 bytes
        cmp     x0, x9
        b.hs    Lfp_done                // n == 0: nothing to do
Lfp_loop:
        stp     w2, w2, [x0], #8        // p[0] = p[1] = v, then p += 2 cells
        cmp     x0, x9
        b.lo    Lfp_loop                // not at the end yet
Lfp_done:
        ret

// Worked example 2. void set_cell(uint32_t *grid, int width, int x, int y, uint32_t v):
// grid[y * width + x] = v.
        .global _set_cell
        .p2align 2
_set_cell:
        madd    w9, w3, w1, w2          // w9 = y * width + x   (32-bit: they are ints)
        str     w4, [x0, w9, sxtw #2]   // grid[w9] = v
        ret

// TODO(you) warm-up 1: void fill_count(uint32_t *p, long n, uint32_t v): p[0..n-1] = v,
//   one cell per str (post-index), counting n down to 0 (section 1). n = 0 must write nothing:
//   check it with cbz before the loop. The driver prints a grid of 3s, guard untouched.

// TODO(you) warm-up 2: void fill_row(uint32_t *grid, int width, int y, uint32_t v): every
//   cell of row y = v. Address of the row start: madd for y * width (+ 0), then
//   add x9, x0, w9, sxtw #2. Then width stores. The driver prints row 2 (the third) all 9.

// Stubs so the driver links before you start (replace each with your function):
        .global _fill_count
        .p2align 2
_fill_count:
        ret
        .global _fill_row
        .p2align 2
_fill_row:
        ret
