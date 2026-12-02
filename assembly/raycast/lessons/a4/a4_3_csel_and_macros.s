// =====================================================================================
//  LESSON A4.3: choosing without a branch (csel), and .equ / .macro / .include
//  Run it:  make a4_3_csel_and_macros           (driver: lessons/a4/x_a4_3_csel_and_macros.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. csel: "condition ? a : b" in one instruction
//  ---------------------------------------------------------------------------------
//
//      Python               C                        ARM64
//      m = a if a < b       m = a < b ? a : b;       cmp   w0, w1
//          else b                                    csel  w0, w0, w1, lt    // lt ? w0 : w1
//
//  csel reads the flags of the last cmp, like a b.cond, but nothing jumps: the CPU never
//  has to guess which way a branch goes (A5 measures what that's worth).
//  The condition names are the same as for branches (lt, ge, lo, hs, eq, ...: lesson a3_2).
//  wzr / xzr is a register that always reads 0: csel w0, w1, wzr, gt  =  gt ? w1 : 0.
//  cset w0, lt   = (lt ? 1 : 0).
//
//  ---------------------------------------------------------------------------------
//  2. NAMES FOR NUMBERS (.equ) AND FOR INSTRUCTION GROUPS (.macro)
//  ---------------------------------------------------------------------------------
//
//      C                               ARM64 assembler
//      #define LIMIT 100               .equ  LIMIT, 100                  then  mov w9, #LIMIT
//      #define MIN_U(d,a,b) ...        .macro MIN_U dst, a, b
//                                              cmp   \a, \b
//                                              csel  \dst, \a, \b, lo
//                                      .endm
//                                      then  MIN_U w0, w0, w1   pastes those two lines in
//      #include "raycast.h"            .include "raycast.inc"
//
//  Like a C macro, a .macro is pasted text, not a function: no bl, no ret. Inside it, an
//  argument is written with a backslash: \dst. Your game files share their constants and
//  macros through lessons/raycast.inc (you fill it in in A4 STEP 1).
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    csel x0, x1, #0, lt           error: invalid operand for instruction
//                                  -> csel takes registers only: use xzr / wzr for 0.
//    a macro argument missing:  MIN_U w0, w1
//                                  <instantiation>:1:13: error: unknown token in expression
//                                  (the error points INSIDE the pasted macro text)
//    .include "raycst.inc"         error: Could not find include file 'raycst.inc'
//    the same .equ name twice      no message: the second value silently wins.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a4_3_csel_and_macros.c)
// =====================================================================================

        .equ    LIMIT, 100

        .macro  MIN_U dst, a, b         // dst = the smaller of a and b (unsigned)
        cmp     \a, \b
        csel    \dst, \a, \b, lo
        .endm

        .text

// Worked example. uint32_t min3_limit(uint32_t a, uint32_t b, uint32_t c): the smallest of
// a, b, c and LIMIT. No branches.
        .global _min3_limit
        .p2align 2
_min3_limit:
        MIN_U   w0, w0, w1
        MIN_U   w0, w0, w2
        mov     w9, #LIMIT
        MIN_U   w0, w0, w9
        ret

// TODO(you) warm-up 1: int clamp255(int v): 0 if v < 0, 255 if v > 255, else v. Two cmp + csel
//   pairs, no branch (wzr for the 0). The driver prints
//   clamp255(300) = 255   clamp255(-4) = 0   clamp255(77) = 77

// TODO(you) warm-up 2: write a macro  PACK dst, r, g, b  that builds (r << 16) | (g << 8) | b
//   (two orr with shifted operands; dst may be the same register as b, so order matters), then
//   uint32_t pack_twice(uint32_t *out) that stores PACK of (0x10, 0x20, 0x30) into out[0] and
//   PACK of (0x40, 0x50, 0x60) into out[1] (mov the numbers into scratch registers first).
//   The driver prints  0x102030 0x405060

// Stubs so the driver links before you start (replace each with your function):
        .global _clamp255
        .p2align 2
_clamp255:
        mov     w0, #0
        ret
        .global _pack_twice
        .p2align 2
_pack_twice:
        ret
