// =====================================================================================
//  STEP A9 (THE CAPSTONE): THE WHOLE FRAME IN ASSEMBLY, AND HOW FAST IS IT?   (comments only)
// =====================================================================================
//
//  BEFORE YOU START: A9 uses everything. Your files from A3-A8 must pass  make test  (A9 calls
//  asm_shade_color from A4, asm_draw_wall_column from A5, asm_cast_ray from A6, and writes rows the
//  way A3/A7 taught). It also needs the C course through M9 (textures); M11 (sprites, depth_buffer)
//  is optional.
//
//  WHAT YOU'LL BUILD
//    lessons/render_frame.s       asm_draw_floor_ceiling(buf, ceiling, ground)
//                                 asm_draw_crosshair(buf)
//                                 asm_render_frame(buf, map, player): the whole 3D view
//    lessons/textured_column.s    asm_draw_textured_column(buf, x, line_height, tex, tex_x, factor)
//    lessons/raycast.inc          six more offsets: Texture and TextureSet
//
//  After this step every pixel of the 3D view is written by YOUR assembly. Only pure-maths
//  helpers stay in C and are called with bl: column_angle, vec2_from_angle, cosf, wall_line_height,
//  wall_shade, texture_column, textures_find. No C function that writes pixels is called.
//
//        make run          TAB between  C  and  ASM : the same picture. Then make bench.
//
//  Given to you: tests/a9/ (test_layout9, test_textured, test_render_frame, bench_render),
//  and in lessons/glue_renderer.c the two pointers you read:
//      asm_textures       the TextureSet the game loaded, or NULL (flat walls)
//      asm_depth_buffer   &depth_buffer if your C course has M11 (sprites), else NULL
//
//  IN THIS ORDER
//    1. Lessons:  make a9_1_big_functions   make a9_2_measuring      (do their warm-ups)
//    2. Copy your starting files:
//           cp lessons/a9/provided/render_frame.s lessons/
//           cp lessons/a9/provided/textured_column.s lessons/
//           cat lessons/a9/provided/raycast_a9.inc >> lessons/raycast.inc
//       (the last line ADDS the six offsets and the 3D colours to your raycast.inc.
//       make test now includes step A9.)
//    3. STEP 1 ... STEP 9 below. Each TODO has HOW TO APPROACH IT + HINT 1/2/3.
//
// =====================================================================================
//  THE INTERFACES (the registers on entry; the result is in the same list)
// =====================================================================================
//
//    C                                                      registers
//    void asm_draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);
//                                                           x0 buf   w1 ceiling   w2 ground
//    void asm_draw_crosshair(uint32_t *buf);                x0 buf
//    void asm_draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex,
//                                  int tex_x, uint32_t factor);
//                                                           x0 buf  w1 x  w2 line_height  x3 tex
//                                                           w4 tex_x  w5 factor
//    void asm_render_frame(uint32_t *buf, const Map *map, const Player *player);
//                                                           x0 buf   x1 map   x2 player
//
//  New offsets (STEP 2):  TEXTURE_WIDTH  TEXTURE_HEIGHT  TEXTURE_PIXELS  TEXTURE_SIZE
//                         TEXSET_ITEMS   TEXSET_COUNT
//
//  The C helpers asm_render_frame calls (A6 taught how floats and a Vec2 travel):
//    float  column_angle(float player_angle, int x);        s0, w0 -> s0
//    Vec2   vec2_from_angle(float angle);                   s0 -> s0, s1
//    float  cosf(float);                                    s0 -> s0
//    int    wall_line_height(float perp);                   s0 -> w0
//    uint32_t wall_shade(float distance, Side side);        s0, w0 -> w0
//    int    texture_column(const RayHit *hit, Vec2 dir, int tex_width);   x0, s0, s1, w1 -> w0
//    const Texture *textures_find(const TextureSet *set, const char *name);   x0, x1 -> x0
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: the two lessons, warm-ups included.
//          a9_1: sum_cos 1.124, hit_sum 7; warm-ups sum_sin_cos 2.000 / 1.875 / 0.000, hit_tiles 34
//          a9_2: prints timings (they vary). Warm-up 1: sum_four, then paste your numbers.
//                Warm-up 2: the two calculations as a comment.
//
//  STEP 2: the six offsets in lessons/raycast.inc (the lines with TODO(you) at the end of the file).
//          Work them out on paper like in A6 (the lines above them help).
//          check: make test-a9 -> every line of test_layout9 ok. (Right now it fails. A wrong
//          number names itself: "Texture.pixels offset expected 24, got 0".)
//          make test-a9 right after the copy: test_textured and test_render_frame FAIL almost
//          everywhere (the stubs draw nothing); the "draws nothing" lines pass; test_renderer_asm 9
//          FAILs the two A9 table lines. That is the starting point.
//
//  STEP 3: _asm_draw_floor_ceiling  in lessons/render_frame.s
//          check: the two "floor/ceiling" lines of make test-a9. A wrong line names the first
//          wrong pixel: y = row. Rows 99 and 100 are where people go wrong (off by one in the
//          ground's formula).
//
//  STEP 4: _asm_draw_crosshair  in lessons/render_frame.s
//          check: the "crosshair" lines: 9 changed pixels, the centre inverted ONCE, (163, 100) untouched.
//
//  STEP 5: _asm_draw_textured_column  in lessons/textured_column.s
//          check: test_textured. First the "draws nothing" lines, then "matrix" (972 combinations:
//          the first three differences are printed with their x, h, tex_x), then the named cases:
//            "h=401 top"      the slice is taller than the screen: the texture row of picture row 0
//                             uses the UNCLIPPED top = -100 (sdiv). With  asr  the top is -101
//                             and this line (and the matrix) fail by one texture row.
//            "tex_x clamped"  -3 is column 0, 100 and 8 are the last column.
//          The fail messages show the pixel, e.g. "(x 160, y 1)": the guard row is y 0, so
//          picture row 0 is y 1.
//
//  STEP 6: _asm_render_frame, FLAT path only (no textures, no depth buffer).
//          Plan first (lesson a9_1): the register map and the frame diagram as comments, the
//          pseudo-code of the C above the function. Then write the flat frame: floor/ceiling,
//          the 320-column loop, the crosshair.
//          check: make test-a9: every "flat" frame ok. The message names the first wrong pixel;
//          the column is  index % 320.  Debug that column in lldb:
//              lldb .build/tests/test_render_frame
//              (lldb) b asm_render_frame
//              (lldb) run
//              (lldb) breakpoint modify -c '$x22 == 160' 1       (x22 = YOUR column register)
//              (lldb) continue
//              (lldb) register read s9 s10 s11                    the ray angle and direction
//              (lldb) register read -f float32 s0 s1              after a bl _cosf: the result
//          Compare with the same column in the C: put a  printf  in your C render_frame, or
//          lldb the C one the same way (b render_frame).
//          Most likely differences: perp computed as distance * cosf(angle - a) (cos is even:
//          it is still the same value, but the subtraction ORDER of your C must match, else
//          the last bit can differ); a float kept in s0-s7 over a bl; the height in w0 used
//          after another bl.
//
//  STEP 7: the textured branch, the "stone" fallback, then (only with C M11) the depth buffer.
//          check: every "textured" frame ok, "flat after textured", "stone fallback", then the
//          "depth buffer" lines (skipped with a note when your C course has no sprites), and
//          "callee-saved registers kept": if it FAILS, the message says which kind (an x
//          register, a d register, sp): your frame does not give back what it took.
//
//  STEP 8: the switch and the measurement.
//          In lessons/glue_renderer.c change the two "A9:" lines:
//              .draw_textured_column = asm_draw_textured_column,
//              .render_frame         = asm_render_frame,
//          check: make test-a9 -> all checks passed (also test_renderer_asm 9), then
//          make test -> all steps ok, including  ok    check-own.
//          Then:   make bench
//          It builds your C course twice (-O0 and -O2, no sanitizers) and prints, for each build,
//              C -O0      3.210 ms/frame   ASM   0.987 ms/frame   (the numbers are examples)
//          Paste the four numbers at the top of lessons/render_frame.s, with ONE sentence on what
//          they say (lesson a9_2: what do you compare with what?).
//
//  STEP 9: the movement check.
//          make run: walk the whole level; TAB between  C  and  ASM  (the textured pictures)
//            - in a corner, standing against a wall (the 3D view is close and tall: the 401 case)
//            - looking along a long corridor and turning fast
//            - with sprites (C M11): barrels must still hide behind walls under ASM (the depth buffer).
//          The two pictures and the crosshair must be identical. "C flat" differs only by having
//          no textures. DIM=160 make run  and  make run SHOW=clear  still work. Escape quits;
//          echo $? prints 0.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test       -> A0-A9 all ok
//    make bench      -> your four numbers pasted in render_frame.s
//    make run        -> STEP 9 looks right
//    Then tell Claude in the chat for the review (register map and frame diagram match the code,
//    every bl respects what is caller-saved, the prologue and epilogue mirror each other, no
//    magic offsets).
//
//  CHECK YOURSELF
//    1. asm_render_frame calls cosf 320 times a frame. Where does make bench say the time really
//       goes: in your .s, or in the C helpers it calls? How do you tell from the two builds?
//    2. Which single test would fail first if asm_draw_textured_column used  asr  for the top,
//       and on which line of its output?
//    3. Why is the crosshair drawn LAST, and why is the centre pixel inverted only once?
// =====================================================================================
