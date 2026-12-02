// =====================================================================================
//  STEP A4: COLOURS IN ASSEMBLY: rgb, shade_color and friends          (comments only)
// =====================================================================================
//
//  WHAT YOU'LL BUILD
//    lessons/raycast.inc   constants and one macro shared by all your game .s files
//    lessons/color.s       four colour functions, the twins of your C course's:
//        asm_rgb(r, g, b)                 (r << 16) | (g << 8) | b
//        asm_shade_color(color, factor)   each channel * factor >> 8   (factor 0..256)
//        asm_color_byte(color, index)     the byte at memory index 0..3 (0 = blue)
//        asm_add_color_sat(a, b)          per channel a + b, at most 255
//    Every result has its top byte 0. Then in the game, under ASM, the walls are shaded by
//    YOUR asm_shade_color and the strip's colours come from YOUR asm_rgb.
//
//  IN THIS ORDER
//    1. Lessons:  make a4_1_bits   make a4_2_byte_order   make a4_3_csel_and_macros
//    2. Copy your starting files:
//           cp lessons/a4/provided/raycast.inc lessons/
//           cp lessons/a4/provided/color.s lessons/
//       (make test now includes step A4.)
//    3. STEP 1 ... STEP 7 below. Each TODO has HOW TO APPROACH IT + HINT 1/2/3.
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: lessons/raycast.inc: HEIGHT, ROW_BYTES, PIXEL_COUNT and the CHANNEL macro.
//          check: make test-a4 builds (an error in the .inc file shows up as an error in
//          color.s, at the .include line). Optional: use WIDTH / ROW_BYTES / PIXEL_COUNT in
//          your clear.s and fill_rect.s instead of 320 / 1280 (add .include "raycast.inc").
//          make test-a4 -> mostly FAIL; the checks whose answer is 0 pass by luck.
//
//  STEP 2: _asm_rgb                     check: the "rgb" lines + "rgb random"
//  STEP 3: _asm_shade_color             check: the "shade_color" lines + "shade_color random"
//  STEP 4: _asm_color_byte              check: the "color_byte" lines + random
//  STEP 5: _asm_add_color_sat           check: test_color says all checks passed
//
//  STEP 6: in lessons/glue_renderer.c change the two "A4:" lines:
//              .rgb         = asm_rgb,
//              .shade_color = asm_shade_color,
//          check: make test-a4 -> all checks passed (also test_renderer_asm).
//
//  STEP 7: the movement check.
//          make run: walk up to a wall and away (the shade changes with distance); look at a
//          corner (the two faces are shaded differently). TAB between C flat and ASM at the same
//          spot: nothing changes, the strip's boxes keep their colours.
//          Then break asm_shade_color on purpose (delete one lsr), make run again: the walls go
//          wrong under ASM only. Put it back.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test       -> A0-A4 all ok
//    make run        -> STEP 7 looks right
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why is factor 0..256 and not 0..255? What would factor 255 do to a white wall?
//    2. On a big-endian machine, what would color_byte(c, 0) return?
//    3. In add_color_sat, why lo and not lt after the cmp?
// =====================================================================================
