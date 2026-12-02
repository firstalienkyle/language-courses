// =====================================================================================
//  STEP A1: PRINTING NUMBERS WITH NO C LIBRARY                    (comments only)
// =====================================================================================
//
//  WHAT YOU'LL BUILD
//    lessons/print.s: a small printing library in pure assembly: print a string, and turn
//    a number into its decimal digits (signed and unsigned, all 64 bits) and print them. No
//    printf, no C library at all: only the kernel's write system call.
//    lessons/numbers.s: a whole program that uses it:
//
//        make numbers
//        Numbers from pure assembly
//        u: 0   i: 0
//        u: 7   i: 7
//        ...
//        u: 9223372036854775808   i: -9223372036854775808
//        big: 244837814094590
//
//    printf("%ld") did this for you in the C course. Now you see what it costs.
//
//  IN THIS ORDER
//    1. Lessons:  make a1_1_sections_and_strings   make a1_2_big_numbers_and_division
//                 make a1_3_stack_and_calls
//       In a1_3, cause the hang (no x30 save) and the "bus error" (sp off by 8) once each,
//       on purpose, so you recognise them later.
//    2. Copy your two starting files into lessons/:
//           cp lessons/a1/provided/print.s lessons/a1/provided/numbers.s lessons/
//       (make test now runs step A1 too: lessons/print.s exists.)
//    3. STEP 1 ... STEP 6 below. Every TODO in print.s has HOW TO APPROACH IT + HINT 1/2/3.
//
//  ---------------------------------------------------------------------------------
//  THE NEW IDEAS (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//    sections        .text code, .data variables, .bss zeros, .cstring read-only text
//    adrp + add      the address of a label:  adrp x1, msg@PAGE / add x1, x1, msg@PAGEOFF
//    syscalls        x16 = number (4 write, 1 exit), x0.. = arguments, svc #0x80
//    bytes           ldrb / strb, and 'a' is just 97
//    big constants   movz + movk, 16 bits at a time
//    digits          udiv (quotient) + msub (remainder), last digit first
//    calls           bl / ret, and x30 must be saved by any function that calls another
//    the stack       sp grows down, always a multiple of 16; a frame record at the bottom
//
//    How C sees your functions (tests/a1/test_print.c):
//        void print_str(const char *s);
//        long format_uint(char *out, unsigned long n);
//        long format_int(char *out, long n);
//        void print_uint(unsigned long n);
//        void print_int(long n);
//    Arguments arrive in x0, x1, ... and the result goes back in x0 (the same as A0's sum_array).
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: make numbers
//    Expected: it builds and prints NOTHING (the stubs), exit 0. make test-a1: everything
//    FAILs except "empty string" and the "no overrun" check (a stub that writes nothing is
//    right about those, by luck).
//
//  STEP 2: _print_str                        check: "no NUL", "empty string" ok
//  STEP 3: _format_uint                      check: the seven format_uint lines ok
//          (0 must give "0": the do/while shape of a1_3's _digits_forward)
//  STEP 4: _format_int                       check: the six format_int lines ok
//          (LONG_MIN: why does neg + udiv give the right digits? Work it out in binary.)
//  STEP 5: _print_uint and _print_int        check: make test-a1 -> all checks passed
//  STEP 6: numbers.s                         check: make numbers prints the 10 lines above,
//                                            and echo $? -> 0
//
//  STEP 7: lldb
//    lldb .build/numbers
//      b print_uint
//      run
//      register read sp x29 x30          sp ends in 0: a multiple of 16
//      stepi                              (once: past the stp)
//      memory read -f x -s 8 -c 2 $sp     the saved x29 and x30, just pushed
//      bt                                 print_uint <- main: the frame records at work
//      q
//    Write here, as a comment, why sp's last hex digit is always 0:
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test-a1      -> all checks passed
//    make numbers      -> the 10 lines
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why can't print_uint keep n in x0 across  bl _format_uint ?
//    2. What would  sub sp, sp, #40  break, and when?
//    3. Why does format_uint use udiv and not sdiv?
// =====================================================================================
