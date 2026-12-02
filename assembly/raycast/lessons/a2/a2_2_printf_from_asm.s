// =====================================================================================
//  LESSON A2.2: calling printf from assembly (variadic arguments go on the STACK)
//  Run it:  make a2_2_printf_from_asm          (a pure-assembly program that uses the C library)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. printf(const char *fmt, ...)
//  ---------------------------------------------------------------------------------
//
//  fmt is a normal argument: x0. The "..." arguments are special ON APPLE: every one of them
//  goes into an 8-byte slot on the stack, starting at [sp] at the moment of the bl.
//  (Linux on ARM64 would put them in x1, x2, ...: code copied from a Linux tutorial prints
//  garbage on a Mac.)
//
//      C                                       ASM (inside a function with a frame record)
//      ------------------------------------    ------------------------------------------
//      printf("x = %ld, y = %ld\n", x, y);     sub   sp, sp, #16          two 8-byte slots
//                                              stp   x19, x20, [sp]       x into [sp], y into [sp+8]
//                                              adrp  x0, fmt@PAGE
//                                              add   x0, x0, fmt@PAGEOFF
//                                              bl    _printf
//                                              add   sp, sp, #16          give the slots back
//
//  The space must keep sp a multiple of 16: one argument still takes 16 bytes. A double for
//  %f goes in a slot too:  str d0, [sp].  printf returns the number of characters in w0.
//
//  ---------------------------------------------------------------------------------
//  2. COMMON MISTAKES AND WHAT YOU SEE
//  ---------------------------------------------------------------------------------
//
//    the argument in x1 instead of the stack     value = 6137179504   (a different garbage
//                                                number each run: whatever was at [sp])
//    stp x9, x10, [sp] right after your  stp x29, x30, [sp, #-16]!  (no sub sp first):
//                                                overwrites your own frame record ->
//                                                zsh: bus error (or segmentation fault)
//    sub sp, sp, #8 for one argument             zsh: bus error   (sp not a multiple of 16)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .cstring
Lfmt1:  .asciz  "value = %ld\n"
Lfmt2:  .asciz  "x = %ld, y = %ld, sum = %ld\n"
Lfmt3:  .asciz  "pi is about %.5f\n"

        .data
        .p2align 3
Lpi:    .double 3.14159265358979

        .text
        .global _main
        .p2align 2
_main:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp

        // ---- Worked example 1: one argument ----
        sub     sp, sp, #16
        mov     x9, #42
        str     x9, [sp]
        adrp    x0, Lfmt1@PAGE
        add     x0, x0, Lfmt1@PAGEOFF
        bl      _printf
        add     sp, sp, #16

        // ---- Worked example 2: three arguments (24 bytes, rounded up to 32) ----
        sub     sp, sp, #32
        mov     x9, #3
        mov     x10, #-4
        add     x11, x9, x10
        stp     x9, x10, [sp]           // x at [sp], y at [sp + 8]
        str     x11, [sp, #16]          // sum at [sp + 16]
        adrp    x0, Lfmt2@PAGE
        add     x0, x0, Lfmt2@PAGEOFF
        bl      _printf
        add     sp, sp, #32

        // ---- Worked example 3: a double ----
        sub     sp, sp, #16
        adrp    x9, Lpi@PAGE
        add     x9, x9, Lpi@PAGEOFF
        ldr     d0, [x9]                // d0: a 64-bit FLOATING-POINT register (A8 says more)
        str     d0, [sp]
        adrp    x0, Lfmt3@PAGE
        add     x0, x0, Lfmt3@PAGEOFF
        bl      _printf
        add     sp, sp, #16

        // ---- Your turn ----

        // TODO(you) warm-up 1: print  3 squared is 9  with ONE printf and two stack arguments
        //   (compute 9 with mul). The format goes in .cstring with an L label.

        // TODO(you) warm-up 2: print  1 2 3 4 5 6 7 8 9 10  with ONE printf and ten stack
        //   arguments (80 bytes: already a multiple of 16). A loop can fill the slots:
        //   str x9, [sp, x10, lsl #3]   stores x9 at sp + x10 * 8.

        mov     w0, #0
        ldp     x29, x30, [sp], #16
        ret

// =====================================================================================
//  EXPECTED OUTPUT
//
//   value = 42
//   x = 3, y = -4, sum = -1
//   pi is about 3.14159
//   3 squared is 9
//   1 2 3 4 5 6 7 8 9 10
// =====================================================================================
