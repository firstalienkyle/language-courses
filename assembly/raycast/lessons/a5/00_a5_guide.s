// =====================================================================================
//  STEP A5: ONE WALL SLICE IN ASSEMBLY: draw_wall_column          (comments only)
// =====================================================================================
//
//  WHAT YOU'LL BUILD
//    lessons/wall_column.s   asm_draw_wall_column(buf, x, line_height, color):
//                            one vertical strip of a wall, centred on the screen, cut off at
//                            the top and bottom of the picture
//
//  The game calls it 320 times per frame (once per screen column, A3's "C flat" path), so
//  from now on every wall you see in the ASM renderer is drawn by YOUR code.
//
//  IN THIS ORDER
//    1. Lessons:  make a5_1_strides   make a5_2_branch_free   (do their warm-ups)
//    2. Copy your starting file:
//           cp lessons/a5/provided/wall_column.s lessons/
//       (make test now includes step A5. raycast.inc comes from A4: it must be in lessons/.)
//    3. STEP 1 ... STEP 6 below. The TODO in wall_column.s has HOW TO APPROACH IT + HINT 1/2/3.
//
// =====================================================================================
//  THE FUNCTION
// =====================================================================================
//
//      void asm_draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);
//
//      x0 = buf          the picture to draw into: 320 x 200 pixels, row after row
//                        (NOT the global pixels: the tests bring their own buffers)
//      w1 = x            the screen column, 0 ... 319
//      w2 = line_height  how tall the wall slice is, in pixels (can be 0, negative or huge)
//      w3 = color        0x00RRGGBB
//
//  What it does (the same as the C version in your C course):
//
//      if x is not 0..319, or line_height <= 0:   draw nothing
//      top    = (200 - line_height) / 2           the slice is centred; C division
//      bottom = top + line_height - 1
//      top    = max(top, 0);  bottom = min(bottom, 199)          clamp to the picture
//      for y = top ... bottom:   buf[y * 320 + x] = color
//
//  Two examples by hand (do these on paper first):
//      line_height 100:  top = 50,  bottom = 149    -> 100 rows
//      line_height 101:  top = 49,  bottom = 149    -> 101 rows (99 / 2 = 49, rounded down)
//      line_height 1:    top = 99,  bottom = 99     -> one pixel in row 99
//      line_height 400:  top = -100, bottom = 299   -> clamped to 0 and 199: the whole column
//
//  New in A5, each with its own lesson:
//      a5_1  walking DOWN a column (a step of 1280 bytes), signed "/ 2", and ONE compare that
//            rejects x < 0 and x >= 320
//      a5_2  clamping with csel (no branch), and why a branch that guesses wrong is slow
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: make test-a5      -> the "nothing" cases pass already (drawing nothing is easy);
//                               everything else FAILs: the stub does nothing.
//
//  STEP 2: in wall_column.s write the REJECT test and top / bottom with the clamps.
//          Not stores yet. Check in lldb that the numbers are right:
//              lldb .build/tests/test_column
//              (lldb) breakpoint set -n asm_draw_wall_column -c '$w2 == 101'
//              (lldb) run
//              (lldb) register read w1 w2 w3      x = 0, line_height = 101, color = 0xc0ffee
//          (the condition makes lldb stop only at the calls with line_height 101). Step with
//          si until your clamps are done, then read the registers you chose for top and
//          bottom: for line_height 101 they must hold 49 and 149.
//
//  STEP 3: the column walk: the address of the first pixel, the count, the store loop.
//          check: make test-a5: every x=... h=... line says ok. A FAIL names the first wrong
//          index: it is (y + 1) * 320 + x, the +1 is the guard row above the picture.
//             first wrong pixel at y = 1 for h=200?   your top is off by one
//             a wrong pixel in the NEXT column         the stride is 1280 BYTES (not 320)
//             a wrong pixel in row 0 of the guard      you stored before the first row
//
//  STEP 4: in lessons/glue_renderer.c change the line marked "A5:":
//              .draw_wall_column = asm_draw_wall_column,
//          check: make test-a5 -> all checks passed (also test_renderer_asm).
//
//  STEP 5: the movement check.
//          make run, TAB to "C flat" and to "ASM" while you walk: the walls must be identical
//          far away (short slices), close up (walk into a wall: slices taller than the
//          screen) and at the left and right edges while you turn.
//          Then write one sentence at the top of wall_column.s: why does the inner loop have
//          no branch except the loop's own?  (320 calls x about 100 rows = 32000 stores a
//          frame: every instruction inside the loop counts 32000 times.)
//
//  STEP 6: review with Claude. Check yourself first:
//    1. Why does ONE unsigned compare reject both x = -1 and x = 320?
//    2. Which test would fail if you stored at  buf + top * 320 + x  without the  * 4 ?
//    3. top = (200 - h) / 2 for h = 401: which number do sdiv and asr give? Does the picture
//       change? (Think about what you clamp afterwards. In A9, textured columns need the
//       C answer, so use sdiv now.)
//
// =====================================================================================
//  DONE?
// =====================================================================================
//    make test       -> A0-A5 all ok
//    make run        -> STEP 5 looks right
// =====================================================================================
