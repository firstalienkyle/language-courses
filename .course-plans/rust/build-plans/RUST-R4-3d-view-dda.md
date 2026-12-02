# R4 "The 3D View (DDA), Walkable Straight Away": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffold, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.
> In this step the student also **writes unit tests** themselves (TODO-7).

**Goal:** A first-person 3D view: one DDA ray per screen column, perpendicular distance (no fisheye), Y-side walls
darker, flat ceiling and floor. It is walkable the moment it appears, with the R3 controls and collision. M toggles back to the top-down map.

**Architecture:** Still `lessons/main.rs`. A `Vec2` value type (`Copy`) with `Add`/`Sub`/`Mul<f64>`/`AddAssign`
replaces `(f64, f64)` tuples, so the maths reads like the formulas. `Player` becomes `{ pos: Vec2, angle: f64 }`
and derives its camera: `dir()` (unit facing vector) and `plane()` (perpendicular × 0.66 → about 66° field of view).
`cast_ray(&Map, origin, dir) -> Option<Hit>` returns `None` when the ray leaves the map or passes `MAX_RAY_DIST`;
`Map::get` returns `Option<Tile>` for exactly that reason. `render_3d` fills ceiling and ground, then for each column
casts one ray and draws the wall slice given by `column_span(dist)`. A `KeyEdge` makes M toggle once per press.

**Tech Stack:** Rust 1.100 (edition 2024), cargo, `std::ops::{Add, Sub, Mul, AddAssign}`, `f64` methods.

**Spec:** `course-plans/3-rust-course.md` (step R4)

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

1. **Axis-aligned rays** (`dir.x == 0.0` or `dir.y == 0.0`): `1.0 / 0.0` is `inf` for `f64` (no panic, unlike integers), and DDA must still hit the right wall with no NaN. Pinned by the student's `ray_north_hits_wall` and the agent's `ray_east_hits_wall` (Task 5 TODO-7, Task 2).
2. **No fisheye**: the distance is the perpendicular one (`side_dist − delta_dist`), so two rays to a flat wall at different camera angles report the same distance. Pinned by `fisheye_free` (Task 2).
3. **Extreme distances**: `column_span` for `0.0`, `1e-300` and `inf` stays inside `0..=200` with no overflow (float→int `as` saturates). Pinned by `column_span_cases`.
4. **A ray that never hits** (open map edge) gives `None`, and the column shows only ceiling and ground, with no panic. Pinned by `ray_leaving_open_map_is_none` (student) and `render_3d_open_map_no_panic` (agent).
5. **Walkability**: diagonal movement is no faster than straight (`diagonal_not_faster`), M toggles exactly once per press (`key_edge_fires_once`), and collision is unchanged. **Movement check** below.

**Movement check:** `cargo run` starts **in the 3D view**. W/S walk, A/D strafe, ←/→ turn, Space sprints, and walls
stop you and let you slide exactly as in R3. Facing a flat wall head-on, its top and bottom edges are straight (no
fisheye bulge). Y-side faces are darker. Tapping M switches to the top-down map and back; holding M doesn't flicker.
Walking into a corner while turning never lets you see through a wall. Escape quits with code 0.

## Basics covered

| Rust basic (design, R4) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `f64` methods (`sin`, `cos`, `sqrt`, `floor`, `abs`, `rem_euclid`) | `r4_1` W1–W3 | TODO-1 (`length`, `from_angle`), TODO-2 (`rem_euclid`), TODO-4 (`abs`, `floor`), TODO-5 |
| Traits: operator overloading (`Add`, `Mul` for `Vec2`) | `r4_2` W1–W2 | TODO-1 (`Add`, `Sub`, `Mul<f64>`, `AddAssign`) |
| `Option` (a ray may hit nothing) | `r4_3` W1 | TODO-3 (`Map::get`, `unwrap_or`), TODO-4 (`cast_ray`), TODO-6 (`if let Some(hit)`) |
| Unit tests: `#[test]`, `cargo test` for DDA | `r4_3` W2 | TODO-7 (four DDA tests the student writes) |

---

### Task 1: Scaffold the R4 game code

**Files:**
- Modify: `raycast/lessons/main.rs` (migrate `Player` to `Vec2`; `Map::start()` returns `Vec2`; add the items below)
- Modify: `raycast/Cargo.toml` (`[[example]]` entries)

**Interfaces:**
- Consumes: R3 `Map`, `Tile`, `WallKind`, `blocked`, `draw_map`; R2 `Input`, `input_from_keys`, `held_keys`, `clamp_dt`; R1 drawing.
- Produces (`lessons/main.rs`):
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq)]
  struct Vec2 { x: f64, y: f64 }
  impl Vec2 {
      const fn new(x: f64, y: f64) -> Vec2;     // provided
      fn from_angle(angle: f64) -> Vec2;        // TODO-1: (cos, sin)
      fn length(self) -> f64;                   // TODO-1
      fn perp(self) -> Vec2;                    // provided: (-y, x), i.e. 90° clockwise on screen
  }
  impl Add for Vec2; impl Sub for Vec2; impl Mul<f64> for Vec2; impl AddAssign for Vec2; // TODO-1
  const FOV_PLANE: f64 = 0.66;
  const MAX_RAY_DIST: f64 = 64.0;
  const CEILING_COLOR: u32 = 0x383850;
  const GROUND_COLOR: u32 = 0x505050;
  const Y_SIDE_SHADE: f64 = 0.7;
  struct Player { pos: Vec2, angle: f64 }      // was x, y, angle
  impl Player {
      fn new(pos: Vec2, angle: f64) -> Player;
      fn dir(&self) -> Vec2;                    // TODO-2: Vec2::from_angle(angle)
      fn plane(&self) -> Vec2;                  // TODO-2: dir().perp() * FOV_PLANE
      fn turn(&mut self, radians: f64);         // TODO-2: rem_euclid replaces the R2 while loops
      fn update(&mut self, input: Input, dt: f64, map: &Map); // TODO-2: normalise the move vector
      fn try_move(&mut self, delta: Vec2, map: &Map);         // migrated from R3 (same logic)
  }
  impl Map {
      fn get(&self, x: i32, y: i32) -> Option<Tile>;          // TODO-3: None outside
      fn tile(&self, x: i32, y: i32) -> Tile;                 // TODO-3: get(...).unwrap_or(Wall(Stone))
      fn start(&self) -> Vec2;                                // migrated
  }
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  enum Side { X, Y }                           // X: crossed a vertical grid line (east/west face)
  #[derive(Debug, Clone, Copy, PartialEq)]
  struct Hit { dist: f64, side: Side, map_x: i32, map_y: i32, wall_x: f64, kind: WallKind }
  fn cast_ray(map: &Map, origin: Vec2, dir: Vec2) -> Option<Hit>;   // TODO-4
  fn column_span(dist: f64) -> (usize, usize);                      // TODO-5: rows [top, bottom)
  fn shade(color: u32, factor: f64) -> u32;                         // provided: scales each channel
  fn render_3d(pixels: &mut [u32], map: &Map, player: &Player);     // TODO-6
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  enum ViewMode { TopDown, FirstPerson }                            // provided
  #[derive(Debug, Default)]
  struct KeyEdge { was_down: bool }
  impl KeyEdge { fn pressed(&mut self, down: bool) -> bool; }       // provided: true on up→down only
  ```
  `Hit.dist` is the perpendicular distance in units of `|dir|`; `wall_x` is the fractional position along the hit face (`y` for `Side::X`, `x` for `Side::Y`), in `[0, 1)`.

- [ ] **Step 1: Migrate the R2/R3 code and tests** to `Vec2` and `pos` mechanically (`player.x` → `player.pos.x`), keeping every assertion's numbers. Explain the migration in a comment at the top of `main.rs`.
- [ ] **Step 2: Add the new items** with `todo!("TODO-n")` stubs and the Task 5 comment blocks. `main` keeps a `ViewMode` (starting `FirstPerson`) and a `KeyEdge` for M, and draws `render_3d` or `draw_map` + `draw_player` depending on the mode.
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles (the `todo!`s panic only when run).

### Task 2: Failing tests (agent part; the student adds more in TODO-7)

**Files:**
- Modify: `raycast/lessons/main.rs` (`mod tests`; also an empty `mod dda_tests` with `use super::*;` and one model test, where the student's tests go)

- [ ] **Step 1: Write the tests:**
  - `vec_add_sub`: `Vec2::new(1.0, 2.0) + Vec2::new(3.0, 4.0) == Vec2::new(4.0, 6.0)`; `Vec2::new(1.0, 2.0) - Vec2::new(3.0, 4.0) == Vec2::new(-2.0, -2.0)`.
  - `vec_mul_and_add_assign`: `Vec2::new(1.0, -2.0) * 3.0 == Vec2::new(3.0, -6.0)`; `let mut v = Vec2::new(1.0, 1.0); v += Vec2::new(0.5, -1.0);` → `(1.5, 0.0)`.
  - `vec_length_and_angle`: `Vec2::new(3.0, 4.0).length() == 5.0`; `from_angle(0.0) == (1, 0)`; `from_angle(FRAC_PI_2)` is within 1e-9 of `(0, 1)`; `Vec2::new(1.0, 0.0).perp() == Vec2::new(0.0, 1.0)`.
  - `camera_vectors`: `Player::new(Vec2::new(5.0, 5.0), 0.0)` → `dir() == (1, 0)`, `plane() == (0, 0.66)`.
  - `turn_uses_rem_euclid`: the R2 `turn_wraps_angle` assertions, unchanged.
  - `diagonal_not_faster`: in the open 20×12 test map, from `(5, 5)` angle 0, `update(Input { forward: 1.0, strafe: 1.0, turn: 0.0, sprint: false }, 1.0, &map)` → `(player.pos - Vec2::new(5.0, 5.0)).length()` within 1e-9 of `3.0`.
  - `map_get_option`: on `["#####", "#P..#", "#####"]`: `get(-1, 0) == None`, `get(5, 1) == None`, `get(1, 1) == Some(Tile::Floor)`, `get(0, 0) == Some(Tile::Wall(WallKind::Stone))`; `tile(-1, 0) == Tile::Wall(WallKind::Stone)`.
  - `column_span_cases`: `1.0 → (0, 200)`, `2.0 → (50, 150)`, `4.0 → (75, 125)`, `0.0 → (0, 200)`, `1e-300 → (0, 200)`, `f64::INFINITY → (100, 100)`.
  - `fisheye_free`: map `["########", "#......#", "#..P...#", "#......#", "########"]`, player at `start()` (3.5, 2.5) angle 0; for `cx` in `[-0.5, 0.5]`, `cast_ray(&map, pos, dir + plane * cx)` is `Some` with `dist` within 1e-9 of `3.5`.
  - `render_3d_draws_wall_column`: map `["#####", "#P..#", "#####"]`, player at start facing east → pixel `(160, 100) == 0x808080` (Side::X is unshaded), `(160, 10) == CEILING_COLOR`, `(160, 190) == GROUND_COLOR` (dist 2.5 → span `(60, 140)`), and `(160, 59) == CEILING_COLOR`.
  - `render_3d_open_map_no_panic`: map `["#####", "#P...", "#####"]` (open east), facing east → pixel `(160, 100) == GROUND_COLOR`, `(160, 99) == CEILING_COLOR`.
  - `key_edge_fires_once`: `pressed(false), pressed(true), pressed(true), pressed(false), pressed(true)` → `false, true, false, false, true`.
  - In `dda_tests`, the model test `ray_east_hits_wall`: on `["#####", "#P..#", "#####"]`, `cast_ray(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0))` → `Some(hit)` with `close(hit.dist, 2.5)`, `hit.side == Side::X`, `(hit.map_x, hit.map_y) == (4, 1)`, `close(hit.wall_x, 0.5)`, `hit.kind == WallKind::Stone`. A comment explains each line as an example for TODO-7.
- [ ] **Step 2: Run `cargo test`.** Expected: the migrated R1–R3 tests pass; the new tests fail with `not yet implemented`.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r4_1_floats.rs`, `r4_2_traits_and_operators.rs`, `r4_3_option_and_tests.rs`

- [ ] **Step 1: `r4_1_floats.rs`**: `f64` vs `f32`; maths functions are **methods** (`x.sqrt()`, `a.sin()`, `y.atan2(x)`, `v.abs()`, `v.floor()`, `a.rem_euclid(TAU)`, `a.hypot(b)`, `min`/`max`/`clamp`), against C's `sqrt(x)` from `math.h` and Python's `math.sqrt(x)`; `std::f64::consts::{PI, TAU, FRAC_PI_2}`; IEEE specials: `1.0 / 0.0 == inf`, `0.0 / 0.0` is NaN, and NaN ≠ NaN, against integer `/ 0`, which panics; comparing floats with a tolerance; float → int with `as` truncates toward zero and saturates (in C, that's undefined behaviour when out of range); `%` vs `rem_euclid` for negatives.
  - Worked examples: `example_circle_points()` (8 points at radius 2, printed `{:.2}`); `example_distance()` (`hypot` vs `sqrt` of the sum); `example_specials()`; `example_wrap()` (`(-0.5f64).rem_euclid(TAU)` vs `% TAU`).
  - Mistakes: `2.sqrt()` → `error[E0689]: can't call method \`sqrt\` on ambiguous numeric type \`{integer}\``; `sqrt(x)` → `error[E0425]: cannot find function \`sqrt\` in this scope`; `x * 2` with `x: f64` → `error[E0277]: cannot multiply \`f64\` by \`{integer}\``; `assert_eq!(0.1 + 0.2, 0.3)` → a runtime failure showing `0.30000000000000004`.
  - Warm-ups: **W1** `fn polar(angle: f64, r: f64) -> (f64, f64)`; expected `(0.00, 2.00)` for `FRAC_PI_2, 2.0`. **W2** redo R2's `normalise_degrees` with `rem_euclid` (same expected output). **W3** predict, then print, `1.0 / 0.0`, `(-1.0f64).sqrt()`, `f64::NAN as i32`, `1e20 as i32`; expected `inf NaN 0 2147483647`.
- [ ] **Step 2: `r4_2_traits_and_operators.rs`**: a trait is a named set of methods a type promises to have (like Python's `__add__` protocol; C has nothing, so you write `vec_add(a, b)`). `impl Add for T { type Output = T; fn add(self, rhs: T) -> T }`; `Mul<f64> for T` (the right-hand type can differ); `AddAssign` for `+=`; why operator types should be `Copy` (operators take `self` by value); a trait of your own (`trait Describe { fn describe(&self) -> String; }`) as a preview of R7/R8.
  - Worked examples: `#[derive(Debug, Clone, Copy, PartialEq)] struct Money { cents: i64 }` with `Add`, `Sub` and `Display`-free printing via a method; `struct Celsius(f64)` implementing `Describe`.
  - Mistakes: `a + b` without an impl → `error[E0369]: cannot add \`Money\` to \`Money\``; using `a` after `a + b` with a non-`Copy` type → `error[E0382]: use of moved value: \`a\``; `m * 2.5` when only `Mul<i64>` exists → `error[E0277]: cannot multiply \`Money\` by \`{float}\``; `3 * m` (the wrong order) → `error[E0277]: cannot multiply \`{integer}\` by \`Money\``; leaving out `type Output` → `error[E0046]: not all trait items implemented, missing: \`Output\``.
  - Warm-ups: **W1** implement `Add` and `AddAssign` for `Money`; expected `€3.50 + €1.25 = €4.75` and, after `+=`, `wallet €4.75`. **W2** implement `Mul<i64> for Money`; expected `€1.25 * 3 = €3.75`.
- [ ] **Step 3: `r4_3_option_and_tests.rs`**: `Option<T>` (`Some(v)`/`None`) against Python's `None` and C's `NULL` or `-1` sentinels (forgetting to check is impossible here: you must unwrap); `match`, `if let`, `unwrap_or`, `?` inside a function returning `Option`, `Vec::get` and `slice.get`, `.unwrap()` and when it's acceptable (tests). Unit tests: `#[cfg(test)] mod tests { use super::*; #[test] fn … }`, `assert!`, `assert_eq!`, `assert_ne!`, a `close()` helper for floats, `#[should_panic(expected = …)]`, `cargo test <filter>`, `cargo test -- --nocapture`, and `cargo test --example <name>` for a lesson program.
  - Worked examples: `fn find_first_negative(v: &[i32]) -> Option<usize>`; `fn safe_div(a: i32, b: i32) -> Option<i32>`; `fn first_two_sum(v: &[i32]) -> Option<i32>` using `?`; a `tests` module with three tests of `safe_div`.
  - Mistakes: `let n: i32 = safe_div(6, 3);` → `error[E0308]: mismatched types … expected \`i32\`, found \`Option<i32>\``; `safe_div(1, 0).unwrap()` → panic `called \`Option::unwrap()\` on a \`None\` value`; a test module without `use super::*;` → `error[E0425]: cannot find function \`safe_div\` in this scope`; a test function without `#[test]` → `running 0 tests` (silently skipped).
  - Warm-ups: **W1** `fn first_wall(row: &[u8]) -> Option<usize>` (index of the first `b'#'`); expected `Some(2)` and `None`. **W2** write three tests for it (`finds_wall`, `none_when_no_wall`, `empty_row_is_none`) and run `cargo test --example r4_3_option_and_tests`; expected `test result: ok. 6 passed` (yours plus the three examples).

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r4_1`, `r4_2`, `r4_3`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches.

### Task 5 (student): Vec2, the ray caster and the 3D view

**Files:**
- Modify: `raycast/lessons/main.rs` (only `TODO(you)` parts and `mod dda_tests`)

- [ ] **Step 1: TODO-1 `Vec2` operators and methods** (~25 lines). Approach: one `impl` block per trait, copying the shape from `r4_2`'s `Money`; then `length` with `sqrt` (or `hypot`) and `from_angle` with `cos`/`sin`. HINT 1: the output type of every operator here is `Vec2`. HINT 2: `impl Mul<f64> for Vec2 { type Output = Vec2; fn mul(self, k: f64) -> Vec2 { … } }`. HINT 3: `AddAssign` takes `&mut self` and returns nothing: `self.x += rhs.x; …`. Check: `cargo test vec_` passes.
- [ ] **Step 2: TODO-2 `Player` camera and movement** (~12 lines). Approach: `dir` and `plane` are one line each. In `turn`, replace the `while` loops with `rem_euclid`. In `update`, build `let mut mv = Vec2::new(input.forward, input.strafe)` and scale it down if its length is over 1, then turn it into world space: `dir * mv.x + dir.perp() * mv.y`, times speed × `dt`, then `try_move`. HINT 1: W+D gives `mv` length √2; dividing by the length makes it 1. HINT 2: `if mv.length() > 1.0 { mv = mv * (1.0 / mv.length()); }`. HINT 3: `let delta = (self.dir() * mv.x + self.dir().perp() * mv.y) * (speed * dt); self.try_move(delta, map);`. Check: `cargo test camera turn diagonal walls slides corner` passes.
- [ ] **Step 3: TODO-3 `Map::get` and `tile`** (~6 lines). Approach: the bounds test from R3 now returns `None`, the index line returns `Some(self.at(i))`; `tile` becomes one line. HINT 1: `self.tiles.get(i)` also returns an `Option`, but the `i32` checks must come first (why?). HINT 2: `self.get(x, y).unwrap_or(Tile::Wall(WallKind::Stone))`. Check: `cargo test map_get outside`.
- [ ] **Step 4: TODO-4 `cast_ray`** (~30 lines). Approach: on paper, redo the C course's DDA for `origin (1.5, 1.5)`, `dir (1, 0.5)` (the answer is in TODO-7's list). Then: start cell `floor()`; `delta = |1/dir|` per axis (`inf` when the component is 0); step direction and initial `side_dist` per axis; a `loop` that advances the smaller `side_dist`, records the side, and checks `map.get(cell)`: `None` → `return None`; `Some(Tile::Wall(kind))` → compute `dist`, `wall_x` and return `Some(Hit { … })`; and `return None` if `dist > MAX_RAY_DIST`. HINT 1: `dist = side_dist − delta` of the axis just stepped. HINT 2: `let delta_x = if dir.x == 0.0 { f64::INFINITY } else { (1.0 / dir.x).abs() };` and `match map.get(map_x, map_y) { None => return None, Some(Tile::Floor) => {}, Some(Tile::Wall(kind)) => { … } }`. HINT 3: `wall_x = (if side == Side::X { origin.y + dist * dir.y } else { origin.x + dist * dir.x })` minus its own `floor()`; on a tie (`side_dist_x == side_dist_y`), step Y (use `<` for X). Check: `cargo test ray_east fisheye` passes.
- [ ] **Step 5: TODO-5 `column_span`** (~5 lines). Approach: slice height `h = HEIGHT / dist`; top and bottom are centred on row 100; clamp in `f64` and only then cast. HINT 1: `f64::max(NaN-free value, 0.0)` and `.min(200.0)` do the clamping. HINT 2: `let top = ((HEIGHT as f64 - h) / 2.0).max(0.0);`. Check: `cargo test column_span`.
- [ ] **Step 6: TODO-6 `render_3d`** (~20 lines). Approach: fill rows 0..100 with `CEILING_COLOR` and 100..200 with `GROUND_COLOR`; for each column `x`, `camera_x = 2x/WIDTH − 1`, `ray = dir + plane * camera_x`; `if let Some(hit) = cast_ray(...)`, colour = `hit.kind.color()`, shaded by `Y_SIDE_SHADE` for `Side::Y`, and write rows `top..bottom` of column `x`. HINT 1: `fill_rect` does the two background halves. HINT 2: `let camera_x = 2.0 * x as f64 / WIDTH as f64 - 1.0;`. HINT 3: `for y in top..bottom { pixels[y * WIDTH + x] = color; }`. Check: `cargo test render_3d`.
- [ ] **Step 7: TODO-7 your own DDA tests** in `mod dda_tests` (~25 lines), modelled on `ray_east_hits_wall`:
  - `ray_north_hits_wall`: `["#####", "#P..#", "#####"]`, origin (1.5, 1.5), dir (0, −1) → dist 0.5, `Side::Y`, cell (1, 0), `wall_x` 0.5.
  - `ray_shallow_diagonal`: `["#####", "#P..#", "#...#", "#...#", "#####"]`, dir (1, 0.5) → dist 2.5, `Side::X`, cell (4, 2), `wall_x` 0.75.
  - `ray_leaving_open_map_is_none`: `["#####", "#P...", "#####"]`, dir (1, 0) → `None`.
  - `ray_reports_wall_kind`: `["#####", "#P.%#", "#####"]`, dir (1, 0) → `kind == WallKind::Brick`, dist 1.5.
  HINT 1: copy the model test and change only the map, direction and expected values. HINT 2: for `None`, `assert_eq!(cast_ray(…), None)` works because `Hit` derives `PartialEq` and `Debug`. Check: `cargo test dda_tests` → `4 passed` (+ the model test). Then break `cast_ray` on purpose (swap `<` for `<=`) and see which of your tests catch it; undo it.
- [ ] **Step 8: Run `cargo run`** and do the **movement check**. Then `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Expected: clean, all tests pass.
- [ ] **Step 9: Agent review.** Look for Euclidean distance (fisheye), `as i32` casts on unclamped floats, `unwrap()` on `cast_ray` outside tests, and division-by-zero guards that are unnecessary for `f64` (explain why `inf` is fine here but integer `/ 0` isn't). Check-in questions: (1) "Why does `cast_ray` return `Option<Hit>` rather than a `Hit` with `dist = -1.0` as in C?" (2) "Your `Vec2` derives `Copy`. What would change in `a + b` if it didn't?"
