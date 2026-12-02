// =====================================================================================
//  M7 GUIDE: WALLS THAT LOOK SOLID
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    - walls get darker with distance, and north/south faces are darker than east/west
//      ones, so corners and depth become readable
//    - ceiling and floor fade towards the horizon
//    - a small crosshair in the middle that is always visible (it inverts what's behind it)
//    - walking diagonally into a wall SLIDES along it instead of stopping dead, and you
//      never get closer than PLAYER_RADIUS (0.2 tiles) to a wall
//    - a short red flash when you bump into something
//
//  IN THIS ORDER
//    1. Lessons:  make m7_1_bits   make m7_2_wraparound   make m7_3_unions
//    2. STEP 1 ... STEP 9 below.
//    3. make test after each step; make run at the end.
//
// =====================================================================================
//  PART 1: THE IDEAS
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. DARKER = every channel times a factor
//  ---------------------------------------------------------------------------------
//
//  A factor from 0 (black) to 256 (unchanged): each of red, green, blue becomes
//  channel * factor / 256. Dividing by 256 is the same as >> 8, and cheaper.
//
//      0xFF8040 at factor 128:   FF*128>>8 = 7F    80*128>>8 = 40    40*128>>8 = 20
//                                -> 0x7F4020 (half as bright)
//
//  The wall's factor comes from its distance: 256 / distance, kept between SHADE_MIN (32,
//  so far walls never vanish completely) and 256. N/S faces get 3/4 of that.
//
//  ---------------------------------------------------------------------------------
//  B. SLIDING: one axis at a time
//  ---------------------------------------------------------------------------------
//
//  M3's rule: "if the new point is in a wall, don't move at all". Walking diagonally into a
//  wall you stick to it. The new rule splits the move into an x part and a y part, and
//  checks each on its own:
//
//          #########            moving up-right (dx > 0, dy < 0) against a north wall:
//          .........  ^ /         - x: is (x + dx + radius, y) free? yes -> move x
//          ....o.....  /          - y: is (x, y + dy - radius) free? no  -> keep y
//                                 result: you slide to the right along the wall
//
//  The probe looks PLAYER_RADIUS further in the direction of travel, so you stop 0.2
//  before the wall: the distance to a wall is then never near 0 (M6's 1600-pixel walls).
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the interface, and stubs
//  ---------------------------------------------------------------------------------
//
//    NEW color.h (guard COLOR_H; includes <stdint.h>), exactly:
//        uint8_t  color_r(uint32_t c);                 // bits 16..23
//        uint8_t  color_g(uint32_t c);                 // bits 8..15
//        uint8_t  color_b(uint32_t c);                 // bits 0..7
//        uint32_t shade_color(uint32_t color, uint32_t factor);  // factor 0..256
//        uint32_t invert_color(uint32_t color);        // each channel 255 - c
//        uint32_t add_color_sat(uint32_t a, uint32_t b);  // per channel, at most 255
//        typedef union { uint32_t value; uint8_t bytes[4]; } ColorBytes;
//        uint8_t  color_byte(uint32_t color, int index);  // byte number index in memory
//
//    render.h: ADD #include "ray.h" (for Side), and:
//        #define SHADE_MIN 32
//        uint32_t wall_shade(float distance, Side side);
//        void draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);
//        void draw_crosshair(uint32_t *buf);
//        void tint_screen(uint32_t *buf, uint32_t add);
//
//    player.h: ADD  #define PLAYER_RADIUS 0.2f
//
//    NEW color.c with stubs; stubs in render.c.
//
//    Check: make test -> "You're at M7". tests/m6/test_render_frame.c says "retired" (its
//    flat colours are about to change; tests/m7/test_shading.c takes over). Most M7 checks
//    FAIL; the earlier ones still pass. make run: plays as in M6.
//
//  ---------------------------------------------------------------------------------
//  STEP 2: color_r, color_g, color_b
//  ---------------------------------------------------------------------------------
//
//    How to approach it: draw the 32 bits (lesson m7_1 section 1). Which shift brings red
//    down to bits 0..7? Then a mask removes everything above.
//
//    HINT 1: lesson m7_1 warm-up 1.
//    HINT 2: return (uint8_t)((c >> SHIFT) & 0xFF);
//    HINT 3: the shifts are 16, 8 and 0.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: shade_color and invert_color
//  ---------------------------------------------------------------------------------
//
//    shade_color: Part 1 A. The result's top byte is 0. Factor 256 must give back exactly
//    the colour; 255 on white gives 0xFEFEFE.
//    invert_color: 255 - c for every channel; top byte 0.
//
//    How to approach it:
//      1. On paper: 0xFF * 128 >> 8 = ? and 0xFF * 256 >> 8 = ?
//      2. shade: unpack, scale each, repack. Do the multiplying in uint32_t: 255 * 256 does
//         not fit in a uint8_t (lesson m7_2).
//      3. invert: "255 - c" flips all 8 bits of c. Which operator flips bits where a mask
//         has a 1?
//
//    Check: the shade_color and invert_color checks of test_color.c.
//
//    HINT 1: shade: uint32_t r = color_r(color) * factor >> 8;  (the same for g, b)
//    HINT 2: return (r << 16) | (g << 8) | b;
//    HINT 3: invert: color ^ 0xFFFFFF, then & 0xFFFFFF to clear the top byte.
//
//  ---------------------------------------------------------------------------------
//  STEP 4: add_color_sat and color_byte
//  ---------------------------------------------------------------------------------
//
//    add_color_sat: red + red, green + green, blue + blue, each at most 255.
//    color_byte: the byte at memory position index (0..3), using ColorBytes.
//
//    Check: make test -> test_color.c: all checks passed.
//
//    HINT 1: lesson m7_2 saturating_add_u8; lesson m7_3 show_bytes.
//    HINT 2: int r = color_r(a) + color_r(b);  if (r > 255) r = 255;
//    HINT 3: ColorBytes cb;  cb.value = color;  return cb.bytes[index];
//
//  ---------------------------------------------------------------------------------
//  STEP 5: wall_shade, draw_floor_ceiling, draw_crosshair, tint_screen (render.c)
//  ---------------------------------------------------------------------------------
//
//    wall_shade(distance, side): (int)(256 / distance), clamped to SHADE_MIN ... 256, then
//      times 3/4 (integer: f * 3 / 4) if side is SIDE_NS.
//    draw_floor_ceiling(buf, ceiling, ground): one colour per row:
//      row y < HEIGHT/2:   shade_color(ceiling, (HEIGHT/2 - y) * 256 / (HEIGHT/2))
//      row y >= HEIGHT/2:  shade_color(ground, (y - HEIGHT/2 + 1) * 256 / (HEIGHT/2))
//      Work out the factor once per row, then fill the row with a pointer.
//    draw_crosshair(buf): invert the 9 pixels (158..162, 100) and (160, 98..102). The centre
//      belongs to both arms, but must be inverted ONCE (twice = back to normal).
//    tint_screen(buf, add): every pixel = add_color_sat(pixel, add).
//
//    How to approach it: check draw_floor_ceiling's formulas on paper at y = 0, 99, 100, 199
//    before writing them (the test expects factors 256, 2, 2, 256).
//
//    Check: the wall_shade, draw_floor_ceiling, draw_crosshair and tint_screen parts of
//    test_shading.c.
//
//    HINT 1: crosshair: the horizontal arm in one loop, the vertical arm in another loop that
//            skips y == 100.
//    HINT 2: uint32_t *row = buf + y * WIDTH;  for (uint32_t *p = row; p < row + WIDTH; p++) ...
//    HINT 3: wall_shade: int f = (int)(256.0f / distance);  then two ifs for the clamp.
//
//  ---------------------------------------------------------------------------------
//  STEP 6: render_frame uses them
//  ---------------------------------------------------------------------------------
//
//    Replace the two flat fills with draw_floor_ceiling(buf, COLOR_CEILING, COLOR_GROUND);
//    draw each wall slice in shade_color(COLOR_WALL_3D, wall_shade(perp, hit.side)); call
//    draw_crosshair(buf) at the very end.
//
//    Check: make test -> test_shading.c: all checks passed.
//
//  ---------------------------------------------------------------------------------
//  STEP 7: sliding in player_update (player.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do (same signature as M5): Part 1 B. Work out dx and dy as before. Then:
//      if dx is not 0: probe x = new x + PLAYER_RADIUS (or - if dx < 0), at the OLD y.
//                      free -> move x; wall -> keep x, remember "bumped".
//      if dy is not 0: the same for y, at the (possibly new) x.
//      return whether either axis bumped.
//
//    Check: make test -> test_sliding.c: all checks passed, and the M5 player checks still
//    pass.
//
//    HINT 1: two separate one-axis moves, one after the other.
//    HINT 2: float probe_x = nx + (dx > 0 ? PLAYER_RADIUS : -PLAYER_RADIUS);
//    HINT 3: if (!map_is_wall(map, probe_x, player->pos.y)) { player->pos.x = nx; }
//            else { bumped = true; }
//
//  ---------------------------------------------------------------------------------
//  STEP 8: main.c: the bump flash, and one line about bytes
//  ---------------------------------------------------------------------------------
//
//    - float flash = 0; before the loop. When player_update returns true, flash = 0.15f;
//      otherwise flash -= dt. After drawing (either view), if flash > 0:
//      tint_screen(pixels, rgb(60, 0, 0)).
//    - once at start-up:
//      printf("byte 0 of 0x00112233 is 0x%02X: this Mac is little-endian\n",
//             color_byte(0x00112233, 0));
//
//  ---------------------------------------------------------------------------------
//  STEP 9: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make run:
//      - near walls bright, far walls dark; at a corner the two faces differ
//      - ceiling and floor fade to black at the horizon
//      - the crosshair is visible on walls, floor and ceiling
//      - walk diagonally into a wall: you slide along it; a short red flash
//      - walk straight at a wall: you stop a little before it, the wall fills the screen,
//        and no sanitizer message appears
//      - the terminal printed "byte 0 of 0x00112233 is 0x33 ..."
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test           -> all checks passed (M1, M5, M6, M7; one M6 program retired)
//    make check-modules  -> modules ok
//    make run            -> the movement check of Step 9
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why must shade_color multiply in uint32_t and not in uint8_t?
//    2. Why does the crosshair centre need special care, but a red tint doesn't?
//    3. On a big-endian machine, what would color_byte(0x00112233, 0) return?
// =====================================================================================
