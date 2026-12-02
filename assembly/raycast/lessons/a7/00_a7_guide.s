// =====================================================================================
//  STEP A7: READING WHAT clang WRITES, THEN REWRITING clear AND fill_rect         (comments only)
// =====================================================================================
//
//  BEFORE YOU START: A3-A6 are done and  make test  passes (A7 counts as reached once
//  lessons/cast_ray.s exists). A7 changes no interface: asm_clear and asm_fill_rect keep their
//  names, arguments and tests. You make them FASTER and SHORTER-RUNNING by borrowing one idea
//  from the optimiser, after you have read how the optimiser thinks.
//
//  WHAT YOU'LL DO
//    1. READ clang's assembly for C functions you know (make listing, make disasm, make count).
//    2. REWRITE asm_clear (lessons/clear.s) with wider stores.
//    3. REWRITE the row loop of asm_fill_rect (lessons/fill_rect.s) with pair stores and a tail.
//    4. DEBUG in lldb: watchpoints, flags, the running game.
//    The rule: clang's output is read, never pasted. make check-own (part of make test) fails
//    if a .s of yours contains clang's own markers (call-frame notes, basic-block comments, LBB labels).
//
//    Given to you: tests/a7/test_rewrite.c (the safety net, see below), three lessons.
//
//  IN THIS ORDER
//    1. Lessons:  make a7_1_reading_clang   make a7_2_optimiser_tricks   make a7_3_lldb
//                 (do their warm-ups: the table in a7_2 is the input of STEP 2 and 3)
//    2. STEP 1 ... STEP 8 below.
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: the three lessons, warm-ups included.
//          a7_1: scale_asm ok, len_asm ok, clamp255_asm ok     (and the counts in your comment)
//          a7_2: sums, fills as the driver says; times320_you ok; the comparison table filled
//          a7_3: "guard intact"; flags_nzcv() = 8; the three matched lines of warm-up 3
//
//  STEP 2: the safety net, BEFORE you change anything.
//              cp lessons/clear.s      .build/clear_a3.s
//              cp lessons/fill_rect.s  .build/fill_rect_a3.s       (your A3 versions, kept)
//              make test-a7
//          -> all ok with your A3 code: test_rewrite compares all 64000 pixels, runs a width
//             sweep (w = 1..17 at four start columns, and at the right edge), and checks that
//             x19-x28, d8-d15 and sp come back unchanged. Read its lines once: this is what
//             every rewrite must still pass. (Fix any FAIL first: it is an A3 bug the old
//             test did not catch.)
//          make count FN=asm_clear  and  make count FN=asm_fill_rect: write both numbers down.
//
//  STEP 3: rewrite _asm_clear in lessons/clear.s: 8 pixels per round.
//          check: make test-a7 -> every "clear" line ok, "asm_clear: x19-x28, d8-d15 preserved" ok.
//          Also compare numbers. The STATIC count (make count) may even grow by one or two
//          lines. What shrinks is the number of instructions that RUN: 32000 rounds of 3
//          instructions before, 8000 rounds after. Write that down.
//
//  STEP 4: rewrite the row loop of _asm_fill_rect: 2 pixels per round (stp w4, w4) and one
//          single-pixel store when the width is odd.
//          check: all "width sweep" lines, "asm_fill_rect ... preserved", and every A3 case.
//          A FAIL line of the sweep names the width and the first wrong pixel:
//            pixel one past the rect's right end   -> the odd pixel was written twice, or the
//                                                      pair loop ran one round too many
//            the rect's last pixel still 0x5A5A5A  -> no tail for odd widths
//            only width 1 fails                    -> you entered the pair loop with 0 pairs
//
//  STEP 5: the review table. Fill in "yours (new) / -O0 / -O2" for clear and fill_rect again
//          (make count FN=...). Under it, two sentences: what did you copy from -O2, and what did
//          you leave out on purpose (clang's -O2 clear also unrolls a second time and has
//          two tails; why does yours not need to)? Claude reads this at the review.
//
//  STEP 6: lldb on the real game (STEP 6 of A3 showed you the picture; now the machine):
//              cd ../../c/raycast
//              lldb ~/Desktop/code/assembly/raycast/.build/raycast
//              (lldb) breakpoint set -n asm_draw_wall_column
//              (lldb) run
//          the window opens: press Tab until the name says ASM. The breakpoint hits.
//              (lldb) register read w1 w2 w3            x, line height, colour of the first column
//              (lldb) disassemble --pc
//              (lldb) memory read -f x -s 4 -c 4 $x0     the first 4 pixels of the buffer
//              (lldb) breakpoint delete 1
//              (lldb) continue
//          Write one line: what was x (w1) on the first hit, and why is that the first column?
//          (The game runs from the C folder because it opens its level and texture files by
//          relative path; the program itself is in this project's .build.)
//
//  STEP 7: the movement check.
//          make run: Tab between C flat and ASM: the HUD strip identical (it is drawn with
//          your fill_rect). make run SHOW=clear: the solid dark-blue picture under all three
//          renderers, with the strip, and no stray pixel in the bottom-right corner (your
//          clear's last round!). Escape quits.
//
//  STEP 8: prove check-own works. Make a scratch file and see it fail, then remove it:
// quoted:     echo '\t.cfi_startproc' > lessons/zz_scratch.s
// quoted:     make check-own        -> FAIL ... lessons/zz_scratch.s:1:	.cfi_startproc
//              rm lessons/zz_scratch.s
//              make check-own        -> ok    check-own
//
// =====================================================================================
//  HOW TO APPROACH THE REWRITES (nothing here is a full solution)
// =====================================================================================
//
//  asm_clear.
//    The A3 loop stores 2 pixels (8 bytes) per round: 32000 rounds. The idea of a7_2, section E:
//    a q register holds 4 pixels, and  stp q0, q0  stores two of them = 32 bytes = 8 pixels.
//    256000 bytes / 32 = 8000 rounds EXACTLY, so there is no tail. Keep your A3 shape:
//    start pointer, end pointer, loop,  cmp / b.lo. Three things change: the colour has to be
//    copied into all four slots of a vector register, the store, and the step.
//    HINT 1: lesson a7_2, worked example 3 (fill32) is this loop with a tail. Read it, then
//            decide what you can delete.
//    HINT 2: dup v0.4s, w0   copies the colour (w0) into v0. Then   stp q0, q0, [x9], #32 .
//            The pointer must move by as much as the store wrote: look at a7_2 mistakes, #16.
//    HINT 3: x9 = &pixels[0], x10 = x9 + 256000 (your A3 code has this); dup first; then
//            Lloop: stp q0, q0, [x9], #32 / cmp x9, x10 / b.lo Lloop / ret.
//            Only v0 is used: v0-v7 are free, no need to save anything.
//
//  asm_fill_rect.
//    Clipping and the row pointer stay as they are. Only the inner loop changes:
//        count = x1 - x0 (pixels per row, > 0 here)
//        pairs = count >> 1;       odd = count & 1
//        per row:  p = row start
//                  repeat `pairs` times:  stp w4, w4, [p], #8        (2 pixels, p += 8 bytes)
//                  if odd:                str w4, [p]               (the last pixel)
//                  row start += 1280 bytes
//    Think of the cases first: count = 1 (0 pairs: the pair loop must NOT run at all), 2, 3, 17.
//    HINT 1: lesson a7_2, worked examples 2 and 3: the tail pattern  "and ... / cbz ..."  and
//            "rounds = n >> k".
//    HINT 2: pairs = count >> 1 is  lsr w, w, #1 .  Test the lowest bit with  tbz w_count, #0,
//            Lno_tail  ("test bit and branch if zero": branch past the tail when the count is even).
//            Do both BEFORE the row loop, in registers that survive it (count is the same on
//            every row), or recompute them per row if you are short of registers.
//    HINT 3: per row, three parts: (a) copy the row pointer and the pair count into scratch
//            registers, and skip part (b) when the pair count is 0 (cbz); (b) the pair loop,
//            counted down with subs / b.ne; (c) the tbz around ONE str of the last pixel.
//            Then move the row start down by 1280 bytes, as in A3.
//    Extra, only if you finish early: use the vector store here too (8 pixels per round with a
//    tail of 0-7). It is the same idea as asm_clear plus the tail of a7_2. The sweep has widths up
//    to 17 for exactly this reason.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test       -> A0-A7 all ok, "ok    check-own"
//    make run        -> STEP 7 looks right
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why does clang -O0 store every argument to the stack first, and why would that be a
//       gift at a breakpoint and a waste in a game?
//    2. Name one thing clang -O2 did in clear or fill_rect that you chose NOT to copy, and why.
//    3. 256000 = 8000 * 32. What would you have to add if the picture were 321 pixels wide
//       (so that the buffer is NOT a multiple of 32 bytes)? Which test line would fail first?
//    4. Why may asm_clear use v0 without saving it, but not v8? (Think of A2's two lists.)
//    5. In the watchpoint transcript of a7_3, why does the arrow point one line AFTER the
//       faulty store?
// =====================================================================================
