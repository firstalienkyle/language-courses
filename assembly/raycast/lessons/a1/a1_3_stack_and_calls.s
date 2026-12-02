// =====================================================================================
//  LESSON A1.3: the stack, bl/ret, saving x30, frame records
//  Run it:  make a1_3_stack_and_calls          (a pure-assembly program)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. CALLING A FUNCTION: bl and ret
//  ---------------------------------------------------------------------------------
//
//      bl   _say          "branch with link": x30 = the address of the NEXT instruction,
//                         then jump to _say
//      ret                jump to the address in x30
//
//  x30 is the "link register". It holds ONE return address. So if _say itself does bl
//  somewhere, that overwrites x30, and _say's own ret would jump to the wrong place (back
//  into itself, forever: the program hangs). A function that calls another must SAVE x30
//  first and restore it before ret. Where? On the stack.
//
//  ---------------------------------------------------------------------------------
//  2. THE STACK
//  ---------------------------------------------------------------------------------
//
//  A memory area for local variables and saved registers. sp points at its current end, and
//  it grows DOWNWARDS: to make room for 32 bytes,  sub sp, sp, #32;  to give it back,
//  add sp, sp, #32.  (C: char buf[32]; inside a function.  Python: each call's frame object.)
//
//  The hardware rule on Apple Silicon: whenever memory is used through sp, sp must be a
//  multiple of 16. So always move sp by multiples of 16.
//
//  ---------------------------------------------------------------------------------
//  3. THE FRAME RECORD: the standard start and end of a function that calls others
//  ---------------------------------------------------------------------------------
//
//      stp  x29, x30, [sp, #-16]!     sp -= 16, then store x29 and x30 there (pre-index, A0)
//      mov  x29, sp                   x29 = "my frame" (lldb's bt follows these x29 links)
//      ...  bl as much as you like ...
//      ldp  x29, x30, [sp], #16       load them back, then sp += 16 (post-index)
//      ret
//
//  Need a local buffer too? Make the frame bigger in one go and put the buffer ABOVE the
//  saved pair:
//      stp  x29, x30, [sp, #-48]!     48 = 16 for x29/x30 + 32 for a buffer
//      mov  x29, sp
//      add  x0, sp, #16               x0 = the buffer: sp+16 ... sp+47
//      ...
//      ldp  x29, x30, [sp], #48
//
//          higher addresses
//          +--------------------+  <- sp + 48 (the caller's sp)
//          |   32-byte buffer   |
//          +--------------------+  <- sp + 16
//          | saved x30          |  sp + 8
//          | saved x29          |  sp + 0    <- sp, and x29
//          +--------------------+
//          lower addresses
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND WHAT YOU SEE (no compiler message for any of them!)
//  ---------------------------------------------------------------------------------
//
//    no x30 save before bl       ret returns to the instruction after your own bl: the
//                                program loops forever. Press Ctrl-C.
//    sub sp, sp, #8 then str x0, [sp]          zsh: bus error   (exit status 138)
//    storing a local at [sp] right after the stp: it overwrites the saved x29/x30, and ret
//                                jumps to garbage: zsh: bus error or segmentation fault
//    forgetting to add back what you took from sp: the restore loads the wrong slots, the
//                                final ret of _main crashes
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .cstring
hello:  .asciz  "hello from _say\n"
a_msg:  .asciz  "a "
b_msg:  .asciz  "b "
nl:     .asciz  "\n"

        .text

// _say(x0 = a C string): writes it. Calls nothing, so it doesn't need to save x30.
        .p2align 2
_say:
        mov     x1, x0
        mov     x9, x0
1:      ldrb    w2, [x9], #1
        cbnz    w2, 1b
        sub     x2, x9, x1
        sub     x2, x2, #1
        mov     x0, #1
        mov     x16, #4
        svc     #0x80
        ret

// _digits_forward(x0 = n): prints n in decimal and a newline, using a buffer on the stack.
// The digits come out last-first, so the buffer is filled from its END.
        .p2align 2
_digits_forward:
        stp     x29, x30, [sp, #-48]!
        mov     x29, sp
        add     x3, sp, #48             // x3 = one past the end of the buffer
        mov     w4, #'\n'
        strb    w4, [x3, #-1]!          // the newline goes last: store it first
        mov     x5, #10
2:      udiv    x6, x0, x5
        msub    x7, x6, x5, x0
        add     w7, w7, #'0'
        strb    w7, [x3, #-1]!          // pre-index: step back one byte, then store
        mov     x0, x6
        cbnz    x0, 2b                  // (TRY: what does this print for n = 0? See warm-up 3.)
        mov     x1, x3                  // first used byte
        add     x2, sp, #48
        sub     x2, x2, x3              // how many bytes were used
        mov     x0, #1
        mov     x16, #4
        svc     #0x80
        ldp     x29, x30, [sp], #48
        ret

// _b: prints "b ". _a: prints "a ", calls _b, prints "a " again. Both save x30 (_a must).
        .p2align 2
_b:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp
        adrp    x0, b_msg@PAGE
        add     x0, x0, b_msg@PAGEOFF
        bl      _say
        ldp     x29, x30, [sp], #16
        ret

        .p2align 2
_a:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp
        adrp    x0, a_msg@PAGE
        add     x0, x0, a_msg@PAGEOFF
        bl      _say
        bl      _b
        adrp    x0, a_msg@PAGE
        add     x0, x0, a_msg@PAGEOFF
        bl      _say
        ldp     x29, x30, [sp], #16
        ret

// TODO(you) warm-up 1: _twice: calls _say with the hello string two times (it calls, so: a
//   frame record). _main then calls _twice twice: 4 lines of "hello from _say".

        .global _main
        .p2align 2
_main:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp

        // ---- Worked examples ----
        adrp    x0, hello@PAGE
        add     x0, x0, hello@PAGEOFF
        bl      _say
        movz    x0, #0x6062             // 90210 = 0x16062: too big for one mov (A1.2):
        movk    x0, #0x1, lsl #16       // mov x0, #90210 gives "expected compatible register
        bl      _digits_forward         //  or logical immediate"
        bl      _a
        adrp    x0, nl@PAGE
        add     x0, x0, nl@PAGEOFF
        bl      _say

        // ---- Your turn ----

        // TODO(you) warm-up 1: bl _twice two times (4 lines).

        // TODO(you) warm-up 2: print 12345 with _digits_forward.     12345

        // TODO(you) warm-up 3: print 0 with _digits_forward. Does it print "0"? The loop
        //   divides BEFORE testing, so it does. Now change the loop into "test first" (cbz
        //   at the top, b at the bottom) and see 0 print as an empty line. That's the bug the
        //   A1 test "format_uint 0" catches. Put the do/while shape back.     0

        // In lldb:  lldb .build/a1_3_stack_and_calls,  b _b,  run,  bt   shows _b <- _a <- _main.

        mov     w0, #0
        ldp     x29, x30, [sp], #16
        ret

// =====================================================================================
//  EXPECTED OUTPUT
//
//   hello from _say
//   90210
//   a b a
//   hello from _say        (warm-up 1: four times)
//   hello from _say
//   hello from _say
//   hello from _say
//   12345
//   0
// =====================================================================================
