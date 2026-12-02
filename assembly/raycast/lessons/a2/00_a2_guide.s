// =====================================================================================
//  STEP A2: C AND ASSEMBLY CALLING EACH OTHER                       (comments only)
// =====================================================================================
//
//  WHAT YOU'LL BUILD
//    lessons/callconv.s: three functions, each one rule of Apple's ARM64 calling convention:
//      sum10       ten arguments: eight in registers, two on the stack
//      apply_sum   calls a C function through a pointer, n times, keeping its state in the
//                  callee-saved registers x19-x22
//      report      calls printf, whose "..." arguments go on the stack on Apple
//    A C program (lessons/a2/x_callconv_main.c, given) uses them:
//
//        make callconv
//        walls             14
//        floor             77
//        doors              4
//        sum10             55
//
//    From A3 on, the C raycaster calls YOUR assembly functions: these rules are what makes
//    that possible.
//
//  IN THIS ORDER
//    1. Lessons:  make a2_1_calling_convention   make a2_2_printf_from_asm   make a2_3_symbols
//    2. Copy your starting file:   cp lessons/a2/provided/callconv.s lessons/
//       (make test now includes step A2.)
//    3. STEP 1 ... STEP 5 below. Each TODO in callconv.s has HOW TO APPROACH IT + HINT 1/2/3.
//
//  ---------------------------------------------------------------------------------
//  THE RULES IN ONE PICTURE (lesson a2_1 has the details)
//  ---------------------------------------------------------------------------------
//
//      x0-x7     arguments, x0 = result           destroyed by any call
//      x9-x15    scratch                          destroyed by any call
//      x18       Apple's: never touch
//      x19-x28   yours to keep across calls       SAVE them first, give them back
//      x29, x30  frame record                     saved by any function that calls
//      sp        multiple of 16, given back exactly
//      args 9+   on the stack: [sp], [sp, #8] on entry
//      printf's "..."   all on the stack, 8-byte slots from [sp] (Apple only!)
//
//  The test checks the rules for you: tests/callee_check.s calls your function with known
//  values in x19-x28 and complains if any changed ("x19-x28 preserved").
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: make callconv -> builds and prints nothing (the stub report does nothing).
//          make test-a2 -> mostly FAIL (a few pass by luck: n = 0, the preserved checks),
//          and check-symbols FAILs on "U _printf" (report doesn't call printf yet).
//  STEP 2: _sum10                         check: the three sum10 lines
//  STEP 3: _apply_sum                     check: the apply_sum lines + "x19-x28 preserved"
//  STEP 4: _report                        check: the report lines, "U _printf", make callconv
//  STEP 5: break it on purpose (undo each):
//          a) in apply_sum, don't save x21/x22 (delete them from the stp/ldp): read which check
//             catches it
//          b) name the loop label loop instead of Lloop: make check-symbols complains
//          c) in report, put the value in x1 instead of on the stack: make callconv prints a
//             garbage number
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test-a2     -> all checks passed, and check-symbols all ok
//    make callconv    -> the four lines above
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why does apply_sum need x19-x22, but sum10 needs no saved registers at all?
//    2. Where is sum10's 9th argument after a  stp x29, x30, [sp, #-16]! ?
//    3. Why would report print garbage on a Mac but work on Linux with the value in x1?
// =====================================================================================
