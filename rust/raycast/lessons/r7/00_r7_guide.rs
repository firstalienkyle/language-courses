// =====================================================================================
//  R7 GUIDE: TEXTURES (brick, stone and wood walls, F12 screenshots, a ray iterator)
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the three lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  Until now every wall was one flat colour. Now a wall is a PICTURE:
//
//      cargo run                          level1.txt, with textured walls
//      cargo run -- lessons/assets/level2.txt
//                                         the bigger level: stone (#), brick (%) and wood (=)
//
//  - Stone `#`, brick `%` and wood `=` each have their own 64 x 64 picture, taken from ONE
//    file: lessons/assets/walls.ppm (64 wide, 192 tall: three pictures stacked).
//  - Faces seen from the side (north / south faces) are darker, as in R4.
//  - The brick has a white letter F on it. From EVERY side it must read as an F, never
//    as a mirror image. That is how you check your tex_u (TODO-5).
//  - F12 saves what is on the screen as ~/Desktop/raycast-screenshot-1.ppm (then -2, -3,
//    ...) and prints its path. Preview opens it, and it matches the screen.
//  - At start the program prints the level size and wall count: `level: 20x12, 96 walls`.
//  - Everything of R6 still works: bad maps and bad arguments give ONE line and exit
//    code 1, with no window. A missing or broken walls.ppm does the same:
//        error: .../lessons/assets/walls.ppm: No such file or directory (os error 2)
//
//  In C M9 you did textures too: ppm_save, texture_load_ppm, tex_x, mirrored faces,
//  draw_textured_column. The JOB is the same and is not taught again. What is NEW is
//  Rust:
//
//    a. lessons/r7/r7_1_closures_and_iterators.rs      closures; map, filter, zip, skip,
//                                                      step_by, collect, chunks_exact
//    b. lessons/r7/r7_2_iterator_trait_and_generics.rs  writing your own Iterator;
//                                                      generics and trait bounds
//    c. lessons/r7/r7_3_lifetimes.rs                   `'a`: borrowed views and structs
//                                                      that hold references
//
//  Do them in order (each says how to run it), then section 3. At the end, section 5
//  (the checks) and tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 WHAT DIFFERS FROM C M9
//        - The PPM header may contain `#` comments and any white space. C M9 refused
//          comments. read_header (given) does it; you parse the pixels.
//        - A PPM problem is a value, PpmError, with a message and exact byte counts
//          ("expected 12 bytes, found 9"), not a `false`.
//        - Textures are a TRAIT (Texture), so the renderer does not care whether it draws
//          from an Image, a borrowed part of one (TextureView) or a computed Checker.
//        - The atlas is stacked VERTICALLY: each 64 x 64 tile is one contiguous run of
//          pixels, so a tile is a sub-slice `&pixels[a..b]`, and a TextureView borrows it
//          with no copy. (If the tiles were side by side, each row of a tile would be
//          in a different place and a view could not be a single slice.)
//
//  2.2 ITERATORS (r7_1). The loops of C become chains: three bytes at a time
//      (`chunks_exact(3).map(...).collect()`), counting walls (`filter(...).count()`),
//      walking one screen column (`iter_mut().skip().step_by(WIDTH).zip(...)`), and the
//      DDA stopping at the first wall (`take_while(...).find_map(...)`).
//
//  2.3 YOUR OWN ITERATOR (r7_2). The DDA loop of R4 becomes RaySteps: a struct holding the
//      loop's variables, with a `next` method. It borrows the map: `RaySteps<'a>`.
//
//  2.4 GENERICS (r7_2). `sample<T: Texture>` and `draw_textured_column<T: Texture>` are
//      written ONCE and compiled once per texture type. No `void *`, no run-time cost.
//
//  2.5 LIFETIMES (r7_3). `TextureView<'a>` holds a `&'a [u32]`. You break it on purpose
//      twice (E0106, E0597) and read what the compiler says.
//
//  2.6 WHAT CHANGES IN YOUR PROJECT
//
//        lessons/assets/walls.ppm   NEW   copied from lessons/r7/provided/walls.ppm
//        lessons/texture.rs         NEW   Texture, Image, TextureView, Checker, sample
//        lessons/ppm.rs             NEW   PpmError, parse_ppm, load_ppm, encode_ppm,
//                                         next_screenshot_path
//        lessons/resources.rs       NEW   Resources (ready-made)
//        lessons/raycast.rs         + Step, RaySteps; cast_ray rewritten as a chain
//        lessons/render.rs          + tex_u, draw_textured_column, wall_count;
//                                   render_3d gets a `walls: &Image` parameter
//        lessons/map.rs             + Map::tiles, WallKind::atlas_index (ready-made)
//        lessons/error.rs           + GameError::Texture (ready-made)
//        lessons/game.rs            Game::new(map, resources); keeps the Resources
//        lessons/main.rs            loads Resources, prints the wall count, F12
//        lessons/lib.rs             + pub mod ppm; pub mod resources; pub mod texture;
//
//      The ready-made code and all the stubs are in lessons/r7/provided/r7_starter.rs
//      (BLOCKS A to G). Same way of working as in R5 and R6.
//
//  2.7 THE TESTS. They are in tests/r7/. What changes from R6:
//
//        - tests/r7/raycast_tests.rs, render_tests.rs, error_tests.rs REPLACE the r6 copies
//          (the same tests, plus new ones; render_3d tests use the placeholder atlas).
//        - tests/r7/game.rs and public_api.rs REPLACE the r6 copies (Game::new has a
//          second argument).
//        - NEW: texture_tests.rs (9), ppm_tests.rs (13), resources_tests.rs (3), included from
//          texture.rs, ppm.rs and resources.rs. Small test files are in tests/r7/ppm/.
//
//      The R6 map_tests.rs, cli_tests.rs, map_files.rs and cli.rs, and the R5 vec / player /
//      minimap tests, stay where they are.
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: baseline, assets, and room for the new code (no new logic yet) =====
//
//  (a) cargo test 2>&1 | grep "test result"     Write the numbers down (R6: 86 unit tests,
//      `game` 4, `public_api` 1, `map_files` 10, `cli` 3, 2 doc tests). Back up what you
//      will change (you keep your R4 DDA in the backup, you will compare with it):
//          cp lessons/raycast.rs ~/Desktop/code/rust/raycast_r6_backup.rs
//  (b) THE ATLAS:
//          cp lessons/r7/provided/walls.ppm lessons/assets/walls.ppm
//          file lessons/assets/walls.ppm
//      Expected: `Netpbm image data, size = 64 x 192, rawbits, pixmap`.
//          open lessons/assets/walls.ppm          (Preview shows three pictures)
//      Open the file in a text editor too (or `head -c 15 lessons/assets/walls.ppm`): you
//      see `P6`, `64 192`, `255`, and then garbage. That is the whole format.
//      Make your level use all three kinds: put a few `%` and `=` in lessons/assets/level1.txt
//      in place of `#` (any tiles; the border can have them too: the map stays closed).
//  (c) NEW FILES from lessons/r7/provided/r7_starter.rs: BLOCK A -> lessons/texture.rs,
//      BLOCK B -> lessons/ppm.rs, BLOCK C -> lessons/resources.rs. Copy exactly what the
//      block says (it starts below its title and ends above the next one).
//      BLOCK F: its three small additions (map.rs, error.rs, lib.rs).
//  (d) BLOCK D into raycast.rs and BLOCK E into render.rs (the stubs and the `use` lines),
//      and in both files change the test include from tests/r6/ to tests/r7/. Do the same in
//      error.rs (tests/r7/error_tests.rs). In render.rs change the SIGNATURE of render_3d to
//      `render_3d(pixels, map, player, walls: &Image)` and leave its body as it is for now
//      (the new parameter is unused: the compiler warns, fine).
//  (e) GAME AND MAIN, only the plumbing:
//        - game.rs: Game gets a field `resources: Resources`; `Game::new(map, resources)`
//          stores it; `Game::draw` passes `&self.resources.walls` as the new argument of
//          render_3d. (BLOCK G, points 1 and 3.)
//        - main.rs: in `run`, after the map loads and BEFORE the window opens, add
//              let resources = Resources::load(Path::new(ASSETS_DIR))?;
//          and pass `resources` to Game::new. (The wall count and F12 come in TODO-6.)
//  (f) Cargo.toml: change the paths of the game and public_api tables from tests/r6/ to
//      tests/r7/. (The map_files and cli tables stay.)
//
//  Check:  cargo build     Expected: builds, with warnings (unused variables and
//          imports, dead code). Fix the errors with the `help:` lines first.
//          cargo test --lib 2>&1 | grep "test result"
//          Expected: 128 tests (86 + 42 new), many FAILED with "not yet implemented". The
//          R6 tests of map, cli, vec, player and the DDA still pass; the render_3d tests
//          fail until TODO-5 because they now expect textures.
//
//  ===== STEP 2: TODO-1 TextureView and the Texture impls (~35 lines) =====
//
//  Everything you need is in the comment blocks in texture.rs (HOW TO APPROACH IT and
//  HINT 1/2/3). Order: TextureView::new and ::pixels, Image::view, the three `impl
//  Texture`, Image::tile_view.
//
//  FIRST, ON PURPOSE. Before you write anything, break the struct. In texture.rs delete
//  the `<'a>` after `TextureView` in the struct line, and the `'a` in `pixels: &'a [u32]`,
//  and build. Expected (trimmed), three errors; read the first:
//
//      error[E0106]: missing lifetime specifier
//        |     pixels: &[u32],
//        |             ^ expected named lifetime parameter
//      help: consider introducing a named lifetime parameter
//        | pub struct TextureView<'a> { ... pixels: &'a [u32],
//      error[E0107]: struct takes 0 lifetime arguments but 1 lifetime argument was supplied
//
//  A struct that holds a reference must say how long the reference is valid. Put the `'a`s
//  back. (r7_3 explains it.)
//
//  THEN write the code. THEN, ON PURPOSE AGAIN, add this test at the bottom of texture.rs
//  (outside the included module) and run `cargo test --lib scratch_dangling`:
//
//      #[cfg(test)]
//      #[test]
//      fn scratch_dangling() {
//          let v;
//          {
//              let img = Image::new(1, 1, vec![7]);
//              v = img.view();
//          }
//          assert_eq!(v.texel(0, 0), 7);
//      }
//
//  Expected:
//      error[E0597]: `img` does not live long enough
//        |         let img = Image::new(1, 1, vec![7]);
//        |             --- binding `img` declared here
//        |         v = img.view();
//        |             ^^^ borrowed value does not live long enough
//        |     }
//        |     - `img` dropped here while still borrowed
//        |     assert_eq!(v.texel(0, 0), 7);
//        |                ------------- borrow later used here
//  The view is just a pointer into the image's Vec. In C this compiles and reads freed
//  memory. Delete the test, and write in a comment above `tile_view` two sentences: what
//  is borrowed, who owns it, and what the C version of this bug is called.
//
//  Check:  cargo test --lib texture::     Expected: 6 of the 9 texture tests pass. The 3 that wait
//          (`sample_wraps_and_clamps`, `sample_never_goes_out_of_range`, `sample_is_generic`)
//          need TODO-2.
//
//  ===== STEP 3: TODO-2 sample (~5 lines) =====
//
//  The block above `sample` in texture.rs has the approach and three hints. The trap is the
//  edge: write down on paper what `rem_euclid` gives for -1e-17 BEFORE you code.
//
//  Check:  cargo test --lib texture::     Expected: 9 passed.
//          cargo test --test public_api    (it still fails to build: ppm and raycast items
//          are not done yet. That is fine.)
//
//  ===== STEP 4: TODO-3 parse_ppm, load_ppm, encode_ppm (~15 lines) =====
//
//  Add `use std::fs;` to ppm.rs when load_ppm needs it. Read `read_header` first: it is
//  the same kind of loop as your map parser of R6, with a position that moves forward.
//  Two chains in this step: bytes -> pixels (`chunks_exact(3)`, r7_1 W2) and pixels ->
//  bytes (`flat_map`).
//
//  Check:  cargo test --lib ppm::     Expected: 12 passed. The 13th, `screenshot_path_counts_up`,
//          waits for TODO-6. (`load_walls_atlas` needs your copy of walls.ppm: step 1b.)
//          cargo test --lib resources::     Expected: 3 passed.
//
//  ===== STEP 5: TODO-4 RaySteps and cast_ray as a chain (~25 lines) =====
//
//  THE HEART OF THE STEP. Read r7_2 first (the Countdown and Stride iterators). The block
//  above `impl Iterator for RaySteps` and the block above the new `cast_ray` in raycast.rs
//  (BLOCK D of the starter) have the details.
//
//  HOW TO APPROACH IT, in two goes:
//    1. `next` only. Run `cargo test ray_steps`. Five tests, each with a map drawn in the
//       comment; look at the east and the west one first.
//    2. Then the NEW cast_ray, written as a chain. Move your old R4 cast_ray into a scratch
//       file first. Every cast_ray test of R4 and R6 must pass UNCHANGED against the new
//       version: that is how you know the rewrite changed nothing.
//
//  Before you type: on paper, run `next` three times for the ray from (1.5, 1.5) with
//  dir (1, 1) on a big room. Which of side_dist.x and side_dist.y is smaller each time?
//  (They are tied at first; the tests accept either axis.)
//
//  HINT 1 (only read if stuck): the state that was in local variables is in `self`.
//         Every `side_dist_x` of your R4 code is `self.side_dist.x` now.
//  HINT 2: `next` has NO loop. One call is one pass of your R4 loop body.
//  HINT 3: in cast_ray, `take_while` and `find_map` each take a closure; the closure of
//         find_map returns `Option<Hit>`. If rustc complains about a type, put the type
//         on a `let`: `let hit: Option<Hit> = ...;`.
//
//  Check:  cargo test --lib raycast::     Expected: all pass: the 11 of raycast_tests (5 from R6 +
//          6 new) and your own R4 DDA tests.
//
//  ===== STEP 6: TODO-5 tex_u and draw_textured_column (~25 lines) =====
//
//  The blocks above the two functions in render.rs have the details. Write tex_u first
//  (four lines, four test cases in the comment), then the column in the four stages of
//  its HOW TO APPROACH IT.
//
//  Then render_3d: where it painted the slice with one colour, it now asks the atlas for
//  `walls.tile_view(hit.kind.atlas_index())` and calls draw_textured_column. Think about
//  the `None` case and write the one-line answer in a comment (see the starter).
//
//  Check:  cargo test --lib tex_u            Expected: 1 passed.
//          cargo test --lib textured         Expected: 6 passed.
//          cargo test --lib render::         Expected: all render tests pass (the 15 of render_tests).
//          cargo run
//          You see textured walls. Walk around a wall corner and look at the brick F: it
//          must read the same from every side. If it is mirrored on two of the four sides,
//          tex_u has a `<` where it needs a `>`.
//
//  ===== STEP 7: TODO-6 wall_count, next_screenshot_path, F12 (~15 lines) =====
//
//  wall_count (render.rs): ONE chain over map.tiles(). In main.rs print the level line
//  before Game::new. next_screenshot_path (ppm.rs): an endless range and `find`. Then F12 in
//  the game loop (BLOCK G, point 4): an edge, `encode_ppm`, `fs::write`, a `match` on the
//  result (a failed screenshot must not end the game: say why in a comment).
//
//  Check:  cargo test --lib wall_count      Expected: 1 passed.
//          cargo test --lib screenshot      Expected: 1 passed.
//          cargo test --lib ppm::             Expected: 13 passed.
//          cargo test
//          Expected: everything passes: 128 unit tests, `game` 5, `public_api` 2,
//          `map_files` 10, `cli` 3, and the 2 doc tests.
//          cargo run, press F12 twice: two files on your Desktop. `open` them: they show
//          exactly what was on the screen. (The map overlay of Tab is in them too.)
//          Do the MOVEMENT CHECK of section 5.
//
//  ===== STEP 8: fmt, clippy, review =====
//
//      cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//
//  Expected: nothing from fmt, no clippy errors, every test passes. Typical clippy messages
//  here: `needless_range_loop` (a `for i in 0..v.len()` that an iterator replaces),
//  `manual_filter_map`, `map_clone` (`.map(|x| *x)` is `.copied()`), `needless_collect`
//  (a `collect` into a Vec that you only iterate again). Follow each `help:` line.
//  NO #[allow(...)].
//  Then tell Claude in the chat: Claude reviews the step. It looks for a `.collect()` into
//  a Vec that is only iterated again, `.clone()` of atlas pixels (a TextureView exists so
//  that you never copy them), index arithmetic inside an iterator chain where an adaptor
//  fits, `dyn Texture` where a generic is enough (save that for R8), and `unwrap()` outside
//  tests.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 2: E0106 and E0597, as described there.
//  (2) In texture.rs write `impl Texture for TextureView {` (no `<'_>`):
//          error[E0726]: implicit elided lifetime not allowed here
//          help: indicate the anonymous lifetime: `TextureView<'_>`
//  (3) In `sample`, replace `T: Texture` by nothing (`fn sample<T>(tex: &T, ...)`):
//          error[E0599]: no method named `width` found for reference `&T` in the current scope
//            = help: items from traits can only be used if the type parameter is bounded
//                    by the trait
//          help: ... perhaps you need to restrict type parameter `T` with it: `T: Texture`
//      Inside a generic function you may only use what the bound promises (r7_2).
//  (4) In RaySteps::next, forget the `Some(...)` around the Step:
//          error[E0308]: mismatched types
//            |     ... expected `Option<Step>`, found `Step`
//          help: try wrapping the expression in `Some`
//  (5) The iterator borrows the map. In a scratch test write
//          let steps;
//          { let m = test_map(&["#####", "#P..#", "#####"]);
//            steps = RaySteps::new(&m, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)); }
//          assert_eq!(steps.count(), 3);
//      Expected: error[E0597]: `m` does not live long enough: the same lesson as step 2,
//      now for `RaySteps<'a>`. Delete the test.
//  (6) Back up lessons/assets/walls.ppm, then `printf 'P3' > lessons/assets/walls.ppm` and
//      `cargo run`: no window, one line:
//          error: .../lessons/assets/walls.ppm: not a binary PPM (expected 'P6')
//      and `echo $?` prints 1. Restore the file. Then `mv` it away entirely: the message
//      ends with `No such file or directory (os error 2)`.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        128 unit tests, `game` 5, `public_api` 2, `map_files` 10, `cli` 3, and the 2 doc
//        tests. (If your numbers differ by your own extra tests: fine.)
//    cargo run
//        MOVEMENT CHECK: textured walls (stone `#`, brick `%`, wood `=`), the darker north
//        and south faces, W/S walk, A/D strafe, the arrows turn, Space sprints, walls stop
//        you and let you slide, M switches to the top-down map and back (once per press), Tab
//        hides and shows the mini-map. Smoothness as in R6 (no visible slowdown). F12 writes
//        ~/Desktop/raycast-screenshot-1.ppm (then -2, ...) and prints its path; Preview shows
//        the same picture as the window. The brick F reads right from all four sides.
//        Escape quits and `echo $?` prints 0.
//    cargo run -- lessons/assets/level2.txt
//        The same, on the bigger level.
//    cargo run -- tests/r6/maps/bad-tile.txt;  echo $?
//        still one line and exit code 1, no window (R6).
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        clean. (The lesson programs may warn about warm-ups you have not done.)
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. `tile_view` returns Option<TextureView<'_>>. What does the compiler stop you from
//       doing with the view after the Image is dropped, and what was the C name of that bug?
//    2. `sample` is generic. How many machine-code versions of it does your program contain,
//       and why is that not slow? (What would a `&dyn Texture` cost instead?)
//    3. Why is the atlas stacked VERTICALLY? What would `tile_view` need if the three tiles
//       were side by side?
//    4. `RaySteps::next` does not check for walls, but `cast_ray` does. What does that make
//       possible that your R4 loop could not do? (Think of `take`, `nth`, and a second use
//       of the same stepper, for example sprites in R8.)
//    5. In F12, why is a failed `fs::write` a message while a failed Resources::load in
//       `run` ends the program?
//    6. `draw_textured_column` computes v from the UNCLIPPED slice height. Describe, in one
//       sentence, what you would see on screen next to a wall if it used the clipped height.
// =====================================================================================
