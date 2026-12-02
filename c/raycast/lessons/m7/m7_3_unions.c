// =====================================================================================
//  LESSON M7.3: union: one set of bytes, two ways to look at it; endianness
//  Run it:  make m7_3_unions          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A union: all members share THE SAME bytes
//  ---------------------------------------------------------------------------------
//
//      struct  { uint32_t value; uint8_t bytes[4]; }   8 bytes: value, THEN bytes
//      union   { uint32_t value; uint8_t bytes[4]; }   4 bytes: value and bytes ARE the
//                                                      same 4 bytes, seen two ways
//
//      typedef union {
//          uint32_t value;
//          uint8_t  bytes[4];
//      } ColorBytes;
//
//      ColorBytes cb;
//      cb.value = 0x11223344;      write the 4 bytes as one number ...
//      cb.bytes[0]                 ... read them back one at a time
//
//  The size of a union is the size of its biggest member. Python has nothing like it (the
//  closest is struct.pack / int.to_bytes).
//
//  ---------------------------------------------------------------------------------
//  2. ENDIANNESS: which byte comes first in memory?
//  ---------------------------------------------------------------------------------
//
//  0x11223344 is four bytes: 11 (the "big end", most significant) ... 44 (the "little end").
//  In memory they sit at four addresses in a row. Which goes at the lowest address?
//
//      address:          a      a+1    a+2    a+3
//      little-endian:    44     33     22     11      <- your Mac (Apple silicon), and Intel
//      big-endian:       11     22     33     44      <- some old machines, network packets
//
//  So on your Mac, bytes[0] of 0x00RRGGBB is the BLUE byte. That's why window.c describes
//  the pixels to macOS as "32-bit little-endian, skip the first byte": in memory a pixel is
//  B, G, R, unused.
//
//  ---------------------------------------------------------------------------------
//  3. A float IS BITS TOO
//  ---------------------------------------------------------------------------------
//
//      union { float f; uint32_t bits; } u;
//      u.f = 1.0f;     u.bits is 0x3F800000   (how a float stores 1.0: sign, exponent, fraction)
//      (uint32_t)1.0f  is 1                   (a CAST converts the value; a union doesn't)
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES (no compiler messages: these are thinking mistakes)
//  ---------------------------------------------------------------------------------
//
//    - expecting a union to CONVERT: after u.f = 1.0f, u.bits is 1065353216, not 1. The
//      program below prints both.
//    - thinking bytes[0] is the "first" (leftmost) hex digit pair: on this Mac it's the LAST.
//    - writing one member and reading a SMALLER different one is fine for looking at bytes;
//      don't use unions to store "either an int or a float" without remembering which one
//      you stored last.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdint.h>
#include <stdio.h>

typedef union {
    uint32_t value;
    uint8_t bytes[4];
} Bytes4;

typedef struct {
    uint32_t value;
    uint8_t bytes[4];
} NotAUnion;

// Prints the 4 bytes of v in MEMORY order (address a, a+1, a+2, a+3).
static void show_bytes(uint32_t v) {
    Bytes4 b;
    b.value = v;
    printf("0x%08X in memory: %02X %02X %02X %02X\n", v, b.bytes[0], b.bytes[1], b.bytes[2], b.bytes[3]);
}

int main(void) {
    // ---- Worked examples ----
    show_bytes(0x11223344);
    printf("this Mac is %s-endian\n", ((Bytes4){ .value = 1 }).bytes[0] == 1 ? "little" : "big");

    union {
        float f;
        uint32_t bits;
    } u;
    u.f = 1.0f;
    printf("1.0f as bits: 0x%08X, as a cast: %u\n", u.bits, (uint32_t)u.f);
    printf("sizeof union: %zu, sizeof struct: %zu\n", sizeof(Bytes4), sizeof(NotAUnion));

    // ---- Your turn ----

    // TODO(you) warm-up 1: print the bytes of the colour 0x00FF8000 (orange) in memory order,
    //   with show_bytes or your own Bytes4:
    //   0x00FF8000 in memory: 00 80 FF 00
    //   Which of the four is the red byte?

    // TODO(you) warm-up 2: the other direction: a Bytes4 whose bytes[0..3] you set to 0x78,
    //   0x56, 0x34, 0x12, then print its value with %08X:
    //   value: 0x12345678

    return 0;
}

// Expected output when you're done:
//   0x11223344 in memory: 44 33 22 11
//   this Mac is little-endian
//   1.0f as bits: 0x3F800000, as a cast: 1
//   sizeof union: 4, sizeof struct: 8
//   0x00FF8000 in memory: 00 80 FF 00
//   value: 0x12345678
