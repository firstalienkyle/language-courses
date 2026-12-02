// shade_neon.s: asm_shade_pixels, shade_color applied to a whole run of pixels (A8).
// C sees it as (lessons/asm.h):
//
//     void asm_shade_pixels(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);
//
//     For i = 0 .. count-1:  dst[i] = shade_color(src[i], factor)   (each channel * factor >> 8,
//     top byte 0, factor 0..256). dst may be the same buffer as src (in place). count may be
//     0 or any positive number: it needs NOT be a multiple of 4. Nothing beyond dst[count-1]
//     may be written.
//
// Check with  make test-a8  (test_neon), then  DIM=160 make run.

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_shade_pixels (x0 = dst, x1 = src, w2 = count, w3 = factor)
//   How to approach it: first the plan on paper, in C:
//
//       groups = count / 4;   tail = count % 4;
//       for each of the `groups` rounds:  4 pixels = ONE v register (lesson a8_1):
//           load 16 bytes, widen, multiply by the factor, >> 8, narrow, clear the top bytes,
//           store 16 bytes                                   (the picture in lesson a8_2, section 2)
//       for each of the `tail` (0..3) remaining pixels:
//           *dst++ = asm_shade_color(*src++, factor)         (YOUR A4 function, one pixel)
//
//   Two decisions before you type:
//    - The tail CALLS asm_shade_color, and a call destroys x0-x15 and x30. So the function needs a
//      frame (lesson a1_3), and dst, src, the pixels left and the factor must live in
//      callee-saved registers (x19-x22) while the tail runs. Save them once at the top and
//      restore them at the end.
//    - The vector part uses only v0-v7: no saving needed (v8-v15 would need d8-d15 saved).
//   count is an int: only w2 is valid, the upper half of x2 is junk. Same for w3.
//   Do it in two steps: first the vector loop (make test-a8: every count that is a multiple of
//   4 passes), then the tail (everything passes).
//   Check: the "count 4", "count 8", "count 64000" lines first; then "count 3", "count 5", "count 7";
//   "top byte" lines need the bic; "callee-saved" needs your frame to be right.
//
//   HINT 1 (the frame and the counts):
//           stp x29, x30, [sp, #-48]!  /  mov x29, sp  /  stp x19, x20, [sp, #16]  /
//           stp x21, x22, [sp, #32]    ... and at the end the same in reverse (ldp, ldp, ldp ..., #48).
//           lsr w9, w2, #2  = groups of 4;   and w10, w2, #3  = the tail count.
//           dup v7.8h, w3   once, before the loop (16-bit lanes: the factor 256 doesn't fit a byte).
//   HINT 2 (what ONE round of the vector loop contains, in this order):
//           ld1 {v0.4s}, [x1], #16     (4 pixels, then src += 16 bytes)
//           uxtl v1.8h, v0.8b   +   uxtl2 v2.8h, v0.16b
//           four multiplies:  umull / umull2 on v1,  umull / umull2 on v2   (into v3, v4, v5, v6)
//           four  ushr ..., #8        (v3-v6, .4s)
//           uzp1 v1.8h, v3.8h, v4.8h  /  uzp1 v2.8h, v5.8h, v6.8h  /  uzp1 v0.16b, v1.16b, v2.16b
//           bic v0.4s, #0xff, lsl #24
//           st1 {v0.4s}, [x0], #16     (4 pixels, then dst += 16 bytes)
//           subs w9, w9, #1  /  b.ne loop
//   HINT 3 (around the loops):
//           cbz w9, Lskip_vectors      so that groups = 0 doesn't run the loop 2^32 times.
//           Before the tail: mov x19, x0 / mov x20, x1 / mov w21, w10 / mov w22, w3, then
//           cbz w21, Ldone; the tail loop is:
//               ldr w0, [x20], #4  /  mov w1, w22  /  bl _asm_shade_color  /  str w0, [x19], #4  /
//               subs w21, w21, #1  /  b.ne Ltail
//           (The tail starts with the pointers where the vector loop left them: x0 and x1 already
//           moved on by 16 bytes per round. Move them into x19/x20 AFTER the vector loop, or the
//           bl would destroy them.)
        .global _asm_shade_pixels
        .p2align 2
_asm_shade_pixels:
        ret
