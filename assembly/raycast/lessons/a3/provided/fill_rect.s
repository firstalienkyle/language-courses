// fill_rect.s: asm_fill_rect, the assembly twin of fill_rect() in your C course's draw.c (A3).
// C sees it as (lessons/asm.h):
//
//     void asm_fill_rect(int x, int y, int w, int h, uint32_t color);
//
//     The rectangle with its top-left corner at (x, y), w wide, h tall. Only the part inside
//     the 320 x 200 picture is drawn; w <= 0 or h <= 0 draws nothing. Writes the global _pixels.
//
// Check with  make test-a3  (the "asm_fill_rect" lines), then  make run  (the HUD strip).

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_fill_rect (w0 = x, w1 = y, w2 = w, w3 = h, w4 = color)
//   How to approach it: write it in C on paper first, then translate line by line:
//
//       x0 = max(x, 0);  x1 = min(x + w, 320);      the columns to draw: x0 .. x1-1
//       y0 = max(y, 0);  y1 = min(y + h, 200);      the rows:            y0 .. y1-1
//       if (x0 >= x1 || y0 >= y1) return;           nothing visible (also w <= 0, h <= 0)
//       row = &pixels[y0 * 320 + x0];
//       for each of the y1 - y0 rows:  write x1 - x0 pixels from row;  row += 320 pixels
//
//   Before typing, write down which register holds what (x0 / x1 / y0 / y1 / row pointer /
//   counters): x9-x15 are free, and asm_fill_rect calls nothing, so no frame is needed.
//   x, y, w, h are SIGNED ints: compare them with b.lt / b.ge / b.le / b.gt (never b.lo/b.hs),
//   and only their w registers hold the value: the upper half of x0-x3 is garbage (the test
//   puts 0xDEADBEEF there). Turn an int into a 64-bit number with sxtw before using it in an
//   address.
//   Check: every asm_fill_rect line; the clipped ones fail if one side's clipping is wrong.
//   HINT 1: lesson a3_2 warm-up 2 (span_length) is the clipping of one side; you need it
//           twice (x with 320, y with 200), but keep the clipped START too, not just the length.
//   HINT 2: max(x, 0):  cmp w0, #0 / b.ge Lx_ok / mov w0, #0 / Lx_ok:
//           min(x + w, 320):  add w9, w0, w2 (with the ORIGINAL x) / mov w10, #320 / cmp w9, w10 /
//           b.le Lend_ok / mov w9, w10 / Lend_ok:
//           (compute x + w BEFORE you overwrite w0 with max(x, 0)).
//   HINT 3: after clipping, w9 = x1 - x0 and w10 = y1 - y0 (both > 0, else ret).
//           row address: mov w11, #320 / madd w12, w1, w11, w0 (y0 * 320 + x0, both now >= 0)
//           adrp x13, _pixels@PAGE / add x13, x13, _pixels@PAGEOFF / add x13, x13, w12, uxtw #2
//           Lrow: mov x14, x13 / mov w15, w9 / Lcol: str w4, [x14], #4 / subs w15, w15, #1 /
//           b.ne Lcol / add x13, x13, #1280 / subs w10, w10, #1 / b.ne Lrow / ret
        .global _asm_fill_rect
        .p2align 2
_asm_fill_rect:
        ret
