// =====================================================================================
//  R8 GUIDE: ENTITIES (barrels, coins and guards, hidden correctly behind walls)
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the three lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  The world gets inhabitants. Three kinds, each with its own behaviour:
//
//      b  BARREL   stands still. Nothing else.
//      c  COIN     disappears when you walk over it. The console prints  coin 2/5
//      g  GUARD    patrols back and forth. Come within 3 tiles and it raises the ALARM:
//                  then ALL guards chase you. A guard that reaches you sends you back to the
//                  start: the console prints  caught! back to start
//
//      cargo run -- lessons/assets/level2.txt      the level with 3 barrels, 5 coins, 2 guards
//
//  - They are drawn as SPRITES: flat pictures that always face you, smaller when far away.
//    Magenta (0xFF00FF) in a picture is see-through. A sprite is hidden behind a wall, and
//    a nearer sprite covers a farther one.
//  - At start the program prints  entities: 3 barrel, 5 coin, 2 guard  (sorted by name).
//  - A sprite whose picture is missing is drawn as a yellow-black checker (it never
//    crashes the game).
//  - Everything of R7 still works (textures, F12, bad maps: one line and exit code 1).
//
//  In C M11 you did sprites too: the projection, the depth buffer (zbuf), sorting far to
//  near, a transparent colour. The JOB is the same and is not taught again. What is NEW
//  is Rust:
//
//    a. lessons/r8/r8_1_trait_objects.rs         `dyn Trait` and `Box<dyn Trait>`: one list
//                                                for barrels, coins and guards (C M10's table
//                                                of function pointers, made by the compiler)
//    b. lessons/r8/r8_2_hashmap_and_sorting.rs   HashMap (sprites by name, `census`) and
//                                                `sort_by` with `total_cmp` for `f64`
//    c. lessons/r8/r8_3_rc_and_refcell.rs        Rc and RefCell, and why the game does NOT
//                                                use them (context passing instead)
//
//  Do them in order (each says how to run it), then section 3. At the end, section 5
//  (the checks) and tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 TRAIT OBJECTS (r8_1). `trait Entity` says what every entity can do: `pos`, `sprite`,
//      `kind_name`, `update`. The game keeps `Vec<Box<dyn Entity>>`: each `Box` points to a
//      Barrel, a Coin or a Guard, and `e.update(..)` finds the right code at run time.
//      R7 used GENERICS (`sample<T: Texture>`): one type per call, no run-time lookup.
//      Here the list holds MIXED types, so `dyn` is the tool. `draw_sprite<T: Texture>`
//      stays generic (hot loop: every pixel), and is called with an Image AND with the
//      MISSING checker: both worlds in one module.
//
//  2.2 CONTEXT PASSING. Entities never hold a reference to the game or to each other. On
//      every update the game hands each one a READ-ONLY `World` (the map and the player's
//      position) and a `&mut Shared` (alarm, coins, caught). That is how "one guard sees
//      you and ALL guards chase" works without sharing pointers. r8_3 teaches the other
//      way (`Rc<RefCell<..>>`) and why the game does not use it: it can panic at run
//      time and it cannot go to R9's threads.
//
//  2.3 HASHMAP AND SORTING (r8_2). `Resources::sprites` is a `HashMap<String, Image>`,
//      found by `entity.sprite()` ("coin"). `census` counts kinds with `entry`.
//      The draw list is sorted far to near with `sort_by(|a, b| b.dist_sq.total_cmp(..))`:
//      `total_cmp`, never `partial_cmp(..).unwrap()` (a NaN would crash the game).
//
//  2.4 WHAT DIFFERS FROM C M11
//        - The sprite name is a STRING key in a HashMap, not an array index. A name that is
//          missing gives a fallback picture (`Option` from `get`), not a crash.
//        - Behaviour is a TRAIT, not a function pointer you store by hand.
//        - Removing a collected coin is `retain_mut`: one pass that updates AND removes.
//          No index juggling, no "swap with the last one" bug.
//        - `draw_sprite` clips with the `clip_span` of R1: a sprite half off the screen
//          draws its visible half and never indexes out of range.
//
//  2.5 WHAT CHANGES IN YOUR PROJECT
//
//        lessons/assets/sprites/*.ppm  NEW   barrel.ppm, coin.ppm, guard.ppm (32 x 32)
//        lessons/assets/level2.txt     REPLACED by the version with b, c, g
//        lessons/entity.rs             NEW   Entity, World, Shared, Action, Barrel, Coin,
//                                            Guard, spawn, census
//        lessons/render/sprites.rs     NEW   SpriteDraw, project (ready-made), sprite_draws,
//                                            sort_far_to_near, draw_sprite, draw_sprites
//        lessons/resources.rs          REPLACED: + sprites, SPRITE_NAMES, load_sprites
//        lessons/map.rs                + SpawnKind, Spawn, Map::spawns; parse_map reads b c g
//        lessons/render.rs             + `pub mod sprites;`; render_3d fills a zbuf
//        lessons/game.rs               + entities, shared, total_coins; update; draw
//        lessons/lib.rs                + pub mod entity;
//        lessons/main.rs               prints the census
//
//      The ready-made code and all the stubs are in lessons/r8/provided/r8_starter.rs
//      (BLOCKS A to F). Same way of working as in R5 to R7.
//
//  2.6 THE TESTS. They are in tests/r8/:
//
//        entity_tests.rs (9)      included at the bottom of entity.rs
//        spawn_tests.rs (5)       included at the bottom of map.rs (R6's map_tests stay)
//        sprites_tests.rs (18)    included at the bottom of render/sprites.rs
//        resources_tests.rs (6)   REPLACES the R7 include in resources.rs (+3 tests)
//        render_tests.rs          REPLACES the R7 include in render.rs (+2: the zbuf)
//        public_api.rs (4)        REPLACES the R7 file (the [[test]] path changes)
//        entities.rs (4)          NEW integration test: the real Game, no window
//
//      tests/r7/game.rs stays as it is (Game::new did not change its arguments).
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: baseline, assets, and room for the new code (no new logic yet) =====
//
//  (a) cargo test 2>&1 | grep "test result"     Write the numbers down (R7: 128 unit tests,
//      `game` 5, `public_api` 2, `map_files` 10, `cli` 3, 2 doc tests).
//  (b) THE PICTURES AND THE LEVEL:
//          mkdir -p lessons/assets/sprites
//          cp lessons/r8/provided/barrel.ppm lessons/r8/provided/coin.ppm \
//             lessons/r8/provided/guard.ppm lessons/assets/sprites/
//          cp lessons/r8/provided/level2.txt lessons/assets/level2.txt
//          file lessons/assets/sprites/coin.ppm
//      Expected: `Netpbm image data, size = 32 x 32, rawbits, pixmap`.
//          open lessons/assets/sprites/guard.ppm
//      Preview shows a guard on a MAGENTA background. In the game the magenta is see-through.
//      Look at lessons/assets/level2.txt: the same map as before, with b, c and g standing
//      on floor tiles.
//  (c) NEW FILES from lessons/r8/provided/r8_starter.rs: BLOCK A -> lessons/entity.rs,
//      BLOCK B -> lessons/render/sprites.rs, BLOCK C -> lessons/resources.rs (it REPLACES the
//      R7 file: keep a copy of the old one if you like, nothing in it is yours).
//      Copy exactly what the block says (it starts below its title and ends above the next one).
//  (d) INTO YOUR FILES: BLOCK D (the types and the accessor into map.rs; the field of Map; the
//      test include), BLOCK E (render.rs: `pub mod sprites;` and the test include now says
//      tests/r8/; leave the zbuf for step 3), BLOCK F (game.rs: the fields, the `use`
//      lines, the PROVIDED parts of `new` and `draw`, and the three accessors; lib.rs: one
//      line; main.rs: the census print). Leave Game::update alone for now (TODO-5).
//  (e) Cargo.toml: change the path of the public_api test from tests/r7/ to tests/r8/, and
//      add the new integration test:
//          [[test]]
//          name = "entities"
//          path = "tests/r8/entities.rs"
//
//  Check:  cargo build     Expected: builds, with warnings (unused variables, imports and
//          dead code). Fix the errors with the `help:` lines first. Most likely errors: a
//          missing `use` line; `render_3d` called with the old arguments in game.rs
//          (the signature changes in step 3: for now pass `&mut zbuf` as BLOCK F says, and
//          let the compiler tell you what is still missing).
//          cargo test --lib 2>&1 | grep "test result"
//          Expected: R7's count + 37 tests, many FAILED with "not yet implemented". The
//          two `project` tests of sprites_tests already PASS (project is ready-made).
//
//  ===== STEP 2: TODO-1 spawn characters in parse_map (~6 lines) =====
//
//  The block in map.rs has the approach and three hints. The map file format grows by
//  three characters, each standing on floor. Everything else of R6 must stay as it is.
//
//  Check:  cargo test --lib spawn_tests      Expected: 5 passed.
//          cargo test --lib map_tests        Expected: still all pass (the R6 rules).
//
//  ===== STEP 3: the depth buffer in render_3d (~3 lines, no TODO number) =====
//
//  BLOCK E (3) says what to do: a new second parameter `zbuf: &mut [f64]`, one value per
//  screen column: the wall's distance, or f64::INFINITY where the ray hit nothing. Then
//  fix the call in game.rs (your `Game::draw` already allocates the buffer, BLOCK F).
//
//  Check:  cargo test --lib render::render_tests     Expected: all pass (17: the 15 of R7,
//          and `render_3d_fills_zbuf`, `render_3d_zbuf_is_infinity_where_no_wall_is_hit`).
//
//  ===== STEP 4: TODO-4 load_sprites (~8 lines) =====
//
//  (Before the entities, because it is short, and after it `cargo run` can load the pictures.)
//  The block above `load_sprites` in resources.rs has the approach. Look at `Resources::load`
//  just above it: the error handling is the same four lines.
//
//  Check:  cargo test --lib resources_tests     Expected: 6 passed (they need your R7
//          `load_ppm` and the files of step 1b).
//
//  ===== STEP 5: TODO-2 `impl Entity` for Barrel, Coin, Guard (~45 lines) =====
//
//  FIRST, ON PURPOSE. In entity.rs add this line to the trait Entity:
//
//          fn draw_with<T: Texture>(&self, t: &T);
//
//  (and `use crate::texture::Texture;` at the top). Build. Expected (trimmed):
//
//      error[E0038]: the trait `Entity` is not dyn compatible
//        |     ... Box<dyn Entity>
//        |             ^^^^^^^^^^ `Entity` is not dyn compatible
//        |     this trait is not dyn compatible...
//        |         fn draw_with<T: Texture>(&self, t: &T);
//        |            ^^^^^^^^^ ...because method `draw_with` has generic type parameters
//        = help: consider moving `draw_with` to another trait
//
//  A trait object needs ONE function pointer per method in its table; a generic method has
//  as many versions as there are types `T`. Remove the line again (r8_1, mistake 4).
//
//  THEN the code, in this order, with `cargo test --lib entity_tests` after each type:
//  Barrel (4 one-liners), Coin (one `if`), Guard (the work). The comment block above the
//  impls has the five steps of the Guard.
//
//  HOW TO APPROACH THE GUARD, in three goes:
//    1. steps 1-3 of its `update` (the distance, the alarm, the catch). Run
//       `cargo test --lib guard_catches`.
//    2. PATROL. On paper: the corridor "#g...#", guard at x = 1.5, patrol speed 1.5, dt 0.1.
//       x grows by 0.15 per update. The wall is at x = 5.0 and `blocked` keeps 0.2 away,
//       so the first blocked step is the one that would reach 4.8. What happens then to
//       `heading`? Run `cargo test --lib guard_patrols`.
//    3. CHASE. `d` points from the guard to the player; dividing it by its length gives a
//       direction of length 1; times speed and dt gives the step. On paper: guard (1.5, 1.5),
//       player (3.5, 1.5): the step is (0.1, 0). Run `cargo test --lib guard_raises` and
//       `alarm_makes_every`.
//
//  HINT 1 (only read if stuck): the two branches are an `if shared.alarm { chase } else { patrol }`
//         AFTER the alarm and catch checks, so a guard that has just raised the alarm
//         chases in the same update.
//  HINT 2: `guard_exactly_on_the_player...` fails with NaN? The distance was 0.0 and you
//         divided by it: skip the chase step when `dist` is 0.
//  HINT 3: the test `alarm_makes_every_guard_chase` has a guard that is 3.16 away: it must
//         move because `shared.alarm` was ALREADY true, not because of its own distance.
//
//  Check:  cargo test --lib entity_tests     Expected: 7 of 9 pass. The two that wait
//          (`spawn_makes_right_types`, `census_counts`) need TODO-3.
//
//  ===== STEP 6: TODO-3 spawn and census (~15 lines) =====
//
//  FIRST, ON PURPOSE. In a scratch test (delete it afterwards) write
//
//          let mut list: Vec<Coin> = Vec::new();
//          list.push(Barrel::new(Vec2::new(1.5, 1.5)));
//
//  Expected (trimmed):
//
//      error[E0308]: mismatched types
//        |     list.push(Barrel::new(Vec2::new(1.5, 1.5)));
//        |          ----  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Coin`, found `Barrel`
//        |          |
//        |          arguments to this method are incorrect
//
//  Write in a comment in `spawn` (2-3 lines) why `Vec<Box<dyn Entity>>` fixes it. Then
//  write `spawn` and `census` (the blocks in entity.rs have the approach and hints).
//
//  Check:  cargo test --lib entity_tests     Expected: 9 passed.
//
//  ===== STEP 7: TODO-5 Game::update with context passing (~12 lines) =====
//
//  The block at the end of BLOCK F in r8_starter.rs has the five steps.
//
//  FIRST, ON PURPOSE. Give Game a helper `fn note_coin(&mut self) {}` and call it inside the
//  closure of `retain_mut`:
//
//          self.entities.retain_mut(|e| {
//              self.note_coin();
//              e.update(&world, &mut self.shared, dt) == Action::Keep
//          });
//
//  Build. Expected (trimmed): two errors.
//
//      error[E0501]: cannot borrow `self.entities` as mutable because previous closure requires unique access
//        |     self.entities.retain_mut(|e| {
//        |     ^             ---------- --- closure construction occurs here
//        |     |             |
//        |     |             first borrow later used by call
//        |         self.note_coin();
//        |         ---- first borrow occurs due to use of `*self` in closure
//      error[E0500]: closure requires unique access to `*self` but it is already borrowed
//        |     let world = World { map: &self.map, player_pos: self.player.pos() };
//        |                         --------- borrow occurs here
//        |     self.entities.retain_mut(|e| {
//        |                              ^^^ closure construction occurs here
//        |         self.note_coin();
//        |         ---- second borrow occurs due to use of `*self` in closure
//
//  Read it: `self.note_coin()` borrows ALL of `*self` mutably, but `self.entities` is
//  already borrowed by `retain_mut`, and `world` still borrows `self.map`. A closure that
//  uses only `self.shared` borrows only that FIELD: no conflict (field-by-field borrows).
//  Remove the helper.
//
//  HOW TO APPROACH IT: 1. `retain_mut` with the closure and `world` first
//  (`cargo test --test entities walking_over_coin`). 2. the `coin n/total` print.
//  3. the `caught` reset (`cargo test --test entities caught_resets`).
//  HINT 1 (only read if stuck): the entities are updated AFTER the player moves, in the
//         same `update`: the player's position goes into `world`.
//  HINT 2: remember the coin count BEFORE the `retain_mut` (one local variable) and compare
//         afterwards: `if self.shared.coins != before { println!("coin {}/{}", ...) }`.
//  HINT 3: resetting the player is one line: the same expression `Game::new` uses to make it.
//
//  Then the written comparison of the starter block (3-5 lines): `Rc<RefCell<Shared>>`
//  (r8_3 W1) against this. What could panic there?
//
//  Check:  cargo test --test entities     Expected: 4 passed.
//          cargo test --test game         Expected: 5 passed (still).
//
//  ===== STEP 8: TODO-6 sprite_draws and sort_far_to_near (~10 lines) =====
//
//  The blocks in render/sprites.rs have the approach and hints. Do `sort_far_to_near` first
//  (one line), then `sprite_draws` (a `map` + `collect`, then the sort).
//
//  FIRST, ON PURPOSE (r8_2, mistake): write the comparator as
//          a.dist_sq.partial_cmp(&b.dist_sq).unwrap()
//  and run `cargo test --lib sort_handles_nan`. Expected: the test panics with
//  `called Option::unwrap() on a None value`. Then switch to `total_cmp`.
//
//  Check:  cargo test --lib sprites_tests     Expected: 6 of 18 pass (the 2 `project` tests,
//          the 2 sort tests, `sprite_draws_sorted` and `sprite_draws_empty`). The rest waits for TODO-7.
//
//  ===== STEP 9: TODO-7 draw_sprite and draw_sprites (~30 lines) =====
//
//  The blocks in render/sprites.rs have the approach (in 4 stages) and hints. Read `project`
//  above them first: it is the maths of this step, commented line by line, and it is ready.
//
//  Before you type, on paper: Projected { screen_x: 160, size: 100, depth: 2.0 }.
//  Which columns does the sprite cover? (110..210.) Which rows? (50..150.) If the wall at
//  column 120 is 1.0 away, is column 120 drawn? (No: the wall is nearer than the sprite.)
//
//  HINT 1 (only read if stuck): the OUTER loop goes over the columns, because the depth
//         test is per column: `for x in first..end { if p.depth >= zbuf[x] { continue; } ... }`.
//  HINT 2: `clip_span` answers `(first, end)` for the columns AND for the rows, in `usize`.
//         Compute the row range once, before the column loop.
//  HINT 3: the half-off-screen tests: `left` is negative for a sprite at the left edge.
//         Keep it an `i32` and only convert the loop variable: `(x as i32 - left)`.
//
//  FIRST, ON PURPOSE (r8_2, mistake 2): in `draw_sprites` look the picture up with
//  `&sprites[d.texture]` instead of `sprites.get(d.texture)`. Run
//  `cargo test --lib missing_texture`. Expected: a panic `no entry found for key`. This is
//  the game crashing because of one missing file. Switch back to `get` and the `match`.
//
//  Check:  cargo test --lib sprites_tests     Expected: 18 passed.
//          cargo run -- lessons/assets/level2.txt
//          You see the barrels, coins and guards. The console shows
//          `entities: 3 barrel, 5 coin, 2 guard`. Walk behind a wall corner and look at
//          a sprite: it must disappear column by column, not pop in and out.
//
//  ===== STEP 10: your own level, and the movement check =====
//
//  Put two or three b / c / g into your own lessons/assets/level1.txt (on floor tiles; not
//  on the border: a border tile must stay a wall). Run both levels and do the MOVEMENT CHECK
//  of section 5.
//
//  ===== STEP 11: fmt, clippy, review =====
//
//      cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//
//  Expected: nothing from fmt, no clippy errors, every test passes. Typical clippy messages
//  here: `needless_range_loop`, `type_complexity`, `new_without_default` (a `new()` with no
//  arguments), `ptr_arg` (`&Vec<T>` where `&[T]` is enough). Follow each `help:` line.
//  NO #[allow(...)].
//  Then tell Claude in the chat: Claude reviews the step. It looks for
//  `partial_cmp(..).unwrap()`, `Rc` / `RefCell` creeping into the game, `Box<dyn Entity>`
//  where a concrete type is known (inside `Guard`'s own methods, for example), a HashMap
//  lookup per PIXEL (look up once per sprite), and `as usize` on a possibly negative
//  sprite coordinate.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 5: a generic method in the trait, E0038.
//  (2) Step 6: pushing a Barrel into a Vec<Coin>, E0308.
//  (3) Step 7: a `&mut self` method called inside the `retain_mut` closure, E0501 + E0500.
//  (4) Step 8: `partial_cmp(..).unwrap()` and a NaN: a panic, not a compile error.
//  (5) Step 9: indexing the HashMap with `[]`: a panic for a missing key.
//  (6) In entity.rs forget the `Box::new` in one arm of `spawn`:
//          error[E0308]: mismatched types
//            |     ... expected `Box<dyn Entity>`, found `Coin`
//          help: store this in the heap by calling `Box::new`
//  (7) Write `Vec<Box<Entity>>` (no `dyn`): error[E0782]: expected a type, found a trait,
//      with `help: you can add the `dyn` keyword`.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        R7's unit tests + 37, `game` 5, `public_api` 4, `entities` 4, `map_files` 10, `cli` 3,
//        and the 2 doc tests. (If your numbers differ by your own extra tests: fine.)
//    cargo run -- lessons/assets/level2.txt
//        MOVEMENT CHECK: walking, turning, sprinting, collision, M, Tab and F12 all work as in R7.
//        Barrels stay put and are hidden correctly when you step behind a wall. Walking over a
//        coin removes it and prints `coin 1/5` (then `coin 2/5`, ...). Guards patrol back and
//        forth along a row; get within 3 tiles and ALL of them start following you (walls
//        stop them like they stop you). If one reaches you, the console prints
//        `caught! back to start` and you stand at `P` again. Escape quits and `echo $?`
//        prints 0.
//    cargo run
//        The same on your own level1.txt.
//    cargo run -- tests/r6/maps/bad-tile.txt;  echo $?
//        still one line and exit code 1, no window (R6).
//    mv lessons/assets/sprites/coin.ppm lessons/assets/sprites/coin.bak
//    cargo run -- lessons/assets/level2.txt;  echo $?
//        error: .../lessons/assets/sprites/coin.ppm: No such file or directory (os error 2)
//        and exit code 1, no window. Put the file back (`mv` it to coin.ppm again).
//        (To SEE the yellow-black MISSING checker, you would call draw_sprites with a
//        sprite name that is not loaded: the unit test does that.)
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        clean. (The lesson programs may warn about warm-ups you have not done.)
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. Why can a `Vec<Box<dyn Entity>>` hold a coin and a guard, while R7's `sample<T>`
//       could not take "either a checker or an image" in one variable? What does each
//       cost? (Think: how many copies of the code, and what happens at each call.)
//    2. Name one bug that an `Rc<RefCell<Shared>>` design could have at run time, and that
//       context passing turns into a compile error.
//    3. `sprite_draws` returns `Vec<SpriteDraw<'a>>`. What does the `'a` say, and what
//       could you NOT do with the list if you removed the last entity first?
//    4. Why does `retain_mut` let the closure use `self.shared` but not `self.note_coin()`?
//    5. A sprite and the wall behind it have the SAME depth. Which comparison in
//       `draw_sprite` decides what you see, and is it `>` or `>=`? Does it matter?
//    6. Why does `census` use `&'static str` keys, while `Resources::sprites` uses `String`?
// =====================================================================================
