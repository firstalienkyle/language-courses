// numbers.s: a whole program in pure assembly, printing numbers with YOUR print.s (A1).
// Build and run:  make numbers
//
// TODO(you): make it print exactly this:
//
//   Numbers from pure assembly
//   u: 0   i: 0
//   u: 7   i: 7
//   u: 1234   i: 1234
//   u: 4294967296   i: 4294967296
//   u: 18446744073709551615   i: -1
//   u: 18446744073709551615   i: -1
//   u: 18446744073709550382   i: -1234
//   u: 9223372036854775808   i: -9223372036854775808
//   big: 244837814094590
//
// Each line "u: ... i: ..." prints the SAME 8 bytes twice: once with print_uint, once with
// print_int. The eight values: 0, 7, 1234, 4294967296, ULONG_MAX, -1, -1234, LONG_MIN.
//
// How to approach it:
//   1. The strings in .cstring (the title, "u: ", "   i: ", "\n", "big: ").
//   2. The table in .data: .p2align 3 (8-byte alignment for 8-byte values), then
//      table: .quad 0, 7, ...   (ULONG_MAX is 0xFFFFFFFFFFFFFFFF, LONG_MIN 0x8000000000000000)
//   3. _main: a frame record, and ALSO save x19 and x20: you'll keep the table pointer and the
//      counter in them, because every bl may change x0-x15 (A2 explains the rule).
//   4. The loop: label, print_uint, label, print_int, newline, next value, 8 times.
//   5. The last line: 244837814094590 is 0xDEADBEEFCAFE. It is NOT in the table: build it in
//      x0 with movz/movk (lesson a1_2) and print_uint it.
//   6. Return 0 from _main (mov w0, #0), restore, ret.
//
// HINT 1: ldr x0, [x19], #8  loads a value and moves to the next one (post-index, A0).
// HINT 2: stp x29, x30, [sp, #-32]! / mov x29, sp / stp x19, x20, [sp, #16]   ... and at the end
//         ldp x19, x20, [sp, #16] / ldp x29, x30, [sp], #32 / ret
// HINT 3: but the table value is printed TWICE: load it with  ldr x0, [x19]  for print_uint, and
//         ldr x0, [x19], #8  for print_int.

        .text
        .global _main
        .p2align 2
_main:
        mov     w0, #0
        ret
