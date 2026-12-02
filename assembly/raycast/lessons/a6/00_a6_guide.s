// =====================================================================================
//  STEP A6: THE RAY CASTER IN ASSEMBLY: floating point                  (comments only)
// =====================================================================================
//
//  WHAT YOU'LL BUILD
//    lessons/raycast.inc   the struct offsets (Map, Vec2, RayHit, Player) as .equ lines
//    lessons/cast_ray.s    asm_cast_ray(map, origin, dir, hit): the DDA of your C course
//                          (C milestone M5), step for step, same tie rule, same results
//
//        make run          Tab to ASM: the 3D view is now cast by YOUR ray caster.
//
//    Given to you: lessons/glue_renderer.c ("ASM" table; one line changes), tests/a6/
//    (test_layout, test_ray). New to learn: float registers, float arithmetic, comparing
//    and converting floats, floats and a Vec2 in calls, struct offsets.
//
//  IN THIS ORDER
//    1. Lessons:  make a6_1_float_registers   make a6_2_compare_and_convert
//                 make a6_3_floats_in_calls          (do their warm-ups)
//    2. Copy your starting files:
//           cp lessons/a6/provided/cast_ray.s lessons/
//           cat lessons/a6/provided/raycast_a6.inc >> lessons/raycast.inc
//       (the second line ADDS the 16 offset lines to the end of your raycast.inc.
//       make test now includes step A6, and A7 counts from here too.)
//    3. STEP 1 ... STEP 6 below. Each TODO has HOW TO APPROACH IT + HINT 1/2/3.
//
// =====================================================================================
//  STEP BY STEP
// =====================================================================================
//
//  STEP 1: the offsets, in lessons/raycast.inc (the 16 lines with TODO(you))
//          Work out each number on paper from your structs (lesson a6_3 section 2).
//          check: make test-a6 -> every line of test_layout ok. (Right now they all fail except
//          the ones that really are 0. A wrong number names itself: "RayHit.point offset
//          expected 4, got 0".)
//
//  STEP 2: the first half of _asm_cast_ray in lessons/cast_ray.s: PARTS 1-3, up to the
//          loop: start tile, deltas, steps, first sides. Write the algorithm of your C cast_ray as
//          a comment first, and the register plan.
//          check in lldb on the first ray test_ray casts (R1, the 20 x 12 map, from (2.5, 3.5)
//          going right, dir (1, 0)):
//              lldb .build/tests/test_ray
//              (lldb) b asm_cast_ray
//              (lldb) run
//              (lldb) register read s0 s1 s2 s3          2.5 3.5 1 0
//              (lldb) register read -f float32 s0 s1     (the same, if you only see hex)
//          Step with  si  until your first loop label (or put a  b  there), then:
//              (lldb) register read -f float32 s4 s5 s6 s7
//              (lldb) register read w9 w10 w11 w12
//          expected: delta_x 1, delta_y 1e+30, side_x 0.5, side_y 5e+29 (huge), and
//          map_x 2, map_y 3, step_x 1, step_y 1.
//
//  STEP 3: the loop and *hit (PARTS 4-5).
//          check: make test-a6, the lines in this order:
//            "R1 up / right / left / down"   the four axis rays (dir.x or dir.y is exactly 0:
//                                            the 1e30 delta; a crash with EXC_BAD_ACCESS here
//                                            means a wrong tile index)
//            "corner tie"                    the ray goes exactly through a corner: only a
//                                            STRICT "side_x < side_y" passes
//            "integer origin"                the start sits ON a grid line: floor, not cut
//            "leaves the map"                outside test; the bad cases crash or loop forever
//            "NULL hit"                      hit == NULL must store nothing
//
//  STEP 4: "random rays" (2160 rays, compared with your C cast_ray) all ok, and
//          the test line "callee-saved registers kept". Then in lessons/glue_renderer.c change
//          the A6 line:
//              .cast_ray = asm_cast_ray,
//          check: make test-a6 -> all checks passed (also test_renderer_asm).
//
//  STEP 5: the movement check. make run: TAB between "C flat" and "ASM" while
//          - turning slowly in a corner (the corner-tie case on the screen),
//          - looking straight along a corridor (axis rays),
//          - with the top-down map (M) if it draws its rays through the table.
//          The walls must look the same; no flicker or seams when you switch.
//
//  STEP 6: send it to Claude in the chat for the review.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test       -> A0-A6 all ok
//    make run        -> STEP 5 looks right
//
//  CHECK YOURSELF
//    1. Why can asm_cast_ray use s16 freely, while a function that calls  bl _cosf  between
//       two uses of a float (A9's asm_render_frame) must not keep it there?
//    2. What would  b.ls  / b.le instead of  b.mi  change, and which test line shows it?
//    3. Why is the start tile found with fcvtms and not fcvtzs? Give an origin where they differ.
//    4. Why does  cmp w9, w15 / b.hs  catch map_x = -1 although a width is never negative?
// =====================================================================================
