# R7 "Textures": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (assets, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** Textured walls from a binary PPM (P6) atlas (your loader again, the Rust way), F12 screenshots saved as PPM,
and the DDA rewritten as an iterator. Everything from R6 still works.

**Architecture:** New modules: `ppm.rs` (parse/encode P6, `PpmError`), `texture.rs` (the `Texture` trait; `Image`
owns pixels, `TextureView<'a>` *borrows* a sub-rectangle of an `Image` without copying, and `Checker` is computed),
and `resources.rs` (`Resources { walls: Image }` loaded from `lessons/assets/`). The wall atlas
`walls.ppm` is 64×192: three 64×64 tiles stacked **vertically**, so each tile is a contiguous run of rows, and
`tile_view(i)` can be a plain sub-slice `&pixels[i*64*64 .. (i+1)*64*64]`. That is the design reason for vertical stacking.
`sample<T: Texture>` is generic, so the renderer works with any texture type and is compiled per type. In `raycast.rs`,
`RaySteps<'a>` (borrowing the `Map`) implements `Iterator<Item = Step>`, and `cast_ray` becomes an iterator chain.
The renderer walks a screen column of the row-major buffer with `iter_mut().skip(..).step_by(WIDTH).zip(..)`.

**Tech Stack:** Rust 1.100 (edition 2024), cargo; P6 PPM (`P6 <w> <h> 255`, then RGB bytes).

**Spec:** `course-plans/3-rust-course.md` (step R7)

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

1. **Texture coordinates at the edges**: `u` or `v` of exactly 1.0, slightly below 0, or 0.999999999 must stay in range (wrap with `rem_euclid`, then clamp the index to `w − 1`). Pinned by `sample_wraps_and_clamps` (Task 2).
2. **PPM headers in the wild**: comments (`#`), any whitespace between fields, maxval ≠ 255 rejected, truncated data reported with both byte counts, extra trailing bytes ignored. Pinned by the `ppm` tests.
3. **Mirrored textures**: two faces of a wall read the texture backwards unless `u` is flipped for `Side::X` with `dir.x > 0` and `Side::Y` with `dir.y < 0`. Pinned by `tex_u_flips`; manual: text-like detail on the brick texture reads the same way on every face.
4. **`TextureView` really borrows**: `tile_view(1)` points into the atlas's own memory (pointer equality), and `tile_view(3)` is `None`. Pinned by `tile_view_borrows_rows`; the student meets E0597 on purpose.
5. **The iterator rewrite changes nothing**: every R4 DDA test (the agent's and the student's) passes unchanged against the iterator-based `cast_ray`. Pinned by the existing tests plus `ray_steps_east` and `ray_steps_stop_outside_map`.

**Movement check:** `cargo run`: walls are textured (stone `#`, brick `%`, wood `=`), Y-side faces darker; walk, strafe,
turn, sprint, collide and slide exactly as in R6, with no visible drop in smoothness. M and Tab still toggle. F12 writes
`~/Desktop/raycast-screenshot-1.ppm` (then `-2`, …) and prints its path; it opens in Preview and matches the screen.
`cargo run -- lessons/assets/level2.txt` works the same. Escape quits with code 0.

## Basics covered

| Rust basic (design, R7) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| Iterators and closures: `map`, `collect`, `chunks_exact` | `r7_1` W1–W2 | TODO-3 (`parse_ppm` pixels, `encode_ppm`) |
| … `filter` | `r7_1` W1 | TODO-6 (`wall_count`) |
| … `zip` | `r7_1` W3 | TODO-5 (column walk with `step_by` + `zip`) |
| … closures capturing state | `r7_1` W4 | TODO-4 (`take_while`/`find_map` closures capturing `map`) |
| Implementing `Iterator` for your own ray stepper | `r7_2` W1 | TODO-4 (`RaySteps::next`) |
| Generics (`fn sample<T: Texture>`) | `r7_2` W2 | TODO-2 (`sample`), TODO-5 (`draw_textured_column<T: Texture>`) |
| Lifetimes (`TextureView<'a>`) | `r7_3` W1–W2 | TODO-1 (`TextureView`, `tile_view`) + E0106/E0597 on purpose |

---

### Task 1: Assets and scaffold

**Files:**
- Create: `raycast/lessons/assets/walls.ppm` (64×192 P6: stone, brick, wood; generated by the agent with a throwaway std-only program run outside the project, not kept)
- Create: `raycast/lessons/ppm.rs`, `texture.rs`, `resources.rs`
- Modify: `raycast/lessons/raycast.rs`, `render.rs`, `map.rs` (add `pub fn tiles(&self) -> &[Tile]`, `WallKind::atlas_index`), `error.rs` (`GameError::Texture`), `game.rs` (`Game::new(map, resources)`), `lib.rs`, `main.rs`

**Interfaces:**
- Consumes: R6 `Map`, `parse_map`, `GameError`, `Game`; R4 `Hit`, `Side`, `cast_ray`, `column_span`, `shade`.
- Produces:
  ```rust
  // texture.rs
  pub trait Texture { fn width(&self) -> usize; fn height(&self) -> usize; fn texel(&self, x: usize, y: usize) -> u32; }
  #[derive(Debug, Clone, PartialEq)]
  pub struct Image { width: usize, height: usize, pixels: Vec<u32> }
  impl Image {
      pub fn new(width: usize, height: usize, pixels: Vec<u32>) -> Image;  // provided; panics "Image::new: 3 pixels for 2x2"
      pub fn pixels(&self) -> &[u32];                                      // provided
      pub fn view(&self) -> TextureView<'_>;                               // TODO-1
      pub fn tile_view(&self, index: usize) -> Option<TextureView<'_>>;    // TODO-1: square tiles, side = width
  }
  #[derive(Debug, Clone, Copy)]
  pub struct TextureView<'a> { width: usize, height: usize, pixels: &'a [u32] }   // TODO-1 (written by the student)
  impl<'a> TextureView<'a> { pub fn new(width: usize, height: usize, pixels: &'a [u32]) -> TextureView<'a>; pub fn pixels(&self) -> &'a [u32]; }
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct Checker { pub size: usize, pub cell: usize, pub a: u32, pub b: u32 }
  // impl Texture for Image, for TextureView<'_>, for Checker                    // TODO-1
  pub fn sample<T: Texture>(tex: &T, u: f64, v: f64) -> u32;                     // TODO-2
  // ppm.rs
  #[derive(Debug)]
  pub enum PpmError { Io(io::Error), NotP6, BadHeader, BadMaxval(usize), TooShort { expected: usize, found: usize } }
  impl fmt::Display for PpmError; impl std::error::Error for PpmError; impl From<io::Error> for PpmError; // provided
  fn read_header(bytes: &[u8]) -> Result<(usize, usize, usize), PpmError>; // provided: (width, height, data_offset); checks P6, comments, maxval
  pub fn parse_ppm(bytes: &[u8]) -> Result<Image, PpmError>;            // TODO-3
  pub fn load_ppm(path: &Path) -> Result<Image, PpmError>;              // TODO-3
  pub fn encode_ppm(pixels: &[u32], width: usize, height: usize) -> Vec<u8>; // TODO-3
  // resources.rs
  pub const ASSETS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/lessons/assets");
  pub struct Resources { pub walls: Image }
  impl Resources {
      pub fn load(dir: &Path) -> Result<Resources, GameError>;  // provided (maps PpmError to GameError::Texture)
      pub fn placeholder() -> Resources;                        // provided: 3 solid 4×4 tiles 0x111111/0x222222/0x333333, for tests and benches
  }
  // raycast.rs
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct Step { pub map_x: i32, pub map_y: i32, pub side: Side, pub dist: f64 } // dist = where the ray enters this cell
  pub struct RaySteps<'a> { map: &'a Map, map_x: i32, map_y: i32, step_x: i32, step_y: i32, side_dist: Vec2, delta: Vec2 }
  impl<'a> RaySteps<'a> { pub fn new(map: &'a Map, origin: Vec2, dir: Vec2) -> RaySteps<'a>; } // provided (setup from the student's R4 code)
  impl Iterator for RaySteps<'_> { type Item = Step; fn next(&mut self) -> Option<Step>; }  // TODO-4: None once outside the map
  pub fn cast_ray(map: &Map, origin: Vec2, dir: Vec2) -> Option<Hit>;                      // TODO-4: rewritten as a chain
  // render.rs
  pub fn tex_u(hit: &Hit, ray_dir: Vec2) -> f64;                                            // TODO-5
  pub fn draw_textured_column<T: Texture>(pixels: &mut [u32], x: usize, hit: &Hit, ray_dir: Vec2, tex: &T); // TODO-5
  pub fn render_3d(pixels: &mut [u32], map: &Map, player: &Player, walls: &Image);          // changed: textured
  pub fn wall_count(map: &Map) -> usize;                                                   // TODO-6
  // map.rs
  impl WallKind { pub fn atlas_index(self) -> usize; }   // provided: Stone 0, Brick 1, Wood 2
  // error.rs
  GameError::Texture { path: String, source: PpmError }   // Display "{path}: {source}"
  ```
  `PpmError` texts: `not a binary PPM (expected 'P6')`, `bad PPM header`, `unsupported maxval 65535 (only 255)`, `pixel data too short: expected 12 bytes, found 9`.

- [ ] **Step 1: Generate `walls.ppm`** and check it with `file lessons/assets/walls.ppm` (expected: `Netpbm image data, size = 64 x 192, rawbits, pixmap`) and by opening it in Preview.
- [ ] **Step 2: Write the provided code** (`read_header`, `Image::new`, `Resources`, `RaySteps::new`, `atlas_index`, the `GameError::Texture` arm) and the stubs with the Task 5 comment blocks. `run()` loads `Resources::load(Path::new(ASSETS_DIR))?` after the map and before the window. `main` gets a `KeyEdge` for F12 (TODO-6).
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles; the TODO stubs `todo!()`.

### Task 2: Failing tests

**Files:**
- Modify: unit tests in `texture.rs`, `ppm.rs`, `raycast.rs`, `render.rs`, `resources.rs`

- [ ] **Step 1: `texture.rs` tests:**
  - `image_texel_row_major`: `Image::new(2, 2, vec![1, 2, 3, 4])` → `texel(1, 0) == 2`, `texel(0, 1) == 3`.
  - `image_new_wrong_len_panics`: `#[should_panic(expected = "Image::new: 3 pixels for 2x2")]`.
  - `checker_pattern`: `Checker { size: 8, cell: 4, a: 1, b: 2 }` → `texel(0,0) == 1`, `texel(4,0) == 2`, `texel(4,4) == 1`, `texel(7,3) == 2`; `width() == 8`.
  - `tile_view_borrows_rows`: atlas `Image::new(2, 6, (0..12).collect())` → `tile_view(1)` is `Some(v)` with `v.width() == 2`, `v.height() == 2`, `v.texel(0, 0) == 4`, `v.texel(1, 1) == 7`, and `std::ptr::eq(v.pixels().as_ptr(), &atlas.pixels()[4])`; `tile_view(3).is_none()`.
  - `sample_wraps_and_clamps`: 4×4 image with `pixel = x + 10*y` → `sample(&img, 0.0, 0.0) == 0`; `(0.99, 0.0) == 3`; `(1.0, 0.0) == 0`; `(-0.25, 0.0) == 3`; `(0.5, 0.5) == 22`; `(0.999999999, 0.999999999) == 33`.
  - `sample_is_generic`: `sample(&Checker { size: 8, cell: 4, a: 1, b: 2 }, 0.6, 0.1) == 2`, and `sample(&img.view(), 0.5, 0.5) == 22`.
- [ ] **Step 2: `ppm.rs` tests:**
  - `parse_simple`: `b"P6\n2 1\n255\n"` + `[255,0,0, 0,0,255]` → `Image` 2×1 with pixels `[0xFF0000, 0x0000FF]`.
  - `parse_header_comments_and_whitespace`: `b"P6 # made by hand\n2\t1 # size\n255\n"` + 6 bytes → `Ok`, 2×1.
  - `not_p6`: `b"P3\n2 1\n255\n…"` → `NotP6`.
  - `bad_maxval`: maxval `65535` → `BadMaxval(65535)`.
  - `too_short`: a 2×2 header + 9 bytes → `TooShort { expected: 12, found: 9 }`, text `pixel data too short: expected 12 bytes, found 9`.
  - `extra_bytes_ignored`: 2×1 + 7 bytes → `Ok`.
  - `encode_round_trip`: a 3×2 image with 6 distinct colours → `encode_ppm(...)` starts with `b"P6\n3 2\n255\n"`, has length `11 + 18`, and `parse_ppm(&bytes).unwrap() == image`.
  - `load_walls_atlas`: `load_ppm(&Path::new(ASSETS_DIR).join("walls.ppm"))` → 64×192; `tile_view(2).is_some()`, `tile_view(3).is_none()`.
- [ ] **Step 3: `raycast.rs`, `render.rs`, `resources.rs` tests:**
  - `ray_steps_east`: map `"#####\n#P..#\n#####"`, origin (1.5, 1.5), dir (1, 0) → `RaySteps::new(...).collect::<Vec<_>>()` equals `[Step{2,1,X,0.5}, Step{3,1,X,1.5}, Step{4,1,X,2.5}]`.
  - `ray_steps_stop_outside_map`: `"#####\n#P...\n#####"` → 3 steps, the last at `(4, 1)`.
  - All R4 DDA tests unchanged.
  - `tex_u_flips`: a `Hit` with `side: Side::X`, `wall_x: 0.25` → `tex_u(&hit, (1, 0)) == 0.75`, `tex_u(&hit, (-1, 0)) == 0.25`; `side: Side::Y` → `(0, -1)` gives `0.75`, `(0, 1)` gives `0.25`.
  - `textured_column_uses_texture`: map `"#####\n#P..#\n#####"`, player facing east, `Resources::placeholder().walls` → pixel `(160, 100) == 0x111111`, `(160, 10) == CEILING_COLOR`.
  - `wall_count_counts_walls`: `"#####\n#P..#\n#####"` → `12`.
  - `resources_missing_dir_is_texture_error`: `Resources::load(Path::new("/no/such/dir"))` → `Err(GameError::Texture { path, .. })` with `path` ending in `walls.ppm`.
- [ ] **Step 4: Migrate `tests/game.rs` and `tests/public_api.rs` to `Game::new(map, Resources::placeholder())`, then run `cargo test`.** Expected: older tests pass except `render_3d_*` (now textured; the agent updates their expected colours to the placeholder's); new tests fail on `todo!`.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r7_1_closures_and_iterators.rs`, `r7_2_iterator_trait_and_generics.rs`, `r7_3_lifetimes.rs`

- [ ] **Step 1: `r7_1_closures_and_iterators.rs`**: closures `|x| x + 1` and `|x| { … }`, and how they capture (by reference, mutable reference, `move`), compared with Python's `lambda` (one expression) and C function pointers + a `void *` context. Iterators: `iter()` / `iter_mut()` / `into_iter()`; adaptors are **lazy** (`map`, `filter`, `zip`, `enumerate`, `skip`, `step_by`, `take_while`, `flat_map`, `find_map`) until a consumer runs them (`collect`, `sum`, `count`, `next`, `find`, `for`); `chunks_exact` on slices; `collect` into `Vec`/`String` and type annotations. Compared with Python generators and comprehensions, and C index loops (with no bounds checks inside the iterator).
  - Worked examples: `example_squares()`; `example_passing_grades()` (`filter` + `count`); `example_zip_names_scores()`; `example_rgb_triples()` (`[u8]` → `Vec<(u8, u8, u8)>` with `chunks_exact(3)`); `example_grid_column()` (one column of a 5×3 row-major grid via `skip(col).step_by(5)`).
  - Mistakes: `let v = it.collect();` → `error[E0282]: type annotations needed`; `v.iter().map(f);` alone → `warning: unused \`Map\` that must be used … iterators are lazy and do nothing unless consumed`; `.filter(|x| x > 3)` → `error[E0308]: mismatched types … expected \`&&i32\`, found integer` (and the `|&&x|` / `**x` fixes); calling `.len()` on a `Map` adapter → `error[E0599]: no method named \`len\` found for struct \`Map\``; a closure that mutates a `Vec` while it is being iterated → `error[E0499]`.
  - Warm-ups: **W1** `(1..=10)` → even squares as `Vec<u32>`; expected `[4, 16, 36, 64, 100]`. **W2** `fn pairs_to_u16(b: &[u8]) -> Vec<u16>` with `chunks_exact(2)`; expected `[258, 772]` for `[1, 2, 3, 4]`. **W3** a dot product of two slices with `zip` + `map` + `sum`; expected `32` for `[1,2,3]·[4,5,6]`. **W4** a closure capturing `let mut calls = 0` that it increments; expected `called 3 times`.
- [ ] **Step 2: `r7_2_iterator_trait_and_generics.rs`**: implementing `Iterator` (`type Item`, `fn next(&mut self) -> Option<Item>`); all the adaptors then come for free. Generics: `fn largest<T: PartialOrd + Copy>(v: &[T]) -> T`; trait bounds, `where` clauses, `impl Trait` in argument position; monomorphisation (one machine-code copy per type: as fast as hand-written, unlike C's `void *` + callback, and checked, unlike Python's duck typing).
  - Worked examples: `struct Countdown { n: u32 }` with `Iterator`, then `Countdown { n: 5 }.filter(...).collect()`; `trait Shape { fn area(&self) -> f64; }` for `Square` and `Circle`, with `fn total_area<T: Shape>(shapes: &[T]) -> f64`.
  - Mistakes: `a > b` on an unbounded `T` → `error[E0369]: binary operation \`>\` cannot be applied to type \`T\`` (`help: consider restricting type parameter \`T\``); an `impl Iterator` without `next` → `error[E0046]: not all trait items implemented, missing: \`next\``; calling a generic function with a type that lacks the bound → `error[E0277]: the trait bound \`Point: PartialOrd\` is not satisfied`; mixing `Square` and `Circle` in one `&[T]` → `error[E0308]` (preview of R8's `dyn`).
  - Warm-ups: **W1** `struct Stride { pos: u32, end: u32, step: u32 }` implementing `Iterator`; expected `0 3 6 9`. **W2** `fn count_equal<T: PartialEq>(v: &[T], x: &T) -> usize`, called with `i32`s and `char`s; expected `2 2`.
- [ ] **Step 3: `r7_3_lifetimes.rs`**: a reference must not outlive its owner; lifetime parameters (`'a`) *name* that relationship, they don't change it; the three elision rules (why most functions need no annotations); structs that hold references (`struct Excerpt<'a> { text: &'a str }`); `'_` and `'static`; methods returning `&'a` data that outlives `&self`. **C contrast:** returning a pointer into a buffer that is later `free`d or `realloc`ed is the classic dangling pointer; here it's E0597/E0515 at compile time. Python contrast: the GC keeps the owner alive.
  - Worked examples: `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`; `struct Grid<'a> { cells: &'a [u8], width: usize }` with `fn row(&self, y: usize) -> &'a [u8]`, used to print rows of a `Vec<u8>` without copying.
  - Mistakes: a reference field without a lifetime → `error[E0106]: missing lifetime specifier`; a view kept after its owner's block ends → `error[E0597]: \`owner\` does not live long enough … borrowed value does not live long enough`; returning a borrow of a local → `error[E0515]`; returning `&self.cells[..]` from a method declared `-> &'a [u8]` when `self` is only borrowed for a shorter time → `error: lifetime may not live long enough`.
  - Warm-ups: **W1** `struct Line<'a> { text: &'a str }` with `fn first_word(&self) -> &'a str`; expected `ray`. **W2** create a `Line` from a `String` declared inside an inner block, use it after the block (E0597), then fix it by moving the `String` out of the block; expected `ray`.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r7_1`, `r7_2`, `r7_3`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches.

### Task 5 (student): Textures, PPM and the iterator ray caster

**Files:**
- Modify: `raycast/lessons/texture.rs`, `ppm.rs`, `raycast.rs`, `render.rs`, `main.rs` (only `TODO(you)` parts)

- [ ] **Step 1: TODO-1 `TextureView` and the `Texture` impls** (~35 lines). **First, on purpose**, declare `pub struct TextureView { width: usize, height: usize, pixels: &[u32] }` → **E0106**; read it, add `<'a>`. Approach: `TextureView::new` checks the length (panic, like `Image::new`); `view()` wraps all pixels; `tile_view(i)`: tile side = `width`, start = `i * width * width`, `None` if the end is past the pixels, else a view of that sub-slice; three `impl Texture` blocks, each three one-liners. Then, **on purpose**, in a test: `let v; { let img = Image::new(…); v = img.view(); } v.texel(0, 0);` → **E0597**; explain it in a comment and delete it. HINT 1: `impl Texture for TextureView<'_>` (the `'_` means "any lifetime"). HINT 2: `self.pixels.get(start..end).map(|p| TextureView::new(self.width, self.width, p))` gives the `Option` in one line. HINT 3: `Checker::texel`: `if (x / self.cell + y / self.cell) % 2 == 0 { self.a } else { self.b }`. Check: `cargo test --lib texture` (all except the `sample` tests).
- [ ] **Step 2: TODO-2 `sample`** (~5 lines). Approach: wrap `u` and `v` into `[0, 1)`, scale by the size, convert to `usize`, clamp to `size − 1`, and call `texel`. HINT 1: `rem_euclid(1.0)` can still return values a hair below 1.0, which times 64 rounds to 64; that's why the clamp is needed. HINT 2: `let x = ((u.rem_euclid(1.0) * tex.width() as f64) as usize).min(tex.width() - 1);`. Check: `cargo test sample`.
- [ ] **Step 3: TODO-3 `parse_ppm`, `load_ppm`, `encode_ppm`** (~15 lines). Approach: `read_header` gives the size and offset; take `&bytes[offset..]`; check the length; `chunks_exact(3).take(w * h).map(|c| rgb(c[0], c[1], c[2])).collect()`; then `Image::new`. Encoding: start a `Vec<u8>` from `format!("P6\n{w} {h}\n255\n").into_bytes()`, then `extend` it with three bytes per pixel. HINT 1: the expected byte count is `w * h * 3`; compare it with `data.len()` before chunking. HINT 2: `out.extend(pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]));`. HINT 3: `load_ppm` is `parse_ppm(&fs::read(path)?)`. Check: `cargo test --lib ppm` → 8 passed.
- [ ] **Step 4: TODO-4 `RaySteps::next` and the new `cast_ray`** (~25 lines). Approach: `next` is the body of your R4 DDA loop *without* the wall check: step the smaller `side_dist`, compute this cell's entry `dist`, return `None` if `map.get(cell)` is `None`, else `Some(Step { … })`. `cast_ray` becomes `RaySteps::new(map, origin, dir).take_while(|s| s.dist <= MAX_RAY_DIST).find_map(|s| …)`, where the closure returns `Some(Hit)` for a wall cell. HINT 1: the closure captures `map`, `origin` and `dir` by reference; nothing needs `move`. HINT 2: `.find_map(|s| match map.get(s.map_x, s.map_y) { Some(Tile::Wall(kind)) => Some(Hit { … }), _ => None })`. HINT 3: the `wall_x` formula moves unchanged from R4 into the closure. Check: `cargo test` (every R4 DDA test plus `ray_steps_*`).
- [ ] **Step 5: TODO-5 `tex_u` and `draw_textured_column`** (~15 lines). Approach: `tex_u` flips `wall_x` for the two mirrored cases. In `draw_textured_column`: get `(top, bottom)` from `column_span`; the full (unclipped) slice height `h = HEIGHT / dist` gives each row's `v = (y − (HEIGHT − h)/2) / h`; walk the column with `pixels.iter_mut().skip(top * WIDTH + x).step_by(WIDTH).zip(top..bottom)`; write `sample(tex, u, v)`, shaded for `Side::Y`. In `render_3d`, pick `walls.tile_view(hit.kind.atlas_index())`. HINT 1: why does `step_by(WIDTH)` give you one column? Draw three rows of a 4-wide grid on paper. HINT 2: `for (px, y) in pixels.iter_mut().skip(top * WIDTH + x).step_by(WIDTH).zip(top..bottom) { … }`. HINT 3: `if let Some(tex) = walls.tile_view(hit.kind.atlas_index()) { draw_textured_column(pixels, x, &hit, ray, &tex); }`. Check: `cargo test tex_u textured`, then `cargo run`.
- [ ] **Step 6: TODO-6 `wall_count` and F12 screenshots** (~12 lines). Approach: `wall_count` is `filter` + `count` over `map.tiles()`; `main` prints `level: 20x12, 96 walls` at start. F12 (with a `KeyEdge`): find the first `~/Desktop/raycast-screenshot-<n>.ppm` that doesn't exist, `fs::write` it with `encode_ppm`, and print the path. A write error prints `screenshot failed: …` and the game continues (a `match`, not `?`: why?). HINT 1: `map.tiles().iter().filter(|t| matches!(t, Tile::Wall(_))).count()`. HINT 2: `(1..).map(|n| dir.join(format!("raycast-screenshot-{n}.ppm"))).find(|p| !p.exists())`. HINT 3: `std::env::var("HOME")` returns a `Result`; in the game loop use `.unwrap_or_else(|_| ".".to_string())`, and say in a comment why a missing `HOME` shouldn't stop the game. Check: `cargo test wall_count`; then the **movement check** (press F12 twice: two files).
- [ ] **Step 7: Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.** Expected: clean.
- [ ] **Step 8: Agent review.** Look for `.collect()` into a `Vec` only to iterate it again, `clone()` of the atlas pixels (a `TextureView` exists to avoid that), indexing inside iterator chains where an adaptor fits, and a `dyn Texture` that a generic would do (save it for R8). Check-in questions: (1) "`tile_view` returns `Option<TextureView<'_>>`. What does the compiler stop you doing with the view after the `Image` is dropped, and what was the C equivalent of that bug?" (2) "`sample` is generic. How many machine-code versions of it does your program contain, and why isn't that slow?"
