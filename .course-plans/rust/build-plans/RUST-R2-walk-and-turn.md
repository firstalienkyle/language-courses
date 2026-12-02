# R2 "A Player That Walks and Turns": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffold, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** Replace the square with a `Player` that has a position and a facing angle, seen from above in an empty
20 × 12.5-unit room: W/S walk, A/D strafe, ←/→ turn, Space sprints. Speed comes from real elapsed time
(`Instant`), and the student meets the borrow checker through four real errors in the game code.

**Architecture:** Still one file, `lessons/main.rs`. World units: 1 unit = 16 pixels (`TILE`), so the room
is 320 × 200 px. Input becomes data: `held_keys(&window)` → `Vec<Key>` → `input_from_keys(&[Key])` → `Input`. That makes
input testable without a window. `Player` owns its state; `update(&mut self, Input, dt)` is the only thing that
moves it. Drawing takes `&Player` (read-only) and `&mut [u32]`; the frame buffer is owned by `main` and
only lent out. y grows **downwards** (screen convention), so increasing the angle turns clockwise on screen.

**Tech Stack:** Rust 1.100 (edition 2024), cargo, `std::time::{Instant, Duration}`, `std::f64::consts::TAU`.

**Spec:** `course-plans/3-rust-course.md` (step R2)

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

1. **Opposite keys cancel** (W+S → 0, A+D → 0), and ↑/↓ are aliases of W/S. Pinned by `input_from_keys_cases` (Task 2).
2. **The angle stays in `[0, TAU)`** however far you turn either way. Pinned by `turn_wraps_angle`.
3. **A long frame (debugger pause, ⌘-Tab) must not teleport the player**: `dt` is clamped to 0.1 s. Pinned by `clamp_dt_limits`; manual: pause with Ctrl-Z, `fg`, and the player hasn't jumped.
4. **y-down orientation**: → turns clockwise on screen, D strafes to the player's right, and at angle π/2 W moves *down* the screen. Pinned by `walk_follows_facing`.
5. **The player never leaves the room** (clamped with radius 0.2). Pinned by `clamp_to_room_keeps_inside`; **movement check** below.

**Movement check:** `cargo run`: the player (yellow 5×5 dot, white 10-px direction line) starts mid-room facing right.
W/↑ walks the way the line points, S/↓ backs up, A/D strafe, ←/→ rotate the line smoothly, and Space doubles the speed.
Walking diagonally into each wall slides along it and never leaves the room. Speed doesn't change when the window is
dragged (frames get slower but `dt` compensates). Escape quits with code 0. R1's square is gone.

## Basics covered

| Rust basic (design, R2) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| Ownership, moving (E0382) | `r2_2` W1 | Step 1 (E0382 on purpose: `present(pixels: Vec<u32>)`) |
| Borrowing `&` vs `&mut` (E0502, E0499, E0596) | `r2_2` W2–W3 | Step 1 (E0596, E0502, E0499 on purpose); TODO-4 (`draw_player(&mut [u32], &Player)`) |
| `struct` + `impl` methods | `r2_1` W1–W2 | TODO-2 (`Player::new/turn/walk/clamp_to_room/update`) |
| `loop` | `r2_3` W3 | TODO-5 (game loop with `break`) |
| `while` | `r2_3` W2 | TODO-2 (`turn` normalises the angle) |
| `match` | `r2_3` W1 | TODO-1 (`input_from_keys`) |
| `std::time::Instant` | `r2_3` W3 | TODO-3 (`clamp_dt`), TODO-5 (measuring `dt`) |

---

### Task 1: Scaffold the R2 game code

**Files:**
- Modify: `raycast/lessons/main.rs` (keep `rgb`, `clear`, `put_pixel`, `clip_span`, `fill_rect` from R1; delete `step`, `next_pulse`, `describe`, `SQUARE` and their tests)
- Modify: `raycast/Cargo.toml` (`[[example]]` entries for Task 3)

**Interfaces:**
- Consumes: R0 `Window`, `Key`; R1 `rgb`, `clear`, `put_pixel`, `fill_rect`.
- Produces (`lessons/main.rs`):
  ```rust
  const TILE: usize = 16;            // pixels per world unit
  const ROOM_W: f64 = 20.0;          // room size in world units
  const ROOM_H: f64 = 12.5;
  const PLAYER_RADIUS: f64 = 0.2;
  const MOVE_SPEED: f64 = 3.0;       // units per second
  const TURN_SPEED: f64 = 2.5;       // radians per second
  const SPRINT: f64 = 2.0;           // speed multiplier while Space is held
  const MAX_DT: f64 = 0.1;           // seconds
  const PLAYER_COLOR: u32 = 0xFFFF00;
  const DIR_COLOR: u32 = 0xFFFFFF;
  #[derive(Debug, Clone, Copy, PartialEq)]
  struct Input { forward: f64, strafe: f64, turn: f64, sprint: bool } // each axis −1.0, 0.0 or 1.0
  #[derive(Debug)]
  struct Player { x: f64, y: f64, angle: f64 }
  impl Player {
      fn new(x: f64, y: f64, angle: f64) -> Player;          // TODO-2
      fn turn(&mut self, radians: f64);                      // TODO-2: keeps angle in [0, TAU) with `while`
      fn walk(&mut self, forward: f64, strafe: f64);         // TODO-2: units along facing / to the right
      fn clamp_to_room(&mut self);                           // TODO-2
      fn update(&mut self, input: Input, dt: f64);           // TODO-2: turn, walk, clamp
  }
  fn held_keys(window: &Window) -> Vec<Key>;                 // provided
  fn input_from_keys(keys: &[Key]) -> Input;                 // TODO-1
  fn direction(angle: f64) -> (f64, f64);                    // provided: (cos, sin); f64 methods are R4
  fn clamp_dt(elapsed: Duration) -> f64;                     // TODO-3
  fn draw_line(pixels: &mut [u32], x0: i32, y0: i32, x1: i32, y1: i32, color: u32); // provided (Bresenham with `loop`)
  fn draw_player(pixels: &mut [u32], player: &Player);       // TODO-4
  ```

- [ ] **Step 1: Write the code above.** Stub bodies are `todo!("TODO-n")` with their comment blocks from Task 5. `draw_line` is complete and commented as a reading exercise for `loop` + `break`. `held_keys` is a `for key in Key::ALL` loop that `push`es held keys.
- [ ] **Step 2: Write the `main` skeleton**: the window plus a `TODO-5` comment block describing the loop. A commented-out fallback loop lets the student see the window early.
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles (with unused warnings until TODO-5).

### Task 2: Failing tests

**Files:**
- Modify: `raycast/lessons/main.rs` (`mod tests`: add `fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }`)

- [ ] **Step 1: Write the tests:**
  - `input_from_keys_cases`: `&[]` → `Input { forward: 0.0, strafe: 0.0, turn: 0.0, sprint: false }`; `&[Key::W, Key::D, Key::Right]` → `{1.0, 1.0, 1.0, false}`; `&[Key::W, Key::S]` → `forward 0.0`; `&[Key::Up]` → `forward 1.0`; `&[Key::Down, Key::A, Key::Left, Key::Space]` → `{-1.0, -1.0, -1.0, true}`; `&[Key::Escape, Key::M]` → all zero.
  - `player_new_sets_fields`: `Player::new(5.0, 6.0, 1.0)` has `x == 5.0`, `y == 6.0`, `angle == 1.0`.
  - `turn_wraps_angle`: from 0, `turn(-0.5)` → `close(angle, TAU - 0.5)`; from 0, `turn(3.0 * TAU + 0.25)` → `close(angle, 0.25)`; from 0, `turn(TAU)` → `angle < TAU` and `close(angle, 0.0)`.
  - `walk_follows_facing`: `(5,5,0)`, `walk(1,0)` → `(6,5)`; `(5,5,FRAC_PI_2)`, `walk(1,0)` → `(5,6)`; `(5,5,0)`, `walk(0,1)` → `(5,6)` (right of east is down the screen); `(5,5,PI)`, `walk(1,0)` → `(4,5)`. All with `close`.
  - `clamp_to_room_keeps_inside`: `Player::new(-3.0, 50.0, 0.0)` after `clamp_to_room()` → `(0.2, 12.3)`.
  - `update_uses_speed_and_dt`: `(5,5,0)` + `update(forward 1, dt 0.5)` → `x == 6.5`; the same with `sprint: true` → `x == 8.0`; `update(turn 1, dt 0.2)` → `angle == 0.5`.
  - `clamp_dt_limits`: `clamp_dt(Duration::from_millis(16)) == 0.016`; `Duration::from_secs(5)` → `0.1`; `Duration::ZERO` → `0.0`.
  - `draw_player_marks_body_and_line`: `Player::new(10.0, 6.0, 0.0)` drawn into a blank buffer → pixel `(160, 96) == PLAYER_COLOR` and `(168, 96) == DIR_COLOR`; pixel `(150, 96) == 0`.
- [ ] **Step 2: Run `cargo test`.** Expected: R1's drawing tests pass; the 8 new tests fail with `not yet implemented`.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r2_1_structs_and_methods.rs`, `r2_2_ownership_and_borrowing.rs`, `r2_3_loops_match_and_time.rs`

- [ ] **Step 1: `r2_1_structs_and_methods.rs`**: `struct` definition and literal (with field-init shorthand), field access, `impl` blocks, associated functions (`Type::new`) vs methods, `self` / `&self` / `&mut self` (which one, and why), `Self`, `#[derive(Debug)]` + `{:?}`/`{:#?}` in one line (R3 explains derives). Python class with `__init__`, and C `struct` + functions taking `Player *`, side by side.
  - Worked examples: `struct Rect { w: f64, h: f64 }` with `Rect::square(s)`, `area(&self)`, `scale(&mut self, k: f64)`; `struct Counter { n: u32 }` with `tick(&mut self) -> u32`.
  - Mistakes: calling a method on a non-`mut` binding → `error[E0596]: cannot borrow \`r\` as mutable, as it is not declared as mutable`; a missing field in the literal → `error[E0063]: missing field \`h\` in initializer of \`Rect\``; `r.square(2.0)` → `error[E0599]: no method named \`square\` found … this is an associated function, not a method`; `{:?}` without the derive → `error[E0277]: \`Rect\` doesn't implement \`Debug\``.
  - Warm-ups: **W1** `struct Thermostat { target: f64 }` with `raise(&mut self, by: f64)` and `reading(&self) -> String`; prints `target 21.5`. **W2** add `Thermostat::new(t: f64) -> Thermostat` and print it with `{:?}`: `Thermostat { target: 18.0 }`.
- [ ] **Step 2: `r2_2_ownership_and_borrowing.rs`**: the three ownership rules; *move* on assignment and on passing to a function (for `Vec`/`String`); `Copy` types (integers, `f64`, `bool`, tuples of `Copy`); `.clone()` as an explicit, visible cost; `&T` (many readers) vs `&mut T` (one writer, no readers); a borrow lasts until its last use. **C contrast:** keeping a pointer into a `realloc`'d array, or using a buffer after `free`, compiles in C and corrupts memory at run time; the same shapes are E0502/E0382 at compile time in Rust. Python contrast: every name shares the object, so aliasing surprises (`b = a; b.append(…)`) are the norm.
  - Worked examples: `example_move_vec()` (moving a `Vec` into `fn consume(v: Vec<i32>) -> usize`, then the borrowing version `fn measure(v: &[i32]) -> usize`); `example_copy_vs_move()`; `example_two_readers()`; `example_one_writer()` (`fn add_one(v: &mut [i32])`); `example_push_after_last_use()` (shows that once the reader is done, `push` is allowed).
  - Mistakes, each as a `BROKEN` block with its message and a one-sentence reading of it: `error[E0382]: borrow of moved value: \`v\`` (+ the "value moved here" note); `error[E0502]: cannot borrow \`v\` as mutable because it is also borrowed as immutable` (a reader `&v[0]` alive across `v.push`); `error[E0499]: cannot borrow \`v\` as mutable more than once at a time`; `error[E0596]: cannot borrow \`v\` as mutable, as it is not declared as mutable`; `error[E0505]: cannot move out of \`v\` because it is borrowed`.
  - Warm-ups: **W1** a given program fails with E0382 because `total(scores)` takes a `Vec`; change only the signature and the call so it borrows; expected `total 12, still have 3 scores`. **W2** a given program fails with E0502 (`let best = &scores[0]; scores.push(9); println!("{best}")`); fix it by copying the value out first; expected `best was 5, now 4 scores`. **W3** write `fn add_bonus(scores: &mut [i32], bonus: i32)` and call it twice; expected `[7, 8, 9]`.
- [ ] **Step 3: `r2_3_loops_match_and_time.rs`**: `loop` (+ `break`, `break value`, `continue`), `while`, `for` over ranges and slices, `match` (with `|`, `_`, ranges `1..=9`, as an expression), exhaustiveness. No fallthrough, compared with C's `switch` (forgotten `break`) and Python's `match`. `std::time::Instant::now()`, `elapsed()`, `Duration`, `as_secs_f64()`, `Duration::from_millis`, and why `Instant` is monotonic (unlike the wall clock).
  - Worked examples: `example_first_power_over(1000)` (a `loop` that `break`s with `1024`); `example_halve_until_small()` (`while`); `fn grade(score: u32) -> char` (`match` with ranges); `example_timing()` (times summing 1..=1_000_000 and prints the milliseconds).
  - Mistakes: a missing case → `error[E0004]: non-exhaustive patterns: \`3_u32..=u32::MAX\` not covered`; match arms of different types → `error[E0308]: \`match\` arms have incompatible types`; `let x = if c { 1 };` → `error[E0317]: \`if\` may be missing an \`else\` clause`; `while n = 0` → `error[E0308]: mismatched types … expected \`bool\`, found \`()\``.
  - Warm-ups: **W1** `enum Dir { North, East, South, West }` is given; write `fn turn_right(d: Dir) -> Dir` with `match`; expected `North -> East -> South -> West -> North`. **W2** `fn normalise_degrees(d: f64) -> f64` with two `while` loops; expected `-30 -> 330`, `725 -> 5`, `360 -> 0`. **W3** a `loop` that spins until `start.elapsed() >= Duration::from_millis(50)`, counting iterations; expected `waited at least 50 ms: true` (the count varies).

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r2_1`, `r2_2`, `r2_3`: read, run, try every `BROKEN` block, and do the warm-ups until the output matches.
- [ ] **Step 2:** The agent checks the outputs and asks one quick question about E0502 before Task 5.

### Task 5 (student): The walking player

**Files:**
- Modify: `raycast/lessons/main.rs` (only `TODO(you)` bodies, plus the temporary error code in Step 1)

- [ ] **Step 1: Meet the borrow checker in the game (on purpose).** Type each snippet into `main`, run `cargo build`, read the error, then undo it:
  - (a) `let player = Player::new(10.0, 6.0, 0.0); player.turn(0.1);` → **E0596**. Fix: `let mut`.
  - (b) Add `fn present(window: &mut Window, pixels: Vec<u32>) -> bool { window.frame(&pixels) }` and call it in a two-iteration `for` loop → **E0382** "value moved here, in previous iteration of loop". Fix: take `&[u32]`.
  - (c) `let before = &player; player.update(input, dt); println!("{}", before.x);` → **E0502**. Fix: copy the number out first (`let before_x = player.x;`), because `f64` is `Copy`.
  - (d) `let a = &mut pixels; let b = &mut pixels; clear(a, 0); draw_player(b, &player);` → **E0499**. Fix: use one borrow after the other.
  - Agent's note (written in the TODO comment): (c) and (d) are exactly the C bugs "pointer into memory that just changed" and "two writers to one buffer".
- [ ] **Step 2: TODO-1 `input_from_keys`** (~12 lines). Approach: start from an all-zero `Input`, loop over the slice, and `match` each key to the field it changes (`+= 1.0` or `-= 1.0`); `Space` sets `sprint`; `_ => {}` ignores the rest. HINT 1: `r2_3`'s `turn_right`, but each arm is a statement, not a value. HINT 2: `for key in keys { match key { Key::W | Key::Up => input.forward += 1.0, … _ => {} } }`. HINT 3: `keys` is `&[Key]`, so `key` is `&Key`; match on `*key` or write `&Key::W` patterns, and the compiler accepts both forms. Check: `cargo test input_from_keys` passes.
- [ ] **Step 3: TODO-2 `impl Player`** (~25 lines). Approach: `new` is a struct literal. `turn` adds, then uses two `while` loops to bring the angle into range. `walk` gets `(dx, dy) = direction(self.angle)` and adds `forward` along `(dx, dy)` and `strafe` along `(-dy, dx)`. `clamp_to_room` uses `f64::clamp`. `update` calls the other three with speeds × `dt`. HINT 1: draw the facing arrow and its right-hand perpendicular on paper with y pointing down; check them against `walk_follows_facing`. HINT 2: `self.x += dx * forward - dy * strafe;`. HINT 3: `update`: `self.turn(input.turn * TURN_SPEED * dt); let speed = MOVE_SPEED * if input.sprint { SPRINT } else { 1.0 }; self.walk(input.forward * speed * dt, input.strafe * speed * dt); self.clamp_to_room();`. Check: `cargo test player turn walk clamp update` (or plain `cargo test`) makes 5 tests pass.
- [ ] **Step 4: TODO-3 `clamp_dt`** (1 line). HINT 1: `Duration` has `as_secs_f64()`. HINT 2: `f64` has `.min(other)`. Check: `cargo test clamp_dt` passes.
- [ ] **Step 5: TODO-4 `draw_player`** (~5 lines). Approach: convert world → pixels (`× TILE`, `as i32`); draw the direction line from the centre to 10 px along `direction(angle)` with `draw_line`; then the 5×5 body with `fill_rect(cx - 2, cy - 2, 5, 5, …)`. Note the parameter types: which one is borrowed mutably, and why the other isn't. HINT 1: the line goes first, so the body isn't overwritten. HINT 2: `let cx = (player.x * TILE as f64) as i32;`. HINT 3: the line's end is `cx + (dx * 10.0) as i32`. Check: `cargo test draw_player` passes.
- [ ] **Step 6: TODO-5 the game loop** (~15 lines). Approach: before the loop, `let mut player = Player::new(ROOM_W / 2.0, ROOM_H / 2.0, 0.0)` and `let mut last = Instant::now()`. In a `loop`: measure `dt` with `clamp_dt(last.elapsed())` and reset `last`; `let keys = held_keys(&window)`; quit on Escape; `player.update(input_from_keys(&keys), dt)`; `clear` to `0x202020`; `draw_player`; `if !window.frame(&pixels) { break; }`. HINT 1: reset `last` straight after measuring, before any slow work. HINT 2: `let now = Instant::now(); let dt = clamp_dt(now - last); last = now;`. HINT 3: `if keys.contains(&Key::Escape) { break; }`. Check: the **movement check** above.
- [ ] **Step 7: Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.** Expected: clean; all tests pass (R0 6, R1 6 kept, R2 8).
- [ ] **Step 8: Agent review.** Look for `.clone()` used to silence the borrow checker (anti-goal), `&mut self` where `&self` is enough, and hidden frame-rate dependence (a speed not multiplied by `dt`). Check-in questions: (1) "In error (c), why does copying `player.x` fix it, while copying `player` would need `Clone`?" (2) "Which C bug from the course does E0502 prevent? Describe the C version in one sentence."
