# R0 "Your C Window in a Rust Program": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffold, failing tests, lesson programs). The student has **never written Rust**, so the lesson programs explain
> every new piece of syntax before any exercise uses it. The agent reveals hints only when the student asks, then reviews the student's code.

**Goal:** Create the cargo project, compile the student's C `window.c` into it with a build script, and wrap the
three C functions in a safe Rust `Window` type. The window shows a red/blue gradient whose green changes while W/A/S/D are held.

**Architecture:** `lessons/build.rs` runs clang on `../../c/raycast/lessons/window.c`, archives the object into
`libwindow.a` in `OUT_DIR`, and tells cargo to link it plus the Cocoa, CoreGraphics and QuartzCore frameworks.
`lessons/window.rs` is the **only** module allowed to use `unsafe`. It declares the C functions in an
`unsafe extern "C"` block and exposes a safe `Window` (`open` / `frame` / `key_down`) that checks every argument
before it crosses into C. A process-wide `Claim`, released in `Drop`, makes "only one window" a rule the type
system enforces. `lessons/main.rs` is safe code only.

**Tech Stack:** Rust 1.100 (edition 2024), cargo, a build script using `std::process::Command`, Apple clang (CLT 26.6), `ar`, Cocoa + CoreGraphics + QuartzCore (inside `window.c` only).

**Spec:** `course-plans/3-rust-course.md` (step R0)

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

1. **The pixel buffer length must match the window exactly.** C's `window_frame` reads `width * height` values from a bare pointer and would read past a short buffer. `Window::frame` calls `check_frame_len`, which panics with a clear message. Pinned by `short_frame_is_rejected` and `long_frame_is_rejected` (Task 2).
2. **The `Key` values must match `window.h`'s enum order.** A mismatch compiles fine and silently reads the wrong key. Pinned by `key_values_match_window_h` (Task 2).
3. **Only one window at a time, and the claim is released however its owner ends** (normal drop or panic). Pinned by `claim_is_exclusive_and_released` (Task 2). It is one test on purpose: the claim is process-wide, and `cargo test` runs tests in parallel.
4. **Bad arguments never reach C**: a title with an interior NUL, or a zero or too-large size, returns `Err`. Pinned by `check_args_rejects_bad_input` (Task 2).
5. **Build-script paths and rebuilds**: `Command` doesn't expand `~`, so the path is built from `CARGO_MANIFEST_DIR`. Editing `window.c` must rebuild it; editing `main.rs` must not rerun clang. A missing `window.c` panics with a message naming the path. Manual checks in Task 5, Step 1.

## Basics covered (each typed by the student in a warm-up, then used in a game TODO)

| Rust basic (design, R0) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `cargo new`, `build`, `run` | `r0_1` W1–W2 (`cargo new` scratch project) | Step 1 (`cargo build -vv`), Step 6 (`cargo run`) |
| Build script compiling `window.c` with clang | `r0_1` W3 (`Command` runs `clang --version`) | TODO-1 (`lessons/build.rs`) |
| `extern "C"` | `r0_3` W1–W2 (`abs`, `strlen` from libc) | TODO-2 (the `unsafe extern "C"` block) |
| `unsafe`, raw pointers, kept in one module | `r0_3` W2–W3 | TODO-3 (`check_frame_len`), TODO-4 (`open`/`frame`/`key_down` + `// SAFETY:`) |
| Safe `Window` wrapper with `Drop` | `r0_4` W1–W2 | TODO-5 (`impl Drop for Claim`) + the E0040 exercise |
| *(Prerequisite syntax, not a design topic)* `fn`, `let`, `if`, types, method calls | `r0_2` W1–W2 | TODO-6 (`green` in `main`) |

No movement yet: R0 reacts to keys (the gradient's green). Movement starts in R1.

---

### Task 1: Cargo project scaffold

**Files:**
- Create: `raycast/Cargo.toml`, `raycast/.cargo/config.toml`
- Create: `raycast/lessons/build.rs` (skeleton with `TODO(you)`)
- Create: `raycast/lessons/window.rs` (types + stubs with `TODO(you)`)
- Create: `raycast/lessons/main.rs`
- Create: `raycast/lessons/00_READ_ME_FIRST.rs` (comments only, never compiled), `raycast/lessons/assets/`, `raycast/tests/` (empty until R5)

**Interfaces:**
- Consumes (C, from `window.h`): `bool window_open(const char *title, int width, int height, int scale); bool window_frame(const uint32_t *pixels); bool window_key_down(Key key);`, where `Key` is `W A S D UP DOWN LEFT RIGHT SPACE TAB M ESCAPE F12` = 0…12.
- Produces (`lessons/window.rs`; the safe API stays unchanged through R10):
  ```rust
  pub const KEY_COUNT: usize = 13;
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  #[repr(i32)]
  pub enum Key { W = 0, A, S, D, Up, Down, Left, Right, Space, Tab, M, Escape, F12 }
  impl Key { pub const ALL: [Key; KEY_COUNT]; }              // in enum order
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum WindowError { AlreadyOpen, BadTitle, BadSize, OpenFailed }
  pub struct Window { width: usize, height: usize, _claim: Claim, _main_thread_only: PhantomData<*const ()> }
  impl Window {
      pub fn open(title: &str, width: usize, height: usize, scale: usize) -> Result<Window, WindowError>; // TODO-4
      pub fn frame(&mut self, pixels: &[u32]) -> bool;   // TODO-4: false once closed
      pub fn key_down(&self, key: Key) -> bool;          // TODO-4
      pub fn width(&self) -> usize;
      pub fn height(&self) -> usize;
  }
  pub(crate) struct Claim { _private: () }
  pub(crate) fn claim() -> Option<Claim>;                 // provided: AtomicBool swap (explained in R9)
  // impl Drop for Claim                                  // TODO-5
  pub(crate) fn check_args(title: &str, width: usize, height: usize, scale: usize)
      -> Result<(CString, c_int, c_int, c_int), WindowError>;   // provided
  pub(crate) fn check_frame_len(len: usize, width: usize, height: usize); // TODO-3: panics on mismatch
  ```
- Produces (`lessons/main.rs`): `const WIDTH: usize = 320; const HEIGHT: usize = 200; const SCALE: usize = 3;` and `fn fill_gradient(pixels: &mut [u32], green: u8)` (provided: red = `x*255/319`, blue = `y*255/199`).

- [ ] **Step 1: Create the project.** `cd ~/Desktop/code/rust && cargo new raycast`. Then move `src/main.rs` to `lessons/main.rs`, delete `src/`, and write `Cargo.toml` with the paths from the Global Constraints. Add `[[example]]` entries for `r0_1_hello_cargo`, `r0_2_functions_and_types`, `r0_3_ffi_unsafe` and `r0_4_drop`, and the comment `# Rule: no crates. This table stays empty.` above `[dependencies]`. Create `.cargo/config.toml` with `[build]` `target-dir = ".build"`.
- [ ] **Step 2: Write `lessons/00_READ_ME_FIRST.rs`** (comments only, modelled on the C course's `00_READ_ME_FIRST.c`): the two folders, the three kinds of file in `lessons/` (lesson programs `rN_k_*.rs`, game files, `window.rs`/`build.rs`), and the commands: `cargo run --example <name>`, `cargo test`, `cargo run`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt`. It also explains how to ask for a hint.
- [ ] **Step 3: Write the `lessons/build.rs` skeleton.** It computes `window_c = <CARGO_MANIFEST_DIR>/../../c/raycast/lessons/window.c`, `window_h` next to it, `out_dir`, `obj = out_dir/window.o` and `lib = out_dir/libwindow.a` (all `PathBuf`). If `window_c` doesn't exist, it panics with `window.c not found at <path>: finish the C course's M12 first`. Then comes the `TODO(you)` block with the TODO-1 comment text (Task 5).
- [ ] **Step 4: Write `lessons/window.rs`** with everything under Interfaces. `claim()`, `check_args` and the `Key`/`WindowError` types are complete and commented line by line (derive, `repr`, `pub(crate)` get one sentence each, plus "explained in R3/R5/R9"). `check_args` returns `BadTitle` for an interior `\0`, and `BadSize` if any of width/height/scale is 0 or doesn't fit in `c_int` (`i32::try_from`), or if `width * scale` or `height * scale` overflows `i32`. The `unsafe extern "C"` block, `Window::open/frame/key_down`, `check_frame_len` and `impl Drop for Claim` are left as `todo!("TODO-n")` or comments, each with the TODO comment block from Task 5 above it. The module's doc comment explains: "the only file with `unsafe`; every block has a `// SAFETY:` comment". It also says the C window has no close function, so in R0–R9 `Drop` only releases the claim, and R10's `Drop` will close the real NSWindow. `_main_thread_only` makes `Window` neither `Send` nor `Sync` (Cocoa is main-thread-only; explained in R9).
- [ ] **Step 5: Write `lessons/main.rs`.** Crate attributes: `#![deny(unsafe_code)]`, `#![deny(clippy::undocumented_unsafe_blocks)]`. Then `#[allow(unsafe_code)] mod window;` and `use window::{Key, Window};`. `main` opens the window (`"Raycast"`, `WIDTH`, `HEIGHT`, `SCALE`) with `.expect("could not open the window")`, makes `let mut pixels = vec![0u32; WIDTH * HEIGHT];`, and loops: `let green: u8 = 0; // TODO-6`, `fill_gradient(&mut pixels, green)`, then `if !window.frame(&pixels) || window.key_down(Key::Escape) { break; }`. Every line gets a short comment for a reader who has never seen Rust.
- [ ] **Step 6: Run `cargo build`.** Expected: a link error listing `_window_open`, `_window_frame` and `_window_key_down` as undefined symbols, because the build script doesn't compile `window.c` yet.

### Task 2: Failing tests

**Files:**
- Modify: `raycast/lessons/window.rs` (add `#[cfg(test)] mod tests` at the bottom, with a comment explaining what `#[cfg(test)]` and `#[test]` mean; R4 teaches writing them)

**Interfaces:**
- Consumes: `Key`, `KEY_COUNT`, `claim`, `check_args`, `check_frame_len`, `WindowError` from Task 1.

- [ ] **Step 1: Write the tests** (none opens a window):
  - `key_values_match_window_h`: `Key::W as i32 == 0`, `Key::D as i32 == 3`, `Key::Up as i32 == 4`, `Key::Right as i32 == 7`, `Key::Space as i32 == 8`, `Key::M as i32 == 10`, `Key::Escape as i32 == 11`, `Key::F12 as i32 == 12`, `Key::ALL.len() == KEY_COUNT`, and `Key::ALL[i] as usize == i` for every `i`.
  - `claim_is_exclusive_and_released`: `let a = claim()` is `Some`; `claim()` is `None` while `a` lives; after `drop(a)`, `claim()` is `Some` again (drop that one too). Then `std::panic::catch_unwind(|| { let _c = claim().unwrap(); panic!("boom"); })` is `Err`, and `claim()` is `Some` afterwards.
  - `check_args_rejects_bad_input`: `check_args("Raycast", 320, 200, 3)` is `Ok` with ints `(320, 200, 3)`; `("a\0b", 320, 200, 3)` → `Err(BadTitle)`; `("x", 0, 200, 3)`, `("x", 320, 0, 3)`, `("x", 320, 200, 0)` → `Err(BadSize)`; `("x", usize::MAX, 200, 3)` → `Err(BadSize)`; `("x", 1_000_000_000, 200, 3)` → `Err(BadSize)` (`width * scale` overflows `i32`).
  - `exact_frame_is_accepted`: `check_frame_len(64_000, 320, 200)` returns normally.
  - `short_frame_is_rejected`: `#[should_panic(expected = "pixel buffer has 63999 pixels, the window needs 64000")]` on `check_frame_len(63_999, 320, 200)`.
  - `long_frame_is_rejected`: `#[should_panic(expected = "pixel buffer has 64001 pixels, the window needs 64000")]`.
- [ ] **Step 2: Run `cargo test`.** Expected: it still fails to link (TODO-1 isn't written yet). Add a comment above the tests saying which tests pass after which TODO.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r0_1_hello_cargo.rs`, `r0_2_functions_and_types.rs`, `r0_3_ffi_unsafe.rs`, `r0_4_drop.rs`

Each file follows the same layout: (1) the explanation in `//` comments, with Python | C | Rust side-by-side tables; (2) the **worked examples**: real functions that `main` calls, each printing what it shows; (3) **common mistakes**: each as a commented-out `BROKEN` line next to its `GOOD` line, with the exact rustc error code and message gist, and how to read it (file:line:col, the `^^^` marker, the `help:` line); (4) **warm-up `TODO(you)`s** with expected output in a comment. Explanation must clearly outweigh exercise (roughly 3:1 lines). The program compiles and runs as shipped (warm-ups are `todo!()` behind a commented call, or commented code), so `cargo run --example` works before the student starts.

- [ ] **Step 1: `r0_1_hello_cargo.rs`**: what cargo is (compared with `make` and `python file.py`), `cargo new/build/run/check`, debug vs release, where the output goes (`.build/`). Covers `fn main`, `println!` with `{}` (the `!` marks a macro; R10 explains macros), comments, statements end in `;`, and how a rustc error is laid out. What a build script is: a Rust program cargo runs *before* compiling, printing `cargo:` lines.
  - Worked examples: `example_hello()` (prints `Hello from Rust! 2 + 3 = 5`); `example_run_command()` (runs `Command::new("echo").arg("built by a Rust program").status()` and prints the exit status, line by line, which is exactly the shape the build script uses).
  - Mistakes: `println("hi")` → `error[E0423]: expected function, found macro \`println\``; missing `;` → `error: expected \`;\`, found …`; an unknown name → `error[E0425]: cannot find value \`x\` in this scope`; `'hello'` → `error: character literal may only contain one codepoint`.
  - Warm-ups: **W1** in a terminal, `cd ~/Desktop/code/rust && cargo new scratch_hello && cd scratch_hello && cargo run`, which prints `Hello, world!`; look at its `src/main.rs` and `Cargo.toml`, then delete the `scratch_hello` folder. **W2** make `main` print `320 x 200 = 64000` using `{}` three times (expected: exactly that line). **W3** in `warmup_clang()`, run `clang --version` with `Command`, then print `clang exited with: exit status: 0`.
- [ ] **Step 2: `r0_2_functions_and_types.rs`**: just enough syntax to read and write R0 (R1 goes deeper). Covers `let` (immutable by default; `mut` in one line, more in R1), `fn name(a: T) -> R`, the last expression without `;` is the return value, `return` for early exits, `if`/`else` as an expression, and `&&`, `||`, `!`. A type table (`i32`/`u8`/`u32`/`usize`/`bool`/`f64` against C's `int`/`uint8_t`/`uint32_t`/`size_t`/`bool`/`double` and Python's `int`/`bool`/`float`), method-call syntax `value.method()`, `as` in one line. `Result` and `Option` preview: `Ok`/`Err`/`Some`/`None`, `.expect("msg")`, and `?` in one paragraph ("full story in R4/R6").
  - Worked examples: `fn larger(a: i32, b: i32) -> i32`; `fn brightness_label(level: u8) -> &'static str` (returns `"dark"`/`"medium"`/`"bright"`; `&'static str` is called "a fixed piece of text", explained in R6); `fn parse_scale(text: &str) -> Result<u32, std::num::ParseIntError>` used with `.expect` and with `match` printing both cases.
  - Mistakes: an ending `;` on the return expression → `error[E0308]: mismatched types … expected \`i32\`, found \`()\`` with `help: remove this semicolon`; passing `300` where `u8` is expected → `error: literal out of range for \`u8\``; `if x { … }` with `x: i32` → `error[E0308]: mismatched types … expected \`bool\`, found \`i32\``; a missing `-> u8` → `error[E0308]: … expected \`()\`, found \`u8\``.
  - Warm-ups: **W1** `fn green_level(w: bool, d: bool) -> u8` (`d` wins, giving 255; else `w` gives 64; else 0); `main` prints `0 64 255 255` for the four combinations. **W2** `fn pixel_count(width: u32, height: u32) -> u32`; prints `pixels: 64000`.
- [ ] **Step 3: `r0_3_ffi_unsafe.rs`** (`#![allow(unsafe_code)]` at the top): calling C from Rust. Covers the C ABI, `unsafe extern "C" { … }` (and why edition 2024 requires `unsafe` there), `std::ffi::{c_int, c_char, CString}`, raw pointers `*const T`/`*mut T` vs C's `const T *`/`T *`, `unsafe { }` blocks (what they allow and what stays checked), slices `&[u32]` carrying a length (`.len()`, `.as_ptr()`), and `// SAFETY:` comments. **C contrast:** a C function given a pointer can't know how many elements are behind it; a slice can, so the Rust side checks before calling.
  - Worked examples: `example_abs()` (declares libc's `abs`, calls it in `unsafe`, prints `abs(-7) = 7`); `example_strlen()` (`CString::new("window").unwrap()`, `strlen(c.as_ptr())` prints `6`); `example_read_through_pointer()` (`let v = [10u32, 20, 30]; let p = v.as_ptr();` then `unsafe { *p.add(2) }` prints `30`, with a SAFETY comment saying why index 2 is in bounds).
  - Mistakes: calling `abs` outside `unsafe` → `error[E0133]: call to unsafe function \`abs\` is unsafe and requires unsafe block`; `extern "C" {` without `unsafe` → `error: extern blocks must be unsafe`; `CString::new("x").unwrap().as_ptr()` stored in a variable → `warning: a dangling pointer will be produced because the temporary \`CString\` will be dropped` (lint `dangling_pointers_from_temporaries`); declaring a misspelled C function → linker `Undefined symbols for architecture arm64: "_abss"` (not a rustc error: how to tell the two apart).
  - Warm-ups: **W1** declare libc's `int toupper(int)` and print `toupper('a') = A` (convert with `as`). **W2** declare `strlen` yourself and print `strlen("raycast") = 7`. **W3** given an `unsafe` block without a comment, run `cargo clippy --example r0_3_ffi_unsafe -- -D clippy::undocumented_unsafe_blocks`, read the error, add a `// SAFETY:` comment; expected: no warnings.
- [ ] **Step 4: `r0_4_drop.rs`**: RAII. Covers scopes `{ }`, owners and "dropped at the closing brace", `struct Name { field: Type }` (shape only; R2 teaches structs), `impl Drop for Name { fn drop(&mut self) { … } }`, `drop(x)`, drop order (reverse of creation), and drop during a panic (`std::panic::catch_unwind`). Python `with`/`__exit__` and C's "free on every return path" side by side. **C contrast:** in C, an early `return` that forgets `fclose` leaks; in Rust the compiler inserts the cleanup.
  - Worked examples: `struct Noisy { id: u32 }` with a `Drop` that prints `dropping Noisy 1`; `example_scopes()` (nested blocks show the order); `example_early_return()` (a function returning early still drops); `example_panic()` (a `catch_unwind` closure, introduced as "a function written inline; R7 explains it", panics, and the drop message still prints).
  - Mistakes: `n.drop()` → `error[E0040]: explicit use of destructor method`; using `n` after `drop(n)` → `error[E0382]: borrow of moved value: \`n\`` (preview of R2).
  - Warm-ups: **W1** write `impl Drop for Lamp` printing `lamp off`; `main` prints `lamp on`, `working`, `lamp off` in that order. **W2** inside `catch_unwind`, create a `Lamp` then `panic!("power cut")`; expected: the panic message, then `lamp off`, then `recovered: true`.
- [ ] **Step 5: Run each one** with `cargo run --example r0_1_hello_cargo` (and so on). Expected: each runs and prints its worked-example output, with the warm-up calls still commented out.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** Read `lessons/00_READ_ME_FIRST.rs`.
- [ ] **Step 2:** For each of `r0_1` … `r0_4` in order: read the explanation, run it, try each `BROKEN` line (uncomment it, run, read the error, undo), then do its warm-ups until the output matches the expected comment.
- [ ] **Step 3:** The agent checks the warm-up output and answers questions before Task 5 starts.

### Task 5 (student): The build script, FFI declarations, safe wrapper and Drop

**Files:**
- Modify: `raycast/lessons/build.rs`, `raycast/lessons/window.rs`, `raycast/lessons/main.rs` (only the `TODO(you)` parts)

Each TODO below lists **Approach** (written into the comment above the TODO) and **Hints** (in the same comment, each marked "only read if stuck").

- [ ] **Step 1: TODO-1 the build script** (~15 lines).
  - Approach: (1) write down on paper the two shell commands you would type: clang to compile, `ar` to archive; (2) turn each into a `Command` chain as in `r0_1`'s `example_run_command`; (3) check `.success()` and panic with a message naming the program; (4) print the seven `cargo:` lines.
  - HINT 1: `Command::new` takes the program name. Each flag is one `.arg`, or put several in one `.args([...])`.
  - HINT 2: shape: `let status = Command::new(<program>).args([<flags>]).arg(<path>).status().expect(<msg>); if !status.success() { panic!(<msg>) }`.
  - HINT 3: run clang with `-std=c17 -O2 -c <window_c> -o <obj>`; check; run `ar rcs <lib> <obj>`; check; `println!("cargo:rustc-link-search=native={}", out_dir.display())`; then `static=window`, the 3 frameworks, and 3 `rerun-if-changed` lines.
  - Check: `cargo build -vv 2>&1 | grep 'cargo:'` shows the seven lines, and the build now fails only on the missing `extern` declarations. Manual checks: (a) `cd /tmp && cargo build --manifest-path ~/Desktop/code/rust/raycast/Cargo.toml` works from another directory; (b) `touch ../../c/raycast/lessons/window.c && cargo build -v` shows `Running … build-script-build`, but `touch lessons/main.rs && cargo build -v` doesn't.
- [ ] **Step 2: TODO-2 the `unsafe extern "C"` block** (3 lines).
  - Approach: copy the three C prototypes from `window.h` into a comment, then translate each type using the table in `r0_3`.
  - HINT 1: `const char *` is a pointer to C chars; `int` is `c_int`; a C enum value travels as an `int`.
  - HINT 2: shape: `unsafe extern "C" { fn name(arg: Type, …) -> Ret; }`.
  - HINT 3: `title: *const c_char`, `width/height/scale: c_int` → `bool`; `pixels: *const u32` → `bool`; `key: c_int` → `bool`.
  - Check: `cargo test` links. `key_values_match_window_h` and `check_args_rejects_bad_input` pass; the frame-length and claim tests hit `todo!`.
- [ ] **Step 3: TODO-3 `check_frame_len`** (3 lines).
  - Approach: compute what the window needs (`width * height`), compare it with `len`, and panic with the exact message from the tests.
  - HINT 1: `assert!(condition, "format {}", value)` panics with that message when the condition is false.
  - HINT 2: shape: `let needed = …; assert!(len == needed, "pixel buffer has {} pixels, the window needs {}", …);`.
  - HINT 3: (no third hint; the shape is the whole function).
  - Check: `cargo test frame` makes 3 tests pass.
- [ ] **Step 4: TODO-4 `Window::open`, `frame` and `key_down`** (~20 lines).
  - Approach for `open`: get the claim (none → `Err(AlreadyOpen)`); validate with `check_args(...)?`; call C in one small `unsafe` block with a SAFETY comment; return `Err(OpenFailed)` if C says false, else `Ok(Window { … })`. For `frame`: call `check_frame_len` *before* the `unsafe` block, then pass `pixels.as_ptr()`. For `key_down`: `key as c_int`.
  - HINT 1: the SAFETY comment names the facts the C call relies on: the `CString` is still alive during the call; the length was just checked and C copies the pixels before returning; the key number is in 0..13.
  - HINT 2: shape: `let Some(claim) = claim() else { return Err(WindowError::AlreadyOpen) };` (the `let … else` form is shown in a comment) then `let (title, w, h, s) = check_args(title, width, height, scale)?;`.
  - HINT 3: `// SAFETY: …` then `let ok = unsafe { window_open(title.as_ptr(), w, h, s) };` then `if !ok { return Err(...) }` then build the struct with `_claim: claim, _main_thread_only: PhantomData`.
  - Check: `cargo test`. Expected: all tests pass except `claim_is_exclusive_and_released`.
- [ ] **Step 5: TODO-5 `impl Drop for Claim`** (3 lines). First, on purpose, write `let c = claim().unwrap(); c.drop();` in a scratch test and run `cargo test`. Expected: **`error[E0040]: explicit use of destructor method`**. Fix it with `drop(c)`, and read why (`drop` takes ownership, so `c` can't be used afterwards). Remove the scratch code.
  - Approach: the flag `WINDOW_CLAIMED` is set to `true` by `claim()`; dropping must set it back.
  - HINT 1: look at how `claim()` uses `WINDOW_CLAIMED.swap(...)`. Dropping is the opposite.
  - HINT 2: shape: `impl Drop for Claim { fn drop(&mut self) { <flag>.store(<value>, Ordering::SeqCst); } }`.
  - HINT 3: (none: Hint 2 is one value away from the answer.)
  - Check: `cargo test`. Expected: `test result: ok. 6 passed`.
- [ ] **Step 6: TODO-6 `green` in `main.rs`** (~6 lines).
  - Approach: none held → 0, W → 64, A → 128, S → 192, D → 255; if several are held, the later one in that list wins. Order your `if`s so that happens.
  - HINT 1: start with `let mut green: u8 = 0;` and overwrite it once per held key.
  - HINT 2: `if window.key_down(Key::W) { green = 64; }` and three more like it.
  - HINT 3: (none.)
  - Check: `cargo run`. Expected: a 960×600 window with black→red left to right and black→blue top to bottom; holding W/A/S/D changes the green. Escape and the red close button both end the program, and `echo $?` prints `0`.
- [ ] **Step 7: Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.** Expected: no output from fmt, no clippy warnings, 6 tests pass. `grep -rn "unsafe" lessons/*.rs | grep -v -e "^lessons/window.rs" -e "^lessons/r0_" -e "^lessons/00_"` prints only the `deny`/`allow` attribute lines in `main.rs`.
- [ ] **Step 8: Agent review.** Check that every `unsafe` block is as small as possible and its SAFETY comment says *why*, not *what*; that nothing in `frame` panics except the length check; and that the build script reports clang failures clearly. Check-in questions: (1) "If `Window::frame` took `*const u32` instead of `&[u32]`, which bug from the C course could come back, and who would catch it?" (2) "Your program panics inside the game loop. Does the claim get released? Which test proves it?"
