// =====================================================================================
//  LESSON A1.2: big constants (movz/movk), mul, udiv, sdiv, and remainders (msub)
//  Run it:  make a1_2_big_numbers_and_division          (a pure-assembly program)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A 64-BIT CONSTANT IN FOUR PIECES
//  ---------------------------------------------------------------------------------
//
//  An instruction is 32 bits, so it can carry at most a 16-bit constant. A bigger one is
//  built 16 bits at a time:
//      movz  x0, #0xCDEF                 x0 = 0x000000000000CDEF   (z = zero the rest)
//      movk  x0, #0x89AB, lsl #16        x0 = 0x0000000089ABCDEF   (k = keep the rest)
//      movk  x0, #0x4567, lsl #32        x0 = 0x0000456789ABCDEF
//      movk  x0, #0x0123, lsl #48        x0 = 0x0123456789ABCDEF
//  The shift must be 0, 16, 32 or 48: the four 16-bit "slots". (C: long x = 0x0123456789ABCDEF;
//  clang does exactly this for you.) mov x0, #-1 is accepted as one instruction (movn).
//
//  ---------------------------------------------------------------------------------
//  2. DIVISION AND REMAINDER
//  ---------------------------------------------------------------------------------
//
//      udiv  x2, x0, x1        x2 = x0 / x1, both UNSIGNED, rounded down
//      sdiv  x2, x0, x1        x2 = x0 / x1, both signed, rounded toward zero (like C)
//      msub  x3, x2, x1, x0    x3 = x0 - x2 * x1:  with x2 = x0 / x1, that's the REMAINDER
//      mul   x3, x1, x2        x3 = x1 * x2
//
//      ASM                         C              Python
//      -------------------------   ------------   ----------------------------------
//      udiv x2, x0, x1             q = a / b;     q = a // b      (same for positives)
//      msub x3, x2, x1, x0         r = a % b;     r = a % b       (-7 % 3: C -1, Python 2)
//      division by 0               undefined      ZeroDivisionError
//                                  (ARM64: the answer is 0, no crash)
//
//  The digits of a number, last first: n % 10 is the last digit, n / 10 drops it. Repeat
//  until n is 0. '0' + digit is that digit's character.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    movk x0, #0x1234, lsl #8       error: expected 'lsl' with optional integer 0, 16, 32 or 48
//    sdiv on 18446744073709551615 (= -1 signed): -1 / 10 = 0 remainder -1, and '0' + -1 is
//                                   '/': it prints "/" with no message at all. Use udiv for
//                                   unsigned numbers.
//    udiv by 0                      silently 0, no message
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .bss
digit:  .space  8

        .text
        .global _main
        .p2align 2
_main:
        adrp    x5, digit@PAGE
        add     x5, x5, digit@PAGEOFF

        // ---- Worked example 1: the last digit of 1987, as a character ----
        mov     x0, #1987
        mov     x1, #10
        udiv    x2, x0, x1              // 198
        msub    x3, x2, x1, x0          // 1987 - 198 * 10 = 7
        add     w3, w3, #'0'
        strb    w3, [x5]
        mov     w3, #'\n'
        strb    w3, [x5, #1]
        mov     x0, #1
        mov     x1, x5
        mov     x2, #2
        mov     x16, #4
        svc     #0x80

        // ---- Worked example 2: the digits of 4096, BACKWARDS (one write per digit) ----
        mov     x6, #4096
        mov     x7, #10
1:      udiv    x8, x6, x7              // x8 = n / 10
        msub    x9, x8, x7, x6          // x9 = n % 10
        add     w9, w9, #'0'
        strb    w9, [x5]
        mov     x0, #1
        mov     x1, x5
        mov     x2, #1
        mov     x16, #4
        svc     #0x80                   // the kernel's answer lands in x0 (x1 may change too):
                                        // that's why n lives in x6 and 10 in x7
        mov     x6, x8                  // n = n / 10
        cbnz    x6, 1b
        mov     w9, #'\n'
        strb    w9, [x5]
        mov     x0, #1
        mov     x1, x5
        mov     x2, #1
        mov     x16, #4
        svc     #0x80

        // ---- Your turn ----

        // TODO(you) warm-up 2: print  1000 / 7  and  1000 % 7  as digits:   142 6
        //   (142 has three digits: printed forwards that needs a buffer (A1.3). Here: print
        //    the hundreds, tens and ones digits with three divisions you work out yourself.)

        // TODO(you) warm-up 3: print the digits of 90210 backwards:   01209

        // TODO(you) warm-up 1 (last, it exits): build 0xCAFE0000BEEF with movz/movk and exit
        //   with (value >> 40) & 0xFF as the status:  lsr x0, x0, #40  and  and x0, x0, #0xFF
        //   echo $?   -> 202

        // ---- Worked example 3: build 0x0123456789ABCDEF, exit with its low byte ----
        movz    x0, #0xCDEF
        movk    x0, #0x89AB, lsl #16
        movk    x0, #0x4567, lsl #32
        movk    x0, #0x0123, lsl #48
        and     x0, x0, #0xFF           // 0xEF = 239
        mov     x16, #1
        svc     #0x80                   // echo $?  -> 239

// =====================================================================================
//  EXPECTED OUTPUT
//
//   7
//   6904
//   142 6
//   01209
//   and  echo $?  prints 239 (or 202 once warm-up 1 replaces worked example 3's exit).
//   make itself then says  make: *** [a1_2_big_numbers_and_division] Error 239 : that is
//   just make reporting your non-zero exit status, not a build problem.
// =====================================================================================
