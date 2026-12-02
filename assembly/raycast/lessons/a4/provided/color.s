// color.s: four colour functions, the assembly twins of rgb() (draw.c) and shade_color(),
// color_byte(), add_color_sat() (color.c) of your C course (A4). C sees them as (lessons/asm.h):
//
//     uint32_t asm_rgb(uint8_t r, uint8_t g, uint8_t b);          (r << 16) | (g << 8) | b
//     uint32_t asm_shade_color(uint32_t color, uint32_t factor);  each channel * factor >> 8
//     uint8_t  asm_color_byte(uint32_t color, int index);         the byte at memory index 0..3
//     uint32_t asm_add_color_sat(uint32_t a, uint32_t b);         per channel a + b, at most 255
//
// Every result has its top byte 0 (0x00RRGGBB), even when an input's top byte is not 0.
// Check with  make test-a4  (test_color compares each with your C function, also on 10000
// random inputs).

        .include "raycast.inc"

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_rgb (w0 = r, w1 = g, w2 = b, each 0..255)
//   How to approach it: write the C one-liner, then see that each "<<" can ride along on an
//   orr (the shifted-operand form of lesson a4_1): two instructions.
//   Check: the "rgb" lines.
//   HINT 1: no masking needed: Apple callers extend a uint8_t argument to 32 bits, so w1 is
//           already 0..255.
//   HINT 2: orr w9, w2, w1, lsl #8       (g << 8 | b)
//   HINT 3: then orr the red in with lsl #16, into w0.
        .global _asm_rgb
        .p2align 2
_asm_rgb:
        mov     w0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _asm_shade_color (w0 = color, w1 = factor 0..256)
//   How to approach it: for each channel: take it out, multiply by factor, shift right by 8,
//   put it back. Build the result in a register that starts at 0, so the top byte stays 0.
//   factor = 256 means "unchanged", and 255 * 256 = 65280 still fits 32 bits easily.
//   Check: the "shade_color" lines, especially "factor 256" and "input top byte".
//   HINT 1: CHANNEL (your macro), mul, lsr, bfi: four instructions per channel.
//   HINT 2: CHANNEL w9, w0, 16 / mul w9, w9, w1 / lsr w9, w9, #8      (the new red)
//   HINT 3: mov w10, #0 first; after each channel  bfi w10, w9, #16, #8  (#8 and #0 for green
//           and blue); at the end mov w0, w10.
        .global _asm_shade_color
        .p2align 2
_asm_shade_color:
        mov     w0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _asm_color_byte (w0 = color, w1 = index 0..3)
//   How to approach it: do what the C union does: put the word in memory, then read ONE byte
//   of it. Memory you may use = the stack, after reserving it (lesson a4_2).
//   Check: the "color_byte" lines (index 0 must give the BLUE byte).
//   HINT 1: lesson a4_2 warm-up 1 is exactly this.
//   HINT 2: sub sp, sp, #16 / str w0, [sp]        (16: sp stays a multiple of 16)
//   HINT 3: ldrb w0, [sp, w1, sxtw]  (index is an int) / add sp, sp, #16 / ret
        .global _asm_color_byte
        .p2align 2
_asm_color_byte:
        mov     w0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _asm_add_color_sat (w0 = a, w1 = b)
//   How to approach it: per channel: take both out, add (at most 255 + 255 = 510), clamp to 255
//   WITHOUT a branch (csel, lesson a4_3), put it back. Each channel on its own: comparing whole
//   words would clamp the wrong channel.
//   Check: the "add_color_sat" lines, especially "only green clamps".
//   HINT 1: lesson a4_3 warm-up 1 (clamp255) on each channel.
//   HINT 2: mov w11, #255 once; then per channel  cmp w9, w11 / csel w9, w9, w11, lo
//           (lo: the sums are unsigned).
//   HINT 3: three times: CHANNEL w9, w0, lsb / CHANNEL w12, w1, lsb / add w9, w9, w12 /
//           cmp + csel / bfi w10, w9, #lsb, #8     (w10 starts at 0), then mov w0, w10.
        .global _asm_add_color_sat
        .p2align 2
_asm_add_color_sat:
        mov     w0, #0
        ret
