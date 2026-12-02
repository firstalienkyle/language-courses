// =====================================================================================
//  LESSON A8.2: widen, multiply, shift, narrow: making room for the product
//  Run it:  make a8_2_widen_and_narrow          (driver: lessons/a8/x_a8_2_widen_and_narrow.c)
// =====================================================================================
//
//  Lesson a8_1 gave you lanes. A pixel channel is a BYTE (0..255). shade_color (A4) does
//  channel * factor >> 8, with a factor up to 256. That does not fit in a byte:
//
//      200 * 128 = 25600   (needs 15 bits)        and a 16-bit * 16-bit product needs up to 32.
//
//  So the SIMD way has three stages, like the scalar one (ubfx, mul, lsr, bfi):
//
//      WIDEN the bytes to wider lanes  ->  MULTIPLY and SHIFT  ->  NARROW back to bytes
//
//  ---------------------------------------------------------------------------------
//  1. THE FIVE NEW INSTRUCTIONS
//  ---------------------------------------------------------------------------------
//
//  Rule for the "half" forms: the name of the SMALL arrangement says how many lanes are read
//  (.8b = the 8 bytes of the low half, .4h = the 4 low halfwords). The result has the same
//  number of lanes, each TWICE as wide. The version with a 2 on the end reads the HIGH half of
//  the source register instead.
//
//      uxtl   v1.8h, v0.8b          low 8 bytes of v0  -> 8 halfwords  (zero-extend, like uxtw)
//      uxtl2  v2.8h, v0.16b         high 8 bytes of v0 -> 8 halfwords
//      umull  v3.4s, v1.4h, v7.4h   low 4 halfwords of v1 * low 4 of v7  -> 4 words (no overflow)
//      umull2 v4.4s, v1.8h, v7.8h   high 4 halfwords of v1 * high 4 of v7 -> 4 words
//      ushr   v3.4s, v3.4s, #8      every lane >> 8 (unsigned shift right; the amount is 1..lane bits)
//      uzp1   v1.8h, v3.8h, v4.8h   "unzip": from v3 then v4 keep lanes 0, 2, 4, 6 (the even ones)
//      xtn    v2.4h, v2.4s          narrow: keep the LOW half of every lane (xtn2: into the high half)
//
//  The "u" means unsigned (s* is the signed twin: sxtl, smull). Same ideas in C and Python:
//
//      Python                              C                               NEON
//      [x for x in bytes]  (ints)          uint16_t w = (uint16_t)byte;    uxtl   v1.8h, v0.8b
//      [(w * f) >> 8 for w in ws]          (w * f) >> 8  (uint32_t)        umull + ushr #8
//      [p & 0xFF for p in products]        (uint8_t)product                uzp1 / xtn
//
//  Why uzp1 narrows: in memory a 32-bit lane is [low half, high half] (little-endian, A4). The
//  even-numbered halfwords of two registers v3, v4 are therefore the LOW halves of their words,
//  and uzp1 puts them side by side in one register. Do it again with .16b and the low BYTES
//  of the halfwords end up side by side. (uzp2 would keep the odd lanes, the HIGH halves.)
//
//  ---------------------------------------------------------------------------------
//  2. THE WHOLE SHADING ROUND ON ONE PICTURE (4 pixels, factor in every lane of v7.8h)
//
//     ld1 {v0.4s}      v0.16b  b0 g0 r0 x0 b1 g1 r1 x1 b2 g2 r2 x2 b3 g3 r3 x3
//                              \_______ low 8 bytes ______/ \______ high 8 bytes ______/
//     uxtl  v1.8h,v0.8b   v1.8h   b0 g0 r0 x0 b1 g1 r1 x1              (pixels 0, 1)
//     uxtl2 v2.8h,v0.16b  v2.8h   b2 g2 r2 x2 b3 g3 r3 x3              (pixels 2, 3)
//     umull v3.4s,v1.4h,v7.4h     v3.4s  b0*f g0*f r0*f x0*f           (pixel 0)
//     umull2 v4.4s,v1.8h,v7.8h    v4.4s  b1*f g1*f r1*f x1*f           (pixel 1)
//     umull v5, v2.4h / umull2 v6, v2.8h:  pixel 2 in v5, pixel 3 in v6
//     ushr  #8 on v3, v4, v5, v6  every lane (channel * f) >> 8
//     uzp1  v1.8h, v3.8h, v4.8h   v1.8h  (pixel 0, pixel 1) as halfwords, the top halves dropped
//     uzp1  v2.8h, v5.8h, v6.8h   v2.8h  (pixel 2, pixel 3)
//     uzp1  v0.16b, v1.16b, v2.16b  v0.16b  all 16 bytes again: the shaded pixels
//     bic   v0.4s, #0xff, lsl #24   clear the top byte of every pixel (shade_color returns 0x00RRGGBB)
//     st1 {v0.4s}
//
//  (The 4th byte of a pixel, x, is the top byte: it is shaded too, then cleared by bic.)
//  Why the factor is  dup v7.8h, w3  : the lanes of v1 are 16 bits wide, so the factor must be
//  in 16-bit lanes too. With  dup v7.16b  the factor 256 would become 0 (it does not fit a byte).
//
//  A note on size: byte * 256 is at most 65280, which still fits in 16 bits. So for THIS job a
//  plain  mul v1.8h, v1.8h, v7.8h  would do instead of umull/umull2 (and would need only
//  2 multiplies instead of 4). umull is the general tool for when the product doesn't fit; the
//  shorter way is a nice challenge after your tests pass.
//
//  ---------------------------------------------------------------------------------
//  3. WORKED EXAMPLES (below; the driver prints their results)
//  ---------------------------------------------------------------------------------
//
//    scale_bytes8(dst, src, k)     8 bytes: dst[i] = src[i] * k >> 8. Widen, umull/umull2,
//                                  ushr, uzp1, xtn: the whole chain on one half register
//    low_halves / high_halves      what uzp1 and uzp2 each keep, on known numbers
//    mul_bytes_wrong(dst, src, k)  the mistake of multiplying WITHOUT widening
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES (the messages are real)
//  ---------------------------------------------------------------------------------
//
//    umull v3.4s, v1.8h, v7.8h       (all 8 halfwords: umull reads only the LOW four)
//        error: invalid operand for instruction
//        -> low four: umull ... v1.4h, v7.4h   high four: umull2 ... v1.8h, v7.8h
//    umull2 v3.4s, v1.4h, v7.4h      (the other way round)
//        error: invalid operand for instruction
//    uxtl v1.8h, v0.16b              (uxtl reads 8 bytes; 16b is the form of uxtl2)
//        error: invalid operand for instruction
//    uzp1 v1.8h, v3.4s, v4.4s        (the arrangement of the inputs must equal the output's)
//        error: invalid operand for instruction
//    ushr v3.4s, v3.4s, #0           (a shift of 0)
//        error: immediate must be an integer in range [1, 32].
//        (for .16b the range is [1, 8]: ushr v0.16b, v0.16b, #9 gives "... in range [1, 8].")
//    mul v0.16b, v0.16b, v1.16b      no message: the product is stored in a BYTE lane, so it wraps:
//        200 * 2 = 400 = 144 (mod 256). The driver prints it. Widen first!
//    uzp2 instead of uzp1            no message: you keep the HIGH halves, which are the zeros
//        you wanted to throw away: the picture goes black. The driver shows what each keeps.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a8_2_widen_and_narrow.c)
// =====================================================================================

        .text

// Worked example 1. void scale_bytes8(uint8_t *dst, const uint8_t *src, uint16_t k):
// dst[i] = (src[i] * k) >> 8 for 8 bytes, k = 0..256.
        .global _scale_bytes8
        .p2align 2
_scale_bytes8:
        ld1     {v0.8b}, [x1]                   // 8 bytes (the upper half of v0 becomes 0)
        dup     v7.8h, w2                       // k in every 16-bit lane (the low 16 bits of w2)
        uxtl    v1.8h, v0.8b                    // 8 halfwords
        umull   v3.4s, v1.4h, v7.4h             // bytes 0..3 * k  (4 words)
        umull2  v4.4s, v1.8h, v7.8h             // bytes 4..7 * k
        ushr    v3.4s, v3.4s, #8                // >> 8
        ushr    v4.4s, v4.4s, #8
        uzp1    v1.8h, v3.8h, v4.8h             // back to 8 halfwords (low halves of the words)
        xtn     v0.8b, v1.8h                    // and to 8 bytes: keep the low byte of each
        st1     {v0.8b}, [x0]                   // store 8 bytes
        ret

// Worked example 2. void low_halves(uint16_t *dst, const uint32_t *a, const uint32_t *b):
// dst[0..7] = the low 16 bits of a[0..3], then of b[0..3]  (uzp1 keeps lanes 0, 2, 4 ...).
        .global _low_halves
        .p2align 2
_low_halves:
        ld1     {v0.4s}, [x1]
        ld1     {v1.4s}, [x2]
        uzp1    v2.8h, v0.8h, v1.8h
        st1     {v2.8h}, [x0]
        ret

// The same with uzp2: the HIGH 16 bits of every word.
        .global _high_halves
        .p2align 2
_high_halves:
        ld1     {v0.4s}, [x1]
        ld1     {v1.4s}, [x2]
        uzp2    v2.8h, v0.8h, v1.8h
        st1     {v2.8h}, [x0]
        ret

// Worked example 3 (the MISTAKE). void mul_bytes_wrong(uint8_t *dst, const uint8_t *src, uint8_t k):
// 16 bytes times k, without widening: every product must fit a byte, and mostly doesn't.
        .global _mul_bytes_wrong
        .p2align 2
_mul_bytes_wrong:
        ld1     {v0.16b}, [x1]
        dup     v1.16b, w2
        mul     v0.16b, v0.16b, v1.16b          // byte * byte -> byte: wraps at 256
        st1     {v0.16b}, [x0]
        ret

// -------------------------------------------------------------------------------------
// TODO(you) warm-up 1: unsigned widen_sum8(const uint8_t *p): the sum of the 8 bytes p[0..7].
//   Bytes would wrap, so widen first: ld1 {v0.8b}, uxtl v0.8h, v0.8b, then addv h0, v0.8h,
//   then umov w0, v0.h[0] (a 2-byte lane read: lesson a8_1). Eight 255s give 2040.
//
// TODO(you) warm-up 2: uint32_t scale_one_pixel(uint32_t c, uint16_t f): the same result as
//   shade_color(c, f) of A4, for ONE pixel, with the chain of this lesson on a single pixel:
//   fmov s0, w0 (the 4 bytes of c into v0) / uxtl v0.8h, v0.8b (4 channels as halfwords) /
//   dup v1.8h, w1 / umull v2.4s, v0.4h, v1.4h / ushr #8 / narrow twice (xtn v2.4h, v2.4s then
//   xtn v2.8b, v2.8h) / fmov w0, s2 / clear the top byte (and w0, w0, #0x00FFFFFF).
//   The driver prints 0x404040 for (0x808080, 128) and 0x808080 for (0xFF808080, 256).

// Stubs so the driver links before you start (replace each with your function):
        .global _widen_sum8
        .p2align 2
_widen_sum8:
        mov     w0, #0
        ret
        .global _scale_one_pixel
        .p2align 2
_scale_one_pixel:
        mov     w0, #0
        ret
