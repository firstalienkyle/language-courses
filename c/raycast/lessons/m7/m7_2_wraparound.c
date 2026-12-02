// =====================================================================================
//  LESSON M7.2: uint8_t, wrap-around, integer promotion, saturating maths
//  Run it:  make m7_2_wraparound          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. UNSIGNED NUMBERS WRAP AROUND (and that's allowed)
//  ---------------------------------------------------------------------------------
//
//  A uint8_t holds 0 ... 255. Go past the end and it wraps, like a car's odometer:
//
//      uint8_t v = 200;  v += 100;     v is 44   (300 - 256)
//      uint8_t z = 0;    z -= 1;       z is 255
//
//  For UNSIGNED types the C standard says exactly this happens: it's defined, the
//  sanitizer says nothing. (SIGNED overflow, int past INT_MAX, is undefined: lesson m6_3.)
//
//  Python never wraps: 200 + 100 is 300, always. So a colour channel "brightened by 100"
//  in C can suddenly turn DARK. That's the bug M7's add_color_sat exists to prevent.
//
//  ---------------------------------------------------------------------------------
//  2. INTEGER PROMOTION: small types become int before any arithmetic
//  ---------------------------------------------------------------------------------
//
//  Before + - * / ~ << etc., C turns uint8_t (and char, short, ...) into int. So:
//
//      uint8_t a = 200, b = 100;
//      int sum = a + b;                 300: the sum is computed as int, nothing wraps yet
//      uint8_t s = a + b;               44: the wrap happens when 300 is STORED in a byte
//
//      uint8_t m = 0x0F;
//      ~m                               -16 (an int!: ~ flipped all 32 bits of 0x0000000F)
//      (uint8_t)~m                      240 (0xF0): cut back to 8 bits
//
//  This promotion is your friend: you can compute in int (or uint32_t), check the range,
//  and only then store. That is "saturating" arithmetic: clamp instead of wrapping.
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      v = min(a + b, 255)                     int t = a + b;  if (t > 255) t = 255;
//                                              uint8_t v = (uint8_t)t;
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    uint8_t v = 300;                         warning: implicit conversion from 'int' to
//                                             'uint8_t' (aka 'unsigned char') changes value
//                                             from 300 to 44 [-Wconstant-conversion]
//                 (clang can only warn when it sees the number while compiling.)
//
//    uint8_t r = ...; r = r + 100;  at run time: NO message at all. A red of 200 becomes 44,
//                 and a bright wall flickers dark. Only a test (or your eyes) catches it.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdint.h>
#include <stdio.h>

static void wrap_demo(void) {
    uint8_t v = 200;
    v += 100;
    int w = 200 + 100;
    printf("uint8_t 200 + 100 = %d, int 200 + 100 = %d\n", v, w);
    uint8_t z = 0;
    z -= 1;
    printf("uint8_t 0 - 1 = %d\n", z);
}

static void promotion_demo(void) {
    uint8_t m = 0x0F;
    printf("~m = %d, (uint8_t)~m = %d\n", ~m, (uint8_t)~m);
}

// Adds two bytes, stopping at 255 instead of wrapping.
static uint8_t saturating_add_u8(uint8_t a, uint8_t b) {
    int t = a + b;            // promoted to int: can be up to 510
    if (t > 255) {
        t = 255;
    }
    return (uint8_t)t;
}

int main(void) {
    // ---- Worked examples ----
    wrap_demo();
    promotion_demo();
    printf("saturating 200 + 100 = %d\n", saturating_add_u8(200, 100));

    // ---- Your turn ----

    // TODO(you) warm-up 1: uint8_t rgb3[3] = { 100, 180, 250 };
    //   a) brighten each value by 100, twice, with plain += 100 (it wraps). Print the three:
    //      wrapping: 44 124 194
    //      Work one out on paper first: 100 -> 200 -> 300, which wraps to 300 - 256 = 44.
    //   b) start again from { 100, 180, 250 } and do the same with saturating_add_u8:
    //      clamped: 255 255 255

    // TODO(you) warm-up 2: uint8_t a = 250, b = 250;
    //   print (a + b) / 2 directly                    -> average: 250
    //   then store a + b in a uint8_t first, divide    -> broken average: 122
    //   Why are they different? (Section 2.)

    return 0;
}

// Expected output when you're done:
//   uint8_t 200 + 100 = 44, int 200 + 100 = 300
//   uint8_t 0 - 1 = 255
//   ~m = -16, (uint8_t)~m = 240
//   saturating 200 + 100 = 255
//   wrapping: 44 124 194
//   clamped: 255 255 255
//   average: 250
//   broken average: 122
