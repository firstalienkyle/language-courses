# R3 "A Top-Down Map You Walk Around In": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffold, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** A 20×12 tile map, written by the student as a `const` array, drawn from above at 16 px per tile, with
walls of three kinds (`Tile::Wall(WallKind)`). The R2 player walks in it: walls block, and the player slides along them.

**Architecture:** Still `lessons/main.rs`. `Tile` is an enum with data, so "what is at (x, y)" is one `Copy`
value, matched exhaustively wherever it's used. `Map` owns a `Vec<Tile>` (row-major, like the pixel buffer) built
from a `const LEVEL1: [&[u8]; 12]` of byte-string rows. Anything outside the map reads as a stone wall, so
collision code never needs its own bounds check. Collision tests the four corners of the player's 0.4×0.4 box,
moving one axis at a time, which makes the player slide.

**Map characters (format decision, reused by R6's file loader):** `#` stone wall, `%` brick wall, `=` wood wall,
`.` floor, `P` player start (exactly one; floor underneath). The brief's `#` / `.` / `P` core is unchanged; `%` and `=`
exist so that `Tile::Wall(...)` carries real data (and R7 picks a texture by kind).

**Tech Stack:** Rust 1.100 (edition 2024), cargo.

**Spec:** `course-plans/3-rust-course.md` (step R3)

## Global Constraints

- Rust standard library only. **No crates from crates.io**: `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]` stay empty; the build script uses only `std` (`std::process::Command`, `std::env`, `std::path`).
- Project: `~/Desktop/code/rust/raycast/`, containing only `Cargo.toml`, `lessons/` and `tests/` (plus `Cargo.lock`, and the hidden `.cargo/config.toml` that sets `target-dir = ".build"` so the build output is hidden, as in the C course). Package `raycast`, edition 2024, rustc/cargo 1.100 via rustup at `~/.cargo`.
- `Cargo.toml` paths: `package.build = "lessons/build.rs"`; `autobins = false`, `autoexamples = false`; `[[bin]] name = "raycast", path = "lessons/main.rs"`; from R5, `[lib] path = "lessons/lib.rs"`; each lesson program is an `[[example]]` with `path = "lessons/rN_k_<topic>.rs"`, run with `cargo run --example rN_k_<topic>`. Game modules sit next to `main.rs` in `lessons/`, and assets (maps, textures) in `lessons/assets/`.
- **Lessons are comments in code**, never markdown. Each lesson program starts with the explanation as `//` comments (Python, C and Rust side by side; worked examples as real code that runs; common mistakes with the exact rustc error code and message), followed by warm-up `TODO(you)`s and their expected output. Every game `TODO(you)` has a comment block above it: how to approach it, then `HINT 1`, `HINT 2` and `HINT 3` (each marked "only read if stuck"). Hints never contain the finished code.
- The window (R0–R9): the build script compiles `~/Desktop/code/c/raycast/lessons/window.c` (reached as `$CARGO_MANIFEST_DIR/../../c/raycast/lessons/window.c`; `~` never appears in a path) with `clang -std=c17 -O2 -c` into `OUT_DIR`, archives it with `ar rcs` as `libwindow.a`, and prints `cargo:rustc-link-search=native=<OUT_DIR>`, `cargo:rustc-link-lib=static=window`, `cargo:rustc-link-lib=framework=Cocoa`, `…=framework=CoreGraphics`, `…=framework=QuartzCore`, and `cargo:rerun-if-changed=` for `window.c`, `window.h` and `lessons/build.rs`. R10 replaces it.
- All `unsafe` lives in `lessons/window.rs` (R0–R9) / `lessons/platform/` (R10) behind a safe API, every block with a `// SAFETY:` comment. Enforced by `#![deny(unsafe_code)]` at the crate root, `#[allow(unsafe_code)]` only on that module, and `#![deny(clippy::undocumented_unsafe_blocks)]`. (Lesson programs that teach `unsafe` carry their own `#![allow(unsafe_code)]`; they are not part of the game.)
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test` green before a step is done.
- 320×200 at scale 3 (960×600 window). Pixels are `u32` `0x00RRGGBB`, row-major: pixel (x, y) is `pixels[y * WIDTH + x]`.
- Tests: R0–R4 tests are unit tests in `#[cfg(test)] mod tests` at the bottom of the `lessons/` file they test (a binary crate can't be reached from `tests/`). From R5, when the library crate exists, integration tests go in `tests/`. Tests never open a window: Cocoa must run on the main thread, and `cargo test` runs tests on worker threads.
- No git: no commit steps.

## Review Focus

1. **Out-of-bounds lookups** (negative, past the width or height, `i32::MIN`) return `Tile::Wall(WallKind::Stone)` and never panic. Pinned by `outside_is_wall` (Task 2).
2. **Truncation toward zero**: `(-0.5f64) as i32` is `0`, not `-1`, so `is_wall_at(-0.5, 1.5)` would wrongly look at column 0. `.floor()` comes before the cast. Pinned by `is_wall_at_uses_floor`.
3. **All four corners are tested, one axis at a time**: the player slides along a wall instead of sticking, and can't cut through a diagonal corner. Pinned by `slides_along_wall` and `cannot_cut_corner` (an invariant checked after every step).
4. **Malformed built-in maps fail loudly** (ragged row, no `P`, two `P`s, an unknown byte), with a message naming the row. Pinned by the `should_panic` tests; R6 turns these panics into `Result` errors.
5. **`Copy`/`PartialEq` on `Tile`**: without them, `map.tiles[i]` moves out of a `Vec` (E0507) and `tile == Tile::Floor` doesn't compile (E0369). The student triggers both on purpose (Task 5, Step 1).

**Movement check:** `cargo run`: the student's LEVEL1 appears (three wall colours, dark floor) with the player at `P`.
WASD/arrows/Space work as in R2. Walking straight into a wall stops flush; walking diagonally into a wall slides
along it; the player can't squeeze through a diagonal gap between two wall corners; and there's no way out of the
map. Escape quits with code 0.

## Basics covered

| Rust basic (design, R3) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `enum` with data (`Tile::Wall(kind)`) | `r3_1` W1 | TODO-1, TODO-2 |
| Exhaustive `match` | `r3_1` W1 | TODO-1 (`WallKind::color`), TODO-2 (`tile_from_byte`) |
| `if let` | `r3_1` W2 | TODO-5 (`draw_map`) |
| `const` | `r3_2` W1 | TODO-3 (`LEVEL1`) |
| Arrays vs `Vec` | `r3_2` W1 | TODO-3 (`[&[u8]; 12]` → `Map::from_rows` builds a `Vec<Tile>`), TODO-4 |
| `#[derive(Debug, Clone, Copy, PartialEq)]` | `r3_2` W2 | Step 1 (E0369/E0507 on purpose, then add the derives) |

---

### Task 1: Scaffold the R3 game code

**Files:**
- Modify: `raycast/lessons/main.rs` (remove `ROOM_W`, `ROOM_H`, `clamp_to_room`; `Player::walk`/`update` gain a `map: &Map` parameter)
- Modify: `raycast/Cargo.toml` (`[[example]]` entries)

**Interfaces:**
- Consumes: R1 drawing functions; R2 `Player`, `Input`, `input_from_keys`, `held_keys`, `clamp_dt`, `draw_player`, `TILE`, `PLAYER_RADIUS`.
- Produces (`lessons/main.rs`):
  ```rust
  enum WallKind { Stone, Brick, Wood }        // derives added by the student (Step 1)
  impl WallKind { fn color(self) -> u32; }    // TODO-1: 0x808080 / 0xA0402A / 0x8B5A2B
  enum Tile { Floor, Wall(WallKind) }         // derives added by the student (Step 1)
  fn tile_from_byte(b: u8) -> Tile;           // TODO-2: panics "unknown tile 'x'"
  const MAP_W: usize = 20;
  const MAP_H: usize = 12;
  const LEVEL1: [&[u8]; MAP_H] = [ /* TODO-3 */ ];
  const FLOOR_COLOR: u32 = 0x303030;
  struct Map { width: usize, height: usize, tiles: Vec<Tile>, start: (f64, f64) }
  impl Map {
      fn from_rows(rows: &[&[u8]]) -> Map;    // TODO-3: panics on ragged rows / P count ≠ 1
      fn width(&self) -> usize;               // provided
      fn height(&self) -> usize;              // provided
      fn start(&self) -> (f64, f64);          // provided: centre of the P tile
      fn at(&self, index: usize) -> Tile;     // provided: `self.tiles[index]` (E0507 until Tile is Copy)
      fn tile(&self, x: i32, y: i32) -> Tile; // TODO-4: outside → Wall(Stone); uses `at`
      fn is_wall_at(&self, x: f64, y: f64) -> bool; // TODO-4: world coords, floor() first
  }
  fn count_walls(map: &Map) -> usize;         // provided: counts `tile != Tile::Floor` (E0369 until PartialEq); main prints "LEVEL1: N wall tiles"
  fn draw_map(pixels: &mut [u32], map: &Map); // TODO-5
  fn blocked(map: &Map, x: f64, y: f64) -> bool;         // TODO-6: any corner of the box in a wall
  impl Player {
      fn try_move(&mut self, dx: f64, dy: f64, map: &Map); // TODO-6: x then y, each only if free
      fn walk(&mut self, forward: f64, strafe: f64, map: &Map); // changed: ends in try_move
      fn update(&mut self, input: Input, dt: f64, map: &Map);   // changed: no clamp_to_room
  }
  ```

- [ ] **Step 1: Write the code above** with `todo!("TODO-n")` stubs and the Task 5 comment blocks. `WallKind` and `Tile` are written **without** derives, and a comment says "Step 1 of your task adds them". `LEVEL1` holds a placeholder that compiles (12 rows of 20 `#` bytes) under its TODO comment.
- [ ] **Step 2: Migrate R2's tests and code**: `walk`/`update` get the `map` argument. Tests use an open test map, `test_map(&["####################", "#..................#", … , "####################"])` (20×12, with `P` at column 10, row 6). `clamp_to_room_keeps_inside` is deleted. `main` builds `let map = Map::from_rows(&LEVEL1);`, starts the player at `map.start()` facing angle 0, and calls `draw_map` before `draw_player`.
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles once Step 1 of Task 5 adds the derives. Until then it fails with E0369/E0507, which is the student's first exercise (state this in the TODO comment).

### Task 2: Failing tests

**Files:**
- Modify: `raycast/lessons/main.rs` (`mod tests`; helper `fn test_map(rows: &[&str]) -> Map`, which converts each `&str` with `.as_bytes()` and calls `Map::from_rows`)

- [ ] **Step 1: Write the tests:**
  - `wall_colors`: `WallKind::Stone.color() == 0x808080`, `Brick → 0xA0402A`, `Wood → 0x8B5A2B`.
  - `tile_from_byte_cases`: `b'#'` → `Tile::Wall(WallKind::Stone)`, `b'%'` → `Wall(Brick)`, `b'='` → `Wall(Wood)`, `b'.'` → `Floor`, `b'P'` → `Floor`.
  - `tile_from_byte_unknown_panics`: `#[should_panic(expected = "unknown tile 'x'")]` on `tile_from_byte(b'x')`.
  - `from_rows_reads_size_and_start`: `test_map(&["#####", "#P..#", "#####"])` → `width() == 5`, `height() == 3`, `start() == (1.5, 1.5)`, `tile(0, 0) == Wall(Stone)`, `tile(2, 1) == Floor`, `tile(1, 1) == Floor`.
  - `from_rows_ragged_panics`: `#[should_panic(expected = "row 2 has 4 tiles, expected 5")]` on `["#####", "#P.#", "#####"]` (rows counted from 1).
  - `from_rows_no_start_panics`: `expected = "no player start"`; `from_rows_two_starts_panics`: `expected = "more than one player start"`.
  - `outside_is_wall`: on the 5×3 map, `tile(-1, 0)`, `tile(5, 1)`, `tile(0, 3)`, `tile(i32::MIN, 0)`, `tile(0, i32::MAX)` are all `Wall(Stone)`.
  - `is_wall_at_uses_floor`: `is_wall_at(1.5, 1.5) == false`; `(0.5, 1.5) == true`; `(-0.5, 1.5) == true`; `(4.99, 1.5) == true`; `(1.99, 1.01) == false`.
  - `walls_block_movement`: in `["#####", "#P..#", "#####"]`, player at `start()` facing `PI`; 10 × `update(forward 1.0, dt 0.1, &map)` → `player.x >= 1.2 - 1e-9`.
  - `slides_along_wall`: in `["#######", "#P....#", "#######"]`, facing `7.0 * PI / 4.0` (up-right); 5 × `update(forward 1.0, dt 0.1)` → `player.y >= 1.2 - 1e-9` and `player.x > 2.4`.
  - `cannot_cut_corner`: in `["####", "#P.#", "#.##", "####"]`, facing `PI / 4.0` (down-right); 20 × `update(forward 1.0, dt 0.1)`, and after **each** step `!blocked(&map, player.x, player.y)`.
  - `draw_map_colors`: `draw_map` of the 5×3 map into a blank buffer → pixel `(8, 8) == 0x808080`; `(24, 24) == FLOOR_COLOR`; `(5 * 16 + 3, 8) == 0` (outside the map, untouched).
  - `level1_is_valid`: `Map::from_rows(&LEVEL1)` has width 20, height 12, and at least one tile of each `WallKind` (count with loops over `tile(x, y)`).
- [ ] **Step 2: Run `cargo test`** (after the student's derive step, or with temporary derives the agent removes again). Expected: the new tests fail with `not yet implemented`; `level1_is_valid` fails until TODO-3.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r3_1_enums_and_match.rs`, `r3_2_const_arrays_and_derive.rs`

- [ ] **Step 1: `r3_1_enums_and_match.rs`**: C `enum` (named integers) vs Rust `enum` (a value that is one of several variants, each optionally carrying data) vs Python (`Enum` plus a class per case). Tuple variants `Coins(u32)`, struct variants `Rect { w, h }`, unit variants; constructing them (`Pickup::Coins(5)`); `match` destructuring with bindings; why exhaustiveness turns "added a new variant" into a list of compile errors pointing at every place to update; `if let` for "only one variant matters"; `let … else`; `matches!`. **C contrast:** a C `switch` on a tag plus a `union` lets you read the wrong member; Rust only gives you the data inside the arm that matched.
  - Worked examples: `enum Shape { Circle(f64), Rect { w: f64, h: f64 } }` with `fn area(s: Shape) -> f64`; `enum Pickup { Nothing, Coins(u32), Key(char) }` with `fn describe(p: Pickup) -> String` (match) and `example_count_keys()` (`if let Pickup::Key(c) = p`).
  - Mistakes: adding a variant and forgetting an arm → `error[E0004]: non-exhaustive patterns: \`Pickup::Gem\` not covered`; `Pickup::Coins` without its field in a pattern → `error[E0532]: expected unit struct, unit variant or constant, found tuple variant \`Pickup::Coins\``; `Pickup::Coins(a, b)` → `error[E0023]: this pattern has 2 fields, but the corresponding tuple variant has 1 field`; writing `Coins(5)` without `Pickup::` → `error[E0425]: cannot find function \`Coins\` in this scope`.
  - Warm-ups: **W1** `enum Light { Off, Dim(u8), Full }` with `fn brightness(l: Light) -> u8` (Off 0, Dim(n) n, Full 255); expected `0 40 255`. **W2** given a `Vec<Pickup>`, total the coins with `for` + `if let`; expected `coins: 7`.
- [ ] **Step 2: `r3_2_const_arrays_and_derive.rs`**: `const` (inlined, typed, uppercase; vs `let` and vs C's `#define`) and `static` in one sentence; arrays `[T; N]` (fixed length, part of the type, can live on the stack) vs `Vec<T>` (heap, grows); `[0; 5]`; array → slice (`&arr` gives `&[T]`); byte strings `b"#.#"` as `&[u8; 3]`; an array of slices `[&[u8]; N]` for rows of a map; `b'#'` byte literals vs `'#'` chars. `#[derive(...)]`: what `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` each give, that `Copy` needs `Clone`, and which types can't be `Copy` (anything owning heap memory).
  - Worked examples: `const ROWS: [&[u8]; 3] = [b"#.#", b"...", b"#.#"];` printed as a grid; `#[derive(Debug, Clone, Copy, PartialEq)] struct Cell { solid: bool }` copied out of a `Vec<Cell>` and compared; `example_array_vs_vec()` (sizes known at compile time vs at run time).
  - Mistakes: `tile == Tile::Floor` without `PartialEq` → `error[E0369]: binary operation \`==\` cannot be applied to type \`Tile\``; `let t = tiles[0];` with a non-`Copy` element → `error[E0507]: cannot move out of index of \`Vec<Tile>\``; `#[derive(Clone, Copy)]` on a struct holding a `Vec` → `error[E0204]: the trait \`Copy\` cannot be implemented for this type`; `let a: [u8; 3] = [1, 2];` → `error[E0308]: mismatched types … expected an array with a size of 3, found one with a size of 2`; rows of different lengths in `[&[u8; 3]; 2]` → `error[E0308]` (and why `&[u8]` slices allow it).
  - Warm-ups: **W1** a `const GARDEN: [&[u8]; 4]` of your own with `*` for flowers; print each row's flower count (`row 1: 2 flowers` …). **W2** `struct Coin { value: u8 }`: first try `==` and copying it out of a `Vec` (see E0369 and E0507), then add the derives; expected `same: true, copies: 3`.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r3_1`, `r3_2`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches.

### Task 5 (student): The map, walls and collision

**Files:**
- Modify: `raycast/lessons/main.rs` (only `TODO(you)` parts and the derives)

- [ ] **Step 1: Derives, from the errors.** Run `cargo build`. Read **E0369** (`!=` on `Tile` in the provided `count_walls`) and **E0507** (`self.tiles[index]` in the provided `Map::at` would move out of the `Vec`). For each, write one sentence explaining it in the comment, then add `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` to `WallKind` and `Tile`. Check: `cargo build` succeeds.
- [ ] **Step 2: TODO-1 `WallKind::color`** (5 lines). Approach: one `match` arm per variant. HINT 1: `self` is the `WallKind`. HINT 2: `match self { WallKind::Stone => 0x808080, … }`. Check: `cargo test wall_colors`.
- [ ] **Step 3: TODO-2 `tile_from_byte`** (7 lines). Approach: match on byte literals; the last arm catches everything else and panics, naming the character. HINT 1: byte literals are written `b'#'`. HINT 2: `other => panic!("unknown tile '{}'", other as char)`. HINT 3: `P` is floor here; `from_rows` notices it separately. Check: `cargo test tile_from_byte`.
- [ ] **Step 4: TODO-3 `LEVEL1` and `Map::from_rows`** (~25 lines). Approach for `LEVEL1`: design a 20×12 map on paper with a closed outer wall, all three wall characters, some corridors, a diagonal gap to test corner-cutting, and one `P`. Approach for `from_rows`: width = length of row 0; `Vec::with_capacity(width * height)`; for each row (with its index), check its length; for each byte, if it's `b'P'`, record the start and count it; push `tile_from_byte(b)`; afterwards, check the start count. HINT 1: `for (y, row) in rows.iter().enumerate()` gives the index too (iterators are R7; this one form is enough). HINT 2: `if row.len() != width { panic!("row {} has {} tiles, expected {}", y + 1, row.len(), width) }`. HINT 3: keep `let mut start: Option<(f64, f64)> = None;` (one line of `Option` preview); on a second `P`, panic; at the end, `let Some(start) = start else { panic!("no player start 'P'") };`. Check: `cargo test from_rows level1`.
- [ ] **Step 5: TODO-4 `Map::tile` and `is_wall_at`** (~8 lines). Approach: in `tile`, reject negatives and anything `>= width/height` *before* converting to `usize`; then index `y * width + x`. In `is_wall_at`, `floor()` both coordinates, cast to `i32`, and ask `tile`. HINT 1: you met this in R1's `put_pixel`. HINT 2: `if x < 0 || y < 0 || x as usize >= self.width || … { return Tile::Wall(WallKind::Stone); }`. HINT 3: `matches!(self.tile(x.floor() as i32, y.floor() as i32), Tile::Wall(_))`. Check: `cargo test outside is_wall_at`.
- [ ] **Step 6: TODO-5 `draw_map`** (~8 lines). Approach: loop over every tile; `if let Tile::Wall(kind) = …` fill a 16×16 rectangle with `kind.color()`, `else` fill it with `FLOOR_COLOR`. HINT 1: `fill_rect` takes `i32`s; convert `x * TILE`. HINT 2: `if let Tile::Wall(kind) = map.tile(x as i32, y as i32) { … } else { … }`. Check: `cargo test draw_map`.
- [ ] **Step 7: TODO-6 `blocked` and `try_move`** (~10 lines). Approach: `blocked` is true if any of `(x ± R, y ± R)` is a wall. `try_move` tries `x + dx` with the old `y`, and applies it only if not blocked; then the same for `y + dy` with the *new* `x`. Then change `walk` to compute `dx, dy` (the R2 formulas) and call `try_move`. HINT 1: four `is_wall_at` calls joined with `||`. HINT 2: `if !blocked(map, self.x + dx, self.y) { self.x += dx; }`. HINT 3: separating the axes is what makes sliding work: explain why in a comment. Check: `cargo test` (all R3 tests pass, R2 tests still pass).
- [ ] **Step 8: Run `cargo run`** and do the **movement check**. Then `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Expected: clean.
- [ ] **Step 9: Agent review.** Look for `as usize` before the sign check, `_ =>` arms that hide future variants in `color` (there must be none), and `if tile == Tile::Wall(...)` chains where `matches!`/`if let` read better. Check-in questions: (1) "If you add `WallKind::Glass`, which lines will the compiler send you to, and why is that a feature?" (2) "Why is `Tile` allowed to be `Copy` but `Map` isn't?"
