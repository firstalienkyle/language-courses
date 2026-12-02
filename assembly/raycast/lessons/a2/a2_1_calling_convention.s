// =====================================================================================
//  LESSON A2.1: the calling convention: who keeps which register
//  Run it:  make a2_1_calling_convention          (driver: lessons/a2/x_a2_1_calling_convention.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A CONTRACT BETWEEN CALLER AND CALLEE
//  ---------------------------------------------------------------------------------
//
//  C and assembly can call each other only because both follow the same rules (Apple's
//  ARM64 calling convention). Python has one too, hidden: "the first argument of a method is
//  self". These are the rules:
//
//      register     job                                 after a bl, is it still the same?
//      ----------   ---------------------------------   ----------------------------------
//      x0 - x7      arguments 1-8; x0 = the result       NO  (caller-saved: "scratch")
//      x8           (address for a big struct result)    NO
//      x9 - x15     temporaries                          NO
//      x16, x17     used by the linker's stubs           NO
//      x18          RESERVED by Apple: never touch it    (the OS may wipe it any time)
//      x19 - x28    long-lived values                    YES (callee-saved: if a function
//                                                             uses one, it must put it back)
//      x29          frame pointer                        YES
//      x30          return address                       (saved by whoever calls further)
//      sp           stack pointer                        YES (put back exactly)
//
//  So: a value you need AFTER a bl goes into x19-x28 (and you save that register's old
//  value first, because YOUR caller may be keeping something there).
//
//      stp  x29, x30, [sp, #-32]!
//      mov  x29, sp
//      stp  x19, x20, [sp, #16]          save the caller's x19, x20
//      ...  use x19, x20, call things ...
//      ldp  x19, x20, [sp, #16]          give them back
//      ldp  x29, x30, [sp], #32
//      ret
//
//  ---------------------------------------------------------------------------------
//  2. CALLING THROUGH A POINTER: blr
//  ---------------------------------------------------------------------------------
//
//      blr  x9           call the function whose address is in x9 (C: fn(x); C course M10)
//  The address of a C function arrives as a normal argument, like any pointer.
//
//  ---------------------------------------------------------------------------------
//  3. MORE THAN 8 ARGUMENTS: the stack
//  ---------------------------------------------------------------------------------
//
//  Arguments 9, 10, ... are put by the CALLER on the stack, in 8-byte slots: on ENTRY to your
//  function the 9th is at [sp], the 10th at [sp, #8]. After your own  stp x29, x30, [sp, #-16]!
//  sp has moved down 16: then they're at [sp, #16], [sp, #24] (or [x29, #16], [x29, #24]).
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES (none of them gives a message!)
//  ---------------------------------------------------------------------------------
//
//    a value kept in x9 across a bl          the callee is allowed to destroy it: wrong
//                                            totals, sometimes only with some callees
//    using x19 without saving it             YOUR caller's value is gone: C code above you
//                                            misbehaves later (a loop counter jumps, ...)
//    reading the 9th argument at [sp] AFTER your own stp   you read your saved x29: a huge
//                                            number like 6130000000
//
// =====================================================================================
//  THE CODE (C calls these: see x_a2_1_calling_convention.c)
// =====================================================================================

        .text

// long weighted9(long a, long b, long c, long d, long e, long f, long g, long h, long i)
//      = a + 2b + 3c + ... + 9i.   i, the 9th argument, is on the stack.
        .global _weighted9
        .p2align 2
_weighted9:
        mov     x9, x0                  // total = a
        add     x9, x9, x1, lsl #1      // + 2b   (lsl #1 = times 2: the shifted-register form)
        mov     x10, #3
        madd    x9, x2, x10, x9         // + 3c   (madd = multiply then add)
        mov     x10, #4
        madd    x9, x3, x10, x9
        mov     x10, #5
        madd    x9, x4, x10, x9
        mov     x10, #6
        madd    x9, x5, x10, x9
        mov     x10, #7
        madd    x9, x6, x10, x9
        mov     x10, #8
        madd    x9, x7, x10, x9
        ldr     x11, [sp]               // the 9th argument: no frame record, so [sp] on entry
        mov     x10, #9
        madd    x0, x11, x10, x9
        ret

// long twice_then_add(long v, long (*f)(long)) = f(v) + f(v). v and f must survive the
// first call, so they live in x19 and x20 (saved first, given back at the end).
        .global _twice_then_add
        .p2align 2
_twice_then_add:
        stp     x29, x30, [sp, #-32]!
        mov     x29, sp
        stp     x19, x20, [sp, #16]
        mov     x19, x0                 // v
        mov     x20, x1                 // f
        blr     x20                     // f(v): the answer in x0
        str     x0, [sp, #-16]!         // the first answer must survive the next blr: x9 would
                                        // not, so park it on the stack (16: keeps alignment)
        mov     x0, x19
        blr     x20                     // f(v) again
        ldr     x9, [sp], #16
        add     x0, x0, x9
        ldp     x19, x20, [sp, #16]
        ldp     x29, x30, [sp], #32
        ret

// long square_via_c(long v) = c_square(v): assembly calling a C function by name.
        .global _square_via_c
        .p2align 2
_square_via_c:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp
        bl      _c_square               // defined in the C driver
        ldp     x29, x30, [sp], #16
        ret

// TODO(you) warm-up 1: long add5(long a, long b, long c, long d, long e) = a + b + c + d + e.
//   The driver prints  add5(1, 2, 3, 4, 5) = 15

// TODO(you) warm-up 2: long last_of_nine(long a, ..., long i): returns i (the 9th argument).
//   The driver prints  last_of_nine(1..9) = 9

// TODO(you) warm-up 3: long call_twice(long (*f)(long), long v) = f(f(v)). Keep f in x19 and
//   the value in x20 (save them!). The driver prints  call_twice(c_square, 3) = 81

// Stubs so the driver links before you start (replace each with your function):
        .global _add5
        .p2align 2
_add5:
        mov     x0, #0
        ret
        .global _last_of_nine
        .p2align 2
_last_of_nine:
        mov     x0, #0
        ret
        .global _call_twice
        .p2align 2
_call_twice:
        mov     x0, #0
        ret

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups; before them the last three print 0)
//
//   weighted9(1..9) = 285
//   twice_then_add(5, c_square) = 50
//   square_via_c(12) = 144
//   add5(1, 2, 3, 4, 5) = 15
//   last_of_nine(1..9) = 9
//   call_twice(c_square, 3) = 81
// =====================================================================================
