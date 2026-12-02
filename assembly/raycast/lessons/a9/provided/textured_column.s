// textured_column.s: asm_draw_textured_column, the assembly twin of draw_textured_column() in
// your C course's draw.c (M9).  C sees it as (lessons/asm.h):
//
//     void asm_draw_textured_column(uint32_t *buf, int x, int line_height,
//                                   const Texture *tex, int tex_x, uint32_t factor);
//
//     Draws one wall slice of line_height pixels, centred on the screen, at column x of buf.
//     The pixel in picture row y is texel (row, tex_x) of the texture, shaded with factor:
//
//         top   = (HEIGHT - line_height) / 2          C division: rounds toward 0 (sdiv, NOT asr)
//         row   = (y - top) * tex->height / line_height
//         pixel = shade_color(tex->pixels[row * tex->width + tex_x], factor)
//
//     Only rows 0..199 are drawn (clip), but `top` is the UNCLIPPED one: a slice of 401 pixels
//     starts at top = -100, and picture row 0 samples texture row 100 * tex->height / 401.
//     x outside 0..319 or line_height <= 0: draws nothing. tex_x is clamped to 0..width-1.
//
// Check with  make test-a9  (test_textured), then  make run  (after step 8 of the guide).

        .include "raycast.inc"
        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_draw_textured_column
//   Arguments:  x0 = buf   w1 = x   w2 = line_height   x3 = tex   w4 = tex_x   w5 = factor
//   (x, line_height, tex_x and factor are 32-bit: the upper half of x1, x2, x4, x5 is junk;
//   the test fills it with 0xDEADBEEF. Use w registers, sxtw/uxtw before you use one as an index.)
//   Result: nothing.
//
//   How to approach it: it is A5's wall column (lesson a5_1) plus ONE new thing per row:
//   which texel? Write the C of the loop first, as a comment:
//
//       if (x < 0 || x >= WIDTH || h <= 0) return;
//       top = (HEIGHT - h) / 2;                       // unclipped
//       if (tex_x < 0) tex_x = 0;  if (tex_x > tex->width - 1) tex_x = tex->width - 1;
//       for (y = max(top, 0); y < min(top + h, HEIGHT); y++) {
//           row = (y - top) * tex->height / h;
//           texel = tex->pixels[row * tex->width + tex_x];
//           buf[y * WIDTH + x] = shade(texel, factor);
//       }
//
//   Then decide the registers. The function calls nothing if you do the shading inline (the
//   A4 instructions: ubfx / mul / lsr / bfi, or the CHANNEL macro), so it is a leaf: no frame,
//   scratch registers x9-x15 and w/x0-x7 are enough. (Calling asm_shade_color needs a frame and
//   x19-x28: possible, but slower and more to get wrong.)
//   Check, in this order: "draws nothing" lines, then h=1 / h=2, then h=50 and h=200, then
//   h=401 (the clipped top), then "tex_x clamped". The message names the first wrong pixel.
//
//   HINT 1 (the parts you know): reject x with  cmp w1, #WIDTH / b.hs  (also catches negative x,
//           lesson a5_2) and h with  cmp w2, #0 / b.le.  top: mov w9, #HEIGHT, sub w9, w9, w2,
//           then  mov w10, #2 / sdiv w9, w9, w10  (A5: sdiv rounds toward zero, asr does not).
//           y0 = max(top, 0), y1 = min(top + h, 200): two cmp + csel (A5).
//   HINT 2 (the new part): ldr w6, [x3, #TEXTURE_WIDTH] / ldr w7, [x3, #TEXTURE_HEIGHT] /
//           ldr x8, [x3, #TEXTURE_PIXELS] once, before the loop. Clamp tex_x with two csel:
//           cmp w4, #0 / csel w4, wzr, w4, lt ... then compare with width - 1 and csel again.
//           Per row:  sub w10, y, top / mul w10, w10, w7 / sdiv w10, w10, h  = the texture row.
//           Texel index: madd w10, w10, w6, w4 (row * width + tex_x), then
//           ldr w11, [x8, w10, uxtw #2]  (the index is >= 0: uxtw is right).
//   HINT 3 (the loop): keep y in a register that counts from y0 up to y1 (or count rows down);
//           the destination pointer starts at buf + (y0 * 320 + x) * 4 (madd + add with
//           sxtw #2, lesson a3_1) and moves  add x12, x12, #ROW_BYTES  per row. Shade the texel
//           into w11 (inline, with factor w5), then  str w11, [x12].
//           A pixel's top byte must be 0 after shading: ubfx / bfi from A4 do that.
        .global _asm_draw_textured_column
        .p2align 2
_asm_draw_textured_column:
        ret
