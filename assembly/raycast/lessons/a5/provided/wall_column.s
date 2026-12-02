// wall_column.s: asm_draw_wall_column, the assembly twin of draw_wall_column() in your C course (A5).
// C sees it as (lessons/asm.h):
//
//     void asm_draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);
//
//     x0 = buf, w1 = x, w2 = line_height, w3 = color.
//     Draws one vertical slice of a wall into buf (a 320 x 200 picture), in column x:
//     centred vertically and cut off at the top and bottom. Draws nothing if x is not in
//     0 ... 319 or line_height <= 0. (Write the one-sentence answer from STEP 5 here.)
//
// Check with  make test-a5, then  make run  (TAB: C flat <-> ASM).

        .include "raycast.inc"          // WIDTH, HEIGHT, ROW_BYTES from A4

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_draw_wall_column (x0 = buf, w1 = x, w2 = line_height, w3 = color)
//   How to approach it: write it in C on paper first (the guide has the numbers for
//   line_height 100, 101, 1 and 400), then translate it line by line:
//
//       if (x is outside 0..319) return;          one cmp + one branch (lesson a5_1, part 3)
//       if (h <= 0) return;                       a second compare
//       top    = (HEIGHT - h) / 2;                C division: sdiv, not asr (lesson a5_1)
//       bottom = top + h - 1;
//       top = max(top, 0);  bottom = min(bottom, HEIGHT - 1);      csel, no branch (a5_2)
//       p = buf + (top * WIDTH + x) * 4 bytes;
//       count = bottom - top + 1;
//       repeat count times:  *p = color;  p += ROW_BYTES;
//
//   Before typing, write down which register holds what (top, bottom, p, count): x9-x15 are
//   free and this function calls nothing, so no frame is needed. x, h and color are 32-bit
//   values: only the w half of x1-x3 is yours (the test puts 0xDEADBEEF in the upper half),
//   so compare with w registers and widen with sxtw (or uxtw) before an address. buf is a
//   pointer: x0 is all yours.
//   Only the reject tests, the loop's own branch and nothing else may branch: the clamps use csel.
//   Check: STEP 2 in the guide (lldb), then the lines of make test-a5.
//
//   HINT 1: lesson a5_1 warm-up 2 (in_range) is the x test. Lesson a5_2 warm-up 1
//           (clamp_row) is the clamp. Lesson a5_1's draw_column8 is the walk: you need
//           the same thing with WIDTH, HEIGHT and ROW_BYTES instead of 8 and 32.
//   HINT 2: the numbers. sdiv wants the 2 in a register:
//               mov  w9, #HEIGHT
//               sub  w9, w9, w2          // HEIGHT - h
//               mov  w10, #2
//               sdiv w9, w9, w10         // top = (HEIGHT - h) / 2
//               add  w10, w9, w2
//               sub  w10, w10, #1        // bottom = top + h - 1
//           the clamp of top:   cmp w9, #0  /  csel w9, w9, wzr, ge
//           (wzr is a register that always reads 0: csel cannot take a number.)
//   HINT 3: bottom is the same idea with HEIGHT - 1 in a register (mov w11, #HEIGHT - 1;
//           cmp w10, w11; csel w10, w10, w11, le). Then:
//               mov  w12, #WIDTH
//               madd w11, w9, w12, w1                  // top * WIDTH + x
//               add  x11, x0, w11, sxtw #2             // p = buf + that * 4
//               sub  w10, w10, w9
//               add  w10, w10, #1                      // count = bottom - top + 1
//           loop:   str w3, [x11] / add x11, x11, #ROW_BYTES / subs w10, w10, #1 / b.ne loop
        .global _asm_draw_wall_column
        .p2align 2
_asm_draw_wall_column:
        ret
