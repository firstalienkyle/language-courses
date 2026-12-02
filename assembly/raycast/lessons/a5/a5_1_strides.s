// =====================================================================================
//  LESSON A5.1: walking down a column (strides), signed "/ 2", one compare for a range
//  Run it:  make a5_1_strides                   (driver: lessons/a5/x_a5_1_strides.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A STRIDE: the step is not 1 element, it is one whole row
//  ---------------------------------------------------------------------------------
//
//  A3 filled a row: next pixel = next cell = +4 bytes. A wall slice is a COLUMN. The picture
//  is stored row after row (C course M1), so the pixel below (x, y) is a whole row later:
//
//      pixel (x, y)      is at index  y * 320 + x
//      pixel (x, y + 1)  is at index  y * 320 + x + 320        a step of 320 pixels
//                                                              = 320 * 4 = 1280 BYTES
//
//      Python                  C                          ARM64
//      i += WIDTH              p += WIDTH;                add  x9, x9, #1280
//
//  In C, p += 320 on a uint32_t pointer moves 320 CELLS. In assembly a pointer register is
//  counted in BYTES: you must do the times-4 yourself. 1280 fits the 12-bit number of add
//  (0 ... 4095). The post-index form of str does NOT: its number must be -256 ... 255. So a
//  step of one row is its own instruction:
//
//              str   w4, [x10]              // store the pixel
//              add   x10, x10, #1280        // one row down
//
//  Worked example (width 8 so the driver can print it: a row is 8 cells = 32 bytes):
//  draw_column8(grid, x, y0, y1, v) sets rows y0 ... y1 (both included) of column x to v:
//
//      C:  for (int y = y0; y <= y1; y++) grid[y * 8 + x] = v;
//
//  The assembly walks a pointer and counts the rows, like A3's loops. It is below.
//
//  ---------------------------------------------------------------------------------
//  2. "/ 2" OF A SIGNED NUMBER: sdiv rounds toward zero, asr rounds down
//  ---------------------------------------------------------------------------------
//
//  The wall's top row is  (200 - h) / 2.  When h is bigger than 200 that is NEGATIVE.
//  There are two ways to halve a signed number and they differ on odd negatives:
//
//      C (int)       ARM64              -3 / 2    -2 / 2    3 / 2
//      v / 2         sdiv (A1)          -1        -1        1       toward zero, like C
//      v >> 1        asr w0, w0, #1     -2        -1        1       down, like Python's -3 // 2
//
//  Python's // also rounds down, so  -3 // 2  is -2 but C's  -3 / 2  is -1. The asr is
//  cheaper (no divide), but it gives the C course's answer only for v >= 0. For the
//  wall it would not change the picture (a negative top is clamped to 0 anyway), but A9's
//  textured columns need the C answer, so use sdiv here. sdiv takes only registers:
//
//              mov   w10, #2
//              sdiv  w9, w9, w10            // w9 = w9 / 2, toward zero
//
//  ---------------------------------------------------------------------------------
//  3. ONE COMPARE FOR "0 <= x < 320"
//  ---------------------------------------------------------------------------------
//
//      C                                  Python
//      if (x < 0 || x >= 320) return;     if not 0 <= x < 320: return
//
//  That is two compares and two branches. Remember A3: the same 32 bits are -1 for a signed
//  compare and 4294967295 for an unsigned one. A negative int, read as unsigned, is HUGE, so
//  it is bigger than 319 too. So ONE unsigned compare does both jobs:
//
//              cmp   w1, #320               // w1 = x: only the w half! (x1 has junk above)
//              b.hs  Lreject                // unsigned >= 320: x >= 320 OR x < 0
//
//  C says the same with a cast:  if ((unsigned)x >= 320) return;
//  Or you want a 0/1 answer: cset w0, lo sets w0 = 1 if the last compare said "lower", else 0.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    str w4, [x10], #1280             (one row down inside a post-index store)
//        error: index must be an integer in range [-256, 255].
//        -> add x10, x10, #1280 as its own instruction.
//    sdiv w9, w9, #2                  (sdiv with a number)
//        error: invalid operand for instruction
//        -> put the 2 in a register first: mov w10, #2 / sdiv w9, w9, w10
//    add x11, x0, w11, lsl #2         (an int index added to a pointer, without sxtw)
//        error: expected '[su]xt[bhw]' with optional integer in range [0, 4]
//        -> add x11, x0, w11, sxtw #2
//    a step counted in cells instead of bytes   no message. The stride is in BYTES: draw_column8
//        needs 32. The driver draws the wrong one (draw_column8_cells): every second cell along
//        the rows, not down a column.
//    asr instead of sdiv on a negative    no message. The driver prints both for -3, -2, 3
//        and for -201 (what  (200 - 401) / 2  needs): sdiv gives -100, asr gives -101.
//    cmp x1, #320 instead of cmp w1, #320    no message. x1 holds junk above the int, so
//        x = 5 can look like a huge number and be rejected. The test puts 0xDEADBEEF there.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a5_1_strides.c)
// =====================================================================================

        .text

// Worked example 1. void draw_column8(uint32_t *grid, int x, int y0, int y1, uint32_t v):
// grid is 8 cells wide; sets rows y0..y1 of column x to v. (Assumes y0 <= y1: no checks.)
//   w1 = x, w2 = y0, w3 = y1, w4 = v
        .global _draw_column8
        .p2align 2
_draw_column8:
        sub     w9, w3, w2              // y1 - y0
        add     w9, w9, #1              // w9 = number of rows
        mov     w10, #8                 // cells per row
        madd    w10, w2, w10, w1        // w10 = y0 * 8 + x   (the first cell)
        add     x10, x0, w10, sxtw #2   // x10 = grid + cell * 4 bytes
Lcol_loop:
        str     w4, [x10]               // one cell
        add     x10, x10, #32           // one row down: 8 cells * 4 bytes
        subs    w9, w9, #1
        b.ne    Lcol_loop
        ret

// The same function with the classic mistake: the step is 8 (cells), not 32 (bytes).
        .global _draw_column8_cells
        .p2align 2
_draw_column8_cells:
        sub     w9, w3, w2
        add     w9, w9, #1
        mov     w10, #8
        madd    w10, w2, w10, w1
        add     x10, x0, w10, sxtw #2
Lcells_loop:
        str     w4, [x10]
        add     x10, x10, #8            // WRONG: 8 bytes = 2 cells, still in the same row
        subs    w9, w9, #1
        b.ne    Lcells_loop
        ret

// void draw_diagonal8(uint32_t *grid, uint32_t v): cells 0, 9, 18, ... 45 (six cells).
// One row down AND one cell right = 8 + 1 cells = 36 bytes.   w1 = v
        .global _draw_diagonal8
        .p2align 2
_draw_diagonal8:
        mov     w9, #6
Ldiag_loop:
        str     w1, [x0]
        add     x0, x0, #36
        subs    w9, w9, #1
        b.ne    Ldiag_loop
        ret

// int half_toward_zero(int v): v / 2 the C way.
        .global _half_toward_zero
        .p2align 2
_half_toward_zero:
        mov     w9, #2
        sdiv    w0, w0, w9
        ret

// int half_down(int v): v >> 1, rounding down (arithmetic shift).
        .global _half_down
        .p2align 2
_half_down:
        asr     w0, w0, #1
        ret

// TODO(you) warm-up 1: void draw_row_span8(uint32_t *grid, int y, int x0, int x1, uint32_t v):
//   row y of the 8-wide grid, columns x0 ... x1 (both included) = v. Assume x0 <= x1.
//   Here the step IS one cell (+4 bytes), so a post-index store works. w1 = y, w2 = x0,
//   w3 = x1, w4 = v. The first cell is y * 8 + x0 (madd), the count is x1 - x0 + 1.
//   The driver prints row 3, columns 2 ... 5.

// TODO(you) warm-up 2: int in_range(int x, int limit): 1 if 0 <= x < limit, else 0.
//   ONE cmp and a cset (section 3). w0 = x, w1 = limit. The driver tries (-1, 8), (0, 8),
//   (7, 8), (8, 8).

// Stubs so the driver links before you start (replace each with your function):
        .global _draw_row_span8
        .p2align 2
_draw_row_span8:
        ret
        .global _in_range
        .p2align 2
_in_range:
        mov     w0, #99                 // not 0 or 1: you will see that it is still a stub
        ret
