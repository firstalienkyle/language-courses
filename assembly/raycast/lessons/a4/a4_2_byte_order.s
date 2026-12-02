// =====================================================================================
//  LESSON A4.2: byte order in assembly: store a word, read its bytes
//  Run it:  make a4_2_byte_order                (driver: lessons/a4/x_a4_2_byte_order.c)
// =====================================================================================
//
//  C course M7 showed the idea with the ColorBytes union: a uint32_t in memory is 4 bytes, and
//  Apple Silicon is LITTLE-ENDIAN: the lowest byte (blue, in 0x00RRGGBB) has the lowest address.
//
//      0x00112233 in memory:   address +0   +1   +2   +3
//                                      33   22   11   00
//      Python:  (0x00112233).to_bytes(4, "little")  ->  b'\x33\x22\x11\x00'
//
//  ---------------------------------------------------------------------------------
//  1. IN ASSEMBLY: str the word, ldrb one byte
//  ---------------------------------------------------------------------------------
//
//      sub   sp, sp, #16           reserve stack space first (16: sp stays a multiple of 16)
//      str   w0, [sp]              the 4 bytes of w0 at sp+0 .. sp+3
//      ldrb  w1, [sp, #1]          ONE byte (zero-extended to 32 bits): the green
//      add   sp, sp, #16           give the space back
//
//  ldrb/strb load and store a single byte (A1 used them on strings). The other way round,
//  ldr w0, [x0] on four bytes 44 33 22 11 gives 0x11223344.
//
//  rev w0, w0  reverses the byte order of a register: needed for "big-endian" data (most
//  significant byte first), like many file formats and network packets.
//
//  ---------------------------------------------------------------------------------
//  2. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    ldrb x0, [sp]               error: invalid operand for instruction
//                                -> a byte always loads into a w register.
//    ldrb w0, [sp, w1]           error: expected 'uxtw' or 'sxtw' with optional shift of #0
//                                -> an int index: [sp, w1, sxtw]   (no shift: bytes)
//    storing BELOW sp without  sub sp, sp, #16
//                                no message, and it usually even works here. But the space
//                                below sp is free for anyone: a signal handler or a debugger
//                                may write there at any moment. Always reserve first.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a4_2_byte_order.c)
// =====================================================================================

        .text

// Worked example. uint32_t third_byte(uint32_t v): the byte at memory index 2 of v.
        .global _third_byte
        .p2align 2
_third_byte:
        sub     sp, sp, #16
        str     w0, [sp]
        ldrb    w0, [sp, #2]            // index 2: for 0x00RRGGBB that's the red
        add     sp, sp, #16
        ret

// uint32_t swap_bytes(uint32_t v): 0x11223344 -> 0x44332211.
        .global _swap_bytes
        .p2align 2
_swap_bytes:
        rev     w0, w0
        ret

// TODO(you) warm-up 1: uint32_t byte_at(uint32_t v, int i): the byte at memory index i (0..3),
//   through the stack like third_byte, but with the index in a register.
//   The driver prints  byte_at(0xA1B2C3D4, 0) = 0xD4   byte_at(0xA1B2C3D4, 3) = 0xA1

// TODO(you) warm-up 2: uint32_t word_from_bytes(const uint8_t *p): the 4 bytes at p read as ONE
//   uint32_t (one instruction + ret). The driver passes the bytes 44 33 22 11 and prints
//   word_from_bytes = 0x11223344   (the first byte became the LOWEST one)

// Stubs so the driver links before you start (replace each with your function):
        .global _byte_at
        .p2align 2
_byte_at:
        mov     w0, #0
        ret
        .global _word_from_bytes
        .p2align 2
_word_from_bytes:
        mov     w0, #0
        ret
