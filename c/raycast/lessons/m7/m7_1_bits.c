// =====================================================================================
//  LESSON M7.1: bits: & | ^ ~ << >>, masks, and packing a colour
//  Run it:  make m7_1_bits          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. BINARY AND HEX: each hex digit is exactly 4 bits
//  ---------------------------------------------------------------------------------
//
//      hex   0    1    2    3    4    5    6    7    8    9    A    B    C    D    E    F
//      bits  0000 0001 0010 0011 0100 0101 0110 0111 1000 1001 1010 1011 1100 1101 1110 1111
//
//  So a colour 0x00FF8040 is 32 bits, read in groups of 8 (one byte = two hex digits):
//
//      bit:   31 ... 24   23 ... 16   15 ...  8    7 ...  0
//             +---------+-----------+-----------+-----------+
//             |   00    |    FF     |    80     |    40     |
//             +---------+-----------+-----------+-----------+
//              (unused)      red        green        blue
//
//  ---------------------------------------------------------------------------------
//  2. THE SIX OPERATORS (Python has the same symbols, on numbers of unlimited size;
//     in C they work on the fixed 8, 16, 32 or 64 bits of the type)
//  ---------------------------------------------------------------------------------
//
//      a & b    AND: 1 only where BOTH are 1         1100 & 1010 = 1000
//      a | b    OR:  1 where EITHER is 1             1100 | 1010 = 1110
//      a ^ b    XOR: 1 where they DIFFER             1100 ^ 1010 = 0110
//      ~a       NOT: flip every bit                  ~1100       = 0011 (in 4 bits)
//      a << n   shift left n places (= a * 2^n)      0011 << 2   = 1100
//      a >> n   shift right n places (= a / 2^n)     1100 >> 2   = 0011
//
//  ---------------------------------------------------------------------------------
//  3. MASKS: reading, setting, clearing, flipping bits
//  ---------------------------------------------------------------------------------
//
//      read a field:   (c >> 8) & 0xFF          move green down to the bottom, keep 8 bits
//      set bits:       flags | WRITE            turn WRITE on, leave the rest
//      clear bits:     flags & ~WRITE           turn WRITE off: AND with "everything but"
//      flip bits:      flags ^ WRITE            on -> off, off -> on (twice = back again)
//      test a bit:     (flags & WRITE) != 0
//
//  And building a number from parts: (r << 16) | (g << 8) | b. That's exactly what your
//  rgb() in M1 did. Now you can also take a colour APART again, which M7 needs: to make a
//  wall darker you unpack red, green and blue, scale each, and pack them again.
//
//  Shift UNSIGNED values only (uint32_t, uint8_t, unsigned): shifting a negative int is
//  undefined behaviour (section 4).
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                clang says
//    -------------------------------------    -------------------------------------------
//    1u << 32   (a 32-bit value)              warning: shift count >= width of type
//                                             [-Wshift-count-overflow]
//                                             and at run time: runtime error: shift exponent
//                                             32 is too large for 32-bit type 'unsigned int'
//    n << 3   with int n = -1                 runtime error: left shift of negative value -1
//    if (x & 0xFF == 0)                       warning: & has lower precedence than ==; ==
//                                             will be evaluated first [-Wparentheses]
//                 (it means x & (0xFF == 0), which is x & 0: always false.
//                  Write (x & 0xFF) == 0.)
//    a << 8 + b                               warning: operator '<<' has lower precedence
//                                             than '+'; '+' will be evaluated first
//                                             [-Wshift-op-parentheses]
//                 (it means a << (8 + b). Write (a << 8) + b, or better (a << 8) | b.)
//
//  The rule: whenever you mix & | ^ << >> with anything else, add parentheses.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdint.h>
#include <stdio.h>

#define READ  0x1u      // 001
#define WRITE 0x2u      // 010
#define EXEC  0x4u      // 100

// Prints the 8 bits of v, highest first.
static void print_binary(uint8_t v) {
    for (int bit = 7; bit >= 0; bit--) {
        printf("%u", (v >> bit) & 1u);
    }
    printf("\n");
}

static void permissions_demo(void) {
    unsigned flags = 0;
    flags = flags | READ | EXEC;                 // set two
    printf("read? %s  write? %s  exec? %s\n", (flags & READ) ? "yes" : "no",
           (flags & WRITE) ? "yes" : "no", (flags & EXEC) ? "yes" : "no");
    flags = flags & ~EXEC;                       // clear one
    printf("after clearing EXEC: flags = %u\n", flags);
}

// The two hex digits of a byte: the high 4 bits and the low 4 bits.
static void nibbles(uint8_t v) {
    printf("%X %X\n", (v >> 4) & 0xFu, v & 0xFu);
}

int main(void) {
    // ---- Worked examples ----
    print_binary(0xA5);
    permissions_demo();
    nibbles(0xAB);
    uint32_t c = 0x00FF8040;
    printf("red %u, green %u, blue %u\n", (c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF);

    // ---- Your turn ----

    // TODO(you) warm-up 1: print the 4 bytes of 0x12345678, highest first, as two hex digits
    //   each (%02X), using >> and & 0xFF in a loop:
    //   12 34 56 78

    // TODO(you) warm-up 2: uint8_t v = 0x01 (binary 00000001). Then, printing v with
    //   print_binary after each step:
    //     set bit 3      -> 00001001
    //     clear bit 0    -> 00001000
    //     flip bit 7     -> 10001000
    //   (bit n alone is (1u << n). Store the result back: v = (uint8_t)(v | ...);)

    // TODO(you) warm-up 3: pack the two bytes 0x12 (high) and 0x34 (low) into one 16-bit
    //   number and print it with %X:
    //   1234

    return 0;
}

// Expected output when you're done:
//   10100101
//   read? yes  write? no  exec? yes
//   after clearing EXEC: flags = 1
//   A B
//   red 255, green 128, blue 64
//   12 34 56 78
//   00001001
//   00001000
//   10001000
//   1234
