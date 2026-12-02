// =====================================================================================
//  STEP A8: SHADING 4 PIXELS AT ONCE WITH NEON                           (comments only)
// =====================================================================================
//
//  BEFORE YOU START: A8 builds on A4 (asm_shade_color: the scalar tail calls it) and on the
//  frames of A1 (a function that calls another saves x29/x30 and what it keeps in x19-x28).
//  So lessons/color.s must pass  make test-a4.
//
//  WHAT YOU'LL BUILD
//    lessons/shade_neon.s     asm_shade_pixels(dst, src, count, factor): shade_color applied
//                             to `count` pixels: 4 per round with NEON vectors, then a scalar
//                             tail of 0-3 pixels. Identical to the C loop for every count.
//    Then the game uses it:
//
//        DIM=160 make run     every frame is darkened by the active renderer's pixel shader
//                             (C for "C" and "C flat", YOUR asm_shade_pixels for "ASM") and
//                             the HUD shows how long it took: "dim 0.123 ms".
//
//    Given to you: the test (tests/a8/test_neon.c) and the HUD code (lessons/glue_hud.c).
//
//  IN THIS ORDER
//    1. Lessons:  make a8_1_vector_registers   make a8_2_widen_and_narrow   (do their warm-ups)
//                 make a8_3_when_simd_helps    (run it now; again after STEP 4, paste your numbers)
//    2. Copy your starting file:
//           cp lessons/a8/provided/shade_neon.s lessons/
//       (make test now includes step A8.)
//    3. STEP 1 ... STEP 7 below. The TODO in shade_neon.s has HOW TO APPROACH IT + HINT 1/2/3.
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: the three lessons, warm-ups included.
//          a8_1: max4 -> "2 9 -3 8", sum_lanes -> 10
//          a8_2: widen_sum8 -> 2040, scale_one_pixel -> 0x404040 and 0x808080
//          a8_3: runs without your code (the NEON line says "not written yet")
//
//  STEP 2: cp lessons/a8/provided/shade_neon.s lessons/
//          make test-a8     -> test_neon: FAIL almost everywhere. Only the count 0 lines pass
//                              (doing nothing is easy). Read one FAIL: it names the pixel and says
//                              "in the vector loop" or "in the tail".
//
//  STEP 3: _asm_shade_pixels, the vector loop only (in lessons/shade_neon.s).
//          Leave the tail for later; start with the frame and the 4-pixel rounds.
//          check: every line whose count is a multiple of 4: "count 4", "count 8", "count 64000",
//          "input top byte, count 4", "in place, count 64000". The other counts still FAIL.
//          The picture to follow is lesson a8_2, section 2, and the C idea is:
//              for each of count / 4 rounds:  dst[0..3] = shade_color(src[0..3], factor)
//
//  STEP 4: the scalar tail (the last count % 4 pixels, one at a time, through asm_shade_color).
//          check: make test-a8 -> every line ok and "all checks passed". Each FAIL says where:
//            "count 3" fails but "count 4" passes   -> the tail
//            "wrote OUTSIDE the N pixels"           -> a store is 4 pixels too long, or the
//                                                      tail runs when count % 4 == 0
//            "no answer after 10 seconds"           -> an endless loop: a counter that starts
//                                                      at 0 (cbz first!) or a bl that destroyed x30
//            "callee-saved ... x19-x28 changed"     -> a register you use but don't restore
//            "input top byte" fails                 -> forgot  bic v0.4s, #0xff, lsl #24
//          Now run a8_3_when_simd_helps again and paste your numbers into its warm-up comment.
//
//  STEP 5: watch it in lldb (you know lldb from A0):
//              lldb .build/tests/test_neon
//              (lldb) b asm_shade_pixels
//              (lldb) run                            the first call: count 0 (it returns at once)
//              (lldb) c   ... until the call with count 4 (register read w2)
//          step with  si  past the first ld1, then:
//              (lldb) register read v0               16 bytes: look at "uint8"-style output
//              (lldb) memory read -f x -s 4 -c 4 '$x1-16'     the same 4 pixels in memory
//          (x1 already moved on by 16 bytes after the post-index ld1.) Step to after the first
//          umull, then
//              (lldb) register read -f "uint32_t[]" v3
//          Write the four values you see in a comment in your .s file and check one of them by
//          hand (channel * factor). Which pixel and which channel are they?
//
//  STEP 6: the game. The HUD code in lessons/glue_hud.c reads DIM:
//              make run                  no DIM: nothing changes
//              DIM=160 make run          the picture is darker; the HUD says "dim 0.xxx ms"
//          Walk around. TAB: under "C" and "C flat" the shading is done by the C loop; under
//          "ASM" by yours. The picture must be EXACTLY as dark under ASM as under C flat (look
//          at the walls and the HUD strip); only the time differs, and it should be several
//          times smaller. DIM=256: nothing changes. DIM=0: black picture (only the HUD text).
//          If ASM is not darkened at all, you are still on the do-nothing stub.
//
//  STEP 7 (bonus, after everything passes): the count of multiplies. Bytes times a factor
//          up to 256 never exceed 65280, so they fit 16 bits. Rewrite the middle of the loop
//          with  mul v1.8h, v1.8h, v7.8h  (2 multiplies) instead of umull/umull2 (4) and
//          a single narrowing step. make test-a8 stays green? How much faster is a8_3 now?
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test       -> A0-A8 all ok
//    DIM=160 make run -> STEP 6 looks right
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why can't asm_draw_wall_column use the same trick to draw 4 rows at once?
//    2. What would go wrong with factor 256 if you had used  dup v7.16b, w3  instead of .8h?
//    3. Why does the tail loop keep dst, src and the pixel count in x19-x22 and not in x9-x12?
// =====================================================================================
