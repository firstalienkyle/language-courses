// render_frame.s: asm_draw_floor_ceiling, asm_draw_crosshair and asm_render_frame (A9).
// Everything that writes a pixel of the 3D view is now YOUR assembly. C sees it as (asm.h):
//
//     void asm_draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);
//     void asm_draw_crosshair(uint32_t *buf);
//     void asm_render_frame(uint32_t *buf, const Map *map, const Player *player);
//
// MEASUREMENTS (STEP 8 of the guide: run `make bench` and paste the four numbers here):
//     C -O0  ...... ms/frame     ASM (with C helpers at -O0) ...... ms/frame
//     C -O2  ...... ms/frame     ASM (with C helpers at -O2) ...... ms/frame
//     What they say, in one sentence: ......
//
// Check with  make test-a9  (test_render_frame), then  make run  (Tab: C <-> ASM).

        .include "raycast.inc"
        .text

// =====================================================================================
// TODO(you) 1: _asm_draw_floor_ceiling   (x0 = buf, w1 = ceiling colour, w2 = ground colour)
//   Result: nothing.  Calls asm_shade_color (A4) once per row, so it needs a frame (a9_1).
//
//   How to approach it: copy the formula of YOUR draw_floor_ceiling (render.c, M7) into a
//   comment first. The course plan's version is:
//
//       for (y = 0; y < HEIGHT; y++) {
//           if (y < HALF_HEIGHT) color = shade_color(ceiling, (HALF_HEIGHT - y) * 256 / HALF_HEIGHT);
//           else                 color = shade_color(ground,  (y - HALF_HEIGHT + 1) * 256 / HALF_HEIGHT);
//           fill row y of buf (320 pixels) with color;
//       }
//
//   (so row 0 is the full ceiling colour, row 99 is nearly black, row 199 the full ground colour:
//   the picture fades towards the horizon. If your C differs, YOUR C is the truth.)
//   The fill of one row is A3/A7: dup v0.4s, w0 once, then stp q0, q0 stores 8 pixels at a time
//   (a row is 320 pixels = 40 stores; unrolled four times, 10 rounds).
//   Check: the two "floor/ceiling" lines of test_render_frame. The first wrong pixel's y tells
//   you the row; y 99 and y 100 are the ones people get wrong.
//
//   HINT 1: either two loops (rows 0..99 for the ceiling, rows 100..199 for the ground) or one
//           loop of 200 rows that picks the colour and the formula with csel. Two loops are
//           longer but each one is simple.
//   HINT 2: the factor of the ceiling rows:  mov w9, #HALF_HEIGHT / sub w9, w9, y /
//           lsl w9, w9, #8 (that is * 256) / udiv w9, w9, w10 (w10 = 100). The ground rows start
//           at y - 99 instead of 100 - y: count from 1 up to 100 (the row number within the half).
//   HINT 3: the frame: x29/x30 and x19-x22 (buf pointer, ground colour, row counter, ...), because
//           bl _asm_shade_color destroys x0-x15. Per row: compute factor -> w1, colour -> w0,
//           bl _asm_shade_color, dup v0.4s, w0 (v0 is not preserved by the call: do the dup
//           AFTER it), 40 stores, then  add x19, x19, #ROW_BYTES.
        .global _asm_draw_floor_ceiling
        .p2align 2
_asm_draw_floor_ceiling:
        ret

// =====================================================================================
// TODO(you) 2: _asm_draw_crosshair   (x0 = buf)
//   Result: nothing.  A leaf (calls nothing).
//
//   How to approach it: 9 pixels are inverted: (158..162, 100) and (160, 98..102), the centre
//   (160, 100) only ONCE (inverting twice puts the old colour back!). Inverting a colour:
//   flip the 24 colour bits and clear the top byte:   c = (c ^ 0xFFFFFF) & 0xFFFFFF.
//   Check: "crosshair" lines of test_render_frame (9 pixels, the other 63991 untouched).
//
//   HINT 1: the horizontal arm is 5 pixels in a row, the vertical arm 4 more (without the centre).
//   HINT 2: the address of the centre = buf + (100 * 320 + 160) * 4 bytes. The neighbours are at
//           -8, -4, +4, +8 bytes and -2560, -1280, +1280, +2560 bytes from it: ldr w9, [x10, #-8].
//   HINT 3: a macro keeps the nine copies short and identical:
//               .macro INVERT off
//                   ldr w9, [x10, #\off]
//                   and w9, w9, #0xFFFFFF       // clears the top byte
//                   eor w9, w9, #0xFFFFFF       // flips the 24 colour bits
//                   str w9, [x10, #\off]
//               .endm
//           then  INVERT -8  INVERT -4  INVERT 0  INVERT 4  INVERT 8  INVERT -2560 ... (lesson a4_3).
        .global _asm_draw_crosshair
        .p2align 2
_asm_draw_crosshair:
        ret

// =====================================================================================
// TODO(you) 3: _asm_render_frame   (x0 = buf, x1 = map, x2 = player)
//   Result: nothing.  The biggest function of the course: plan it on paper BEFORE you type
//   (lesson a9_1: register map, frame diagram, local labels).
//
//   The C it must copy, step by step (render_frame of YOUR render.c, M9 (+ M11): where your C
//   differs from this, YOUR C is the truth, the tests compare with it):
//
//       asm_draw_floor_ceiling(buf, COLOR_CEILING, COLOR_GROUND);
//       set = asm_textures;                            // the global of glue_renderer.c, NULL = flat
//       for (x = 0; x < WIDTH; x++) {
//           a   = column_angle(player->angle, x);              // C: s0 = angle, w0 = x  -> s0
//           dir = vec2_from_angle(a);                          // C: s0 = a -> Vec2 in s0, s1
//           if (asm_cast_ray(map, player->pos, dir, &hit)) {   // YOUR A6: x0 map, s0,s1 pos, s2,s3 dir, x1 &hit
//               perp   = hit.distance * cosf(a - player->angle);   // C: cosf in libm
//               h      = wall_line_height(perp);                   // C: s0 -> w0
//               factor = wall_shade(perp, hit.side);               // C: s0 = perp, w0 = side -> w0
//               if (set != NULL) {
//                   tex = textures_find(set, hit.side == SIDE_EW ? "brick" : "stone");  // C: x0 set, x1 name
//                   if (tex == NULL) tex = &set->items[0];         // fallback: the first texture
//                   tex_x = texture_column(&hit, dir, tex->width); // C: x0 &hit, s0,s1 dir, w1 width -> w0
//                   asm_draw_textured_column(buf, x, h, tex, tex_x, factor);
//               } else {
//                   asm_draw_wall_column(buf, x, h, asm_shade_color(COLOR_WALL_3D, factor));
//               }
//               if (asm_depth_buffer != NULL) asm_depth_buffer[x] = perp;      // only with C M11
//           } else if (asm_depth_buffer != NULL) {
//               asm_depth_buffer[x] = 1e30f;                                   // the ray left the map
//           }
//       }
//       asm_draw_crosshair(buf);                                               // last: on top of everything
//
//   (asm_depth_buffer is a pointer the glue gives you: lesson a9_1 does a global like this,
//   `adrp x9, _asm_depth_buffer@PAGE / ldr x9, [x9, _asm_depth_buffer@PAGEOFF]`, and the same for
//   _asm_textures. The strings "brick" and "stone" go in a .cstring section (A1).)
//
//   How to approach it, in four stages (do not type everything at once!):
//     STAGE 1  the register map and the frame diagram as a comment (a9_1). Write the .equ names
//              of the stack offsets (.equ F_HIT, ...) and the total frame size.
//     STAGE 2  the flat path only: floor/ceiling, the column loop with cast_ray and the flat wall,
//              the crosshair. Leave the texture branch and the depth buffer out.
//              make test-a9: every "flat" frame ok. (If one differs, the message names the first
//              wrong pixel: column = index % 320. Then in lldb:  b asm_render_frame, then a
//              condition on your column register: breakpoint modify -c '$x22 == 160' 1  ).
//     STAGE 3  the textured branch (+ the fallback). make test-a9: every "textured" frame,
//              "flat after textured", "stone fallback" ok.
//     STAGE 4  the depth buffer (only if your C course has M11). "depth buffer" lines ok.
//     Then "callee-saved registers kept" tells you if your frame is right.
//
//   HINT 1: one `bl` per line of the pseudo-code above. After a bl, the C helper's result is in
//           s0 (a float) or w0 / x0 (an int / pointer): move it to a safe register at once.
//           Everything you need AFTER a bl lives in a callee-saved register: x19-x28, d8-d15.
//   HINT 2: a register map to start from (change it if you like, but write it down):
//             x19 buf   x20 map   x21 player   x22 column x   x23 textures (or NULL)
//             s8 player angle (loaded ONCE: ldr s8, [x21, #PLAYER_ANGLE])
//             s9 the column's ray angle a      s10, s11 dir.x, dir.y
//           Per column:  fmov s0, s8 / mov w0, w22 / bl _column_angle / fmov s9, s0 /
//           bl _vec2_from_angle (a is already in s0) / fmov s10, s0 / fmov s11, s1.
//           cast_ray wants the position in s0, s1 and the direction in s2, s3: ldp s0, s1,
//           [x21, #PLAYER_POS], fmov s2, s10, fmov s3, s11, mov x0, x20, add x1, sp, #F_HIT.
//           (d8-d12 are callee-saved: your function must save the ones it uses in its prologue.)
//   HINT 3: the frame: x29/x30 (16) + x19-x24 (48) + d8-d12 (40) + a 24-byte RayHit = 128
//           (if your map needs fewer registers, the sum is smaller: round it UP to a multiple
//           of 16). Offsets: stp x29, x30 at 0, x19... at 16.., d8... after them, F_HIT last;
//           every offset in a .equ.
//           perp: first  fsub s0, s9, s8  (a - angle),  bl _cosf  (s0 = the cosine; s8-s11
//           survive the call), then  ldr s1, [sp, #F_HIT + RAYHIT_DISTANCE] / fmul s12, s1, s0
//           (perp, kept in s12: save d12 too, or keep perp in the frame instead). The ORDER of the
//           float operations must be the one of your C, or the last bit differs and so may a
//           pixel. If `make listing SRC=render` shows clang fusing a multiply and an add into one
//           fmadd in YOUR C, use fmadd too.
//           After  bl _wall_line_height  the height is in w0: mov w23, w0 (or the stack) before the
//           next bl. For the textured call the six arguments are x0 buf, w1 x, w2 h, x3 tex,
//           w4 tex_x, w5 factor: set them last.
        .global _asm_render_frame
        .p2align 2
_asm_render_frame:
        ret
