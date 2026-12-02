// =====================================================================================
//  R4 GUIDE: THE 3D VIEW (DDA), WALKABLE STRAIGHT AWAY
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the three lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  The top-down map becomes a FIRST-PERSON VIEW: for every one of the 320 screen
//  columns one ray goes out into your LEVEL1, finds the wall, and a wall slice is drawn
//  (near walls tall, far walls short). Ceiling above, floor below. Walls hit on a
//  horizontal grid line are drawn darker, which is what makes corners readable.
//
//  It is walkable the moment it appears, with R3's controls and collision (W/S walk,
//  A/D strafe, arrows turn, Space sprints, walls stop you and let you slide). New:
//  walking diagonally is no faster than walking straight, and M switches between the
//  3D view and the top-down map of R3 (one press = one switch; holding M doesn't flicker).
//
//  The algorithm (DDA: stepping a ray from grid line to grid line) you already know
//  from the C course (M5 to M7, lesson m5_4_dda_on_paper) and the assembly course (A6).
//  It is NOT re-taught here. What is new is the Rust around it:
//
//    a. lessons/r4/r4_1_floats.rs                 f64 methods, inf, NaN, rem_euclid
//    b. lessons/r4/r4_2_traits_and_operators.rs   traits; `a + b` for your own Vec2
//    c. lessons/r4/r4_3_option_and_tests.rs       Option; writing your own unit tests
//
//  Do them in order (each says how to run it), then section 3. At the end, section 5
//  (the checks) and tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 A Vec2 REPLACES THE (f64, f64) PAIRS. Everything with a position or a direction
//      becomes `Vec2 { x, y }`, which is Copy and has the operators + - * and +=. The
//      ray formula  origin + dir * t  is now written exactly like that. In C this was
//      two lines (x and y separately) or a function call per operation (vec_add).
//
//  2.2 THE CAMERA IS TWO VECTORS. `dir` is where the player looks (length 1). `plane`
//      is a vector at 90 degrees to it, of length 0.66 (FOV_PLANE). The ray for screen
//      column x is
//
//            camera_x = 2 * x / WIDTH - 1                 -1 at the left edge, +1 at the right
//            ray      = dir + plane * camera_x
//
//      The rays are NOT unit vectors: the further from the middle, the longer they are.
//      That is on purpose, see 2.3. (In C you used one angle per column and a `cos`
//      correction. Here there are no angles in the render loop at all.)
//
//  2.3 NO FISHEYE, FOR FREE. If you measure the Euclidean distance to the hit point,
//      a flat wall bulges (fisheye). The DDA can give the PERPENDICULAR distance (straight
//      ahead, not along the ray) directly: it is  side_dist - delta  of the axis you just
//      stepped. This works BECAUSE the ray is not a unit vector: the distance comes out in
//      units of the ray's own length, and the ray's length already includes the
//      stretching. Hit.dist is in those units; the hit point is  origin + dir * dist.
//      The test `fisheye_free` checks it: rays at different screen columns must report the
//      same distance to a flat wall.
//
//  2.4 `Option` MEANS "MAYBE NOTHING". A ray can leave an open map or run out of range.
//      So  cast_ray -> Option<Hit>  and  Map::get -> Option<Tile>. In C you returned a
//      Hit with distance -1 and hoped every caller checked. Here the compiler makes every
//      caller look. In render_3d a column with no hit simply stays ceiling and floor.
//
//  2.5 FLOAT DIVISION BY ZERO IS FINE. A ray going exactly east has dir.y == 0.0, and
//      1.0 / 0.0 is `inf` for f64 (not a crash like integers). inf means "this ray never
//      reaches the next horizontal line", which is exactly the truth. The danger is NaN
//      (0.0 * inf), see r4_1.
//
//  2.6 WHERE THE TESTS COME FROM. tests/r4/ has four files. They REPLACE tests/r3/ (the
//      same R3 tests, moved to Vec2, plus the new ones). At the bottom of main.rs delete
//      the two R3 includes and add:
//
//          #[cfg(test)]
//          #[path = "../tests/r4/vec_tests.rs"]
//          mod vec_tests;
//          #[cfg(test)]
//          #[path = "../tests/r4/map_tests.rs"]
//          mod map_tests;
//          #[cfg(test)]
//          #[path = "../tests/r4/player_tests.rs"]
//          mod player_tests;
//          #[cfg(test)]
//          #[path = "../tests/r4/ray_tests.rs"]
//          mod ray_tests;
//
//      Keep R0 / R1's includes. And YOU write tests too, in TODO-7.
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast. (Cargo.toml already lists the
//  three r4 lesson programs; nothing to add there.)
//
//  ===== STEP 1: paste the starter code =====
//
//  (a) At the top of main.rs add:   use std::ops::{Add, AddAssign, Mul, Sub};
//  (b) Open lessons/r4/provided/r4_starter.rs. Paste the block it marks ("start of the
//      block to paste" ... "end") into main.rs, below draw_player / blocked / your R3
//      code and above `fn main`.
//  (c) Replace the two R3 test includes by the four R4 includes of section 2.6.
//
//  What the starter gives you: the render constants, Vec2 (with `new` and `perp`
//  finished, and stubs for from_angle, length and the four operators), a second
//  `impl Player` block with stubs dir / plane, `impl Map` with a stub `get`, Side, Hit,
//  stubs for cast_ray, column_span, render_3d, the finished shade, ViewMode, KeyEdge,
//  and `mod dda_tests` with one finished test.
//
//  Check:  cargo build
//  Expected: it builds, with "never used" warnings for the new items.
//          cargo test
//  Expected: it does NOT compile: the tests of tests/r4 use `Player::new(Vec2, f64)`,
//  `p.pos` and `map.start()` as a Vec2, and your R3 code still has x / y pairs.
//  The errors are the to-do list of step 2.
//
//  ===== STEP 2: the mechanical move to Vec2 (about 15 small edits) =====
//
//  Change YOUR R3 code, and let the compiler list the places (cargo test, read the errors
//  from the top). The changes:
//
//    Player      the fields `x` and `y` become ONE field `pos: Vec2`; `angle` stays.
//                new(pos: Vec2, angle: f64).
//    Map         the field `start` is a Vec2, and  fn start(&self) -> Vec2.
//                from_rows builds it with Vec2::new(x as f64 + 0.5, y as f64 + 0.5)
//                (its local `Option<(f64, f64)>` becomes `Option<Vec2>`).
//    try_move    fn try_move(&mut self, delta: Vec2, map: &Map): the SAME logic as in R3
//                (x part first, then the y part), reading delta.x and delta.y and
//                self.pos.x / self.pos.y.
//    walk        keeps its signature for now. Where it called try_move(dx, dy, map) it
//                calls try_move(Vec2::new(dx, dy), map).
//    draw_player player.x -> player.pos.x (and y). The 5 x 5 body and the line are the
//                same.
//    main        let mut player = Player::new(map.start(), 0.0);  (no more `let (sx, sy)`).
//
//  Do NOT touch `tile`, `update` or `turn` yet.
//
//  Check:  cargo build     Expected: builds, with "never used" warnings for the stubs.
//          cargo test      Expected: it compiles. FAILING (with "not yet implemented"):
//                          the vec_ tests, camera_vectors, diagonal_not_faster, the map_get
//                          tests, and all of ray_tests except shade_scales_channels, plus
//                          dda_tests::ray_east_hits_wall. EVERYTHING ELSE PASSES (the R3
//                          behaviour, moved). A passing test after a migration means "I
//                          didn't break it": that is what they are for.
//
//  ===== STEP 3: TODO-1 Vec2 methods and operators (~18 lines) =====
//
//      fn from_angle(angle: f64) -> Vec2        fn length(self) -> f64
//      impl Add for Vec2   impl Sub for Vec2   impl Mul<f64> for Vec2   impl AddAssign for Vec2
//
//  The block above the stubs has the plan and 3 hints. Lesson r4_2 has the shapes.
//  Check:  cargo test vec_tests   Expected: 6 passed.
//
//  ===== STEP 4: TODO-2 the camera and the movement (~15 lines) =====
//
//      fn dir(&self) -> Vec2           fn plane(&self) -> Vec2          (stubs in the starter)
//      fn turn(&mut self, radians: f64)                                  (YOURS: change it)
//      fn update(&mut self, input: Input, dt: f64, map: &Map)           (YOURS: change it)
//
//  HOW TO APPROACH IT:
//    1. dir and plane: one line each (the block above them has the maths).
//    2. turn: delete the two `while` loops and use `rem_euclid(TAU)` (r4_1, section 4).
//    3. update: no more walk. Delete `walk` and the `direction` function. In update:
//         - turn, as before;
//         - build the MOVE VECTOR  mv = Vec2::new(input.forward, input.strafe);
//         - if its length is over 1 (W and D together: sqrt(2)), scale it down to 1;
//         - turn it into world space: forward along dir(), strafe along dir().perp();
//         - multiply by speed * dt (speed has the sprint factor, as in R2) and call
//           self.try_move(delta, map).
//  HINT 1 (only read if stuck): W + D gives mv = (1, 1), whose length is 1.41. Dividing a
//         vector by its own length gives length 1. Why is a vector of length 0.5 left
//         alone? (The test diagonal_not_faster checks that too.)
//  HINT 2: if mv.length() > 1.0 { mv = mv * (1.0 / mv.length()); }     (no division by zero:
//         if the length is over 1 it is not 0.)
//  HINT 3: let delta = (self.dir() * mv.x + self.dir().perp() * mv.y) * (speed * dt);
//         then self.try_move(delta, map);
//
//  Check:  cargo test player_tests Expected: 14 passed (cargo test takes ONE filter; the
//          word matches the module name player_tests, so it runs the whole file).
//
//  ===== STEP 5: TODO-3 Map::get and Map::tile (~8 lines) =====
//
//      fn get(&self, x: i32, y: i32) -> Option<Tile>        (stub in the starter)
//      fn tile(&self, x: i32, y: i32) -> Tile               (YOURS: becomes one line)
//
//  HOW TO APPROACH IT: get is your R3 `tile` with `return None` for the outside and
//  `Some(..)` for the result. tile is then `self.get(x, y).unwrap_or(...)`: the stone
//  wall for the outside, as before. Everything that called tile (is_wall_at, draw_map)
//  keeps working. The block above the stub has 3 hints.
//
//  Check:  cargo test map_tests  Expected: 16 passed (13 from R3, 3 new: map_get_option,
//                              map_get_kinds, map_tile_is_get_or_stone).
//
//  ===== STEP 6: TODO-4 cast_ray (~30 lines) THE HARD ONE =====
//
//      fn cast_ray(map: &Map, origin: Vec2, dir: Vec2) -> Option<Hit>
//
//  FIRST ON PAPER (10 minutes; it makes the code easy). Take the 5 x 5 room
//
//          #####        origin (1.5, 1.5)    dir (1, 0.5)
//          #P..#        delta_x = |1 / 1|   = 1.0       delta_y = |1 / 0.5| = 2.0
//          #...#        side_dist_x = (2 - 1.5) * 1 = 0.5    side_dist_y = (2 - 1.5) * 2 = 1.0
//          #...#
//          #####        step   smaller side_dist   cell after the step   side_dist after
//                        1     x  (0.5 < 1.0)      (2, 1)  floor         x = 1.5   y = 1.0
//                        2     y  (1.0 < 1.5)      (2, 2)  floor         x = 1.5   y = 3.0
//                        3     x  (1.5 < 3.0)      (3, 2)  floor         x = 2.5   y = 3.0
//                        4     x  (2.5 < 3.0)      (4, 2)  WALL          x = 3.5   y = 3.0
//
//      The wall is hit after a step on x, so  dist = side_dist_x - delta_x = 3.5 - 1.0 = 2.5
//      and the hit point is (1.5 + 2.5, 1.5 + 2.5 * 0.5) = (4.0, 2.75): wall_x = 0.75.
//      Draw your own second example (a ray going up and left: dir (-1, -0.5)) before coding.
//
//  WHAT IS NEW IN RUST (the rest is the DDA you know):
//    - `map.get(cell_x, cell_y)` is an Option: a `match` with three arms: None (the ray
//      left the map), Some(Tile::Floor) (go on), Some(Tile::Wall(kind)) (done).
//    - the result is an Option<Hit>: `return None` and `return Some(Hit { .. })`.
//    - division by zero is allowed and gives inf (r4_1). Beware of NaN.
//    - the loop is `loop { }` with returns inside (r2_3), not `while`.
//
//  Check as you go: cargo test ::ray_      Expected at the end: 5 passed
//  (ray_west_and_dist_units, ray_negative_steps, ray_leaving_south_is_none,
//  ray_gives_up_at_max_dist, and dda_tests::ray_east_hits_wall; "::ray_" matches the
//  tests whose own name starts with ray_); and
//  cargo test fisheye      Expected: 1 passed.
//  The block above the stub in the starter has HOW TO APPROACH IT (4 stages) and HINT 1/2/3.
//
//  ===== STEP 7: TODO-5 column_span (~5 lines) =====
//
//      fn column_span(dist: f64) -> (usize, usize)
//
//  Check:  cargo test column_span     Expected: 1 passed (it tests dist 0.0 and infinity: no
//                                     overflow, no panic).
//
//  ===== STEP 8: TODO-6 render_3d, then main, and a first look =====
//
//      fn render_3d(pixels: &mut [u32], map: &Map, player: &Player)
//
//  Check:  cargo test render_3d    Expected: 4 passed.
//
//  Then change `main`:
//    - before the loop:  let mut view = ViewMode::FirstPerson;   (so `cargo run` starts in 3D)
//                        let mut m_key = KeyEdge::default();
//    - in the loop, with the keys you already collect: if m_key.pressed(keys.contains(&Key::M))
//      switch the view to the OTHER one (a `match` on the current view that returns the other).
//    - drawing: `match view { ... }`. FirstPerson: render_3d(&mut pixels, &map, &player).
//      TopDown: clear, draw_map, draw_player, as in R3.
//    - the player update, Escape, and the frame call stay as they are.
//
//  Check:  cargo run   Expected: you are INSIDE your level. W/S/A/D and the arrows move and
//          turn you; walls stop you. Tap M: the top-down map; tap M again: back.
//
//  ===== STEP 9: TODO-7 four tests of your own (~25 lines) =====
//
//  In `mod dda_tests` (at the end of the pasted block) there is ONE finished test,
//  `ray_east_hits_wall`, with every line explained. Add four more, copying its shape
//  and changing only the map, the ray and the numbers. Work each result out ON PAPER
//  first, THEN write the test, then run it:
//
//    ray_north_hits_wall      ["#####", "#P..#", "#####"], origin (1.5, 1.5), dir (0, -1)
//                             -> dist 0.5, Side::Y, cell (1, 0), wall_x 0.5
//    ray_shallow_diagonal     ["#####", "#P..#", "#...#", "#...#", "#####"],
//                             origin (1.5, 1.5), dir (1, 0.5)   (your paper example!)
//                             -> dist 2.5, Side::X, cell (4, 2), wall_x 0.75
//    ray_leaving_open_map_is_none   ["#####", "#P...", "#####"], origin (1.5, 1.5), dir (1, 0)
//                             -> None
//    ray_reports_wall_kind    ["#####", "#P.%#", "#####"], origin (1.5, 1.5), dir (1, 0)
//                             -> kind WallKind::Brick, dist 1.5
//
//  HOW TO APPROACH IT: (1) copy the model test four times. (2) change the map and ray.
//  (3) change the expected values. (4) The None test: no `.expect`, instead
//  assert_eq!(cast_ray(..), None) (Hit derives PartialEq and Debug, so this compiles).
//  HINT 1 (only read if stuck): `["#####", ...]` are &str rows; the model's `test_map`
//         helper turns them into a Map.
//  HINT 2: the Brick tile is the character %. The dist is 1.5 because its west face is at
//         x = 3 and the ray starts at x = 1.5.
//  Check:  cargo test dda_tests     Expected: 5 passed (the model + your four).
//
//  THEN BREAK IT ON PURPOSE: in cast_ray return side_dist instead of side_dist - delta
//  (the classic off-by-one-delta). Run cargo test ::ray_ and cargo test dda_tests: which of YOUR
//  tests fail? Undo it. A test you wrote that cannot fail catches nothing.
//
//  ===== STEP 10: the whole step =====
//
//  Run the commands in section 5. Fix whatever fmt / clippy report. Read each clippy
//  message: it usually says what to write instead.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 3: delete `impl Sub for Vec2` and run cargo build.
//          error[E0369]: cannot subtract `Vec2` from `Vec2`
//      The `-` in your tests needs the impl.
//  (2) Take `Copy` off Vec2's derive. The errors that come (E0382, "use of moved value",
//      "operator moves the left-hand side") are why the operators want a Copy type.
//      Undo it.
//  (3) FISHEYE. In render_3d, give column_span the Euclidean distance to the hit point
//      instead of hit.dist:   ray.length() * hit.dist   (the ray is longer toward the screen
//      edges). The tests of cast_ray still pass. Run cargo run and face a flat wall: its top
//      and bottom edges BEND, away from you at the edges. Undo it. That bulge is what the
//      perpendicular distance saves you from.
//  (4) The None path. In LEVEL1, change one `#` of the OUTER wall into a `.` (a hole). Run
//      cargo run and look through the hole: those columns show only ceiling and floor, with
//      no crash. Try to walk through it: you cannot (outside the map is a wall, R3). Undo it.
//      Now write `cast_ray(...).unwrap()` in render_3d and look through the hole again:
//      "called `Option::unwrap()` on a `None` value". That is why game code uses `if let`.
//  (5) Make `Side::Y` walls NOT darker (use the base colour for both sides): the room
//      still works, but corners become hard to see. Undo it.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        test result: ok. 64 passed (R0's 6, R1's 6, then tests/r4: 6 vec, 16 map,
//        14 player, 11 ray, and 5 dda_tests = the model + your four).
//    cargo run
//        MOVEMENT CHECK: the game starts in the 3D view of YOUR level. W/S walk, A/D strafe,
//        the arrows turn, Space sprints, and walls stop you and let you slide, exactly as in
//        R3. Face a flat wall head-on: its top and bottom edges are straight (no bulge). The
//        faces that point north or south are darker than the east/west ones. Tap M: the
//        top-down map; tap again: back; holding M does not flicker. Walking into a corner
//        while turning never lets you see through a wall. Walking diagonally (W + D) is not
//        faster than walking straight. Escape quits; `echo $?` prints 0.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        no output from fmt, no clippy warnings (the lesson programs may print warnings
//        about warm-ups you have not done: those are not yours), every test passes.
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. Why does cast_ray return Option<Hit> rather than a Hit with dist = -1.0, as in C?
//       Which line of render_3d would silently draw garbage with the -1.0 version?
//    2. Your Vec2 derives Copy. What would change in `a + b` if it didn't, and why is that
//       a problem for `origin + dir * dist`?
//    3. 1.0 / 0.0 is inf and 1 / 0 (integers) panics. Why is inf the RIGHT answer for a ray
//       with dir.y == 0.0, and what would go wrong if f64 division panicked?
//    4. Two rays at different screen columns hit the same flat wall. Why do they have
//       different lengths but the same Hit.dist?
//    5. Why does the diagonal fix scale the move vector only when its length is MORE than 1?
// =====================================================================================
