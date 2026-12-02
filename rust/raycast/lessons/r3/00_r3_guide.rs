// =====================================================================================
//  R3 GUIDE: A TOP-DOWN MAP YOU WALK AROUND IN
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the two lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  The empty room is gone. In its place: a 20 x 12 MAP that you write yourself in the
//  source code, drawn from above at 16 pixels per tile (320 x 192 pixels; the bottom
//  8 pixel rows of the window stay black). Floor is dark grey. Walls come in three
//  kinds, three colours: stone (grey), brick (red-brown), wood (brown). The yellow
//  player starts on the tile where you wrote `P`, and the controls are the same as in R2.
//
//  What is new in how it plays: WALLS BLOCK. Walk straight into one and you stop. Walk
//  diagonally into one and you SLIDE along it. You can't squeeze through a diagonal gap
//  between two wall corners, and there is no way out of the map.
//
//  What you write: lessons/main.rs only. Order of work:
//    a. Lesson programs, in order (each says how to run it):
//         lessons/r3/r3_1_enums_and_match.rs           enum with data, match, if let
//         lessons/r3/r3_2_const_arrays_and_derive.rs   arrays, byte strings, derive
//    b. Section 3 of this guide, steps 1-10.
//    c. Section 5: the checks. Then tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 A TILE IS ONE VALUE THAT SAYS EVERYTHING.
//
//          enum WallKind { Stone, Brick, Wood }
//          enum Tile { Floor, Wall(WallKind) }
//
//      "Floor" or "a wall of this kind", in one Copy value. Wherever you look at a
//      tile you `match` it, and the compiler checks you handled every case.
//      In C you would have a char and a pile of `if (c == '#')`.
//
//  2.2 THE MAP IS A GRID IN ONE Vec, ROW-MAJOR, like the pixel buffer:
//      tile (x, y) is tiles[y * width + x]. It is built from LEVEL1, a `const` array of
//      byte-string rows, so you can SEE the level in the source code:
//
//          const LEVEL1: [&[u8]; 12] = [ b"####################", b"#P.......", ... ];
//
//  2.3 WORLD UNITS AND TILES. One tile is one world unit, which is 16 pixels (TILE).
//      The player's x = 2.7 is in tile column 2 (floor of 2.7). The player at 1.5, 1.5 is
//      in the MIDDLE of tile (1, 1). That is why `start` is (x + 0.5, y + 0.5).
//
//  2.4 NOTHING IS "OUT OF BOUNDS". Anything outside the map is a stone wall, so the
//      collision code never needs its own bounds check, and the player can't leave.
//
//  2.5 `as` CUTS TOWARD ZERO, SO FLOOR FIRST. (-0.5) as i32 is 0, not -1. With the
//      cast alone, a player at x = -0.5 would be "inside tile 0". Call `.floor()`
//      before `as i32` (R1 told you; here it matters).
//
//  2.6 COLLISION BY CORNERS, ONE AXIS AT A TIME. The player is a 0.4 x 0.4 box (centre
//      +- PLAYER_RADIUS). A move is allowed if none of the box's four corners lands in
//      a wall. To slide, try the x part of the move, then the y part, each on its own.
//
//  2.7 WHERE THE TESTS COME FROM. tests/r3/ has two files. At the bottom of main.rs add:
//
//          #[cfg(test)]
//          #[path = "../tests/r3/map_tests.rs"]
//          mod map_tests;
//
//      The second file, tests/r3/player_tests.rs, REPLACES R2's tests/r2/player_tests.rs
//      (the R2 tests need clamp_to_room and the room, which are going away). In step 9
//      you delete the R2 include and add the R3 one. Keep R0 / R1's includes.
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast. (Cargo.toml already lists the
//  two r3 lesson programs; nothing to add there.)
//
//  ===== STEP 1: paste the starter code =====
//
//  (a) Open lessons/r3/provided/r3_starter.rs. Paste the block it marks ("start of the
//      block to paste" ... "end") into main.rs, below draw_player and above `fn main`.
//  (b) Add the map_tests include from section 2.7 at the bottom of main.rs.
//
//  What the starter gives you: WallKind and Tile (WITHOUT derives, on purpose),
//  MAP_W, MAP_H, FLOOR_COLOR, a placeholder LEVEL1, the struct Map with the finished
//  width / height / start / at, the finished count_walls, and SIX stubs with
//  todo!() bodies:
//      WallKind::color (TODO-1)      tile_from_byte (TODO-2)     LEVEL1 + Map::from_rows (TODO-3)
//      Map::tile and is_wall_at (TODO-4)      draw_map (TODO-5)     blocked + Player::try_move (TODO-6)
//
//  Check:  cargo build
//  Expected: it FAILS, with exactly the two errors of step 2. That is the first exercise.
//
//  ===== STEP 2: derives, from the compiler's messages =====
//
//  Read the errors one at a time (r3_2, section 4):
//
//  (a) error[E0369]: binary operation `!=` cannot be applied to type `Tile`
//      It is in the PROVIDED count_walls, which writes  map.at(i) != Tile::Floor.
//      Write one sentence in a comment saying what is missing and why. Add the fix
//      the compiler suggests to `Tile`. A new error appears: `WallKind` needs it too
//      (Tile contains a WallKind). Add it there.
//  (b) error[E0507]: cannot move out of index of `Vec<Tile>`
//      It is in the PROVIDED Map::at: `self.tiles[index]`. Write one sentence in a
//      comment: why can't a Vec give away one item? Then derive what makes Tile Copy.
//      (Copy needs Clone, and every field of Tile must be Copy too: WallKind again.)
//  The final line above BOTH types:   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//  (Debug: the tests print tiles when they fail. Eq: r3_2.)
//
//  Check:  cargo build     Expected: builds, with "never used" warnings for the stubs.
//          cargo test      Expected: every R3 test FAILS with "not yet implemented"
//                          (or "did not panic with the expected message"). R0-R2 pass.
//
//  ===== STEP 3: TODO-1 WallKind::color (5 lines) =====
//
//      fn color(self) -> u32
//
//  The block above the stub has the colours and 3 hints: a `match`, one arm per kind,
//  NO `_ =>` arm.
//  Check:  cargo test wall_colors      Expected: 1 passed.
//
//  ===== STEP 4: TODO-2 tile_from_byte (7 lines) =====
//
//      fn tile_from_byte(b: u8) -> Tile
//
//  Check:  cargo test tile_from_byte   Expected: 2 passed.
//
//  ===== STEP 5: TODO-3 LEVEL1 and Map::from_rows (~25 lines) =====
//
//      const LEVEL1: [&[u8]; MAP_H]
//      fn from_rows(rows: &[&[u8]]) -> Map
//
//  PART 1, LEVEL1. HOW TO APPROACH IT: draw your level on paper first. It must be
//  exactly 20 columns x 12 rows. A closed outer wall; all three wall characters used
//  (# % =); a few rooms and corridors; exactly one P; and one DIAGONAL GAP: two wall
//  tiles touching only at a corner, with floor on both other diagonal tiles
//  (like  #.  /  .#  ), where you can later test that the player does NOT squeeze through.
//  Write it with one `b"..."` per row.
//  PART 2, from_rows. The comment above the stub lists the three panic messages the
//  tests expect, and the hints build it in two stages (tiles first, then the checks).
//  Rows count from 1 in the message.
//
//  Check:  cargo test from_rows    Expected: 3 passed (the ragged / no start / two starts
//                                  tests); the 4th, from_rows_reads_size_and_start,
//                                  needs step 6.
//
//  (ORDER NOTE: from_rows_reads_size_and_start, level1_is_valid and count_walls_counts
//  also call Map::tile, which is step 6. If one of them fails with "TODO-4", that's
//  why. Do step 6 and run them again: cargo test level1, cargo test count_walls.)
//
//  ===== STEP 6: TODO-4 Map::tile and Map::is_wall_at (~10 lines) =====
//
//      fn tile(&self, x: i32, y: i32) -> Tile
//      fn is_wall_at(&self, x: f64, y: f64) -> bool
//
//  HOW TO APPROACH IT: tile first. Reject the outside cases BEFORE you turn anything
//  into a usize; only then index. Then is_wall_at is two lines on top of tile.
//  The three hints in the comment above each function are the tail of that idea.
//  Both must never panic, for any number you could throw at them.
//
//  Check:  cargo test outside        Expected: 1 passed.
//          cargo test is_wall_at     Expected: 1 passed.
//          Now re-run step 5's three: cargo test from_rows (4 passed), level1, count_walls.
//
//  ===== STEP 7: TODO-5 draw_map, and a first look =====
//
//      fn draw_map(pixels: &mut [u32], map: &Map)
//
//  Then change `main` (see the end of r3_starter.rs):
//    - before the loop:  let map = Map::from_rows(&LEVEL1);  and print
//      "LEVEL1: N wall tiles" with count_walls (println! with {}).
//    - make the player at map.start() instead of the middle of the room.
//    - in the loop, call draw_map(&mut pixels, &map) after clear and BEFORE draw_player.
//  Leave the rest of the loop as it is for now (the player still uses R2's room clamp).
//
//  Check:  cargo test draw_map     Expected: 1 passed.
//          cargo run               Expected: YOUR map appears; the yellow player stands on
//                                  your P. The terminal prints the wall count.
//
//  ===== STEP 8: TODO-6, part 1: blocked =====
//
//      fn blocked(map: &Map, x: f64, y: f64) -> bool
//
//  Check:  cargo test blocked      Expected: 1 passed.
//
//  ===== STEP 9: TODO-6, part 2: try_move, and walk / update use the map =====
//
//      fn try_move(&mut self, dx: f64, dy: f64, map: &Map)       (new, a stub)
//      fn walk(&mut self, forward: f64, strafe: f64, map: &Map)   (YOURS from R2: change it)
//      fn update(&mut self, input: Input, dt: f64, map: &Map)     (YOURS from R2: change it)
//
//  HOW TO APPROACH IT:
//    1. Write try_move (the block above the stub has the plan and 3 hints).
//    2. Change `walk`: it still computes the move (dx, dy) exactly as in R2 but does not
//       add them to x and y; it calls self.try_move(dx, dy, map) instead.
//    3. Change `update`: it takes `map: &Map` and passes it to walk. Delete its call to
//       clamp_to_room (the map's border does that job now).
//    4. Delete clamp_to_room, ROOM_W, ROOM_H. In main pass &map to player.update.
//    5. At the bottom of main.rs: DELETE the R2 include (tests/r2/player_tests.rs) and ADD
//
//          #[cfg(test)]
//          #[path = "../tests/r3/player_tests.rs"]
//          mod player_tests;
//
//    The compiler will tell you every place that still uses the old signatures. That
//    list is the point of exhaustive, typed code (r3_1).
//  HINT 1 (only read if stuck, on the walk change): the old end of walk was two lines,
//         self.x += something and self.y += something. The somethings become dx and dy.
//
//  Check:  cargo test              Expected: 35 passed: R0's 6, R1's 6, and the 23 in
//                                  tests/r3 (13 map tests, 10 player tests).
//
//  ===== STEP 10: the whole step =====
//
//  Run the commands in section 5. Fix whatever fmt / clippy report.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 2: E0369, then E0507 (and E0277/E0204 if you derive Copy on Tile but not on
//      WallKind: "this field does not implement `Copy`").
//  (2) Add `Glass` to WallKind (a fourth variant). Run cargo build. The compiler lists
//      EVERY match that needs a new arm:
//          error[E0004]: non-exhaustive patterns: `WallKind::Glass` not covered
//      (in color, and in the level1_is_valid test). Undo it. This is why the arms in
//      color() have no `_`.
//  (3) In tile_from_byte, replace the last arm by a `_ => Tile::Floor`. cargo test
//      tile_from_byte_unknown_panics fails: a typo in a map would silently become floor.
//      Undo it.
//  (4) In try_move, test BOTH axes with one check
//      (`if !blocked(map, self.x + dx, self.y + dy) { move both }`). Run the game and
//      walk diagonally into a wall: you STICK. Run `cargo test slides`: it fails. Undo it.
//  (5) In blocked, test only the centre (x, y). cargo test cannot_cut_corner fails; in
//      the game, the player's yellow body sinks into the walls. Undo it.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        test result: ok. 35 passed (R0's 6, R1's 6, then 13 map tests in
//        tests/r3/map_tests.rs and 10 player tests in tests/r3/player_tests.rs; the
//        10 include R2's tests, moved onto the map).
//    cargo run
//        MOVEMENT CHECK: your LEVEL1 appears (three wall colours, dark floor), with the
//        player on your P and "LEVEL1: N wall tiles" in the terminal. WASD / arrows /
//        Space work as in R2. Walking straight into a wall stops you flush against it.
//        Walking diagonally into a wall slides you along it. The player cannot squeeze
//        through your diagonal gap, and there is no way out of the map. Escape quits;
//        `echo $?` prints 0.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        no output from fmt, no clippy warnings, every test passes.
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. If you add WallKind::Glass, which lines will the compiler send you to, and why is
//       that a feature compared with C's `switch` and `default:`?
//    2. Why is Tile allowed to be Copy but Map isn't?
//    3. Why does `tile(&self, x: i32, y: i32)` take i32 and not usize, and what goes
//       wrong if is_wall_at casts with `as i32` before calling .floor()?
//    4. Why does moving x and y separately make the player slide, when one combined
//       check makes it stick?
// =====================================================================================
