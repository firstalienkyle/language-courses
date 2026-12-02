// =====================================================================================
//  R5 GUIDE: MODULES AND PROJECT STRUCTURE (a library + a thin program, and a mini-map)
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the two lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  Almost nothing changes on screen, on purpose: this step is about the CODE. Your
//  single main.rs of about 1000 lines becomes a LIBRARY crate (several files, each one
//  module, with deliberate visibility) and a main.rs of about 25 lines. You also
//  document every public item, and make clippy and rustfmt completely quiet.
//
//  One new thing is visible: a MINI-MAP in the top-left corner of the 3D view (a 96 x 64
//  box, 4 pixels per tile, the player as a red dot). Tab shows and hides it (one press =
//  one switch). It is the first feature you add in the new structure.
//
//  Splitting code into files and deciding what is public is an idea you know from the C
//  course (M4: .c / .h, `static`). It is NOT re-taught: r5_1 says in one table what is
//  the same and what differs in Rust. The lessons:
//
//    a. lessons/r5/r5_1_modules_and_visibility.rs   mod, use, pub, pub(crate), private fields
//    b. lessons/r5/r5_2_docs_clippy_fmt.rs          ///, //!, doc tests, clippy, rustfmt
//
//  Do them in order (each says how to run it), then section 3. At the end, section 5
//  (the checks) and tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 TWO CRATES IN ONE PACKAGE. lessons/lib.rs is the root of the LIBRARY (named
//      `raycast`, it holds ALL the game code). lessons/main.rs is the root of the
//      PROGRAM, a separate crate that uses the library like any other: `use raycast::...`.
//      A separate crate sees ONLY `pub` items. So `pub(crate)` ("my library may use it,
//      the program may not") is a real wall, and the compiler proves it.
//
//  2.2 THE MODULE MAP (what you build). Every file is in lessons/. Names in your code
//      may differ a little from the R-guides' names: use YOUR names.
//
//      file            what goes in it                                 declared by
//      --------------  ----------------------------------------------  ---------------------
//      lib.rs          the crate attributes, the `pub mod` lines        (the root)
//      window.rs       Window, Key (unchanged, only its location)       #[allow(unsafe_code)] pub mod window;
//      draw.rs         WIDTH, HEIGHT, rgb, clear, put_pixel, clip_span,  pub mod draw;
//                      fill_rect, draw_line, shade
//      vec2.rs         Vec2 and its operators                            pub mod vec2;
//      map.rs          TILE, WallKind, Tile, tile_from_byte, MAP_W/H,    pub mod map;
//                      FLOOR_COLOR, LEVEL1, Map, count_walls,
//                      and the test helper test_map
//      input.rs        Input, input_from_keys, held_keys, KeyEdge,       pub mod input;
//                      clamp_dt, MAX_DT
//      player.rs       Player, PLAYER_RADIUS, MOVE_SPEED, TURN_SPEED,    pub mod player;
//                      SPRINT, FOV_PLANE, blocked
//      raycast.rs      Side, Hit, cast_ray, MAX_RAY_DIST                 pub mod raycast;
//      render.rs       the colours (PLAYER_COLOR, DIR_COLOR,             pub mod render;
//                      CEILING_COLOR, GROUND_COLOR, Y_SIDE_SHADE),
//                      ViewMode, render_3d, column_span, draw_map,
//                      draw_player, and `pub mod minimap;`
//      render/         (a folder) minimap.rs: draw_minimap + constants   pub mod minimap;   in render.rs
//      game.rs         Game                                              pub mod game;
//      main.rs         SCALE and main                                    (the program's root)
//
//      (A module named `raycast` inside a crate named `raycast`: the path is
//      raycast::raycast::cast_ray from outside, crate::raycast::cast_ray from inside.
//      Confusing at first. It is only a name.)
//
//  2.3 VISIBILITY, DECIDED ON PURPOSE (the target of step 3):
//
//        draw      everything pub, but clip_span is pub(crate)
//        vec2      Vec2 pub, fields x and y pub (plain data, nothing to protect)
//        map       Map's fields PRIVATE (also `at`); test_map is #[cfg(test)] pub(crate);
//                  the rest pub
//        input     everything pub; KeyEdge's was_down PRIVATE
//        player    Player's fields PRIVATE, with pub getters pos() and angle();
//                  `blocked` is pub(crate)
//        raycast   everything pub; Hit's fields pub (plain data)
//        render    column_span is pub(crate); the rest pub
//        game      Game's fields private
//
//      The rule behind it: make a thing public only when OUTSIDE code needs it. Fields
//      that other code could put in an invalid state (a Map whose `tiles` has the wrong
//      length) stay private behind methods.
//
//  2.4 THE TESTS MOVE WITH THE CODE. Your R0-R4 tests are included with
//      `#[cfg(test)] #[path = "..."] mod name;` (R0 guide). The tests/r5 folder has the
//      R4 test files, cut into one file per module (the ray tests became raycast_tests and
//      render_tests, and they use the shared helper `test_map`). You include each from
//      the module it tests, so it sits INSIDE that module and may touch its private items
//      (the player tests read `p.pos` directly; that is exactly what a unit test is for).
//
//          include from              file in tests/r5/             # tests
//          ------------------------  ----------------------------  -------
//          window.rs                 (R0's tests/r0/window_tests.rs, unchanged)   6
//          draw.rs                   (R1's tests/r1/draw_tests.rs, unchanged)      6
//          vec2.rs                   vec_tests.rs                                  6
//          map.rs                    map_tests.rs                                 16
//          player.rs                 player_tests.rs                              14
//          raycast.rs                raycast_tests.rs (+ your own dda_tests: 5)   5 + 5
//          render.rs                 render_tests.rs                               6
//          render/minimap.rs         minimap_tests.rs   (NEW)                      2
//
//      The R4 files in tests/r4 are not used any more. The unit tests total 64 as before,
//      plus the 2 new mini-map tests = 66. (If your R1 test total is not 6, use yours.)
//
//      From now on there are also INTEGRATION TESTS: files in tests/ that are their own
//      crate and use your library from outside, like a user. tests/r5/public_api.rs and
//      tests/r5/game.rs. They need a `[[test]]` table each in Cargo.toml (steps 2 and 4).
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: record the baseline, then create the library =====
//
//  (a) cargo test 2>&1 | grep "test result"      Write down the number of tests that pass
//      (64 for the R4 layout). After the split it must be the same, plus the 2 new
//      mini-map tests. A move must not change behaviour.
//  (b) Back up the file you are about to cut up:
//          cp lessons/main.rs ~/Desktop/code/rust/main_r4_backup.rs
//      (There is no git here. This is your undo button.)
//  (c) Cargo.toml: below [dependencies] add
//
//          [lib]
//          name = "raycast"
//          path = "lessons/lib.rs"
//
//      The [[bin]] table of R0 stays: one package, two crates.
//  (d) Create lessons/lib.rs:
//
//          #![deny(unsafe_code)]
//          #![deny(clippy::undocumented_unsafe_blocks)]
//
//          #[allow(unsafe_code)]
//          pub mod window;
//
//      (these two `#![...]` lines were at the top of main.rs: leave `#![deny(unsafe_code)]`
//      there too, a program has no business with unsafe either). In main.rs delete the
//      `mod window;` line and add  use raycast::window::{Key, Window};  (or whatever
//      you imported). In window.rs delete the `#[allow(dead_code)] // until R5` lines:
//      the items are public now, so they are not "dead".
//  Check:  cargo build    Expected: builds. The R0 tests now run as part of the library.
//          cargo test     Expected: the same total as the baseline.
//
//  ===== STEP 2: TODO-1 THE SPLIT (moving code, about 0 new lines) =====
//
//  HOW TO APPROACH IT: one module at a time, LEAVES FIRST, in this order, because a file
//  can only `use crate::...` modules that already exist:
//      (a) draw   (b) vec2   (c) map   (d) input   (e) player   (f) raycast
//      (g) render (with render/minimap.rs)   (h) game        then (i) main.rs
//  For EACH module:
//      1. create lessons/<name>.rs; CUT its items (section 2.2) out of main.rs and paste
//         them in. Put `pub` in front of every moved ITEM (fn, struct, enum, const), for
//         now: make it work first, narrow it in step 3. Do NOT put `pub` on struct fields
//         yet, except where the compiler says E0616 about a field that another module
//         needs (Vec2's x and y, Input's fields, Hit's fields, Player's pos and angle).
//      2. add  pub mod <name>;  to lib.rs.
//      3. in the new file, add `use crate::...;` lines until the file compiles.
//      4. in main.rs (it still holds the rest of the game), add
//         use raycast::<name>::{...};  for the items main.rs still uses.
//      5. CUT the module's test include (and its tests, if inline) out of main.rs and
//         paste it at the bottom of the new file, with the path of section 2.4:
//
//             #[cfg(test)]
//             #[path = "../tests/r5/vec_tests.rs"]
//             mod vec_tests;
//
//         (the R1 draw tests: keep their r1 path. Your own `mod dda_tests` goes to
//         raycast.rs together with cast_ray.)
//      6. cargo build, then cargo test. Fix, then the next module.
//  Special cases:
//      (c) map.rs also gets the test helper:
//              #[cfg(test)]
//              pub(crate) fn test_map(rows: &[&str]) -> Map { ... }
//          It is the helper that the R4 tests defined locally (copy its body from the
//          starter's old `mod dda_tests`). #[cfg(test)] = it exists only when testing, so
//          it is not in the finished library. pub(crate) = the tests of the OTHER
//          modules (player, raycast, render, minimap) call it as crate::map::test_map.
//          It must exist before the map tests compile.
//      (d) held_keys needs Window: that is why window moved first.
//      (g) in render.rs add the line  pub mod minimap;  and create lessons/render/minimap.rs
//          from BLOCK A of lessons/r5/provided/r5_starter.rs (TODO-4 is in it; its two tests
//          fail with "not yet implemented" until you do it). render.rs STAYS lessons/render.rs;
//          only its child goes in the folder.
//      (h) create lessons/game.rs from BLOCK B of the starter (TODO-3 is in it). Add
//          `pub mod game;` to lib.rs. Do NOT write its bodies yet (step 4).
//      (i) main.rs ends up with only SCALE, main and its `use raycast::...` lines: it may
//          still call things the old way until step 4, that is fine.
//
//  HINT 1 (only read if stuck): the compiler's `help: consider importing ...` lines give
//         you the exact `use` to add. Copy them.
//  HINT 2: inside the library, paths start with `crate::` (use crate::vec2::Vec2;); in
//         main.rs they start with the crate name (use raycast::vec2::Vec2;).
//  HINT 3: a test file starts with `use super::*;`: that is the module that INCLUDES it,
//         so it sees its items. The extra items it needs from other modules are imported
//         by `use crate::...` lines inside the test file already (read its top).
//
//  Check (after the last module): cargo build   Expected: builds, with warnings about
//          unused things in the stubs and about unused imports (expected until step 4).
//          cargo test --lib    Expected: 64 passed, 2 FAILED (the two minimap tests,
//          "not yet implemented").
//
//  Then add to Cargo.toml (below [lib]):
//
//          [[test]]
//          name = "public_api"
//          path = "tests/r5/public_api.rs"
//
//  Check:  cargo test --test public_api     Expected: 1 passed.
//          (Before the split this file does not compile: "unresolved import `raycast`".)
//
//  ===== STEP 3: TODO-2 VISIBILITY, FROM THE ERRORS (on purpose) =====
//
//  Part 1, three experiments. Do them one at a time, read the message, then undo.
//    (a) In main.rs add the line   raycast::draw::clip_span(0, 5, 320);
//        First make clip_span `pub(crate)` in draw.rs. Expected:
//            error[E0603]: function `clip_span` is private
//        Write a comment (in main.rs, then delete both) explaining in your words why
//        render.rs and draw.rs may call it, but main.rs may not.
//    (b) In render.rs temporarily write  let _ = map.tiles.len();   Expected:
//            error[E0616]: field `tiles` of struct `Map` is private
//        (Map's fields have no `pub`, see step 2.) The outside must use map.tile(x, y).
//    (c) In main.rs temporarily write  game.player.pos  (with Game's fields private).
//        Expected:  error[E0616]: field `player` of struct `Game` is private
//        with `help: a method `player` also exists`.
//  Part 2, apply every decision of section 2.3. Make Player's fields private again
//  (if you had opened them in step 2): the compiler lists every place that read `player.pos` / `player.angle` from OUTSIDE
//  player.rs (render, the tests of other modules): replace them with the getters
//  pos() and angle(). Add those two getters to player.rs.
//
//  Check:  cargo build            Expected: builds.
//          cargo test --lib       Expected: 64 passed, 2 failed (minimap), as before.
//          cargo test --test public_api     Expected: 1 passed.
//
//  ===== STEP 4: TODO-3 Game AND THE THIN main (~40 lines moved, ~10 new) =====
//
//      pub fn Game::new(map: Map) -> Game
//      pub fn update(&mut self, keys: &[Key], dt: f64)
//      pub fn draw(&self, pixels: &mut [u32])
//
//  The block above each stub in game.rs has HOW TO APPROACH IT and HINT 1/2/3.
//  Every local variable that main kept between frames (map, player, view, the toggles)
//  is a field now. `update` is the logic of one frame, `draw` the drawing.
//
//  Then cut main down. It keeps ONLY: SCALE; open the window; the pixel buffer;
//  `let mut game = Game::new(Map::from_rows(&LEVEL1));`; the timing (`last`, dt); and in
//  the loop: held_keys, the Escape check, game.update(&keys, dt), game.draw(&mut pixels),
//  and `if !window.frame(&pixels) { break; }`. (If main printed the wall count of R3,
//  keep that line.) Roughly 25 lines.
//
//  Add to Cargo.toml:
//
//          [[test]]
//          name = "game"
//          path = "tests/r5/game.rs"
//
//  Check:  cargo test --test game     Expected: 4 passed.
//          cargo test --lib           Expected: 64 passed, 2 failed (minimap).
//          Do NOT cargo run yet: the mini-map is ON at the start and draw_minimap still
//          says todo!() (step 5).
//
//  ===== STEP 5: TODO-4 draw_minimap (~20 lines) =====
//
//      pub fn draw_minimap(pixels: &mut [u32], map: &Map, player: &Player)
//
//  In lessons/render/minimap.rs. The block above the stub has the exact rules, HOW TO
//  APPROACH IT and HINT 1/2/3. The mini-map must stay inside its box for ANY map size
//  (the test uses a 40 x 30 map, bigger than the box).
//
//  Check:  cargo test minimap     Expected: 2 passed (minimap_stays_in_box,
//          minimap_marks_player).
//          cargo run              Expected: the 3D view with a small red-dotted map in the
//          top-left corner. Walk: the dot moves. Tab hides and shows it. M shows the
//          top-down map (no mini-map there) and back.
//
//  ===== STEP 6: TODO-5 DOCUMENTATION =====
//
//  (a) In lib.rs add  #![deny(missing_docs)]  below the other two lines. The build now
//      fails and LISTS every undocumented public item. Work through the list.
//  (b) `//!` at the top of lib.rs (one paragraph: what the crate is) and of every module
//      file. `///` on every pub item: functions, structs, fields, enum variants,
//      constants. One sentence of WHAT; a second one of WHY only when it is not obvious.
//      (window.rs: document whatever R0 left bare.)
//  (c) Two doc tests, in `# Examples` sections:
//          rgb:          assert_eq!(raycast::draw::rgb(255, 136, 0), 0xFF8800);
//          Vec2::length: a 3-4-5 triangle:  Vec2::new(3.0, 4.0).length() is 5.0
//      (doc tests see your crate from OUTSIDE: full paths, raycast::vec2::Vec2.)
//  (d) A `# Panics` section on Map::from_rows (when does it panic?) and on Window::frame
//      if yours panics on a wrong buffer length.
//  HINT 1 (only read if stuck): `#![deny(missing_docs)]` lists items one error at a time;
//         `cargo build 2>&1 | grep -A2 "missing documentation"` shows them compactly.
//  HINT 2: a good doc is short: "Packs red, green and blue into 0x00RRGGBB." A doc that
//         only repeats the signature is worse than none.
//  HINT 3: a doc test's code runs inside a hidden `fn main`, so  assert_eq!  lines are
//         all you need.
//
//  Check:  cargo build       Expected: builds under deny(missing_docs).
//          cargo test --doc  Expected: 2 passed.
//          cargo doc --no-deps --open     Expected: your docs in the browser: every module
//          is listed, and `clip_span` is NOT (it is pub(crate)).
//
//  ===== STEP 7: TODO-6 CLIPPY AND RUSTFMT =====
//
//      cargo clippy --all-targets -- -D warnings
//
//  Fix everything it reports, following each `help:` line. One lint is planted for you,
//  `LINT-1` in render/minimap.rs (the function `in_box`: both halves); the rest, if any,
//  are in YOUR code (often needless_range_loop, manual_range_contains, len_zero, from
//  r5_2). NO #[allow(...)]. Then
//
//      cargo fmt
//
//  Check:  cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//          Expected: no output from fmt, no clippy errors, every test passes.
//
//  ===== STEP 8: cargo run, the movement check, a review =====
//
//  Do the movement check of section 5. Then tell Claude in the chat: Claude reviews
//  the split: things that are `pub` only because a test needed them (use pub(crate), or
//  keep them private), `use super::super::...` chains (use crate::), glob imports outside
//  tests, and doc comments that only repeat the signature.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 3 (a), (b) and (c): E0603 and E0616, as described there.
//  (2) Step 3: make `Map::at` private (it already is) and call map.at(0) from main.rs:
//          error[E0624]: method `at` is private
//      A private METHOD has its own code, E0624, different from a private field.
//  (3) In lib.rs, comment out the line  pub mod vec2;  and run cargo build:
//          error[E0432]: unresolved import `crate::vec2`   (every file that uses it)
//      A file that no `mod` line mentions does not exist for the compiler. Undo it.
//  (4) Rename render/minimap.rs to render/minimap2.rs and run cargo build:
//          error[E0583]: file not found for module `minimap`
//      Undo it.
//  (5) Put  #[allow(clippy::manual_range_contains)]  above in_box and run clippy: quiet.
//      Why is that the WRONG fix here? (Section 6, question 4.) Remove it, fix the code.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        every test passes: 66 unit tests in the library (64 from before + 2 minimap),
//        4 in `game`, 1 in `public_api`, and 2 doc tests.
//    cargo run
//        MOVEMENT CHECK: everything from R4 works unchanged: the 3D view, W/S walk, A/D
//        strafe, the arrows turn, Space sprints, walls stop you and let you slide, M
//        switches to the top-down map and back (once per press). New: the mini-map in the
//        top-left with a RED DOT that moves in step with you as you walk (the dot has no
//        direction line). Tab hides and shows the mini-map, once per press. The mini-map never draws outside its box. Escape quits;
//        `echo $?` prints 0.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        no output from fmt, no clippy errors, every test passes. (The lesson programs may
//        warn about warm-ups you have not done: those are not yours.)
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. render.rs can call `clip_span` (through draw) but main.rs can't. Why? What are
//       the two crates, and which lines of Cargo.toml say that they exist?
//    2. Why does `test_map` have BOTH #[cfg(test)] and pub(crate)? What would break with
//       only one of them?
//    3. What would have to change if `Map`'s fields had been `pub` and you later switched
//       `tiles` from a Vec<Tile> to a 2D array? And now, with the fields private?
//    4. Why is #[allow(clippy::...)] the wrong answer to LINT-1, when the code works?
//    5. The doc test of `rgb` calls raycast::draw::rgb with the full path. What does that
//       tell you about which items must be `pub`?
// =====================================================================================
