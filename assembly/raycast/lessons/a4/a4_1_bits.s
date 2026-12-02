// =====================================================================================
//  LESSON A4.1: bits: and / orr / eor, shifts, and bitfields (ubfx, bfi)
//  Run it:  make a4_1_bits                      (driver: lessons/a4/x_a4_1_bits.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE BITWISE INSTRUCTIONS (C course M7 did the same in C)
//  ---------------------------------------------------------------------------------
//
//      Python / C          ARM64                       what it does
//      a & b               and  w0, w1, w2             keep the bits set in both
//      a | b               orr  w0, w1, w2             bits set in either
//      a ^ b               eor  w0, w1, w2             bits set in exactly one (flip)
//      ~a                  mvn  w0, w1                 every bit flipped
//      a & ~b              bic  w0, w1, w2             "bit clear": a with b's bits removed
//      a << 8              lsl  w0, w1, #8             shift left  (fills with 0)
//      a >> 8 (unsigned)   lsr  w0, w1, #8             shift right (fills with 0)
//      a >> 8 (signed)     asr  w0, w1, #8             shift right, copying the sign bit
//
//  The SECOND register of and/orr/eor/add/sub can be shifted for free:
//
//      orr  w0, w1, w2, lsl #8         w0 = w1 | (w2 << 8)      one instruction, not two
//
//  Immediates: and/orr/eor accept only "pattern" numbers: a run of 1-bits, possibly repeated.
//  #0xFF, #0xFF00, #0xFFFFFF, #0x00FF00FF are fine; #0x123 is not (put it in a register).
//
//  ---------------------------------------------------------------------------------
//  2. BITFIELDS: take out / put in a group of bits in one instruction
//  ---------------------------------------------------------------------------------
//
//      ubfx  w1, w0, #8, #8      "unsigned bitfield extract": 8 bits of w0 starting at bit 8,
//                                moved down to bit 0.   C/Python:  (c >> 8) & 0xFF   (the green)
//      bfi   w0, w1, #8, #8      "bitfield insert": the LOW 8 bits of w1 go into bits 8-15 of w0,
//                                every other bit of w0 stays.
//                                C:  c = (c & ~0xFF00) | ((v & 0xFF) << 8)
//
//      a colour 0x00RRGGBB:   bits 31..24   23..16   15..8   7..0
//                             (always 0)     red     green   blue
//      so red = ubfx #16, #8   green = ubfx #8, #8   blue = ubfx #0, #8 (or: and #0xFF)
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    and w2, w2, #0x123            error: expected compatible register or logical immediate
//                                  -> not a bit pattern: mov it into a register first.
//    ubfx w0, w1, #16, #20         error: requested extract overflows register
//                                  -> 16 + 20 > 32: the field doesn't fit (bfi: "insert overflows").
//    lsr where asr was meant       no message: -16 >> 1 gives 0x7FFFFFF8 instead of -8
//                                  (the driver shows both).
//    forgetting the top byte       no message: a colour comes out 0xFF123456. Build results
//                                  in a register that starts at 0, or and with #0xFFFFFF.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a4_1_bits.c)
// =====================================================================================

        .text

// Worked example. uint32_t swap_red_blue(uint32_t c): 0x00RRGGBB -> 0x00BBGGRR, top byte 0.
        .global _swap_red_blue
        .p2align 2
_swap_red_blue:
        ubfx    w9, w0, #16, #8         // w9  = red
        ubfx    w10, w0, #0, #8         // w10 = blue
        and     w0, w0, #0x00FF00       // keep only green (this also clears the top byte)
        bfi     w0, w10, #16, #8        // blue goes where red was
        orr     w0, w0, w9              // red goes where blue was (bits 0-7 are 0 now)
        ret

// Shown in the "mistakes" section: the two right shifts of a negative int.
        .global _shift_unsigned
        .p2align 2
_shift_unsigned:
        lsr     w0, w0, #1
        ret
        .global _shift_signed
        .p2align 2
_shift_signed:
        asr     w0, w0, #1
        ret

// TODO(you) warm-up 1: uint32_t green_of(uint32_t c): the green byte, with lsr and and
//   (not ubfx: do it the long way once). The driver prints  green_of(0x123456) = 0x34

// TODO(you) warm-up 2: uint32_t set_blue(uint32_t c, uint32_t v): c with its blue byte
//   replaced by the low 8 bits of v, with ONE bfi.
//   The driver prints  set_blue(0x123456, 0xAB) = 0x1234AB   set_blue(0x123456, 0x1FF) = 0x1234FF

// Stubs so the driver links before you start (replace each with your function):
        .global _green_of
        .p2align 2
_green_of:
        mov     w0, #0
        ret
        .global _set_blue
        .p2align 2
_set_blue:
        mov     w0, #0
        ret
