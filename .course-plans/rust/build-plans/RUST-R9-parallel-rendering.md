# R9 "Multithreaded Rendering": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (refactor to a column renderer, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** Render the 3D view on all CPU cores, with output bit-identical to the single-threaded renderer. A background
thread prints live stats once a second (`fps 60 | wall hits/s 19200 | render 0.84 ms | 8 threads`), and a benchmark
measures the speed-up against one thread.

**Architecture (the key decision):** the frame buffer is **row-major**, but the work unit (one ray) is a **column**.
A row-major buffer can't be split into disjoint *column* groups with `chunks_mut`, because a column is strided across every row.
Options considered:

| Option | How | Trade-off | Chosen |
|---|---|---|---|
| **A. Column-major scratch buffer + transpose** | `Renderer` owns `scratch: Vec<u32>` (W×H, column-major: column `x` is `scratch[x*H .. (x+1)*H]`). `scratch.chunks_mut(cols_per_thread * H)` hands each thread a contiguous, disjoint group of whole columns; `zbuf.chunks_mut(cols_per_thread)` likewise. After the scope ends, `transpose_into` copies into the row-major `pixels`. | +256 KB and one 64,000-pixel copy per frame (~tens of µs). The wall/sprite code stays column-oriented, and each column write is *contiguous* (better cache use than row-major column writes). Sprites must clip to the thread's column range. | **Yes** |
| B. Horizontal bands | `pixels.chunks_mut(rows * W)`; first cast all 320 rays (shared, read-only), then each band thread draws its rows of every column. | No transpose, but two phases, every thread loops over all 320 columns, and the ray pass needs its own parallel split. | No |
| C. `unsafe` raw-pointer writes into strided columns | Each thread writes its columns through a shared `*mut u32`. | Fast and simple, but `unsafe` outside `window.rs` breaks the course rule, and "fearless" becomes "trust me". | No |

So the agent first refactors R8's `render_3d` + `draw_sprites` into `render_columns(scene, first_col, out, zbuf)`,
which draws columns `first_col ..` into a column-major `out` (the same pixels, only indexed `c * HEIGHT + y`), and pins
that the refactor doesn't change a single pixel. The student then writes the split (`thread::scope` + `chunks_mut` + `zip`),
the transpose, the shared stats (`AtomicU64`, `Mutex<Vec<Duration>>`), and the reporter thread (`Arc` + a stop
`AtomicBool`). Everything a render thread reads is gathered in `Scene<'a>`: references to `Map`, `Player`,
`Resources`, plus `Vec<SpriteDraw>` (plain data). That makes `Scene` `Sync`; `Box<dyn Entity>` is deliberately not in it.
The thread count comes from `std::thread::available_parallelism()` and can be overridden with `RAYCAST_THREADS=n`.

**Tech Stack:** Rust 1.100 (edition 2024), cargo, `std::thread::{scope, spawn}`, `std::sync::{Arc, Mutex, atomic::{AtomicU64, AtomicBool, Ordering}}`, `std::time::Instant`.

**Spec:** `course-plans/3-rust-course.md` (step R9)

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

1. **Bit-identical output** for thread counts 1, 2, 3, 4, 7, 8, 320 and 1000 (more threads than columns). Pinned by `parallel_matches_single` (Task 2).
2. **Width not divisible by the thread count** (320 / 7): column offsets come from `chunk_index × cols_per_thread`, not from accumulated chunk lengths, and the last chunk is shorter. Pinned by `cols_per_thread_cases` and the 7-thread case of #1.
3. **A sprite spanning thread boundaries** has no seam: each thread draws only its columns of every sprite. Pinned by `sprite_across_boundary` (sprite centred on column 46, the 7-thread boundary).
4. **Exact shared counts under contention**: 8 threads × 1000 `fetch_add` → 8000; `take_report` resets to zero. Pinned by `stats_counts_from_many_threads`.
5. **Clean shutdown**: the reporter thread stops within ~100 ms of the stop flag and is joined; Escape exits within a second with code 0. Pinned by `reporter_stops_quickly`; manual check in the movement check.

**Movement check:** `cargo run --release -- lessons/assets/level2.txt`: everything from R8 works unchanged (walk, turn,
sprint, collide, coins, guards, M, Tab, F12). Once a second the console prints a stats line with `60` fps and your
thread count. `RAYCAST_THREADS=1 cargo run --release` looks and plays identically (the stats show 1 thread and a higher render
time). Escape quits within a second with exit code 0 (the reporter thread was joined).

## Basics covered

| Rust basic (design, R9) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `std::thread::scope` | `r9_1` W1–W3 | TODO-3 (`Renderer::render`) |
| `chunks_mut` to hand out separate parts of the buffer | `r9_1` W1–W2 | TODO-1 (`cols_per_thread`), TODO-3 (`scratch` and `zbuf` `chunks_mut` + `zip`) |
| `Send` / `Sync` | `r9_2` W1–W2 | Step 1 (E0277 on purpose: `Window` and `dyn Entity`), TODO-3 (why `Scene` is `Sync`) |
| `Arc` | `r9_3` W3 | TODO-5 (`spawn_reporter`) + E0373 on purpose |
| `Mutex` | `r9_3` W2 | TODO-4 (`render_times`) |
| Atomics for shared stats | `r9_3` W1, W3 | TODO-4 (`frames`, `wall_hits`), TODO-5 (stop flag) |
| Timing vs single-threaded | `r9_4` (the benchmark is the TODO) | TODO-6 (`r9_4_bench_render`) |

---

### Task 1: Refactor to a column renderer (agent), pinned by a golden hash

**Files:**
- Create: `raycast/lessons/render/parallel.rs`, `raycast/lessons/stats.rs`
- Modify: `raycast/lessons/render.rs`, `render/sprites.rs`, `game.rs`, `cli.rs`, `lib.rs`, `main.rs`

**Interfaces:**
- Consumes: R8 `render_3d`, `draw_sprite`, `sprite_draws`, `project`, `Resources`, `Game`.
- Produces:
  ```rust
  // render.rs
  pub struct Scene<'a> { pub map: &'a Map, pub player: &'a Player, pub resources: &'a Resources, pub draws: Vec<SpriteDraw<'a>> }
  pub fn render_columns(scene: &Scene<'_>, first_col: usize, out: &mut [u32], zbuf: &mut [f64]) -> u64;
      // provided (refactor): draws columns first_col .. first_col + zbuf.len() into column-major `out`
      // (len = zbuf.len() * HEIGHT); returns the number of wall hits
  // render/parallel.rs
  pub fn default_threads() -> usize;                                   // provided: available_parallelism or 1
  pub fn cols_per_thread(width: usize, threads: usize) -> usize;       // TODO-1
  pub fn transpose_into(columns: &[u32], pixels: &mut [u32]);          // TODO-2: column-major → row-major
  pub struct Renderer { threads: usize, scratch: Vec<u32>, zbuf: Vec<f64> }
  impl Renderer {
      pub fn new(threads: usize) -> Renderer;                          // provided: threads.max(1), buffers sized W*H and W
      pub fn threads(&self) -> usize;
      pub fn render(&mut self, scene: &Scene<'_>, pixels: &mut [u32], stats: &Stats); // TODO-3
  }
  // stats.rs
  #[derive(Debug, Default)]
  pub struct Stats { pub frames: AtomicU64, pub wall_hits: AtomicU64, pub render_times: Mutex<Vec<Duration>> }
  impl Stats {
      pub fn record_frame(&self, render_time: Duration);               // TODO-4
      pub fn take_report(&self) -> Report;                             // TODO-4: read and reset
  }
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct Report { pub frames: u64, pub wall_hits: u64, pub avg_render: Duration }
  pub fn spawn_reporter(stats: Arc<Stats>, stop: Arc<AtomicBool>, threads: usize) -> JoinHandle<()>; // TODO-5
  // cli.rs
  pub fn threads_from_env(value: Option<&str>) -> usize;               // provided: Some("4") → 4; None/invalid/"0" → default_threads()
  // game.rs
  impl Game { pub fn scene(&self) -> Scene<'_>; pub fn draw(&self, renderer: &mut Renderer, pixels: &mut [u32], stats: &Stats); } // draw changed
  ```

- [ ] **Step 1: Pin the old output.** Before touching anything, add the test helper `fn frame_hash(pixels: &[u32]) -> u64` (FNV-1a over the bytes) and a fixed scene: map `GOLDEN_MAP` (12×10 room, one `%` pillar, one `c`, one `b`), player at (2.5, 5.0), angle 0.2, `Resources::placeholder()`. Compute R8's `Game::draw` hash for it and write it into `const GOLDEN_HASH: u64 = 0x…;` in `render/parallel.rs`'s tests.
- [ ] **Step 2: Refactor** `render_3d` + `draw_sprites` into `render_columns`. Ceiling, ground, walls and `zbuf` work per column; for sprites, `draw_sprite` gets the column range and skips columns outside it, so its `x` loop runs over `max(left, first_col) .. min(right, first_col + ncols)`. All writes become `out[(x - first_col) * HEIGHT + y]`. A temporary single-threaded `Renderer::render` (one call + a provided naive transpose) keeps the game running.
- [ ] **Step 3: Run `cargo test`.** Expected: every R1–R8 test passes (the `render_3d`/`draw_sprites` tests are re-pointed at `Renderer::new(1)`), and `refactor_keeps_frame` passes: the hash is unchanged. Then replace the temporary `render`/transpose with `todo!("TODO-3")`/`todo!("TODO-2")` and their comment blocks.
- [ ] **Step 4: Wire `main`**: `let threads = threads_from_env(std::env::var("RAYCAST_THREADS").ok().as_deref());`, `let mut renderer = Renderer::new(threads);`, `let stats = Arc::new(Stats::default());`, a stop flag, the reporter (TODO-5) started before the loop, and `stop.store(true, …)` + `join` after it. `record_frame` gets the time around `game.draw`.

### Task 2: Failing tests

**Files:**
- Modify: unit tests in `render/parallel.rs`, `stats.rs`

- [ ] **Step 1: Write the tests:**
  - `refactor_keeps_frame`: `Renderer::new(1)` on the golden scene → `frame_hash == GOLDEN_HASH` (passes after TODO-2/3; it passed in Task 1 with the temporary code).
  - `cols_per_thread_cases`: `(320, 1) → 320`, `(320, 4) → 80`, `(320, 7) → 46`, `(320, 320) → 1`, `(320, 1000) → 1`, `(320, 0) → 320`.
  - `transpose_round_trip`: `columns[x * 200 + y] = (x * 1000 + y) as u32` → `pixels[y * 320 + x] == x * 1000 + y` at (0,0), (319,0), (0,199), (319,199), (123,45).
  - `parallel_matches_single`: the golden scene; for `t` in `[1, 2, 3, 4, 7, 8, 320, 1000]`, `Renderer::new(t)`'s pixels `==` `Renderer::new(1)`'s (whole-buffer equality; on failure, print the first differing (x, y)).
  - `sprite_across_boundary`: golden map, player (5.0, 5.0) angle 0, one coin at (7.0, 4.06) (screen_x ≈ 46, size 100) → the 7-thread pixels equal the 1-thread pixels, and pixels (45, 100) and (46, 100) are both the coin colour `0x00FF00`.
  - `stats_counts_from_many_threads`: in `thread::scope`, 8 threads each do 1000 × `wall_hits.fetch_add(1, Relaxed)` and one `record_frame(Duration::from_millis(2))` → `take_report() == Report { frames: 8, wall_hits: 8000, avg_render: Duration::from_millis(2) }`; a second `take_report()` gives `Report { frames: 0, wall_hits: 0, avg_render: Duration::ZERO }`.
  - `reporter_stops_quickly`: `spawn_reporter(stats, stop.clone(), 1)`; sleep 50 ms; `stop.store(true, SeqCst)`; `handle.join()` completes within 500 ms of the store (measured with `Instant`).
- [ ] **Step 2: Run `cargo test`.** Expected: the new tests fail on `todo!` (except `refactor_keeps_frame`, which now also hits `todo!`).

### Task 3: Lesson programs (explanation first; explanation tapers here)

**Files:**
- Create: `raycast/lessons/r9_1_threads_and_scope.rs`, `r9_2_send_and_sync.rs`, `r9_3_arc_mutex_atomics.rs`, `r9_4_bench_render.rs` (uses the library)

- [ ] **Step 1: `r9_1_threads_and_scope.rs`**: OS threads; `thread::spawn` + `JoinHandle::join`; `move` closures and why `spawn` needs `'static` data; `thread::scope` lets threads borrow locals because they are all joined before it returns; `chunks`/`chunks_mut`/`split_at_mut` give each thread its own disjoint slice, and the compiler accepts it *because* they are disjoint. **C contrast:** with pthreads, two threads writing the same buffer is a data race (undefined behaviour) that compiles silently; here it is E0499. Python contrast: the GIL serialises pure-Python threads, so this speed-up isn't available there.
  - Worked examples: `example_spawn_join()` (two threads sum two halves of a moved `Vec`); `example_scoped_sum()` (4 threads sum `chunks` of a borrowed `Vec`); `example_scoped_fill()` (scoped threads fill their own `chunks_mut` with their index; prints `[0,0,0,1,1,1,2,2,2,3]`).
  - Mistakes: `thread::spawn(|| v.len())` → `error[E0373]: closure may outlive the current function, but it borrows \`v\``; two scoped threads both capturing `&mut v` → `error[E0499]`; moving the same `Vec` into two `move` closures → `error[E0382]: use of moved value` ("value moved into closure here"); forgetting `join` with `spawn` → output missing at exit (explained, not shown).
  - Warm-ups: **W1** squares 1..=8 in place, using 4 scoped threads over `chunks_mut(2)`; expected `[1, 4, 9, 16, 25, 36, 49, 64]`. **W2** 10 elements over 3 threads with `len.div_ceil(3)`; print each chunk's start index and length; expected `0:4 4:4 8:2`. **W3** write the E0373 version, read it, then fix it with `thread::scope`; expected `sum 36`.
- [ ] **Step 2: `r9_2_send_and_sync.rs`**: `Send` (may move to another thread) and `Sync` (may be shared by `&` between threads); they are automatic, derived from the fields; `Rc` is neither, `RefCell` isn't `Sync`, raw pointers are neither (which is why R0's `Window` holds a `PhantomData<*const ()>`: Cocoa is main-thread-only); `dyn Trait` is only `Send`/`Sync` if written `dyn Trait + Sync`. The `fn assert_send<T: Send>() {}` trick.
  - Worked examples: `assert_send::<Vec<u32>>()`, `assert_sync::<&[u32]>()`, `assert_sync::<std::sync::Mutex<u32>>()`, with `BROKEN` lines for `Rc<u32>`, `RefCell<u32>`, `*const u8`.
  - Mistakes: `error[E0277]: \`Rc<u32>\` cannot be sent between threads safely`; `error[E0277]: \`RefCell<u32>\` cannot be shared between threads safely`; `error[E0277]: \`(dyn Shape + 'static)\` cannot be shared between threads safely`; `error[E0277]: \`*const ()\` cannot be sent between threads safely`.
  - Warm-ups: **W1** predict Send/Sync for `String`, `Rc<String>`, `Arc<String>`, `Cell<u8>`, `&str`, `Mutex<Vec<u8>>`, then check each by uncommenting its `assert_*` line; expected (in a comment) `yes/yes, no/no, yes/yes, yes/no, yes/yes, yes/yes`. **W2** `struct Job { name: Rc<String> }` fails to cross a scoped thread; make it compile by changing only the field type; expected `job: render`.
- [ ] **Step 3: `r9_3_arc_mutex_atomics.rs`**: `Arc` (an atomic reference count; `Rc` for threads), `Mutex<T>` (`lock()` → a guard that unlocks in `Drop`: RAII from R0; poisoning and `.unwrap()` on `lock`), atomics (`AtomicU64::fetch_add/load/swap`, `AtomicBool`, `Ordering::Relaxed` for independent counters and `SeqCst` when unsure; R0's window claim was an `AtomicBool`). **C contrast:** `pthread_mutex_lock` without its `unlock` on an early return deadlocks the next caller; a `MutexGuard` can't be forgotten.
  - Worked examples: `example_atomic_counter()` (8 threads × 10,000 → `80000`); `example_mutex_log()` (4 threads push strings into `Arc<Mutex<Vec<String>>>`); `example_stop_flag()` (a spawned worker loops until an `Arc<AtomicBool>` is set, then reports its tick count).
  - Mistakes: `*counter += 1` on an `Arc<u64>` → `error[E0594]: cannot assign to data in an \`Arc\``; `v.push(..)` on `Arc<Vec<_>>` → `error[E0596]: cannot borrow data in an \`Arc\` as mutable`; `Cell` across threads → `error[E0277]: \`Cell<u64>\` cannot be shared between threads safely`; locking the same `Mutex` twice in one thread hangs (explained in a comment only).
  - Warm-ups: **W1** 4 threads × 2500 `fetch_add` → `10000`. **W2** each of 4 threads pushes its id into a `Mutex<Vec<u32>>`; sort and print; expected `[0, 1, 2, 3]`. **W3** a `spawn`ed worker with an `Arc<AtomicBool>` stop flag; main sleeps 30 ms, sets it, joins; expected `worker stopped: true`.
- [ ] **Step 4: `r9_4_bench_render.rs`**: how to benchmark honestly: `--release`; warm-up frames; many frames; `Instant`; report ms/frame and speed-up; why the game's 60 fps cap hides the gain (both versions show 60 fps); why 320×200 limits the speed-up (thread start-up per frame, the transpose, the memory bandwidth). The provided `main` builds the golden scene from `lessons/assets/level2.txt` + `Resources::load` and calls the student's `fn time_frames(threads: usize, frames: usize) -> Duration` (TODO-6, in this file) for `[1, 2, 4, default_threads()]`, printing a table.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r9_1`, `r9_2`, `r9_3`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches. Read `r9_4`'s explanation (its TODO is TODO-6 below).

### Task 5 (student): Parallel renderer, stats and benchmark

**Files:**
- Modify: `raycast/lessons/render/parallel.rs`, `stats.rs`, `r9_4_bench_render.rs` (only `TODO(you)` parts), plus temporary code in `main.rs`/`parallel.rs` for Step 1

- [ ] **Step 1: `Send`/`Sync` in the game (on purpose).** (a) In `main.rs`: `std::thread::spawn(move || { let _w = window; });` → **E0277** "`*const ()` cannot be sent between threads safely". Note which field causes it and why that's correct for Cocoa. (b) In `Renderer::render`'s scope: capture `&game.entities` (or a `&[Box<dyn Entity>]`) in a spawned closure → **E0277** "`dyn Entity` cannot be shared between threads safely". Write in a comment why `Scene` holds `Vec<SpriteDraw>` instead. Undo both.
- [ ] **Step 2: TODO-1 `cols_per_thread`** (2 lines). HINT 1: treat 0 threads as 1. HINT 2: `usize::div_ceil`. Check: `cargo test cols_per_thread`.
- [ ] **Step 3: TODO-2 `transpose_into`** (~4 lines). Approach: for each column `x` and row `y`, `pixels[y * WIDTH + x] = columns[x * HEIGHT + y]`. HINT 1: two nested `for` loops are fine; or iterate `columns.chunks_exact(HEIGHT).enumerate()` to get each column as a slice. Check: `cargo test transpose`.
- [ ] **Step 4: TODO-3 `Renderer::render`** (~15 lines). Approach: (1) work out the columns per thread; (2) open a `thread::scope`; (3) walk the scratch chunks (`cols * HEIGHT` long) and the zbuf chunks (`cols` long) *together*, with their chunk index; (4) spawn one thread per pair that calls `render_columns` with the right first column and adds its wall hits to `stats.wall_hits`; (5) after the scope, transpose into `pixels`. HINT 1: "together" is `zip`, and "with their index" is `enumerate`, exactly as in `r9_1` W1. HINT 2: the shape is `thread::scope(|s| { for (i, (out, zb)) in … { s.spawn(move || { … }); } });`. Why `move`, when `scene` and `stats` are references? (Moving a reference copies the reference.) HINT 3: the first column of chunk `i` is `i * cols`, never the sum of the previous chunks' lengths; and if the compiler complains that `self` is borrowed in the closure, take `let scratch = &mut self.scratch; let zbuf = &mut self.zbuf;` before the scope. Check: `cargo test parallel sprite_across refactor_keeps` → all pass.
- [ ] **Step 5: TODO-4 `Stats::record_frame` and `take_report`** (~12 lines). Approach: `record_frame`: `frames.fetch_add(1)`, then lock `render_times` and push. `take_report`: `swap(0)` both counters (read and reset in one step: why not `load` then `store`?), lock the times, compute the mean (`Duration::ZERO` if empty), `clear()`. HINT 1: `self.render_times.lock().unwrap().push(t);` (the guard unlocks at the end of the statement). HINT 2: mean: `total / count as u32`, where `total: Duration = times.iter().sum()`. Check: `cargo test stats_counts`.
- [ ] **Step 6: TODO-5 `spawn_reporter`** (~15 lines). **First, on purpose**, write it taking `stats: &Stats` and calling `thread::spawn(|| … stats …)` → **E0373**; explain why `scope` worked for the renderer but can't here (the reporter outlives any one frame). Then: `thread::spawn(move || loop { … })`, sleeping in 100 ms steps, up to 1 s, checking `stop` between them; on stop, `break`; otherwise `take_report()` and print `fps {frames} | wall hits/s {hits} | render {ms:.2} ms | {threads} threads`. HINT 1: the caller passes `Arc::clone(&stats)`; the thread owns that clone. HINT 2: `for _ in 0..10 { if stop.load(Ordering::SeqCst) { return; } thread::sleep(Duration::from_millis(100)); }`. Check: `cargo test reporter`, then `cargo run --release` shows one line per second.
- [ ] **Step 7: TODO-6 `time_frames` in `r9_4_bench_render.rs`** (~10 lines). Approach: make a `Renderer::new(threads)`, a pixel buffer and a `Stats`; render 20 warm-up frames; then time `frames` renders with one `Instant`; return the elapsed time divided by `frames`. Run `cargo run --release --example r9_4_bench_render`. Expected: a table like `threads 1: 1.9 ms/frame (1.00x)` … `threads 8: 0.5 ms/frame (3.8x)` (your numbers will differ; more than one thread must be faster than one). Then run it once *without* `--release` and note the difference in a comment.
- [ ] **Step 8: Run the movement check**, then `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Expected: clean.
- [ ] **Step 9: Agent review.** Look for a `Mutex` around the frame buffer (it serialises the threads; `chunks_mut` is the point), `Arc` inside the scoped renderer (unneeded, since scoped threads can borrow), `SeqCst` where `Relaxed` is enough (and say why it's harmless here), `unsafe` anywhere (there must be none), and `unwrap()` on `available_parallelism`. Check-in questions: (1) "Why can each render thread hold a `&mut` into `scratch` at the same time without breaking the 'one `&mut`' rule?" (2) "We chose a column-major scratch buffer plus a transpose. What would horizontal bands have cost instead, and when would they win?"
