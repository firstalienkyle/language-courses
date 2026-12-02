# Learn Rust by Rebuilding the Raycaster: Course Design

*2026-11-22 · Status: draft, waiting for approval · Third course of three (C → ARM64 assembly → Rust)*

## Intent

Learn **Rust, covering all the basics**, **project first**: **rebuild the raycaster in Rust**, then
take it further than the C version (multithreaded rendering, entities, better error handling).

Why this project works well for Rust:
- You already understand the raycaster, so all your attention goes to **Rust itself**.
- **C-vs-Rust comparisons are built in.** Every Rust feature is shown against the C bug it prevents:
  the borrow checker vs use-after-free, `Result` vs forgotten return codes, slices vs buffer overflows.
- Multithreaded rendering is where Rust's "fearless concurrency" pays off, which C made risky.

## Rules

- **Rust's standard library only: no crates** from crates.io (no `minifb`, `winit`, `image`…).
- The macOS window: at first your **C `window.c`**, linked into Rust (that also teaches FFI).
  In the capstone you rewrite it in Rust.
- Toolchain: `rustc`/`cargo` 1.100 (already installed), `cargo fmt`, `cargo clippy`, `cargo test`.
- Location: `~/Desktop/code/rust/raycast/` (its own cargo project).

## Goals

1. Every basic in the topic checklist is used in real code.
2. A Rust raycaster with all the C features, plus: multithreaded rendering, entities, and
   error messages that point to the bad line in a map file.
3. All `unsafe` code sits in one module behind a safe wrapper, and in the end you wrote it.
4. **You can move from R1.** Every step from R1 on ends with something you steer with the keyboard.
   The 3D view is walkable the moment it appears (R4).

## Non-goals

- Async Rust (`async`/`await`, tokio). There's no networking.
- Publishing crates, procedural macros.
- Porting the assembly parts (the inline `asm!` macro is shown once in R10, for comparison).

## Anti-goals

- "Fighting the borrow checker" with `.clone()` everywhere, or `unsafe` to make errors go away.
- A line-by-line translation of the C code. The point is to write it the way Rust does it.

## Approaches considered

| Option | Trade-off | Chosen |
|---|---|---|
| **Rebuild the raycaster, then extend it** | Familiar problem, comparisons with C built in; less novelty | **Yes** |
| A new Rust project (e.g. a CLI tool) | Fresh, but no comparison with C, and graphics/ownership lessons would be weaker | No |
| Use crates (`minifb` for the window) | Faster start, but breaks your "no prewritten code" rule | No |

## Steps

| # | What you build | Rust basics learned on the way |
|---|---|---|
| **R0** | **Your C window in a Rust program**: a gradient that changes colour when you press keys | `cargo new`, `build`, `run` · `build.rs` compiling `window.c` with clang (no crates) · `extern "C"`, `unsafe`, raw pointers, kept in one `window` module · a safe `Window` wrapper with `Drop` |
| **R1** | **A square you move with WASD** | `let`/`let mut`, shadowing · integer types and overflow (panics in debug!) · `as` casts, tuples, `println!`/`format!` · `Vec<u32>` · **slices** `&mut [u32]` and bounds checking · functions, `usize` indexing |
| **R2** | **A player that walks and turns** (position + facing direction, ←/→ to turn) | **Ownership, moving, borrowing** (`&` vs `&mut`) through real borrow-checker errors · `struct` + `impl` methods · `loop`, `while`, `match` · `std::time::Instant` |
| **R3** | **A top-down map you walk around in**, with walls blocking you | `enum` with data (`Tile::Wall(color)`) · exhaustive `match`, `if let` · `const`, arrays vs `Vec` · `#[derive(Debug, Clone, Copy, PartialEq)]` |
| **R4** | **The 3D view (DDA), walkable straight away** | `f64` methods (`sin`, `sqrt`) · **traits**: operator overloading (`Add`, `Mul` for `Vec2`) · `Option` (a ray may hit nothing) · **unit tests**: `#[test]`, `cargo test` for DDA |
| **R5** | **Modules and project structure** | `mod`, `pub`, `use`, files as modules · `pub(crate)` · doc comments `///` and `cargo doc` · `cargo clippy` and `cargo fmt` |
| **R6** | **Map files with precise errors** ("line 4: unknown tile 'x'") | `String` vs `&str` · `std::fs`, `lines()`, `chars()` · **`Result` and `?`** · your own error `enum` with `impl Display` and `From` · `panic!` vs `Result` · command-line args via `std::env::args` |
| **R7** | **Textures** (your `.ppm` loader again) | **Iterators and closures**: `map`, `filter`, `zip`, `chunks_exact`, `collect` · implementing `Iterator` for your own ray stepper · **generics** (`fn sample<T: Texture>`) · **lifetimes**: a `TextureView<'a>` that borrows pixels without copying |
| **R8** | **Entities** (sprites with different behaviours) | **Trait objects** `Box<dyn Entity>` vs generics · `Vec` sorting with `sort_by` + closures · `HashMap` for textures by name · `Rc`/`RefCell` and when to avoid them |
| **R9** | **Multithreaded rendering**: columns split across all CPU cores | `std::thread::scope` · `chunks_mut` to hand out separate parts of the buffer safely · `Send`/`Sync` · `Arc`, `Mutex`, atomics for shared stats · timing vs single-threaded |
| **R10** | **Capstone: replace `window.c` with Rust** | FFI to Cocoa from Rust: `objc_msgSend`, `#[repr(C)]`, `std::mem::transmute` (and why it's dangerous) · **`macro_rules!`** for a tidy `msg_send!` · reviewing every `unsafe` block and writing its safety comment · a glimpse of `asm!` |

## Topic checklist ("all the basics") → where each is learned

| Topic | Step | Topic | Step |
|---|---|---|---|
| Cargo, crates, `build.rs` | R0 | `String` vs `&str` | R6 |
| Variables, mutability, shadowing | R1 | `Result`, `?`, custom errors | R6 |
| Scalar types, overflow behaviour | R1 | `panic!` vs recoverable errors | R6 |
| `Vec`, slices, bounds checks | R1 | Iterators, closures | R7 |
| Ownership, move semantics | R2 | Generics, trait bounds | R7 |
| Borrowing, `&` / `&mut` | R2 | Lifetimes | R7 |
| Structs, `impl`, methods | R2 | Trait objects, `dyn` | R8 |
| Control flow, `loop`/`while`/`for` | R2 | `HashMap`, sorting | R8 |
| Enums with data, `match`, `if let` | R3 | `Box`, `Rc`, `RefCell` | R8 |
| `derive`, common traits | R3 | Threads, `Arc`, `Mutex`, `Send`/`Sync` | R9 |
| `Option` | R4 | `unsafe`, raw pointers, FFI | R0, R10 |
| Traits, operator overloading | R4 | `macro_rules!` | R10 |
| Testing (`cargo test`) | R4 | `Drop` and RAII | R0 |
| Modules, visibility, docs | R5 | Clippy, rustfmt | R5 |

## How each step works

**You know programming but not Rust syntax, so every step explains first and asks second.**
Concepts can move fast; syntax is never assumed.

1. **Lesson notes, explanation first.** For every new piece of syntax:
   - the Rust syntax **next to the Python** you already know,
   - a **fully worked, runnable example** that is similar to the exercise but not the same
     (e.g. borrowing a `Vec` in a tiny program before the borrow checker meets your pixel buffer),
   - the **common mistakes**, with the exact error message each one produces and how to read it.
2. **Warm-up.** 2–4 tiny exercises in `~/Desktop/code/rust/raycast/lessons/` as numbered lesson programs `rN_k_<topic>.rs` (run with `cargo run --example <name>`) that practise only the new syntax, each with its
   expected output, so you've typed every new construct once before using it in the project.
3. **The real task.** Starter code with `TODO(you)`, and for each TODO a step-by-step
   "how to approach it": what to work out on paper first, which syntax from the notes to use, in what order.
4. **Graded hints, only when you ask:** Hint 1 is a nudge, Hint 2 shows the shape of the syntax,
   Hint 3 is near-solution pseudo-code. Never the finished answer.
5. **A check** you can run or see, then a **review** of your code and one or two questions.

In the early steps, explanation clearly outweighs exercises. That shifts as you get fluent.

## Decisions left to the builder

- Exact exercises and tests in each step.
- How `build.rs` invokes clang for `window.c` (proposal: `std::process::Command` + `cargo:rustc-link-lib=framework=Cocoa`).
- Whether R8 uses `Rc`/`RefCell` or an index-based design (proposal: show both, keep indices).
