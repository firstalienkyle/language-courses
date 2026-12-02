// clear.s: asm_clear, the assembly twin of clear() in your C course's draw.c (A3).
// C sees it as (lessons/asm.h):
//
//     void asm_clear(uint32_t color);        every one of the 64000 pixels = color
//
// pixels is the global array  uint32_t pixels[320 * 200]  defined in draw.c: its symbol is
// _pixels. Check with  make test-a3  (the "asm_clear" lines).

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_clear (w0 = color)
//   How to approach it: three values: where to write (the address of _pixels), where to stop
//   (that address + 64000 * 4 bytes = 256000), and the colour. Then the end-pointer loop of
//   lesson a3_1, two pixels per store (64000 is even, so there is no odd pixel left over).
//   asm_clear calls nothing: scratch registers x9-x15 are enough, no frame record.
//   Check: "clear 0", "clear 0xFF8800", "clear 0xFFFFFFFF", "clear last pixel".
//   HINT 1: lesson a3_1 worked example 1 (fill_pairs) is this loop on a small grid.
//   HINT 2: adrp x9, _pixels@PAGE / add x9, x9, _pixels@PAGEOFF   (lesson a1_1, for a C global).
//           256000 doesn't fit an add immediate (0-4095): build it with movz/movk (lesson a1_2)
//           or with two adds:  256000 = 62 * 4096 + 2048  ->  add x10, x9, #62, lsl #12  then
//           add x10, x10, #2048.
//   HINT 3: x10 = end;  Lloop: stp w0, w0, [x9], #8 / cmp x9, x10 / b.lo Lloop;  ret.
//           (b.lo: addresses are unsigned numbers, lesson a3_2.)
        .global _asm_clear
        .p2align 2
_asm_clear:
        ret
