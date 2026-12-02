// callee_check.s: two helpers the tests use to catch calling-convention mistakes.
// (Written for you. You may read it once you've done A2: every instruction in it is from A0-A2.)
//
//   long call_checked(void *fn, long a, long b, long c);
//       Puts known patterns into x19-x28 and d8-d15, remembers sp, calls fn(a, b, c),
//       then checks that fn gave all of them back unchanged. Returns what fn returned.
//       If something changed, it sets the global int callee_check_failed:
//         bit 0 (1) = one of x19-x28 changed     bit 1 (2) = the low half of one of d8-d15 changed
//         bit 2 (4) = sp is not where it was
//
//   void call_dirty(void *fn, unsigned mask, long a, long b, long c, long d, long e, long f);
//       Calls fn(a, b, c, d, e, f), but first, for each bit i set in mask, writes 0xDEADBEEF
//       into the UPPER 32 bits of argument i. An `int` argument only lives in the low 32 bits
//       (w0, w1, ...): Apple's rules say the upper half is undefined, so your function must not
//       look at it. This helper makes the upper half really be garbage.

        .text

        .globl  _call_checked
        .p2align 2
_call_checked:
        stp     x29, x30, [sp, #-160]!
        mov     x29, sp
        stp     x19, x20, [sp, #16]        // our caller's values: we give them back at the end
        stp     x21, x22, [sp, #32]
        stp     x23, x24, [sp, #48]
        stp     x25, x26, [sp, #64]
        stp     x27, x28, [sp, #80]
        stp     d8, d9, [sp, #96]
        stp     d10, d11, [sp, #112]
        stp     d12, d13, [sp, #128]
        stp     d14, d15, [sp, #144]

        mov     x9, x0                     // x9 = fn
        mov     x0, x1                     // fn's arguments: a, b, c
        mov     x1, x2
        mov     x2, x3

        adrp    x10, Lpatterns@PAGE
        add     x10, x10, Lpatterns@PAGEOFF
        ldp     x19, x20, [x10]
        ldp     x21, x22, [x10, #16]
        ldp     x23, x24, [x10, #32]
        ldp     x25, x26, [x10, #48]
        ldp     x27, x28, [x10, #64]
        ldp     d8, d9, [x10, #80]
        ldp     d10, d11, [x10, #96]
        ldp     d12, d13, [x10, #112]
        ldp     d14, d15, [x10, #128]

        blr     x9                         // fn(a, b, c)

        mov     w15, #0                    // w15 = failure bits
        adrp    x10, Lpatterns@PAGE
        add     x10, x10, Lpatterns@PAGEOFF
        mov     x12, #0                    // x12 = OR of (register XOR expected): 0 if all equal
        ldp     x13, x14, [x10]
        eor     x13, x13, x19
        eor     x14, x14, x20
        orr     x12, x12, x13
        orr     x12, x12, x14
        ldp     x13, x14, [x10, #16]
        eor     x13, x13, x21
        eor     x14, x14, x22
        orr     x12, x12, x13
        orr     x12, x12, x14
        ldp     x13, x14, [x10, #32]
        eor     x13, x13, x23
        eor     x14, x14, x24
        orr     x12, x12, x13
        orr     x12, x12, x14
        ldp     x13, x14, [x10, #48]
        eor     x13, x13, x25
        eor     x14, x14, x26
        orr     x12, x12, x13
        orr     x12, x12, x14
        ldp     x13, x14, [x10, #64]
        eor     x13, x13, x27
        eor     x14, x14, x28
        orr     x12, x12, x13
        orr     x12, x12, x14
        cbz     x12, Lx_ok
        orr     w15, w15, #1
Lx_ok:
        mov     x12, #0
        add     x11, x10, #80              // x11 walks the 8 d-patterns
        fmov    x13, d8
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d9
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d10
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d11
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d12
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d13
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d14
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        fmov    x13, d15
        ldr     x14, [x11], #8
        eor     x13, x13, x14
        orr     x12, x12, x13
        cbz     x12, Ld_ok
        orr     w15, w15, #2
Ld_ok:
        mov     x13, sp
        cmp     x13, x29
        b.eq    Lsp_ok
        orr     w15, w15, #4
        mov     sp, x29                    // put sp back so the restores below still work
Lsp_ok:
        cbz     w15, Lrestore
        adrp    x10, _callee_check_failed@PAGE
        ldr     w11, [x10, _callee_check_failed@PAGEOFF]
        orr     w11, w11, w15
        str     w11, [x10, _callee_check_failed@PAGEOFF]
Lrestore:
        ldp     d14, d15, [sp, #144]
        ldp     d12, d13, [sp, #128]
        ldp     d10, d11, [sp, #112]
        ldp     d8, d9, [sp, #96]
        ldp     x27, x28, [sp, #80]
        ldp     x25, x26, [sp, #64]
        ldp     x23, x24, [sp, #48]
        ldp     x21, x22, [sp, #32]
        ldp     x19, x20, [sp, #16]
        ldp     x29, x30, [sp], #160
        ret                                 // x0 is still fn's result

        .globl  _call_dirty
        .p2align 2
_call_dirty:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp
        mov     x9, x0                     // x9  = fn
        mov     w10, w1                    // w10 = mask
        mov     x0, x2                     // a..f move down two registers
        mov     x1, x3
        mov     x2, x4
        mov     x3, x5
        mov     x4, x6
        mov     x5, x7
        movz    x11, #0xBEEF, lsl #32      // x11 = 0xDEADBEEF00000000
        movk    x11, #0xDEAD, lsl #48
        tbz     w10, #0, 1f
        mov     w0, w0                     // writing w0 clears the upper half ...
        orr     x0, x0, x11                // ... then fill it with garbage
1:      tbz     w10, #1, 1f
        mov     w1, w1
        orr     x1, x1, x11
1:      tbz     w10, #2, 1f
        mov     w2, w2
        orr     x2, x2, x11
1:      tbz     w10, #3, 1f
        mov     w3, w3
        orr     x3, x3, x11
1:      tbz     w10, #4, 1f
        mov     w4, w4
        orr     x4, x4, x11
1:      tbz     w10, #5, 1f
        mov     w5, w5
        orr     x5, x5, x11
1:      blr     x9
        ldp     x29, x30, [sp], #16
        ret

        .section __TEXT,__const
        .p2align 3
Lpatterns:
        .quad   0x1919191919191919, 0x2020202020202020, 0x2121212121212121, 0x2222222222222222
        .quad   0x2323232323232323, 0x2424242424242424, 0x2525252525252525, 0x2626262626262626
        .quad   0x2727272727272727, 0x2828282828282828
        .quad   0x0808080808080808, 0x0909090909090909, 0x1010101010101010, 0x1111111111111111
        .quad   0x1212121212121212, 0x1313131313131313, 0x1414141414141414, 0x1515151515151515

        .globl  _callee_check_failed
        .zerofill __DATA,__bss,_callee_check_failed,4,2
