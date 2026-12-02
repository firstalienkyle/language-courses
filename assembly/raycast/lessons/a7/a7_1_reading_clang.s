// =====================================================================================
//  LESSON A7.1: reading what clang writes (a listing, -O0 against -O2)
//  Run it:  make a7_1_reading_clang       (driver: lessons/a7/x_a7_1_reading_clang.c)
//  Look at: make listing SRC=lessons/a7/a7_1_tiny.c
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE IDEA: clang can show you its work
//  ---------------------------------------------------------------------------------
//
//  Until now YOU wrote assembly and C compiled the rest. Every C file you ever built became
//  assembly first: clang just threw it away. You can keep it:
//
//      Python                          C / clang
//      import dis                      make listing SRC=lessons/a7/a7_1_tiny.c
//      dis.dis(clamp255)               -> .build/listing/a7_1_tiny.O0.s   (no optimising)
//                                      -> .build/listing/a7_1_tiny.O2.s   (optimising: -O2)
//
//  Python's dis shows the bytecode of a function. A listing shows the real instructions the
//  CPU will run. Open both files in your editor, next to this one.
//
//  You can also look at a program that is ALREADY built (no source needed):
//
//      otool -tv .build/a7_1_reading_clang                 the machine code of a program
//      objdump -d --no-show-raw-insn --disassemble-symbols=_clamp255_asm .build/a7_1_reading_clang
//      make disasm FN=asm_clear      the same, for one function of the game
//      make count  FN=asm_clear      "asm_clear: N instructions"
//
//  Why read it? Because clang is a very good assembly writer. Reading its answer to the
//  problem you just solved shows you tricks you did not know. The rule of this step: you
//  READ it, you never paste it. (make check-own fails if a .s of yours looks pasted.)
//
//  ---------------------------------------------------------------------------------
//  2. ONE WORKED EXAMPLE: clamp255_c at -O0, line by line
//  ---------------------------------------------------------------------------------
//
//  The C (a7_1_tiny.c):  if (v < 0) return 0;  if (v > 255) return 255;  return v;
//  Here is what  clang -O0  wrote for it, with the boring lines taken out (your file has them):
//
//  _clamp255_c:                            ; @clamp255_c
//          sub     sp, sp, #16             make room on the stack: 16 bytes
//          str     w0, [sp, #8]            the argument v is saved to the stack ...
//          ldr     w8, [sp, #8]            ... and loaded again at once!
//          tbz     w8, #31, LBB0_2         bit 31 = the sign bit. 0 -> v >= 0, jump on
//          b       LBB0_1
//  LBB0_1:  str wzr, [sp, #12]  /  b LBB0_5        v < 0:     result slot = 0
//  LBB0_2:  ldr w8, [sp, #8]; subs w8, w8, #255; b.le LBB0_4; b LBB0_3     v > 255 ?
//  LBB0_3:  mov w8, #255 ; str w8, [sp, #12] ; b LBB0_5                    result slot = 255
//  LBB0_4:  ldr w8, [sp, #8]; str w8, [sp, #12]; b LBB0_5                  result slot = v
//  LBB0_5:  ldr w0, [sp, #12]              the result is loaded from its slot into w0
//          add     sp, sp, #16             give the stack back
//          ret                             20 instructions in all
//
//  The point: at -O0 EVERY C variable lives on the stack, and every use loads it again.
//  clang does not try to be fast: it translates each C line on its own, so a debugger can
//  stop at any line and find every variable in memory. That is what -O0 is for.
//  Reading -O0 code as "what the CPU must do" is wrong: it is what clang does WITHOUT thinking.
//
//  Now -O2, the same function:
//
//  _clamp255_c:
//          bic     w8, w0, w0, asr #31     v with all bits cleared where v's sign bit is 1:
//                                          v if v >= 0, else 0   (the "v < 0" test is gone)
//          mov     w9, #255
//          cmp     w8, #255
//          csel    w0, w8, w9, lt          the smaller of the two: csel from A4
//          ret                             5 instructions, no stack, no branch
//
//  (bic and asr are new: bic = "bit clear" = a AND NOT b; asr = shift right keeping the sign.
//   You do not need to learn them. Warm-up 2 asks for the SHAPE, cmp + csel, and you may do
//   it with plain compares.)
//
//  ---------------------------------------------------------------------------------
//  3. READING THE LINES AROUND THE CODE
//  ---------------------------------------------------------------------------------
//
//  A listing has more lines than instructions. What they are (and what to ignore):
//
//  // quoted:     .section __TEXT,__text,regular,pure_instructions    "this is code" (your .text)
//  // quoted:     .globl _clamp255_c        ; -- Begin function ...   the same .global you write
//  // quoted:     .p2align 2                                          same as yours (4-byte aligned)
//  // quoted:     _clamp255_c:   ; @clamp255_c                        the label; ";" starts a comment
//  // quoted:     .cfi_startproc  /  .cfi_def_cfa_offset 16           "call frame information":
//          notes for debuggers and crash reports about where the stack is. IGNORE them.
//  // quoted:     ; %bb.0:                                            "basic block 0": a run of
//          instructions with no jump inside. Clang's own name for it; ignore it.
//  // quoted:     LBB0_2:                                             a label made by clang:
//          L = local (not in nm, like your own Lloop), B = block, 0 = function number, 2 = block.
//  // quoted:     mov  w8, #255      ; =0xff                          the same number in hex
//  // quoted:     .subsections_via_symbols  /  .build_version ...     file footers and headers.
//
//  ";" is clang's comment character on this machine. Your files may use ";" or "//".
//  What clang calls LBB0_2 you call Lfp_done: only the name differs.
//
//  ---------------------------------------------------------------------------------
//  4. WORKED EXAMPLES: two twins, written by hand in the -O2 shape
//  ---------------------------------------------------------------------------------
//
//  scale_c is  v * 5 + 1.  At -O2 clang wrote two instructions: v * 5 = v + v * 4
//  (one add with a shifted register), then + 1. No mul. (-O0 used mul and 8 instructions.)
//
//  len_c counts characters until the NUL. At -O2 clang did something unexpected:
//
//  // quoted:     _len_c:  b  _strlen
//
//  ONE instruction: it noticed the loop IS strlen and jumped to the library's. The -O2 code
//  is not always "your code, faster": sometimes it is somebody else's code. (Not every
//  function stays either: a small function called from the same file can vanish into its
//  callers, "inlined". Then nm no longer shows its name. Lesson a7_2.)
//  Below is len written by hand: a loop with one load and one test.

        .text

// int scale_asm(int v) = v * 5 + 1
        .global _scale_asm
        .p2align 2
_scale_asm:
        add     w0, w0, w0, lsl #2      // v + v * 4 = v * 5
        add     w0, w0, #1
        ret

// long len_asm(const char *s) = strlen(s)
        .global _len_asm
        .p2align 2
_len_asm:
        mov     x1, x0                  // x1 walks the string
Llen_loop:
        ldrb    w2, [x1], #1            // c = *x1++   (x1 ends ONE PAST the NUL)
        cbnz    w2, Llen_loop
        sub     x0, x1, x0              // bytes walked, NUL included ...
        sub     x0, x0, #1              // ... minus the NUL
        ret

//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    pasting a listing into your .s (the call-frame lines, the basic-block comments, LBB labels)
//        make check-own then says (this is real output):
//          FAIL  check-own: these lines look pasted from clang's output:
// quoted:   lessons/clear.s:7:	.cfi_startproc
// quoted:   lessons/clear.s:8:; %bb.0:
//        -> it names the file and the line. Retype the idea in your own words and labels.
//           (Pasted code would still build: the check is about learning, not about errors.)
//    expecting -O2 to keep "your" function
//        make listing SRC=lessons/a7/a7_1_tiny.c, then  nm .build/...  shows len_c is just a jump.
//        And in a real program, a small helper may have no code of its own at all.
//    counting lines instead of instructions
//        a listing line is not an instruction. Use  make count  or
//        objdump -d --no-show-raw-insn --disassemble-symbols=_f file.o | grep -cE '^ +[0-9a-f]+:'
//
//  ---------------------------------------------------------------------------------
//  6. WARM-UPS
//  ---------------------------------------------------------------------------------
//
// TODO(you) warm-up 1: count the instructions of clamp255_c at -O0 and at -O2, from the OBJECT
//   files, with objdump (not by eye):
//       clang -O0 -c lessons/a7/a7_1_tiny.c -o .build/tiny0.o
//       clang -O2 -c lessons/a7/a7_1_tiny.c -o .build/tiny2.o
//       objdump -d --no-show-raw-insn --disassemble-symbols=_clamp255_c .build/tiny0.o | grep -cE '^ +[0-9a-f]+:'
//   Write your two numbers here:   -O0: ____    -O2: ____      (the driver does not check this)
//
// TODO(you) warm-up 2: int clamp255_asm(int v): v clamped to 0..255, in the -O2 SHAPE:
//   no stack, no branch, no frame: compare with 0 and with 255 and pick with csel (A4).
//   The driver tests it for 1000 inputs against clamp255_c and prints "clamp255_asm ok".
//   Reminder: v is a signed int: use  lt / gt  conditions, not lo / hi.
//
// TODO(you) warm-up 3: in your own words, one sentence each (a comment is enough):
//   a) what is the "cfi" line right under a function's label for, and why can you ignore it?
//   b) what is the "bb.0" comment (the first line after it)?
//   c) what is  LBB0_2:  and how is it like your Lloop?
//
// Stub so the driver links (replace its body):
        .global _clamp255_asm
        .p2align 2
_clamp255_asm:
        ret
