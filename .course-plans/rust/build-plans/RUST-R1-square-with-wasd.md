# R1 "A Square You Move with WASD": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffold, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** Draw into a `Vec<u32>` through slices, with clipped rectangles, and move a 20×20 square with WASD (Space = faster). The square's colour pulses using deliberate `u8` wrap-around.

**Architecture:** Everything stays in `lessons/main.rs` (modules come in R5). Drawing functions take
`pixels: &mut [u32]`, a borrowed view of the `Vec` owned by `main`, so they work the same in tests (a fresh `vec!`)
and in the game. Coordinates are `i32` (they can be negative or off-screen); they become `usize` only after
clipping, at the moment of indexing. `clip_span` does the clipping arithmetic in `i64`, so no input can overflow.
The square's position is a tuple `(i32, i32)` (structs come in R2).

**Tech Stack:** Rust 1.100 (edition 2024), cargo; the C window from R0 through `lessons/window.rs`.

**Spec:** `course-plans/3-rust-course.md` (step R1)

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

1. **Negative coordinates cast to `usize`**: `-1i32 as usize` is 18446744073709551615, so a missing check panics with "index out of bounds". `put_pixel` checks *before* casting. Pinned by `put_pixel_ignores_off_screen` (Task 2); the student triggers the panic on purpose in Task 5.
2. **Overflow in clipping**: `x + w` with `x` near `i32::MAX` panics in debug builds. `clip_span` widens to `i64`. Pinned by `clip_span_cases` (the `i32::MAX - 1` case) and `fill_rect_clips`.
3. **Partly or fully off-screen rectangles** draw exactly the visible part; zero or negative sizes draw nothing. Pinned by `fill_rect_inside` and `fill_rect_clips`.
4. **The pulse must wrap, not panic**: `255u8 + 1` panics in debug. `next_pulse` uses `wrapping_add`. Pinned by `pulse_wraps`; the student sees the panic first.
5. **The square never leaves the screen**, even when moving fast into a corner. Pinned by `step_clamps_to_screen`; **movement check** (below).

**Movement check:** `cargo run`: W/A/S/D move the square 2 px per frame, and with Space held 4 px. It stops flush against every edge (try each corner while moving diagonally). Releasing all keys stops it immediately. The console prints `square at (x, y)` only on frames where it moved. Escape quits with code 0.

## Basics covered

| Rust basic (design, R1) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `let` / `let mut`, shadowing | `r1_1` W1–W2 | TODO-9 (`let mut pos`, shadowed `speed`) |
| Integer types and overflow (panics in debug) | `r1_2` W1 | TODO-7 (`next_pulse`, after seeing the panic) |
| `as` casts | `r1_2` W1, W3 | TODO-1 (`rgb`), TODO-3, TODO-4 |
| Tuples | `r1_2` W2 | TODO-4 (returns `(usize, usize)`), TODO-6 (`step`) |
| `println!` / `format!` | `r1_2` W3 | TODO-8 (`describe`), TODO-9 |
| `Vec<u32>` | `r1_3` W2 | TODO-9 (`vec![…]`, passing `&mut pixels`) |
| Slices `&mut [u32]` and bounds checking | `r1_3` W1–W3 | TODO-2, TODO-3 (plus the on-purpose panic), TODO-5 |
| Functions, `usize` indexing | all warm-ups | TODO-1 … TODO-8 |

---

### Task 1: Scaffold the R1 game code

**Files:**
- Modify: `raycast/lessons/main.rs` (replace the R0 gradient demo; keep `WIDTH`, `HEIGHT`, `SCALE`)
- Modify: `raycast/Cargo.toml` (add the three `[[example]]` entries for Task 3)

**Interfaces:**
- Consumes: `Window::open/frame/key_down`, `Key` (R0).
- Produces (`lessons/main.rs`):
  ```rust
  const SQUARE: i32 = 20;                                             // side length in pixels
  fn rgb(r: u8, g: u8, b: u8) -> u32;                                 // TODO-1
  fn clear(pixels: &mut [u32], color: u32);                           // TODO-2
  fn put_pixel(pixels: &mut [u32], x: i32, y: i32, color: u32);       // TODO-3: ignore off-screen
  fn clip_span(start: i32, len: i32, limit: usize) -> (usize, usize); // TODO-4: visible [begin, end)
  fn fill_rect(pixels: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32); // TODO-5
  fn step(pos: (i32, i32), dx: i32, dy: i32) -> (i32, i32);           // TODO-6: clamped to screen
  fn next_pulse(p: u8) -> u8;                                         // TODO-7: wraps 255 -> 0
  fn describe(pos: (i32, i32)) -> String;                             // TODO-8: "square at (x, y)"
  ```
  `clip_span` contract: `begin = clamp(start, 0, limit)`, `end = clamp(start + len, 0, limit)` computed in `i64`; if `end < begin` then `end = begin`.

- [ ] **Step 1: Write the stubs.** Each body is `todo!("TODO-n")`, with the TODO comment block from Task 5 above it (approach + HINT 1/2/3). `rgb`'s comment repeats the `0x00RRGGBB` diagram from the C course's `draw.c`.
- [ ] **Step 2: Write the `main` skeleton.** It opens the window, then a `TODO-9` block (comments only) describing the loop. A working fallback loop (clear to `0x202020`, `frame`, Escape) stays below it, commented out, so the student can see the window before TODO-9 is done. Every function is called from `main`, so there are no `dead_code` warnings once TODO-9 is written.
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles, with `unused` warnings that TODO-9 will remove.

### Task 2: Failing tests

**Files:**
- Modify: `raycast/lessons/main.rs` (`#[cfg(test)] mod tests` at the bottom; helper `fn blank() -> Vec<u32> { vec![0; WIDTH * HEIGHT] }` and `fn count(p: &[u32], c: u32) -> usize`)

- [ ] **Step 1: Write the tests:**
  - `rgb_packs_channels`: `rgb(0x12, 0x34, 0x56) == 0x123456`; `rgb(255, 255, 255) == 0xFFFFFF`; `rgb(255, 0, 0) == 0xFF0000`; `rgb(0, 0, 1) == 0x000001`.
  - `clear_sets_every_pixel`: after `clear(&mut p, 0x123456)`, `p[0]`, `p[63_999]` and `p[100 * 320 + 160]` are `0x123456`, and `count(&p, 0x123456) == 64_000`.
  - `put_pixel_ignores_off_screen`: `put_pixel` at `(-1, 0)`, `(320, 0)`, `(0, 200)`, `(0, -1)` and `(i32::MIN, i32::MIN)` leaves `count(&p, 0) == 64_000`; `put_pixel(&mut p, 319, 199, 7)` sets `p[63_999] == 7`.
  - `clip_span_cases`: `(-5, 10, 320) → (0, 5)`; `(315, 100, 320) → (315, 320)`; `(400, 5, 320) → (320, 320)`; `(10, 0, 320) → (10, 10)`; `(10, -3, 320) → (10, 10)`; `(i32::MAX - 1, 10, 320) → (320, 320)`; `(i32::MIN, i32::MAX, 320) → (0, 0)`.
  - `fill_rect_inside`: `fill_rect(&mut p, 10, 20, 5, 3, 0xFF)` → `count == 15`; `(10,20)` and `(14,22)` set; `(15,20)` and `(10,23)` not.
  - `fill_rect_clips`: `(-5,-5,10,10)` → 25 pixels; `(315,195,100,100)` → 25; `(400,10,5,5)` → 0; `(10,10,0,5)` → 0; `(10,10,5,-3)` → 0; `(i32::MAX - 1, 0, 10, 10)` → 0 with no panic.
  - `step_clamps_to_screen`: `step((0, 0), -3, 0) == (0, 0)`; `step((300, 180), 5, 5) == (300, 180)` (max x = 320 − 20, max y = 200 − 20); `step((100, 100), 2, -2) == (102, 98)`; `step((299, 0), 4, 0) == (300, 0)`.
  - `pulse_wraps`: `next_pulse(7) == 8`; `next_pulse(254) == 255`; `next_pulse(255) == 0`.
  - `describe_formats_position`: `describe((10, -3)) == "square at (10, -3)"`.
- [ ] **Step 2: Run `cargo test`.** Expected: every test fails with `not yet implemented: TODO-n`.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r1_1_variables.rs`, `r1_2_numbers_and_tuples.rs`, `r1_3_vec_and_slices.rs`

Same layout as R0: explanation with Python | C | Rust tables, worked examples as functions that `main` calls, `BROKEN`/`GOOD` mistake pairs with the exact error, and warm-ups with expected output. Explanation clearly outweighs exercise.

- [ ] **Step 1: `r1_1_variables.rs`**: `let`, `let mut`, why immutability is the default, shadowing (`let x = …; let x = …;`) compared with Python rebinding and C's "redefinition" error, the block `{ }` as an expression, type inference vs annotations, `const` in one line (R3 goes deeper).
  - Worked examples: `example_counter()` (a `mut` counter in a `for` loop over `1..=3`); `example_shadow_parse()` (`let size = "42"; let size: i32 = size.parse().expect("number");` prints `size + 1 = 43`); `example_block_value()`.
  - Mistakes: assigning to a non-`mut` variable → `error[E0384]: cannot assign twice to immutable variable \`x\`` (the `help: consider making this binding mutable` line); an unneeded `mut` → `warning: variable does not need to be mutable`; using a variable before giving it a value → `error[E0381]: used binding \`x\` isn't initialized`.
  - Warm-ups: **W1** `let speed = 2;` then shadow it to `speed * 3` when a `bool` `fast` is true; prints `speed 6`. **W2** a `mut` total summing 1..=4; prints `total 10`.
- [ ] **Step 2: `r1_2_numbers_and_tuples.rs`**: the integer table (`i8`…`i64`, `u8`…`u64`, `isize`/`usize`) against C and Python (Python ints never overflow). Overflow: debug builds panic (`attempt to add with overflow`), release builds wrap; `wrapping_add`, `checked_add`, `saturating_add`. `as` casts: truncation (`300i32 as u8 == 44`), sign (`-1i32 as usize`), float→int saturates and NaN becomes 0 (versus C, where it's undefined behaviour). Integer division truncates. Tuples: `(i32, i32)`, `.0`/`.1`, destructuring `let (x, y) = p;`. Formatting: `{}`, `{:?}`, `{:#010X}`, `{:>5}`, `format!` returns a `String`, `println!` prints one.
  - Worked examples: `example_overflow_kinds()` (prints `wrapping 250+10 = 4`, `checked 250+10 = None`, `saturating 250+10 = 255`); `example_casts()`; `fn min_max(a: i32, b: i32) -> (i32, i32)` and its destructuring; `example_format()`.
  - Mistakes: `let n: usize = 3; let i: i32 = 1; n + i` → `error[E0308]: mismatched types` + `error[E0277]: cannot add \`i32\` to \`usize\``; `let b: u8 = 256;` → `error: literal out of range for \`u8\``; `println!("{}", (1, 2))` → `error[E0277]: \`({integer}, {integer})\` doesn't implement \`std::fmt::Display\`` (use `{:?}`); a runtime `attempt to multiply with overflow` panic and how to read its `src:line:col`.
  - Warm-ups: **W1** `fn next_hue(h: u8) -> u8` adds 10 and wraps; prints `250 -> 4`. Also print `-2i32 as u8` and predict it first (`254`). **W2** `fn swap_pair(p: (i32, i32)) -> (i32, i32)`; prints `(3, -1) -> (-1, 3)`. **W3** print `0x00FF8800u32` as `0x00FF8800` with `{:#010X}`, and build `let s = format!("{} items", 3);` then print `s.len() = 7`.
- [ ] **Step 3: `r1_3_vec_and_slices.rs`**: `Vec::new`, `vec![value; n]`, `push`, `len`, indexing with `usize` only, ranges `a..b`/`a..=b`, slices `&v[a..b]` and `&mut v[a..b]`, why functions take `&[T]`/`&mut [T]` rather than `&Vec<T>` (a `&mut Vec` becomes a `&mut [T]` automatically), `for x in v.iter_mut() { *x = … }`, `.fill()`, the bounds-check panic, and `.get(i)` in one line (`Option`, R4). **C contrast:** in C, `buf[64000] = 0` silently overwrites whatever is next (the C course needed AddressSanitizer); in Rust it stops at once with the length and the index.
  - Worked examples: `fn sum(values: &[i32]) -> i32`; `fn double_all(values: &mut [i32])`; `example_grid_row()` (a 4×3 `Vec<char>` grid, fill row 1 through `&mut grid[1 * 4..2 * 4]`, print it as 3 lines).
  - Mistakes: `v[i]` with `i: i32` → `error[E0277]: the type \`[u32]\` cannot be indexed by \`i32\``; passing `v` where `&mut [u32]` is expected → `error[E0308]: mismatched types … expected \`&mut [u32]\`, found \`Vec<u32>\``; `let v = vec![…]; v[0] = 1;` → `error[E0596]: cannot borrow \`v\` as mutable, as it is not declared as mutable`; `v[10]` on a length-3 Vec → panic `index out of bounds: the len is 3 but the index is 10`.
  - Warm-ups: **W1** `fn count_zeros(v: &[u8]) -> usize`; prints `zeros: 3` for `[0, 5, 0, 0, 9]`. **W2** `fn fill_column(grid: &mut [char], width: usize, col: usize, c: char)` on a 5×3 grid of `'.'`; printing it shows `..#..` three times. **W3** uncomment the line that indexes past the end and read the panic message (expected: `the len is 15 but the index is 15`).

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r1_1`, `r1_2`, `r1_3` in order: read, run (`cargo run --example r1_1_variables` and so on), try every `BROKEN` line, and do the warm-ups until the output matches.
- [ ] **Step 2:** The agent checks the outputs and answers questions.

### Task 5 (student): Drawing with slices and moving the square

**Files:**
- Modify: `raycast/lessons/main.rs` (only `TODO(you)` bodies)

- [ ] **Step 1: TODO-1 `rgb`** (1–3 lines). Approach: widen each `u8` to `u32` first, then shift red 16 and green 8 places and combine with `|`. HINT 1: shifting a `u8` left by 16 loses the bits, so cast first. HINT 2: `(r as u32) << 16`. HINT 3: `(r as u32) << 16 | (g as u32) << 8 | b as u32`, in that order. Check: `cargo test rgb` passes.
- [ ] **Step 2: TODO-2 `clear`** (3 lines). Approach: visit every element of the slice and overwrite it. HINT 1: `r1_3`'s `double_all`. HINT 2: `for p in pixels.iter_mut() { … }`. HINT 3: inside the loop, assign through `*p`. Check: `cargo test clear` passes.
- [ ] **Step 3: TODO-3 `put_pixel`** (4 lines). **First, on purpose**, write only `pixels[y as usize * WIDTH + x as usize] = color;` and run `cargo test put_pixel`. Expected: panic `index out of bounds: the len is 64000 but the index is 18446744073709551615`. Explain where that number comes from (`-1 as usize`). Then write it properly. Approach: test the range in `i32` (where negatives exist), and only then cast. HINT 1: four comparisons joined with `&&`, against `0` and `WIDTH as i32`. HINT 2: `if x >= 0 && x < WIDTH as i32 && … { … }`. HINT 3: inside, `let (x, y) = (x as usize, y as usize);` then index `y * WIDTH + x`. Check: `cargo test put_pixel` passes.
- [ ] **Step 4: TODO-4 `clip_span`** (~6 lines). Approach: on paper, work out the visible part of `start..start+len` inside `0..limit` for the seven test cases; then widen to `i64`, clamp both ends, fix `end < begin`, and cast back. HINT 1: `i64` has room for `i32::MAX + i32::MAX`. HINT 2: `let begin = (start as i64).clamp(0, limit as i64);`. HINT 3: `end` likewise from `start as i64 + len as i64`; `let end = end.max(begin);` (shadowing!); return `(begin as usize, end as usize)`. Check: `cargo test clip_span` passes.
- [ ] **Step 5: TODO-5 `fill_rect`** (~6 lines). Approach: clip x and y with `clip_span`, then two nested `for` loops over the clipped `usize` ranges. HINT 1: destructure the tuple: `let (x0, x1) = …`. HINT 2: `for row in y0..y1 { for col in x0..x1 { … } }`. HINT 3: the index is `row * WIDTH + col`; no checks are needed inside, because clipping already made the ranges valid. Check: `cargo test fill_rect` passes.
- [ ] **Step 6: TODO-6 `step`** (3 lines). Approach: add the movement, then clamp each coordinate to `0..=WIDTH - SQUARE` (and the same for height). HINT 1: `i32` has `.clamp(min, max)`. HINT 2: `let x = (pos.0 + dx).clamp(0, WIDTH as i32 - SQUARE);`. HINT 3: same for `y`, then return `(x, y)`. Check: `cargo test step` passes.
- [ ] **Step 7: TODO-7 `next_pulse`.** **First, on purpose**, write `p + 1` and run `cargo test pulse`. Expected: panic `attempt to add with overflow`. Then run `cargo test --release pulse` and see it pass (release wraps silently: the C behaviour). Fix it so both agree. HINT 1: `r1_2`'s `example_overflow_kinds`. HINT 2: `p.wrapping_add(…)`. Check: `cargo test pulse` passes in both modes.
- [ ] **Step 8: TODO-8 `describe`** (1 line). HINT 1: `format!` works like `println!` but returns the text. HINT 2: `format!("square at ({}, {})", …)`. Check: `cargo test describe` passes.
- [ ] **Step 9: TODO-9 the game loop in `main`** (~20 lines). Approach: before the loop: `let mut pixels = vec![…]`, `let mut pos = (150, 90)`, `let mut pulse: u8 = 0`. Each frame: `let speed = 2;` then **shadow** it to 4 if Space is held; build `dx`/`dy` from W/A/S/D; `let new_pos = step(pos, dx * speed, dy * speed)`; if it differs from `pos`, `println!("{}", describe(new_pos))`; store it; advance `pulse`; `clear` to `0x202020`; `fill_rect` the square in `rgb(255, pulse, 0)`; `frame`; quit on Escape or close. HINT 1: start with `let mut dx = 0;` and add or subtract 1 per key. HINT 2: `let speed = if window.key_down(Key::Space) { speed * 2 } else { speed };`. HINT 3: `fill_rect(&mut pixels, pos.0, pos.1, SQUARE, SQUARE, rgb(255, pulse, 0));` then `if !window.frame(&pixels) || window.key_down(Key::Escape) { break; }` (with `loop { … }`, which R2 explains; one line of comment is enough here). Check: the **movement check** above.
- [ ] **Step 10: Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.** Expected: clean; R0's 6 tests + R1's 9 tests pass.
- [ ] **Step 11: Agent review.** Look for casts placed before checks, `as` used where `.clamp`/`i64` belongs, needless `mut`, and loops that write `pixels[...]` through checked indexing in the inner loop (fine, and why the optimiser often removes the check). Check-in questions: (1) "In C, `fill_rect` with `x = INT_MAX - 1` was undefined behaviour. What does each Rust build mode do with `x + w` there, and what did you do instead?" (2) "Why does `clear` take `&mut [u32]` and not `Vec<u32>`?"
