// print.s: printing text and numbers with NO C library, only the write system call (A1).
// C sees these functions as (tests/a1/test_print.c declares them):
//
//     void print_str(const char *s);                 write the C string s to the terminal
//     long format_uint(char *out, unsigned long n);  n's decimal digits into out[0..len-1]
//                                                    (no '\0'), returns len (1..20)
//     long format_int(char *out, long n);            optional '-', then the digits; returns len
//     void print_uint(unsigned long n);              format_uint into a stack buffer, then write
//     void print_int(long n);                        format_int into a stack buffer, then write
//
// Each function: a TODO(you) block, then a stub. Check with  make test-a1  after each one.

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _print_str (x0 = s)
//   How to approach it: find the length first (walk with ldrb until the 0 byte, as in
//   lesson a1_1), then ONE write(1, s, length). Writing the 0 byte is wrong ("no NUL" check).
//   Check: "no NUL" and "empty string" ok.
//   HINT 1: two pointers: the start (keep it) and a moving one.
//   HINT 2: ldrb w9, [x10], #1   then  cbnz w9, <back>
//   HINT 3: length = moving - start - 1;  x0 = 1, x1 = start, x2 = length, x16 = 4, svc #0x80
        .global _print_str
        .p2align 2
_print_str:
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _format_uint (x0 = out, x1 = n), returns the length in x0
//   How to approach it: digits come out last-first (lesson a1_2). Fill a scratch area on the
//   stack from its END (like a1_3's _digits_forward), then copy the used bytes forward into
//   out. Use a do/while loop (divide, THEN test), so 0 still produces "0". Use udiv, not sdiv:
//   ULONG_MAX must print 18446744073709551615.
//   Check: the seven format_uint checks.
//   HINT 1: a1_3's _digits_forward does nearly all of it; it writes instead of copying.
//   HINT 2: udiv x9, x1, x10 / msub x11, x9, x10, x1 / add w11, w11, #'0' / strb w11, [x13, #-1]!
//   HINT 3: sub sp, sp, #32 (scratch; this function calls nothing, so no frame record needed),
//           count = end - first used byte, a copy loop of count bytes, x0 = count,
//           add sp, sp, #32, ret.
        .global _format_uint
        .p2align 2
_format_uint:
        mov     x0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _format_int (x0 = out, x1 = n), returns the length in x0
//   How to approach it: if n < 0, store '-' at out[0], use out + 1, and negate n. Then
//   format_uint does the digits; the answer is its length + 1 if there was a '-'.
//   LONG_MIN negated is LONG_MIN again: but read as UNSIGNED (udiv), that's exactly
//   9223372036854775808, the right digits. So no special case.
//   It calls format_uint, so: a frame record. And "was it negative?" must survive the bl:
//   keep it in x19 (save and restore x19 yourself: str x19 / ldr x19, A2 explains why).
//   Check: the six format_int checks.
//   HINT 1: cmp x1, #0 / b.ge <skip>
//   HINT 2: strb w9, [x0], #1  stores '-' and moves out on by one in a single instruction.
//   HINT 3: stp x29, x30, [sp, #-32]! / mov x29, sp / str x19, [sp, #16] ... bl _format_uint
//           ... add x0, x0, x19 ... ldr x19, [sp, #16] / ldp x29, x30, [sp], #32 / ret
        .global _format_int
        .p2align 2
_format_int:
        mov     x0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _print_uint (x0 = n) and _print_int (x0 = n)
//   How to approach it: draw the frame on paper: 16 bytes for x29/x30 + a 32-byte buffer = 48
//   (lesson a1_3 section 3). Format into the buffer, then write(1, buffer, length).
//   Check: make test-a1 -> all checks passed (they're called 3 times in a row: a missing x30
//   save hangs, a misaligned sp gives "bus error").
//   HINT 1: a1_3's frame picture.
//   HINT 2: stp x29, x30, [sp, #-48]!  puts the record at the bottom, the buffer at [sp, #16].
//   HINT 3: mov x1, x0 / add x0, sp, #16 / bl _format_uint / then x2 = x0 (the length),
//           x1 = sp + 16, x0 = 1, x16 = 4, svc #0x80
        .global _print_uint
        .p2align 2
_print_uint:
        ret

        .global _print_int
        .p2align 2
_print_int:
        ret
