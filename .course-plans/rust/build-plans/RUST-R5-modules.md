# R5 "Modules and Project Structure": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (module map, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.
> The student does the split themselves: moving code and deciding what is `pub` *is* the exercise.

**Goal:** Split the single `main.rs` into a library crate of documented modules with deliberate visibility, plus a
thin binary. Add one new visible feature in the new structure: **Tab toggles a mini-map** in the top-left corner of the 3D view.

**Architecture:** `Cargo.toml` gains `[lib] path = "lessons/lib.rs"`. The library `raycast` owns all game code;
`lessons/main.rs` becomes a ~25-line binary that `use`s it (the binary is a *separate crate*, so it sees only `pub`
items, while `pub(crate)` helpers stay internal). A `Game` struct gathers the state that lived in `main`'s locals
(map, player, view mode, toggles). The `render` module becomes a folder module (`render.rs` + `render/minimap.rs`). Now that a library exists,
integration tests move into `tests/`.

**Module map (the target the student builds):**

| File (`lessons/`) | Contents | Visibility decision |
|---|---|---|
| `lib.rs` | `//!` crate docs; `#![deny(unsafe_code, missing_docs)]`, `#![deny(clippy::undocumented_unsafe_blocks)]`; `pub mod draw; pub mod vec2; pub mod map; pub mod input; pub mod player; pub mod raycast; pub mod render; pub mod game;` and `#[allow(unsafe_code)] pub mod window;` | — |
| `draw.rs` | `WIDTH`, `HEIGHT`, `rgb`, `clear`, `put_pixel`, `fill_rect`, `draw_line`, `shade` | `pub`; `clip_span` is `pub(crate)` |
| `vec2.rs` | `Vec2` + operator impls | `pub`, fields `pub` (plain data) |
| `map.rs` | `TILE`, `WallKind`, `Tile`, `Map`, `LEVEL1`; the shared test helper `test_map` | `Map` fields private; `at` private; `#[cfg(test)] pub(crate) fn test_map` (used by the tests in `player`, `raycast`, `render`); the rest `pub` |
| `input.rs` | `Input`, `input_from_keys`, `held_keys`, `KeyEdge`, `clamp_dt`, `MAX_DT` | `pub`; `KeyEdge.was_down` private |
| `player.rs` | `Player`, movement constants, `blocked` | fields private + `pos()`/`angle()` getters; `blocked` is `pub(crate)` |
| `raycast.rs` | `Side`, `Hit`, `cast_ray`, `MAX_RAY_DIST` | `pub`, `Hit` fields `pub` |
| `render.rs` | colours, `ViewMode`, `render_3d`, `draw_map`, `draw_player`; `pub mod minimap;` | `column_span` is `pub(crate)` |
| `render/minimap.rs` | `draw_minimap` + its constants | `pub` |
| `game.rs` | `Game` | fields private |
| `window.rs` | unchanged | unchanged |
| `main.rs` | `SCALE`, `main` | binary only |

**Tech Stack:** Rust 1.100 (edition 2024), cargo, `cargo doc`, `cargo clippy`, `cargo fmt`.

**Spec:** `course-plans/3-rust-course.md` (step R5)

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

1. **`pub(crate)` really is internal**: `main.rs` (a separate crate) can't call `raycast::draw::clip_span`. Checked by the student's on-purpose E0603 (Task 5, Step 2); the public surface is pinned by `tests/public_api.rs`.
2. **No behaviour change from the move**: every R1–R4 unit test still exists (moved into its module) and passes. The agent records the test count before the split (`cargo test 2>&1 | grep "test result"`), and afterwards the unit-test total must be the same. Plus the **movement check**.
3. **Docs are real**: `#![deny(missing_docs)]` passes, and the doc tests on `rgb` and `Vec2::length` run (`cargo test --doc` → `2 passed`).
4. **Lint-clean, not lint-silenced**: `cargo clippy --all-targets -- -D warnings` is clean, with no `#[allow(clippy::…)]` added by the student. The three lints the agent planted (`needless_range_loop`, `manual_range_contains`, `len_zero`) are fixed, not allowed.
5. **The mini-map stays in its box** (96×64 px at (4, 4)) for any map size, and marks the player. Pinned by `minimap_stays_in_box` and `minimap_marks_player`.

**Movement check:** `cargo run`: everything from R4 works unchanged (3D view, WASD/arrows/Space, collision, M). New:
the mini-map shows in the top-left with a red dot that moves and stays in step as you walk; Tab hides and shows it,
once per press. Escape quits with code 0.

## Basics covered

| Rust basic (design, R5) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `mod`, files as modules | `r5_1` W1 | TODO-1 (split into files; `render/minimap.rs` folder module) |
| `pub`, `use` | `r5_1` W1–W2 | TODO-1, TODO-2 (visibility per the map), TODO-3 (`main.rs` `use raycast::…`) |
| `pub(crate)` | `r5_1` W1 | TODO-2 (`clip_span`, `column_span`, `blocked`) + E0603 on purpose |
| Doc comments `///`, `cargo doc` | `r5_2` W1 | TODO-5 (docs on every `pub` item, two doc tests) |
| `cargo clippy`, `cargo fmt` | `r5_2` W2–W3 | TODO-6 (fix the planted and real lints) |

---

### Task 1: Module map and support code

**Files:**
- Modify: `raycast/Cargo.toml` (add `[lib] name = "raycast", path = "lessons/lib.rs"`; `[[example]]` entries)
- Modify: `raycast/lessons/main.rs` (only a comment header pointing to the module map, and the planted lints)
- Create: `raycast/lessons/render/` (empty folder)

**Interfaces:**
- Consumes: everything in R4's `main.rs`.
- Produces (written by the student in Task 5; signatures fixed here):
  ```rust
  // game.rs
  pub struct Game { map: Map, player: Player, view: ViewMode, show_minimap: bool, map_key: KeyEdge, minimap_key: KeyEdge }
  impl Game {
      pub fn new(map: Map) -> Game;                    // player at map.start(), angle 0, FirstPerson, minimap on
      pub fn update(&mut self, keys: &[Key], dt: f64); // M / Tab edges, then player.update
      pub fn draw(&self, pixels: &mut [u32]);          // 3D (+ minimap) or top-down
      pub fn player(&self) -> &Player;
      pub fn map(&self) -> &Map;
      pub fn view(&self) -> ViewMode;
      pub fn minimap_shown(&self) -> bool;
  }
  // player.rs (new getters)
  impl Player { pub fn pos(&self) -> Vec2; pub fn angle(&self) -> f64; }
  // render/minimap.rs
  pub const MINIMAP_TILE: usize = 4;      // pixels per tile
  pub const MINIMAP_X: usize = 4;         // top-left corner of the box
  pub const MINIMAP_Y: usize = 4;
  pub const MINIMAP_W: usize = 96;        // box size; larger maps are cropped
  pub const MINIMAP_H: usize = 64;
  pub const MINIMAP_PLAYER: u32 = 0xFF0000;
  pub fn draw_minimap(pixels: &mut [u32], map: &Map, player: &Player); // TODO-4
  ```

- [ ] **Step 1: Record the baseline**: `cargo test 2>&1 | grep "test result"` and note the unit-test count in a comment at the top of `main.rs` (`// R4 baseline: N tests`).
- [ ] **Step 2: Plant three lints** in provided code, each marked `// LINT-n` so the student can find them after clippy reports them: `held_keys` rewritten as `for i in 0..Key::ALL.len()` with `Key::ALL[i]` (`needless_range_loop`); `shade`'s factor check as `factor >= 0.0 && factor <= 1.0` (`manual_range_contains`); a `keys.len() == 0` early return in `input_from_keys` (`len_zero`).
- [ ] **Step 3: Write the module map** (the table above) as a comment at the top of `main.rs`, with a "what moves where" checklist and the order to do it in: leaf modules first (`draw`, `vec2`), then `map`, `input`, `player`, `raycast`, `render`, `game`, then `main`.
- [ ] **Step 4: Run `cargo build`.** Expected: unchanged behaviour; `cargo clippy --all-targets -- -D warnings` reports exactly the 3 planted lints.

### Task 2: Failing tests

**Files:**
- Create: `raycast/tests/game.rs`, `raycast/tests/public_api.rs`
- Create (with the test module only, plus a `todo!()` stub): `raycast/lessons/render/minimap.rs`

- [ ] **Step 1: Write `tests/public_api.rs`** (it compiles only once the split is done; that is the point):
  - `public_surface_is_usable`: `raycast::draw::rgb(1, 2, 3) == 0x010203`; `raycast::vec2::Vec2::new(3.0, 4.0).length() == 5.0`; build `let rows: [&[u8]; 3] = [b"#####", b"#P..#", b"#####"];`, `let map = raycast::map::Map::from_rows(&rows);` and `raycast::raycast::cast_ray(&map, map.start(), Vec2::new(1.0, 0.0)).unwrap().map_x == 4`; `raycast::draw::WIDTH == 320`.
  - A comment block lists what must **not** compile from here (`raycast::draw::clip_span`, `map.tiles`); the student proves it in Task 5, Step 2.
- [ ] **Step 2: Write `tests/game.rs`** (helper `fn small_map() -> Map` from the 3-row map above):
  - `game_starts_first_person_at_start`: `Game::new(small_map())` → `view() == ViewMode::FirstPerson`, `player().pos() == map().start()`, `minimap_shown() == true`.
  - `m_toggles_view_once_per_press`: `update(&[Key::M], 0.016)` → `TopDown`; `update(&[Key::M], 0.016)` (still held) → `TopDown`; `update(&[], 0.016)`; `update(&[Key::M], 0.016)` → `FirstPerson`.
  - `tab_toggles_minimap`: `update(&[Key::Tab], 0.016)` → `minimap_shown() == false`; release, press → `true`.
  - `walking_moves_player`: `update(&[Key::W], 0.1)` → `player().pos().x` within 1e-9 of `1.8` (1.5 + 3.0 × 0.1).
- [ ] **Step 3: Write the minimap tests** in `render/minimap.rs`:
  - `minimap_stays_in_box`: a 40×30 map (border of `#`, floor inside, `P` at (1, 1)) drawn into a blank buffer → every pixel outside `x in 4..100, y in 4..68` is still 0, and at least one pixel inside is non-zero.
  - `minimap_marks_player`: the 5×3 map, player at start (1.5, 1.5) → pixel `(4 + 6, 4 + 6) == MINIMAP_PLAYER`; pixel `(4 + 1, 4 + 1) == WallKind::Stone.color()`.
- [ ] **Step 4: Note the expected state**: until TODO-1 is done, `cargo test` fails to compile the `tests/` files (`unresolved import raycast`). That's expected, and the TODO comment says so.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r5_1_modules_and_visibility.rs`, `r5_2_docs_clippy_fmt.rs`

- [ ] **Step 1: `r5_1_modules_and_visibility.rs`**: a crate is a compilation unit; a package can hold a library crate and a binary crate. `mod name { … }` (inline) vs `mod name;` (file `name.rs`) vs a folder module (`render.rs` + `render/minimap.rs`). Paths: `crate::`, `super::`, `self::`; `use` brings names in, and `use … as …` renames them. Everything is private by default: `pub`, `pub(crate)`, private struct fields with a constructor and getters. Compared with C (`static` = private to the file; the header = the public list) and Python (everything public, `_name` by convention, `import` paths). How the binary reaches the library (`use raycast::game::Game`). Because an example is its own crate, the worked examples use inline modules.
  - Worked examples: `mod geometry { pub struct Point { pub x: i32, y: i32 } impl Point { pub fn new(x, y) … pub fn y(&self) … } fn helper() … pub(crate) fn area(...) … pub mod shapes { … super::helper() … } }` and `main` calling through full paths, then through `use`.
  - Mistakes: calling a private function → `error[E0603]: function \`helper\` is private`; reading a private field → `error[E0616]: field \`y\` of struct \`Point\` is private`; building a struct literal with a private field → `error[E0451]: field \`y\` of struct \`Point\` is private`; a wrong path → `error[E0433]: failed to resolve: use of undeclared crate or module \`geometri\``; `mod missing;` without the file → `error[E0583]: file not found for module \`missing\``; a name used without `use` → `error[E0425]`/`error[E0412]: cannot find type …` with the `help: consider importing this struct` suggestion.
  - Warm-ups: **W1** an inline module `temperature` with `pub fn to_fahrenheit(c: f64) -> f64` and a private `fn ratio() -> f64`; call the public one through `use`, then call `ratio` from `main` to see E0603; expected `20 C = 68 F`. **W2** a `pub struct Thermometer { reading: f64 }` with a private field: try a struct literal from `main` (E0451), then add `pub fn new` and a `reading()` getter; expected `reading 21.5`.
- [ ] **Step 2: `r5_2_docs_clippy_fmt.rs`**: `///` (item docs) and `//!` (module/crate docs); markdown in docs; the `# Examples`, `# Panics` and `# Errors` sections; **doc tests** run with `cargo test --doc`, *only for library crates*, so this file points at `lessons/draw.rs` for the live one. `cargo doc --no-deps --open`; `#![deny(missing_docs)]`. Clippy: what it is, lint levels (`allow`/`warn`/`deny`), how to read a clippy message (the lint name, `help:`, the docs URL), why `-D warnings` in this course, and when an `#[allow]` is justified (rarely, with a comment). `cargo fmt`, `cargo fmt --check`, and why everyone uses the same formatting.
  - Worked examples: a documented `pub fn clamp_percent(v: i32) -> u8` with `# Examples`; three small functions that are clippy-clean versions of the planted lints, side by side with their lint-triggering versions in comments.
  - Mistakes: a failing doc test's output (`---- lessons/draw.rs - draw::rgb (line 12) stdout ----`); `error: missing documentation for a function` under `deny(missing_docs)`; the clippy messages for `needless_range_loop` ("the loop variable \`i\` is only used to index \`v\`"), `manual_range_contains` ("manual \`RangeInclusive::contains\` implementation") and `len_zero` ("length comparison to zero").
  - Warm-ups: **W1** write a `///` doc with an `# Examples` block for `clamp_percent`, then run `cargo doc --no-deps --open` and find it (expected: the page shows your example). **W2** the file contains three deliberately linty functions; run `cargo clippy --example r5_2_docs_clippy_fmt -- -D warnings`, fix each by following its `help:` line; expected: no warnings. **W3** a badly indented function: run `cargo fmt`, then `cargo fmt --check` (expected: no output).

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r5_1`, `r5_2`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches.

### Task 5 (student): Split, document, lint and add the mini-map

**Files:**
- Create: `raycast/lessons/lib.rs`, `draw.rs`, `vec2.rs`, `map.rs`, `input.rs`, `player.rs`, `raycast.rs`, `render.rs`, `game.rs`
- Modify: `raycast/lessons/main.rs`, `raycast/lessons/render/minimap.rs`

- [ ] **Step 1: TODO-1 the split** (moving code, ~0 new lines). Approach: follow the module map's order. For each module: create the file, move its items *and their tests* into it, add `pub mod <name>;` to `lib.rs`, add `use crate::…` lines at the top until `cargo build` is quiet, then run `cargo test` before the next module. HINT 1: the compiler's `help: consider importing …` lines tell you the exact `use` to add. HINT 2: inside the library, paths start with `crate::` (`use crate::vec2::Vec2;`); in `main.rs` they start with `raycast::`. HINT 3: test modules keep `use super::*;` and may need extra `use crate::map::Map;`-style lines for items from other modules. Check after the last module: `cargo test` shows the baseline count of unit tests passing, and the `tests/` files compile.
- [ ] **Step 2: TODO-2 visibility, from the errors (on purpose).** (a) In `main.rs`, call `raycast::draw::clip_span(0, 5, 320)` → **E0603** "function \`clip_span\` is private"; explain in a comment why `pub(crate)` blocks the binary but not `render.rs`. (b) In `render.rs`, read `map.tiles` → **E0616**; use `map.tile(x, y)` instead. (c) In `main.rs`, read `game.player.pos` → **E0616**; use the getters. Undo the scratch code. Then apply every visibility decision in the module map. Check: `cargo build` and `cargo test --test public_api` pass.
- [ ] **Step 3: TODO-3 `Game` and the thin `main`** (~40 lines moved, ~10 new). Approach: every local `main` kept between frames (map, player, view, toggles) becomes a field; `update` is the per-frame logic; `draw` is the drawing. `main` keeps only: open the window, `let mut game = Game::new(Map::from_rows(&LEVEL1))`, `dt`, `held_keys`, Escape, `game.update`, `game.draw`, `window.frame`. HINT 1: `update` reads the toggles with `self.map_key.pressed(keys.contains(&Key::M))`. HINT 2: `draw(&self, …)` takes `&self` (drawing never changes the game); if the compiler says otherwise, something in `draw` is mutating. HINT 3: `if self.view == ViewMode::FirstPerson { render_3d(…); if self.show_minimap { draw_minimap(…) } } else { draw_map(…); draw_player(…) }`. Check: `cargo test --test game` → `4 passed`.
- [ ] **Step 4: TODO-4 `draw_minimap`** (~20 lines). Approach: for each tile, compute its 4×4 square's position (`MINIMAP_X + x * MINIMAP_TILE`, …); skip tiles whose square would cross the box's right or bottom edge; fill walls with `kind.color()` and floor with `FLOOR_COLOR`; then a 2×2 `MINIMAP_PLAYER` dot centred at `player.pos() * 4` + the origin. HINT 1: compute how many tiles fit (`MINIMAP_W / MINIMAP_TILE`) and loop only over `x < map.width().min(that)`. HINT 2: `fill_rect` takes `i32`; do the arithmetic in `usize`, cast at the call. HINT 3: dot: `fill_rect(px - 1, py - 1, 2, 2, MINIMAP_PLAYER)`, skipped if outside the box. Check: `cargo test minimap` → `2 passed`.
- [ ] **Step 5: TODO-5 documentation.** Add `//!` to `lib.rs` and every module, and `///` to every `pub` item, until `cargo build` passes under `#![deny(missing_docs)]`. Write two doc tests: `rgb` (`assert_eq!(raycast::draw::rgb(255, 136, 0), 0xFF8800);`) and `Vec2::length`. Add a `# Panics` section to `Window::frame` and `Map::from_rows`. HINT 1: the error lists each undocumented item; work through it from the top. HINT 2: one sentence saying *what*, then (only if needed) one saying *why*. Check: `cargo test --doc` → `2 passed`; `cargo doc --no-deps --open` shows every module.
- [ ] **Step 6: TODO-6 lints and formatting.** Run `cargo clippy --all-targets -- -D warnings`; fix `LINT-1`…`LINT-3` and anything clippy finds in your own code, following each `help:` line (no `#[allow]`). Run `cargo fmt`. Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` is clean, and the unit-test count matches the baseline plus 2 minimap tests.
- [ ] **Step 7: Run `cargo run`** and do the **movement check**.
- [ ] **Step 8: Agent review.** Look for `pub` on things only tests need (use `pub(crate)` or keep them private), `use super::super::…` chains (prefer `crate::`), glob imports outside tests, and doc comments that restate the signature. Check-in questions: (1) "`render.rs` can call `clip_span` but `main.rs` can't. Why are they different crates, and how does `Cargo.toml` say so?" (2) "What would have to change if `Map`'s fields were `pub` and you later switched `tiles` to a 2D array?"
