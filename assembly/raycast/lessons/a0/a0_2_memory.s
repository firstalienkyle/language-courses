// =====================================================================================
//  LESSON A0.2: memory: ldr, str, offsets, post-index and pre-index
//  Run it:  make a0_2_memory          (driver: lessons/a0/x_a0_2_memory.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. MEMORY IS ONE BIG BYTE ARRAY, A POINTER IS AN INDEX INTO IT
//  ---------------------------------------------------------------------------------
//
//  Registers are few (31). Everything else (arrays, structs, the pixel buffer) lives in
//  memory: a huge array of bytes. A pointer is just the index of a byte in it: a 64-bit
//  number, so it always lives in an x register.
//
//  The CPU can't add a register to memory directly. It's always three moves:
//  LOAD from memory into a register, compute in registers, STORE back.
//
//      ASM                       C                        Python (mem = a bytearray)
//      -----------------------   ----------------------   --------------------------------
//      ldr  x1, [x0]             long v = *p;             v = int.from_bytes(mem[p:p+8], "little")
//      str  x1, [x0]             *p = v;                  mem[p:p+8] = v.to_bytes(8, "little")
//      ldr  x1, [x0, #8]         long v = p[1];           (the 8 bytes starting at p + 8)
//      ldr  x1, [x0], #8         long v = *p++;           v = load(p); p += 8
//      ldr  x1, [x0, #8]!        long v = *++p;           p += 8; v = load(p)
//
//  The square brackets mean "the memory at this address". The size of the register says how
//  many bytes move: x = 8 bytes (a long), w = 4 bytes (an int).
//
//  ---------------------------------------------------------------------------------
//  2. OFFSETS ARE IN BYTES, NOT ELEMENTS
//  ---------------------------------------------------------------------------------
//
//  In C, p[1] means "the next long", and C multiplies by sizeof(long) for you.
//  Assembly doesn't: you write the BYTE offset.
//
//      long a[3] at address A:     a[0]      a[1]      a[2]
//                                 [A+0..7] [A+8..15] [A+16..23]
//      ldr x1, [x0, #16]    ->  a[2]       (x0 = A)
//
//      int b[3] at address B:      b[0]      b[1]      b[2]
//                                 [B+0..3] [B+4..7]  [B+8..11]
//      ldr w1, [x0, #8]     ->  b[2]       (x0 = B; w = 4 bytes)
//      ldrsw x1, [x0, #8]   ->  b[2], sign-extended to 64 bits (a negative int stays negative)
//
//  Notice: the ADDRESS is always an x register, even when the data is a w.
//
//  ---------------------------------------------------------------------------------
//  3. POST-INDEX AND PRE-INDEX: LOAD AND MOVE THE POINTER IN ONE INSTRUCTION
//  ---------------------------------------------------------------------------------
//
//      ldr  x1, [x0], #8       POST-index: use x0 as the address, THEN x0 = x0 + 8
//                              exactly C's  v = *p++;   the way to walk an array
//      ldr  x1, [x0, #8]!      PRE-index:  x0 = x0 + 8 FIRST, then use it
//                              (the ! means "write the new address back into x0")
//      ldr  x1, [x0, #8]       plain offset: x0 is NOT changed
//
//  Python has nothing like it: you'd write two lines, `v = a[i]` and `i += 1`.
//
//  ---------------------------------------------------------------------------------
//  4. LITTLE-ENDIAN (a first look; lesson A4 goes deeper)
//  ---------------------------------------------------------------------------------
//
//  A long is 8 bytes. Apple Silicon stores its LOWEST byte at the LOWEST address:
//  the long 1 is the bytes  01 00 00 00 00 00 00 00.  Mistake 2 below shows why it matters.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .text

// ---- Worked example 1:  long second(const long *a)  ->  a[1]
        .global _second
        .p2align 2
_second:                                // x0 = a (an address)
        ldr     x0, [x0, #8]            // x0 = the 8 bytes at a + 8 = a[1]
        ret

// ---- Worked example 2:  void swap_first_two(long *a)
        .global _swap_first_two
        .p2align 2
_swap_first_two:
        ldr     x1, [x0]                // x1 = a[0]
        ldr     x2, [x0, #8]            // x2 = a[1]
        str     x2, [x0]                // a[0] = old a[1]
        str     x1, [x0, #8]            // a[1] = old a[0]
        ret                             // void: nothing to put in x0

// ---- Worked example 3:  long first_plus_third(const long *a)  ->  a[0] + a[2]
        .global _first_plus_third
        .p2align 2
_first_plus_third:
        ldr     x1, [x0], #8            // x1 = a[0], then x0 points at a[1]
        ldr     x2, [x0, #8]            // x0 + 8 is now a[2]
        add     x0, x1, x2
        ret

// ---- Worked example 4:  int int_third(const int *b)  ->  b[2]   (4-byte elements)
        .global _int_third
        .p2align 2
_int_third:
        ldr     w0, [x0, #8]            // 2 elements * 4 bytes = 8
        ret

// ---- Shown on purpose (COMMON MISTAKES 2):  offset #1 where #8 was meant
        .global _second_wrong
        .p2align 2
_second_wrong:
        ldr     x0, [x0, #1]            // 8 bytes starting at byte 1: straddles a[0] and a[1]
        ret

// =====================================================================================
//  COMMON MISTAKES (reproduced on this Mac)
// =====================================================================================
//
//  1. An address in a w register:          ldr  x0, [w1]
//       error: invalid operand for instruction
//     Addresses are 64 bits: always [x...].
//
//  2. A byte offset of 1 where you meant one element (8 bytes): no message at all.
//     second_wrong above reads bytes 1..8 of {0, 1}: seven zero bytes of a[0], then the
//     lowest byte of a[1], which is 01. That byte lands at the TOP of the register:
//       second_wrong({0, 1}) = 72057594037927936        (= 1 << 56)
//
//  3. A register offset scaled for the wrong size:   ldr  x0, [x1, x2, lsl #2]
//       error: expected 'lsl' or 'sxtx' with optional shift of #0 or #3
//     [x1, x2, lsl #3] means x1 + x2 * 8 (element x2 of a long array). For an 8-byte load
//     the only shifts allowed are 0 and 3. (For 4-byte loads it is #2: lesson A3.)
//
// =====================================================================================
//  YOUR TURN
// =====================================================================================

// TODO(you) 1:  long third(const long *a)  ->  a[2]
//               The driver prints  third({5, 6, 7}) = 7
        .global _third
        .p2align 2
_third:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// TODO(you) 2:  long sum_first_two(const long *a)  ->  a[0] + a[1]
//               Use a POST-INDEX load for a[0], then a plain load for a[1].
//               The driver prints  sum_first_two({5, 6, 7}) = 11
        .global _sum_first_two
        .p2align 2
_sum_first_two:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// TODO(you) 3:  void store_pair(long *out, long a, long b)  ->  out[0] = a, out[1] = b
//               The driver prints  out = {3, 4}
        .global _store_pair
        .p2align 2
_store_pair:
        // stub: a void function that does nothing; add your stores above the ret
        ret

// =====================================================================================
//  EXPECTED OUTPUT (after the three TODOs; before them: 0, 0 and out = {0, 0})
//
//   second({10, 20, 30}) = 20
//   after swap_first_two: {20, 10, 30}
//   first_plus_third({20, 10, 30}) = 50
//   int_third({7, 8, 9}) = 9
//   second_wrong({0, 1}) = 72057594037927936
//   third({5, 6, 7}) = 7
//   sum_first_two({5, 6, 7}) = 11
//   out = {3, 4}
// =====================================================================================
