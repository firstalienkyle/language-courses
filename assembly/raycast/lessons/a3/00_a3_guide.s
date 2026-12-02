// =====================================================================================
//  STEP A3: clear AND fill_rect IN ASSEMBLY, INSIDE THE GAME            (comments only)
// =====================================================================================
//
//  BEFORE YOU START: A3-A9 link your assembly into the raycaster of your C COURSE, so they
//  need the C course finished through M10 (lessons/renderer.h there). make check-c tells you.
//  Nothing of the C course is copied or changed: the Makefile compiles it from
//  ../../c/raycast/lessons and adds your .s files.
//
//  WHAT YOU'LL BUILD
//    lessons/clear.s       asm_clear(color): all 64000 pixels = color
//    lessons/fill_rect.s   asm_fill_rect(x, y, w, h, color): a clipped rectangle
//    Both write the C global pixels[] of draw.c. Then you plug them into the game:
//
//        make run          walk around; TAB cycles  C -> C flat -> ASM.
//                          A strip at the bottom is drawn with the active renderer's fill_rect.
//
//    Given to you (lessons/): asm.h (all asm_* prototypes), glue_renderer.c (the "ASM" table:
//    you change one line per step), glue_hud.c (the bottom strip, SHOW=clear).
//
//  IN THIS ORDER
//    1. Lessons:  make a3_1_store_loops   make a3_2_compare_and_clip   (do their warm-ups)
//    2. Copy your starting files:
//           cp lessons/a3/provided/clear.s lessons/
//           cp lessons/a3/provided/fill_rect.s lessons/
//       (make test now includes step A3.)
//    3. STEP 1 ... STEP 6 below. Each TODO has HOW TO APPROACH IT + HINT 1/2/3.
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: make check-c        -> "check-c: C course found (...)"
//          make run            -> your C game with a dark strip at the bottom and the renderer's
//                                 name. TAB to ASM: it looks exactly like C flat (its table still
//                                 points at your C functions). Escape quits.
//          make test-a3        -> mostly FAIL (the stubs do nothing). The empty rects
//                                 (w=0, negative h, ...) pass already: drawing nothing is easy.
//
//  STEP 2: _asm_clear  in lessons/clear.s
//          check: the four "clear" lines of make test-a3
//
//  STEP 3: _asm_fill_rect  in lessons/fill_rect.s
//          check: every asm_fill_rect line. The clipped ones name the first wrong pixel:
//          x 0..9 wrong -> the left side; y 199 -> the bottom; a pixel at the END of a row
//          when the rect sticks out on the left -> you clipped w but kept the negative x.
//
//  STEP 4: in lessons/glue_renderer.c change the two "A3:" lines:
//              .clear     = asm_clear,
//              .fill_rect = asm_fill_rect,
//          check: make test-a3 -> all checks passed (also test_renderer_asm).
//
//  STEP 5: watch it in lldb (you know lldb from A0):
//              lldb .build/tests/test_fill
//              (lldb) b asm_fill_rect
//              (lldb) run
//              (lldb) register read w0 w1 w2 w3 w4      the first rect: 10 20 30 40 0xff0000
//              (lldb) register read x0                  the upper half: 0xdeadbeef (junk!)
//          step with  si  to your first store, then:
//              (lldb) memory read -f x -s 4 -c 4 $x14   (your row pointer's register)
//              (lldb) si
//              (lldb) memory read -f x -s 4 -c 4 $x14   the cell before it changed
//
//  STEP 6: the movement check.
//          make run: walk around, TAB between C flat and ASM. The strip must be identical:
//          the red box cut at the left edge, the blue one at the right edge, the yellow one at
//          the bottom; nothing for the two empty ones. Only the name changes.
//          make run SHOW=clear: a solid dark-blue picture with the strip, under all three
//          renderers; no 3D pixel anywhere (look at the bottom-right corner: that's the last
//          pixel asm_clear writes). Escape quits; echo $? prints 0.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test       -> A0-A3 all ok
//    make run        -> STEP 6 looks right
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why does (320, 0, 5, 5) draw nothing, and which compare makes sure of it?
//    2. What would the screen look like with SHOW=clear if asm_clear stopped 2 pixels early?
//    3. Why must the clipping use b.lt / b.ge, but the clear loop's  cmp x9, x10  uses b.lo?
// =====================================================================================
