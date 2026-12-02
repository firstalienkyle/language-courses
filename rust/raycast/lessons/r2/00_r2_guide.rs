// =====================================================================================
//  R2 GUIDE: A PLAYER THAT WALKS AND TURNS
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the three lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  The square is gone. In its place: a PLAYER seen from above, in an empty room that
//  fills the window (20 x 12.5 world units; 1 unit = 16 pixels, so 320 x 200 pixels).
//  The player is a yellow 5 x 5 dot with a white 10-pixel line showing where it faces.
//
//      W / Up      walk forward          A / D      strafe left / right
//      S / Down    walk backward         Left/Right turn left / right
//      Space       sprint (double speed) Escape     quit
//
//  Speed comes from REAL TIME, not from "2 pixels per frame" as in R1: each frame you
//  measure how many seconds passed (dt) and move speed * dt. The game now runs at the
//  same speed on a slow or a fast computer. The player never leaves the room.
//
//  What you write: lessons/main.rs only. Order of work:
//    a. Lesson programs, in order (each says how to run it):
//         lessons/r2/r2_1_structs_and_methods.rs      struct, impl, self / &self / &mut self
//         lessons/r2/r2_2_ownership_and_borrowing.rs  moves, & and &mut, the borrow checker
//         lessons/r2/r2_3_loops_match_and_time.rs     loop / while / for, match, Instant
//    b. Section 3 of this guide, steps 1-8.
//    c. Section 5: the checks. Then tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 INPUT BECOMES DATA. The path of one key press is now three small steps:
//
//      held_keys(&window)  ->  Vec<Key>  ->  input_from_keys(&keys)  ->  Input
//        (asks the window)       (a list)       (a pure function)        (one frame's intent)
//
//  Only held_keys talks to the window. input_from_keys is a plain function from a
//  slice to a struct, so the tests can call it with `&[Key::W, Key::D]` and never open
//  a window (Cocoa can't run inside cargo test, R0). That's the reason for the design.
//
//  2.2 Player OWNS its state; Input and Player are small. update(&mut self, input, dt)
//  is the ONLY thing that moves the player. Drawing takes `&Player`: it may look, not
//  touch. The frame buffer is owned by main and only lent out as `&mut [u32]`.
//
//  2.3 THE Y AXIS POINTS DOWN (screen convention, as in C). With angle 0 = facing right:
//
//          0 (east)  ->  x grows
//          |
//          v  PI/2 faces DOWN the screen
//      y grows
//
//      facing arrow            (cos a, sin a)
//      the arrow on its right  (-sin a, cos a)     a quarter turn clockwise ON SCREEN
//
//  So an INCREASING angle turns CLOCKWISE on screen, the Right key adds to the angle,
//  D strafes to the player's right, and at angle PI/2 pressing W moves DOWN the screen.
//  If your walking feels mirrored, check this first.
//
//  2.4 THE ANGLE STAYS IN [0, TAU). TAU = 2 * PI = a full turn, in std::f64::consts.
//  Turning past it would grow the number forever (and lose precision), so turn() brings
//  it back with `while` loops (r2_3, W2).
//
//  2.5 dt AND THE LONG FRAME. dt = seconds since the last frame, from Instant (r2_3).
//  If you pause the program (Ctrl-Z), the next dt is huge, and the player would fly
//  through the wall. clamp_dt caps it at MAX_DT = 0.1 s.
//
//  2.6 WHERE THE TESTS COME FROM. tests/r2/player_tests.rs has 8 tests. Add this at the
//  bottom of main.rs next to R1's draw_tests include, and DELETE R1's square_tests
//  include (the square's functions go away in step 1):
//
//      #[cfg(test)]
//      #[path = "../tests/r2/player_tests.rs"]
//      mod player_tests;
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast. (Cargo.toml already lists the
//  three r2 lesson programs; nothing to add there.)
//
//  ===== STEP 1: remove the square, paste the starter code =====
//
//  (a) In main.rs delete SQUARE, step, next_pulse, describe, and the `square_tests`
//      include. Keep rgb, clear, put_pixel, clip_span, fill_rect, WIDTH, HEIGHT, SCALE,
//      and the `draw_tests` include. (Also remove the square from main's loop: for now
//      keep only `clear`, `window.frame` and the Escape check.)
//  (b) Open lessons/r2/provided/r2_starter.rs. Paste the block it marks ("start of the
//      block to paste" ... "end") into main.rs below fill_rect and above `fn main`. Add
//      the three `use` lines it lists at the top of main.rs.
//  (c) Add the player_tests include from section 2.6 at the bottom.
//
//  What the starter gives you: the constants, Input, the Player struct, held_keys,
//  direction, draw_line (read it once: it is r2_3's `loop` + `break`), and FIVE stubs
//  with todo!() bodies: input_from_keys (TODO-1), the Player methods (TODO-2), clamp_dt
//  (TODO-3), draw_player (TODO-4). TODO-5 is the game loop in main, yours from scratch.
//
//  Check:  cargo test
//  Expected: 6 + 6 = 12 old tests pass (R0 and R1's drawing); the 8 NEW tests FAIL with
//  "not yet implemented: TODO-n". If it doesn't compile, fix that first. `cargo build`
//  will show "never used" warnings for the stubs; they disappear as you go.
//
//  ===== STEP 2: meet the borrow checker in the game (on purpose) =====
//
//  Type each snippet into `main` (inside or just before the loop), run `cargo build`,
//  READ the error with r2_2's section 4 beside you, then UNDO it. Four errors, four
//  fixes. (Player::new is still a stub: that's fine, these snippets only need to compile.)
//
//  (a) let player = Player::new(10.0, 6.0, 0.0); player.turn(0.1);
//        -> E0596 cannot borrow `player` as mutable. Fix: `let mut player`.
//  (b) Add   fn present(window: &mut Window, pixels: Vec<u32>) -> bool { window.frame(&pixels) }
//      and call  present(&mut window, pixels)  inside the loop. ->
//        E0382 "value moved here, in previous iteration of loop".
//        Fix: take `pixels: &[u32]` and call present(&mut window, &pixels).
//  (c) let before = &player; player.update(input, dt); println!("{}", before.x); ->
//        E0502 cannot borrow `player` as mutable because it is also borrowed as immutable.
//        Fix: copy the NUMBER out first:  let before_x = player.x;   (f64 is Copy.)
//        (Use any Input value and dt, e.g. input_from_keys(&[]) and 0.01.)
//  (d) let a = &mut pixels; let b = &mut pixels; clear(a, 0); draw_player(b, &player); ->
//        E0499 cannot borrow `pixels` as mutable more than once at a time.
//        Fix: use the first borrow completely, then take the second.
//
//  Notes: (c) is the C bug "a pointer into memory that just changed". (d) is the C bug
//  "two writers to one buffer". Rust finds both without running the program.
//  Delete all four snippets before step 3.
//
//  ===== STEP 3: TODO-1 input_from_keys (~12 lines) =====
//
//      fn input_from_keys(keys: &[Key]) -> Input
//
//  The comment block above the stub in main.rs has the key table, the approach and
//  three hints (it is the one in r2_starter.rs). The shape: a zeroed Input, a `for`
//  loop over the keys, a `match` that does `+= 1.0` or `-= 1.0` to one field per arm,
//  and `_ => {}` for everything else.
//  Why `+=` and `-=` and not `= 1.0`? Think about holding W and S together.
//
//  Check:  cargo test input_from_keys    Expected: 1 passed.
//
//  ===== STEP 4: TODO-2 impl Player (~25 lines) =====
//
//      fn new(x: f64, y: f64, angle: f64) -> Player
//      fn turn(&mut self, radians: f64)
//      fn walk(&mut self, forward: f64, strafe: f64)
//      fn clamp_to_room(&mut self)
//      fn update(&mut self, input: Input, dt: f64)
//
//  (Rename the `_x` style parameters to real names as you write each body.) Details,
//  approach and three hints are in the comment block inside the impl. Do them in the
//  order they appear; every method has a test. Which of the five need `&mut self`?
//  Which would `&self` be wrong for, and what would the compiler say?
//
//  The order of work and the checks:
//      new            cargo test player_new       (1 passed)
//      turn           cargo test turn             (1 passed)
//      walk           cargo test walk             (1 passed)
//      clamp_to_room  cargo test clamp_to         (1 passed)
//      update         cargo test update           (1 passed)
//
//  If turn_wraps_angle fails with an angle just below TAU where you expected ~0, or a
//  tiny negative, re-read the `while` conditions: they decide who wins at exactly 0.0
//  and at exactly TAU.
//
//  ===== STEP 5: TODO-3 clamp_dt (1 line) =====
//
//      fn clamp_dt(elapsed: Duration) -> f64
//
//  Check:  cargo test clamp_dt    Expected: 1 passed.
//
//  ===== STEP 6: TODO-4 draw_player (~5 lines) =====
//
//      fn draw_player(pixels: &mut [u32], player: &Player)
//
//  The comment block above the stub has the approach and the three hints. Look at the
//  two parameter types: one is borrowed mutably, the other only shared. Why? (Answer in
//  the chat at the end.) This function uses YOUR R1 fill_rect and, through draw_line,
//  put_pixel.
//
//  Check:  cargo test draw_player    Expected: 1 passed.
//
//  ===== STEP 7: TODO-5 the game loop in main (~15 lines) =====
//
//  Replace the R1 loop. Before the loop:
//      let mut player = Player::new(ROOM_W / 2.0, ROOM_H / 2.0, 0.0);
//      let mut last = Instant::now();
//  Each frame, in a `loop { ... }`:
//      1. dt = clamp_dt(time since `last`); then `last` becomes "now".
//      2. let keys = held_keys(&window);
//      3. if keys contains Key::Escape, break.
//      4. player.update(input_from_keys(&keys), dt);
//      5. clear(&mut pixels, 0x202020);  draw_player(&mut pixels, &player);
//      6. if !window.frame(&pixels) { break; }   (the red close button)
//
//  HOW TO APPROACH IT: first get a still player drawn. Then add the keys. Then add dt.
//  HINT 1 (only read if stuck): reset `last` right after measuring, before any slow
//         work, so the next frame's dt doesn't include this frame's work twice.
//  HINT 2: let now = Instant::now(); let dt = clamp_dt(now - last); last = now;
//         (Instant - Instant = Duration, r2_3.)
//  HINT 3: if keys.contains(&Key::Escape) { break; }    (a slice has .contains(&item))
//
//  Check: the movement check in section 5.
//
//  ===== STEP 8: the whole step =====
//
//  Run the commands in section 5. Fix whatever fmt / clippy report.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS TO CAUSE ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 2: E0596, E0382 (use of moved value: `pixels` ... "value moved here, in
//      previous iteration of loop"), E0502, E0499.
//  (2) In turn(): change `&mut self` to `&self` and write the body ->
//          error[E0594]: cannot assign to `self.angle`, which is behind a `&` reference
//      A method that doesn't say &mut can't change the fields. Undo it.
//  (3) In input_from_keys remove the `_ => {}` arm ->
//          error[E0004]: non-exhaustive patterns: `&Key::Tab`, `&Key::M` and `&Key::Escape` not covered
//      (the exact list depends on which arms you wrote; with more missing keys it ends
//      "... and N more not covered"). match must cover every Key.
//  (4) Leave out `let mut` on `last` in main, then write `last = now;` ->
//          error[E0384]: cannot assign twice to immutable variable `last`
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        test result: ok. 20 passed  (R0's 6, R1's 6 drawing tests, R2's 8).
//    cargo run
//        MOVEMENT CHECK: the player (yellow dot, white direction line) starts in the
//        middle of the room facing right. W / Up walks the way the line points, S / Down
//        backs up, A / D strafe, Left / Right turn the line smoothly, Space doubles the
//        speed. Walk diagonally into each wall: the player slides along it and never
//        leaves the room. Drag the window around while walking: the speed doesn't
//        change. Press Ctrl-Z in the terminal for a few seconds, then `fg`: the player
//        has NOT jumped. Escape quits; `echo $?` prints 0.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        no output from fmt, no clippy warnings, 20 tests pass.
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. In step 2(c), why does copying `player.x` fix the error, while copying
//       `player` itself would need `Clone`?
//    2. Which C bug from the C course does E0502 prevent? Describe the C version in
//       one sentence.
//    3. draw_player takes `pixels: &mut [u32]` and `player: &Player`. What would go
//       wrong, in each case, if you swapped the two kinds of borrow?
// =====================================================================================
