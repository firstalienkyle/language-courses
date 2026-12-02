// =====================================================================================
//  M6 GUIDE: THE FIRST 3D VIEW, WALKABLE STRAIGHT AWAY
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    The game opens in first person. Every one of the 320 screen columns casts one ray
//    (your M5 cast_ray) and draws a vertical wall slice: tall when the wall is near, short
//    when it is far. Ceiling above, ground below. You walk with the same keys, and M
//    switches to the top-down map with rays and back.
//
//        +------------------------------------------+
//        |                ceiling                   |
//        |   |||                        ||||||||||  |    each | is one column's slice
//        |   |||||||||            ||||||||||||||||  |    near walls: tall slices
//        |   |||||||||   ||||||   ||||||||||||||||  |    far walls: short slices
//        |   |||                        ||||||||||  |
//        |                 ground                   |
//        +------------------------------------------+
//
//  IN THIS ORDER
//    1. Lessons:  make m6_1_pointer_arithmetic   make m6_2_arrays_and_pointers
//                 make m6_3_undefined_behaviour  make m6_4_lldb  (with lldb)
//    2. STEP 1 ... STEP 9 below.
//    3. make test after each step; make run when the guide says.
//
// =====================================================================================
//  PART 1: THE IDEAS
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. ONE RAY PER COLUMN
//  ---------------------------------------------------------------------------------
//
//  Column x of the screen looks a little left or right of where you face. Column 160 (the
//  middle) looks straight ahead, column 0 looks FOV/2 to the left, column 319 nearly FOV/2
//  to the right. column_angle(player_angle, x) gives that angle.
//
//  Why not spread the angles evenly (like the M5 fan)? A flat screen in front of your eye:
//  equal steps ACROSS THE SCREEN are not equal steps in ANGLE. So:
//
//      camera = 2 * x / WIDTH - 1          -1 at the left edge, 0 in the middle, ~+1 right
//      angle  = player_angle + atan(camera * tan(FOV / 2))
//
//                  screen  (a flat line in front of you)
//            -1 +----+----+----+----+ +1          equal steps along the screen ...
//                \    \   |   /    /
//                 \    \  |  /    /                ... are slightly unequal angles
//                  \    \ | /    /
//                     you (eye)
//
//  ---------------------------------------------------------------------------------
//  B. DISTANCE -> HEIGHT, and the FISHEYE fix
//  ---------------------------------------------------------------------------------
//
//  A wall twice as far looks half as tall:  height = WALL_SCALE / distance  (240 / d: a
//  wall 1 tile away is 240 pixels tall, more than the screen; 7.5 tiles away, 32 pixels).
//
//  But use the RAY's distance and a flat wall in front of you bulges like a fish-eye lens:
//  the slanted rays at the sides are longer than the middle one, so the sides look farther.
//  Fix: use the PERPENDICULAR distance, measured straight ahead:
//
//      perp = ray distance * cos(ray angle - player angle)
//
//          wall   |-------------------|
//                 |\        |        /|
//                 | \  perp |       / |        the slanted ray is longer,
//                 |  \      |      /  |        but perp is the same for
//                 |ray\     |     /   |        the whole flat wall
//                      \    |    /
//                        \  |  /
//                          you
//
//  ---------------------------------------------------------------------------------
//  C. A WALL SLICE: a pointer walking down one column
//  ---------------------------------------------------------------------------------
//
//  A slice of height h in column x is centred on the screen: its first row is
//  (HEIGHT - h) / 2, its last row that + h - 1. Rows outside 0 ... HEIGHT-1 are CLAMPED off
//  (a wall right in front of you is 1600 pixels tall: only the visible 200 are drawn).
//  Then lesson m6_1's column walk: point at the first pixel, write, p += WIDTH, repeat.
//
//  ---------------------------------------------------------------------------------
//  D. buf, NOT pixels
//  ---------------------------------------------------------------------------------
//
//  The new drawing functions take the buffer as a parameter (uint32_t *buf) instead of
//  writing to the global pixels. main passes pixels (lesson m6_2: the array decays to a
//  pointer); the tests pass a buffer of their own and check that pixels is untouched.
//  The assembly course will write draw_wall_column and render_frame again, in assembly,
//  with exactly these signatures.
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the interface, and stubs
//  ---------------------------------------------------------------------------------
//
//    Add exactly these lines (the tests use them), each with a short comment of your own:
//
//    draw.h:
//        void draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);
//
//    ray.h (it also needs #include "draw.h" for WIDTH, or put WIDTH's include in ray.c):
//        float column_angle(float player_angle, int x);
//
//    render.h (it also needs #include "draw.h" for HEIGHT):
//        #define WALL_SCALE      240.0f          // height in pixels of a wall 1 tile away
//        #define MAX_LINE_HEIGHT (HEIGHT * 8)    // the cap for very close walls
//        #define COLOR_CEILING   0x383848
//        #define COLOR_GROUND    0x585040
//        #define COLOR_WALL_3D   0xB0B0C0
//        int  wall_line_height(float perp_distance);
//        void render_frame(uint32_t *buf, const Map *map, const Player *player);
//
//    Stub bodies in draw.c, ray.c and render.c (return 0 or 0.0f, or empty).
//
//    Check: make test -> "You're at M6. Running the tests of: M1 M5 M6". The M5 checks still
//    pass; most M6 checks FAIL (a few "nothing drawn" checks pass by luck).
//    make run: the game plays as in M5 (main.c isn't changed yet).
//
//    HINT 1: (void)buf; (void)x; ... in a stub silences "unused parameter".
//    HINT 2: render.h: #include "draw.h" next to its other #includes.
//    HINT 3: an undeclared WIDTH in ray.c means ray.c (or ray.h) doesn't include draw.h.
//
//  ---------------------------------------------------------------------------------
//  STEP 2: draw_wall_column (in draw.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: in buf, rows (HEIGHT - line_height) / 2 ... that + line_height - 1 of
//    column x get color, clipped to rows 0 ... HEIGHT - 1. Nothing at all if x is off the
//    screen or line_height <= 0. No other pixel changes.
//
//    How to approach it:
//      1. On paper, h = 100: first row 50, last row 149 (100 rows). h = 101: 49 ... 149.
//         h = 1000: -400 ... 599, clamped to 0 ... 199.
//      2. Reject the "nothing" cases first (return early).
//      3. Work out top and bottom, clamp both.
//      4. A pointer to (x, top), then the column walk.
//
//    Check: make test -> test_wall_column.c: all checks passed, no sanitizer report.
//
//    HINT 1: lesson m6_1 warm-up 3 is the same walk, with GW instead of WIDTH.
//    HINT 2: uint32_t *p = buf + top * WIDTH + x;
//            for (int y = top; y <= bottom; y++) { *p = color; p += WIDTH; }
//    HINT 3: int top = (HEIGHT - line_height) / 2;  int bottom = top + line_height - 1;
//            if (top < 0) top = 0;  if (bottom > HEIGHT - 1) bottom = HEIGHT - 1;
//
//  ---------------------------------------------------------------------------------
//  STEP 3: wall_line_height (in render.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: (int)(WALL_SCALE / perp_distance), but MAX_LINE_HEIGHT whenever the
//    distance is so small (or zero, or negative) that the answer would be bigger than that.
//
//    How to approach it: when exactly is 240 / d bigger than 1600? Solve it for d on paper.
//    Check that limit BEFORE dividing (lesson m6_3 section 2).
//
//    Check: make test -> all eight wall_line_height checks, and NO "runtime error" line.
//
//    HINT 1: lesson m6_3 warm-up 2.
//    HINT 2: if (perp_distance <= WALL_SCALE / MAX_LINE_HEIGHT) return MAX_LINE_HEIGHT;
//    HINT 3: otherwise: return (int)(WALL_SCALE / perp_distance);
//
//  ---------------------------------------------------------------------------------
//  STEP 4: column_angle (in ray.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: Part 1 A. Column WIDTH / 2 must give player_angle EXACTLY (the test
//    uses ==: with camera exactly 0, atanf(0) is exactly 0, so it works out).
//
//    Check: make test -> test_column_angle.c: all checks passed.
//
//    HINT 1: two lines: the camera value, then the return.
//    HINT 2: float camera = 2.0f * x / WIDTH - 1.0f;
//    HINT 3: return player_angle + atanf(camera * tanf(FOV / 2));
//
//  ---------------------------------------------------------------------------------
//  STEP 5: render_frame (in render.c), FIRST WITHOUT the fisheye fix
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      1. rows 0 ... HEIGHT/2 - 1 of buf: COLOR_CEILING; rows HEIGHT/2 ... HEIGHT - 1:
//         COLOR_GROUND. Use pointer loops (lesson m6_1 section 1), no x/y.
//      2. for every column x: the angle (column_angle), its direction (vec2_from_angle),
//         cast_ray from the player. If it hit a wall: the distance -> wall_line_height ->
//         draw_wall_column(buf, x, height, COLOR_WALL_3D). If not, nothing.
//
//    How to approach it:
//      1. Write it with the RAY's distance first (no cosine).
//      2. make test: "fisheye fixed" FAILS (fewer than 32 wall pixels at columns 60 and 260):
//         the sides of a flat wall are drawn too short. Now add Part 1 B's cosine.
//
//    Check: make test -> test_render3d.c: all checks passed.
//
//    HINT 1: the middle of the buffer is buf + WIDTH * HEIGHT / 2; the end is
//            buf + WIDTH * HEIGHT (one past the last pixel: a stop sign, never written).
//    HINT 2: for (uint32_t *p = buf; p < middle; p++) *p = COLOR_CEILING;
//    HINT 3: float a = column_angle(player->angle, x);  RayHit hit;
//            if (cast_ray(map, player->pos, vec2_from_angle(a), &hit)) {
//                float perp = hit.distance * cosf(a - player->angle);  ... }
//
//  ---------------------------------------------------------------------------------
//  STEP 6: main.c: 3D by default, M for the map
//  ---------------------------------------------------------------------------------
//
//    What it must do: a bool show_map (starts false). Each new press of M flips it (use
//    key_pressed_edge, as SPACE does). In the loop: if show_map, what M5 drew (clear, map,
//    rays); else render_frame(pixels, &map, &player).
//
//    MOVEMENT CHECK: make run
//      - the game opens in 3D. W walks towards the middle of the screen, S backs off,
//        LEFT/RIGHT turn the view, A/D sidestep, walls stop you
//      - walk right up to a wall: it fills the screen, no sanitizer report in the terminal
//      - a long flat wall looks flat, not bulging
//      - M switches to the map: your marker stands where you were and faces the same way
//
//    HINT 1: show_map = !show_map;
//    HINT 2: if (key_pressed_edge(KEY_M, window_key_down(KEY_M))) { ... }
//    HINT 3: render_frame(pixels, &map, &player);  (pixels decays to &pixels[0])
//
//  ---------------------------------------------------------------------------------
//  STEP 7: break it on purpose (undo each one!)
//  ---------------------------------------------------------------------------------
//
//    a) In draw_wall_column, delete the clamp of bottom. make test. Read the
//       global-buffer-overflow report: which line of draw.c, and which buffer?
//    b) In wall_line_height, delete the cap. make test. Read:
//           runtime error: inf is outside the range of representable values of type 'int'
//
//  ---------------------------------------------------------------------------------
//  STEP 8: lldb in the real game
//  ---------------------------------------------------------------------------------
//
//    lldb .build/raycaster
//      b render_frame
//      run                        (the window opens, then lldb stops in render_frame)
//      p *player                  your position and angle
//      p map->width               20
//      breakpoint delete
//      b render.c:NN              NN = the line of your cast_ray call in render_frame
//      breakpoint modify -c 'x == 160' 2
//      c
//      n
//      p hit                      the middle ray: distance, point, tile, side.
//                                 Do they match what you see in the window?
//      q
//
//  ---------------------------------------------------------------------------------
//  STEP 9: read your code once more
//  ---------------------------------------------------------------------------------
//
//    Every pointer you write through: can it go past the buffer? Every float -> int: can
//    the float be inf or huge? Which pointer parameters could be const?
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test           -> all checks passed (M1, M5, M6)
//    make check-modules  -> modules ok
//    make run            -> the movement check of Step 6
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. In draw_wall_column, why is the step p += WIDTH and not p += 1?
//    2. Name one kind of undefined behaviour the sanitizer caught for you, and one it can't.
//    3. Why does render_frame take a uint32_t *buf instead of using pixels directly?
// =====================================================================================
