# R10 "Capstone: Replace window.c with Rust": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (platform skeleton and declarations, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.
> The student ports **their own** C `window.c` (rewritten in C M12) to Rust; that file is the reference.

**Goal:** The game talks to macOS through Rust code only: Cocoa via `objc_msgSend`, CoreGraphics via `extern` blocks,
and a `msg_send!` macro the student writes. The safe `Window` API is **unchanged**, so not one game file changes. The C
backend stays available behind `--features c-window` for side-by-side comparison. Every `unsafe` block is reviewed and
documented, and `Drop` finally closes the real window.

**Architecture:** `lessons/window.rs` becomes the folder module `lessons/platform/`:

| File (`lessons/platform/`) | Contents |
|---|---|
| `mod.rs` | `Key`, `KEY_COUNT`, `WindowError` (+ `Display`), `Claim`, `claim`, `check_args`, `check_frame_len`, all moved unchanged from `window.rs`; picks the backend: `#[cfg(not(feature = "c-window"))] pub use cocoa::Window;` / `#[cfg(feature = "c-window")] pub use c_window::Window;`; `pub mod asm;` |
| `c_window.rs` | R0–R9's C-backed `Window`, moved unchanged (only compiled with the feature) |
| `objc.rs` | Objective-C runtime FFI (`#[link(name = "objc")]`), `Id`/`Sel`/`Class` types, `class()`, `sel()`, `nsstring()`, `AutoreleasePool` (RAII), and the `msg_send!` macro |
| `cg.rs` | `#[repr(C)]` `CGPoint`/`CGSize`/`CGRect`, CoreGraphics/CoreFoundation `extern` blocks, and RAII wrappers `ColorSpace` and `CgImage` |
| `cocoa.rs` | the Rust `Window`: fields instead of C's `static` globals, `open`, `frame`, `key_down`, `Drop` |
| `asm.rs` | `counter_ticks()` / `counter_frequency()` with `asm!` (the glimpse) |

`lib.rs` replaces `#[allow(unsafe_code)] pub mod window;` with `#[allow(unsafe_code)] pub mod platform;` and
`pub use platform as window;`, so every `use crate::window::…` in the game still resolves. `Cargo.toml` gains
`[features] c-window = []`, and the build script compiles `window.c` **only** when `CARGO_FEATURE_C_WINDOW` is set
(otherwise it only prints `cargo:rerun-if-changed=lessons/build.rs`). The Rust backend links its frameworks with
`#[link(name = "Cocoa", kind = "framework")]` (and `CoreGraphics`, `CoreFoundation`, `QuartzCore`, `Foundation`). `Window`
now holds raw pointers, so it is automatically `!Send`/`!Sync`, and the R0 `PhantomData` becomes redundant (kept for the C backend).

**`msg_send!` design (fixed here):** `msg_send!(receiver, c"selector:with:", a: TypeA, b: TypeB => ReturnType)`.
Arguments must be *identifiers* (bind values to locals first) because an `expr` fragment can't be followed by `:`.
The expansion transmutes `objc_msgSend` (declared `fn objc_msgSend();`) to exactly
`unsafe extern "C" fn(Id, Sel, TypeA, TypeB) -> ReturnType`, with turbofish types on `transmute`, and calls it.
It does **not** contain `unsafe` itself: every call site writes its own `// SAFETY:` + `unsafe { }`.

**Tech Stack:** Rust 1.100 (edition 2024), cargo features, FFI to libobjc / AppKit / CoreGraphics / CoreFoundation / QuartzCore, `macro_rules!`, `std::mem::transmute`, `core::arch::asm!` (aarch64).

**Spec:** `course-plans/3-rust-course.md` (step R10)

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

1. **Every `msg_send!` signature matches the Objective-C method exactly** (`BOOL` = `bool`, `NSUInteger` = `usize`, doubles in float registers, `CGRect` by value). A wrong type compiles and returns garbage. Pinned by `msg_send_with_args` (an `f64` round trip through `NSNumber`), `nsstring_round_trip` and `cgrect_layout` (Task 2).
2. **No leaks per frame**: an `AutoreleasePool` per frame, and `CgImage`/`CFData`/provider released by RAII wrappers. Manual: run 60 s, then `ps -o rss= -p $(pgrep -n raycast)` twice, 30 s apart; the values differ by under 5 MB.
3. **No stuck keys**: keys are cleared whenever the app isn't active, and every keycode maps correctly. Pinned by `key_for_code_table`; manual ⌘-Tab check (hold D, ⌘-Tab away and back, release: the player stops).
4. **`Drop` really closes**: Escape and the red button end the program immediately with code 0; the window is closed and released, and the colour space released. Manual check + the unchanged `claim_is_exclusive_and_released` test.
5. **`unsafe` confined and documented; the game untouched**: `grep` finds `unsafe` only under `lessons/platform/`, clippy's `undocumented_unsafe_blocks` and `multiple_unsafe_ops_per_block` (on `platform`) pass, the SHA-256 of every game file is unchanged, and `api_signatures_unchanged` compiles. Task 5, Steps 8–9.

**Movement check:** `cargo run --release -- lessons/assets/level2.txt` with the **Rust** backend: identical to R9: walk, strafe,
turn, sprint, collide, coins, guards, M, Tab, F12, crisp nearest-neighbour pixels, about 60 fps in the stats line.
`cargo run --release --features c-window -- lessons/assets/level2.txt` behaves the same. ⌘-Tab doesn't leave keys stuck.
Escape and the red close button quit with code 0.

## Basics covered

| Rust basic (design, R10) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| FFI to Cocoa: `objc_msgSend` | `r10_2` W1–W3 | TODO-2 (`objc.rs`), TODO-4/5 (`cocoa.rs`) |
| `#[repr(C)]` | `r10_1` W1, W3 | TODO-3 (`CGPoint`/`CGSize`/`CGRect`) |
| `std::mem::transmute` (and why it's dangerous) | `r10_2` W1 | TODO-1 (inside `msg_send!`) |
| `macro_rules!` for a tidy `msg_send!` | `r10_3` W1–W2 | TODO-1 |
| Reviewing every `unsafe` block, writing its safety comment | `r10_1` W2 | TODO-7 (the audit) |
| `unsafe`, raw pointers, FFI (topic shared with R0) | `r10_1` W1–W2 | TODO-2 … TODO-6 |
| A glimpse of `asm!` | `r10_4` W1 | TODO-8 (`asm.rs`) |

---

### Task 1: Platform skeleton and declarations

**Files:**
- Create: `raycast/lessons/platform/mod.rs`, `c_window.rs` (moved from `lessons/window.rs`), `objc.rs`, `cg.rs`, `cocoa.rs`, `asm.rs`
- Delete: `raycast/lessons/window.rs` (after the move)
- Modify: `raycast/Cargo.toml` (`[features] c-window = []`, `[[example]]` entries), `raycast/lessons/build.rs`, `raycast/lessons/lib.rs`

**Interfaces:**
- Consumes: R0's `Window` API (unchanged) and the C `window.c` as a reference; R9 game code (not modified).
- Produces:
  ```rust
  // objc.rs
  pub type Id = *mut c_void; pub type Sel = *const c_void; pub type Class = *mut c_void;
  pub type NSUInteger = usize; pub type NSInteger = isize;
  #[link(name = "objc")] unsafe extern "C" { /* TODO-2: objc_getClass, sel_registerName, objc_msgSend, objc_autoreleasePoolPush/Pop */ }
  pub fn class(name: &CStr) -> Option<Class>;          // TODO-2
  pub fn sel(name: &CStr) -> Sel;                      // TODO-2
  pub fn nsstring(s: &str) -> Option<Id>;              // TODO-2: None for an interior NUL; autoreleased
  pub struct AutoreleasePool(*mut c_void);
  impl AutoreleasePool { pub fn new() -> AutoreleasePool; }  // TODO-2
  // impl Drop for AutoreleasePool                     // TODO-2
  macro_rules! msg_send { /* TODO-1 */ }  pub(crate) use msg_send;
  // cg.rs
  #[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] pub struct CGPoint { pub x: f64, pub y: f64 }        // TODO-3
  #[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] pub struct CGSize { pub width: f64, pub height: f64 } // TODO-3
  #[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] pub struct CGRect { pub origin: CGPoint, pub size: CGSize } // TODO-3
  // extern blocks (provided): CGColorSpaceCreateWithName, CGColorSpaceRelease, kCGColorSpaceSRGB, CFDataCreate,
  // CGDataProviderCreateWithCFData, CGDataProviderRelease, CGImageCreate, CGImageRelease, CGImageGetWidth,
  // CGImageGetHeight, CFRelease
  pub const K_CG_IMAGE_ALPHA_NONE_SKIP_FIRST: u32 = 6;
  pub const K_CG_BITMAP_BYTE_ORDER_32_LITTLE: u32 = 2 << 12;
  pub struct ColorSpace(CGColorSpaceRef);  impl ColorSpace { pub fn srgb() -> Option<ColorSpace>; }  // provided, with Drop
  pub struct CgImage(CGImageRef);
  impl CgImage {
      pub fn from_pixels(pixels: &[u32], width: usize, height: usize, cs: &ColorSpace) -> Option<CgImage>; // TODO-3: copies; releases CFData + provider
      pub fn as_id(&self) -> Id;           // provided: for layer.setContents:
      pub fn width(&self) -> usize;        // provided (CGImageGetWidth)
  }
  // impl Drop for CgImage                 // TODO-3
  // cocoa.rs
  pub struct Window { width: usize, height: usize, app: Id, window: Id, layer: Id, colorspace: ColorSpace,
                      keys: [bool; KEY_COUNT], next_frame: Instant, _claim: Claim }
  impl Window {   // the same signatures as R0, character for character
      pub fn open(title: &str, width: usize, height: usize, scale: usize) -> Result<Window, WindowError>; // TODO-4
      pub fn frame(&mut self, pixels: &[u32]) -> bool;   // TODO-5
      pub fn key_down(&self, key: Key) -> bool;          // provided: self.keys[key as usize]
      pub fn width(&self) -> usize; pub fn height(&self) -> usize;
  }
  const KEYCODES: [u16; KEY_COUNT] = [13, 0, 1, 2, 126, 125, 123, 124, 49, 48, 46, 53, 111]; // provided, in Key order
  fn key_for_code(code: u16) -> Option<Key>;             // TODO-5
  // fn pump_events(&mut self), fn show_pixels(&self, pixels: &[u32]), fn wait_for_next_frame(&mut self)  // TODO-5
  // impl Drop for Window                                // TODO-6
  // asm.rs
  pub fn counter_ticks() -> u64;                         // TODO-8: mrs cntvct_el0
  pub fn counter_frequency() -> u64;                     // TODO-8: mrs cntfrq_el0
  ```
  Cocoa constants (provided in `cocoa.rs`, copied from the student's C `window.c`, each with the Apple header name): activation policy Regular 0; style Titled|Closable|Miniaturizable = 1|2|4; backing Buffered 2; event KeyDown 10, KeyUp 11; Command flag `1 << 20`.

- [ ] **Step 1: Record the game's fingerprint**: `shasum -a 256 lessons/{main,game,map,player,input,raycast,render,draw,vec2,entity,texture,ppm,resources,error,cli,stats}.rs lessons/render/*.rs > .build/r9-game.sha256`.
- [ ] **Step 2: Move and split** `window.rs` into `platform/mod.rs` (shared types) and `platform/c_window.rs` (the C-backed `Window` + its `extern` block), unchanged. Update `lib.rs`, `Cargo.toml` and the build script. Run `cargo test --features c-window` and `cargo run --features c-window`. Expected: everything works exactly as in R9.
- [ ] **Step 3: Write the declarations and stubs** listed above (`todo!("TODO-n")`, with the Task 5 comment blocks citing the matching lines of the student's own C `window.c`). Without the feature, `cargo build` compiles once TODO-1's macro exists. Until then, the TODO comment explains the expected `cannot find macro \`msg_send\`` error.

### Task 2: Failing tests

**Files:**
- Modify: unit tests in `platform/objc.rs`, `cg.rs`, `cocoa.rs`, `asm.rs`
- Modify: `raycast/tests/public_api.rs`

All tests run off the main thread, so they touch only Foundation/CoreGraphics objects that are documented as thread-safe (`NSString`, `NSNumber`, `CGImage`), never AppKit. Each test body runs inside an `AutoreleasePool`.

- [ ] **Step 1: Write the tests:**
  - `cgrect_layout`: `size_of::<CGRect>() == 32`, `align_of::<CGRect>() == 8`, `offset_of!(CGRect, size) == 16`, `offset_of!(CGSize, height) == 8`.
  - `class_lookup`: `class(c"NSString").is_some()`, `class(c"NoSuchClass123").is_none()`.
  - `nsstring_round_trip`: `let s = nsstring("héllo").unwrap();` → `msg_send!(s, c"length" => NSUInteger) == 5`; `msg_send!(s, c"UTF8String" => *const c_char)` read with `CStr::from_ptr` equals `"héllo"`.
  - `nsstring_rejects_nul`: `nsstring("a\0b").is_none()`.
  - `msg_send_with_args`: `[NSNumber numberWithInteger: 42]` then `integerValue` → `42`; `[NSNumber numberWithDouble: 2.5]` then `doubleValue` → `2.5` (if the macro or the declared types are wrong, this returns garbage).
  - `cg_image_from_pixels`: `CgImage::from_pixels(&[0x00FF_0000; 4], 2, 2, &ColorSpace::srgb().unwrap())` is `Some(img)` with `img.width() == 2`; `from_pixels(&[0; 3], 2, 2, …)` panics via `check_frame_len` (`#[should_panic(expected = "pixel buffer has 3 pixels")]`).
  - `autorelease_pools_nest`: 1000 × `{ let _p = AutoreleasePool::new(); nsstring("x"); }` completes.
  - `key_for_code_table`: `13 → Some(Key::W)`, `0 → A`, `1 → S`, `2 → D`, `126 → Up`, `125 → Down`, `123 → Left`, `124 → Right`, `49 → Space`, `48 → Tab`, `46 → M`, `53 → Escape`, `111 → F12`, `12 → None`; and for every `k` in `Key::ALL`, `key_for_code(KEYCODES[k as usize]) == Some(k)`.
  - `counter_ticks_track_time`: `counter_frequency() > 0`; ticks across `thread::sleep(10 ms)` correspond to between 8 and 50 ms.
  - In `tests/public_api.rs`, `api_signatures_unchanged` (compile-time pin): `let _: fn(&str, usize, usize, usize) -> Result<Window, WindowError> = Window::open; let _: fn(&mut Window, &[u32]) -> bool = Window::frame; let _: fn(&Window, Key) -> bool = Window::key_down;`.
- [ ] **Step 2: Run `cargo test --features c-window`** (the new platform tests are `#[cfg(not(feature = "c-window"))]` except `api_signatures_unchanged` and `key_for_code_table`). Expected: green. Without the feature, they fail on `todo!` / the missing macro.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r10_1_ffi_and_repr_c.rs`, `r10_2_objc_and_transmute.rs`, `r10_3_macro_rules.rs`, `r10_4_asm_glimpse.rs`

- [ ] **Step 1: `r10_1_ffi_and_repr_c.rs`**: Rust's default struct layout may reorder fields, while `#[repr(C)]` uses C's rules; `size_of`/`align_of`/`offset_of!`; structs passed by value to C (on arm64, `CGRect` is a homogeneous float aggregate that travels in `d0`–`d3`, which you saw in the assembly course); `#[link(name = …, kind = "framework")]`; `extern` statics (`static kCGColorSpaceSRGB: CFStringRef`); `c"…"` literals and `&CStr`; `ptr::null()`, `is_null()`; **RAII wrappers** around C resources (a struct whose `Drop` calls the C release function: R0's lesson, now for real). Writing SAFETY comments that name the invariant, who guarantees it, and for how long.
  - Worked examples: libc's `div(17, 5)` returning `#[repr(C)] struct DivT { quot: c_int, rem: c_int }` by value; `example_layout()` (`struct A { a: u8, b: u32, c: u8 }` is 8 bytes by default but 12 with `repr(C)`); `struct CfString(CFStringRef)` built with `CFStringCreateWithCString`, measured with `CFStringGetLength`, and released in `Drop` (printing `released`).
  - Mistakes: `DivT` without `repr(C)` in an `extern` signature → `warning: \`extern\` fn uses type \`DivT\`, which is not FFI-safe`; a missing `#[link(kind = "framework")]` → linker `Undefined symbols … "_CFStringGetLength"`; reading an `extern static` outside `unsafe` → `error[E0133]: use of extern static is unsafe and requires unsafe block`; a `CString` dropped before the call (`dangling_pointers_from_temporaries`).
  - Warm-ups: **W1** call `div(17, 5)`; expected `quot 3 rem 2`. **W2** finish `CfString` (its `Drop` and a SAFETY comment on each block), then run `cargo clippy --example r10_1_ffi_and_repr_c -- -D clippy::undocumented_unsafe_blocks`; expected `length 7` then `released`, and no clippy findings. **W3** print `size_of` for `A` with and without `repr(C)`; expected `8 12`.
- [ ] **Step 2: `r10_2_objc_and_transmute.rs`**: the Objective-C runtime model (classes, selectors, messages); `objc_msgSend` as a register-preserving trampoline, which is why it must be called through a function-pointer type that exactly matches the method (arguments in `x0`…`x7`/`d0`…`d7`, result in `x0`/`d0`); function-pointer types `unsafe extern "C" fn(Id, Sel) -> Id`; `std::mem::transmute` (reinterpret the same bits as another type of the same size), why `as` can't change a fn-pointer signature, and why transmute is the most dangerous tool in the language (the compiler checks only the size); autorelease pools. The C contrast: the student's own `send_*` cast helpers in `window.c`.
  - Worked examples (each transmute written out by hand, no macro yet): `NSString stringWithUTF8String:` + `length` + `UTF8String`; `NSNumber numberWithDouble:` + `doubleValue`; push/pop of an autorelease pool around them.
  - Mistakes: transmuting between differently sized types → `error[E0512]: cannot transmute between types of different sizes, or dependently-sized types`; `transmute` without type annotations → `clippy::missing_transmute_annotations`; a misspelled selector → a runtime abort with `unrecognized selector sent to instance` (shown as text); declaring `doubleValue` as returning `f32` → wrong numbers (explained with the register view, not run).
  - Warm-ups: **W1** `NSNumber numberWithInteger: 7` → `integerValue`; expected `7`. **W2** `NSString` `length` of `"raycast"`; expected `7`. **W3** `[[NSProcessInfo processInfo] processorCount]`; expected the same number as `std::thread::available_parallelism()` (print both).
- [ ] **Step 3: `r10_3_macro_rules.rs`**: `macro_rules! name { (pattern) => { expansion }; … }`; fragment kinds (`expr`, `ident`, `ty`, `literal`, `tt`); repetition `$( … ),*` and `$(,)?`; hygiene; follow-set rules (why `$a:expr :` is refused but `$a:ident : $t:ty` is fine, and `=> $ret:ty` after a `ty`); `pub(crate) use name;` to share a macro inside the crate; how to debug an expansion with no crates (write the expansion by hand next to it). **C contrast:** `#define SQUARE(x) x*x` gives `SQUARE(1+2) == 5`, and `#define` is text substitution; `macro_rules!` works on token trees, so `square!(1 + 2) == 9`.
  - Worked examples: `square!`; `max_of!` (variadic, recursive); `typed_call!(f, a: i32, b: f64 => f64)`, which turns a plain Rust `fn` into an exact `fn(i32, f64) -> f64` pointer with `as` and calls it. That is the same *shape* as `msg_send!`, without Objective-C.
  - Mistakes: `error: no rules expected the token \`,\``; `` error: `$a:expr` is followed by `:`, which is not allowed for `expr` fragments ``; using a macro above its definition in the same file → `error: cannot find macro \`square\` in this scope`; an unbalanced repetition → `error: meta-variable \`a\` repeats 2 times, but \`b\` repeats 1 time`.
  - Warm-ups: **W1** `max_of!(3, 9, 4)`; expected `max 9`. **W2** finish `typed_call!` so that `typed_call!(add, a: i32, b: f64 => f64)` with `a = 2, b = 0.5` prints `add(2, 0.5) = 2.5`.
- [ ] **Step 4: `r10_4_asm_glimpse.rs`** (uses the library): `core::arch::asm!`, `out(reg)`, `options(nomem, nostack, preserves_flags)`, `#[cfg(target_arch = "aarch64")]`; the ARM64 generic timer (`CNTVCT_EL0`, `CNTFRQ_EL0`) from the assembly course; why the course otherwise avoids `asm!` (no checks at all, not portable, rarely faster than the compiler). The provided `main` times a 10 ms sleep with `raycast::platform::asm::counter_ticks()` and with `Instant`. Warm-up **W1** (after TODO-8): run it; expected `ticks say ~10.x ms, Instant says ~10.x ms`.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r10_1`, `r10_2`, `r10_3`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches. (`r10_4` comes after TODO-8.)

### Task 5 (student): The Rust window

**Files:**
- Modify: `raycast/lessons/platform/objc.rs`, `cg.rs`, `cocoa.rs`, `asm.rs` (only `TODO(you)` parts)

- [ ] **Step 1: TODO-1 `msg_send!`** (~10 lines). Approach: write the expansion by hand for `length` (zero arguments) and for `numberWithDouble:` (one argument) as in `r10_2`; spot what varies (receiver, selector, argument names and types, return type); turn exactly those into fragments. HINT 1: pattern `($obj:expr, $sel:expr $(, $arg:ident : $ty:ty)* => $ret:ty)`. HINT 2: the expansion is a block `{{ … }}` that builds `let f = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel $(, $ty)*) -> $ret>(objc_msgSend as unsafe extern "C" fn());` and then calls `f($obj, sel($sel) $(, $arg)*)`. HINT 3: paths inside the macro must be absolute (`$crate::platform::objc::Id`), because the macro is used in other files. Check: `cargo build` gets past the missing-macro error.
- [ ] **Step 2: TODO-2 `objc.rs`** (~30 lines). Approach: declare the five runtime functions; `class` converts a null result into `None`; `sel` wraps `sel_registerName`; `AutoreleasePool::new` pushes and its `Drop` pops; `nsstring` makes a `CString` (`None` on NUL), then `msg_send!` `stringWithUTF8String:` on `class(c"NSString")`. Each `unsafe` block gets a SAFETY comment (e.g. "`name` is a valid NUL-terminated C string for the duration of the call"). HINT 1: compare with your C `cls`/`sel`/`nsstring` helpers. HINT 2: `let p = unsafe { objc_getClass(name.as_ptr()) }; if p.is_null() { None } else { Some(p) }`. HINT 3: inside `nsstring`, bind `let utf8 = c.as_ptr();` first, then `msg_send!(cls, c"stringWithUTF8String:", utf8: *const c_char => Id)`. Check: `cargo test class_lookup nsstring msg_send autorelease`.
- [ ] **Step 3: TODO-3 `cg.rs`** (~25 lines). Approach: the three `#[repr(C)]` structs (field order as in Apple's headers); `CgImage::from_pixels`: `check_frame_len`, `CFDataCreate` (which copies the pixels), the provider, `CGImageCreate` with the same arguments as your C `show_pixels` (8 bits per component, 32 bits per pixel, `width * 4` bytes per row, `NONE_SKIP_FIRST | BYTE_ORDER_32_LITTLE`), then release the data and the provider (the image keeps its own references); `Drop` releases the image. HINT 1: return `None` if any create call returns null, after releasing what was already created. HINT 2: the byte pointer is `pixels.as_ptr() as *const u8`, and the length is `(pixels.len() * 4) as isize`. Check: `cargo test cgrect_layout cg_image`.
- [ ] **Step 4: TODO-4 `Window::open`** (~40 lines). Approach: port your C `window_open` line by line: claim, `check_args`, pool, `sharedApplication`, `setActivationPolicy:`, `finishLaunching`, `alloc`/`initWithContentRect:styleMask:backing:defer:` (a `CGRect` by value!), `setReleasedWhenClosed:`, `setTitle:`, `center`, the content view's layer with `setMagnificationFilter: kCAFilterNearest`, `makeKeyAndOrderFront:`, `activateIgnoringOtherApps:`, colour space, `next_frame = Instant::now()`. Keep each `unsafe` block to one Cocoa call or a small group with one shared invariant, each with its own SAFETY comment. HINT 1: for a null `window`, return `Err(WindowError::OpenFailed)`. The pool and the claim are released by `Drop` on that early return: point that out in a comment (in C it was a manual `drain` before `return`). HINT 2: `let frame = CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: (width * scale) as f64, height: (height * scale) as f64 } };` then `msg_send!(w, c"initWithContentRect:styleMask:backing:defer:", frame: CGRect, style: NSUInteger, backing: NSUInteger, defer: bool => Id)`. HINT 3: `NSDefaultRunLoopMode` and `kCAFilterNearest` are `extern` statics in `#[link(kind = "framework")]` blocks, of type `Id`. Check: `cargo run` opens a 960×600 window (black at first if `frame` is still `todo!`, which panics: that's expected).
- [ ] **Step 5: TODO-5 `frame`, `pump_events`, `show_pixels`, `wait_for_next_frame`, `key_for_code`** (~50 lines). Approach: as in your C file, with three Rust upgrades: key state is `self.keys` (no globals); `CgImage` and `AutoreleasePool` clean themselves up; pacing uses `Instant` + `thread::sleep` (reset `next_frame` if more than one frame behind). `key_for_code` searches `KEYCODES` (an iterator `position` is enough). HINT 1: `frame` = new pool → `pump_events` → `isVisible`? → `show_pixels` → drop the pool → wait → return visible. HINT 2: `let pos = KEYCODES.iter().position(|&c| c == code)?; Some(Key::ALL[pos])`. HINT 3: `CATransaction` `begin`, `setDisableActions: true`, `layer setContents: image.as_id()`, `commit`. Check: `cargo test key_for_code`, then `cargo run --release` and the **movement check**.
- [ ] **Step 6: TODO-6 `impl Drop for Window`** (~8 lines). Approach: `close` the window, then `release` it (we own it because of `setReleasedWhenClosed: NO`); the `ColorSpace` and `Claim` fields drop themselves afterwards. HINT 1: field drop order is declaration order, *after* your `drop` body runs. HINT 2: two `msg_send!` calls, `=> ()`. Check: Escape closes the window instantly; `echo $?` prints `0`.
- [ ] **Step 7: TODO-7 the `unsafe` audit.** Add `#![deny(clippy::multiple_unsafe_ops_per_block)]` to `platform/mod.rs` and fix what it reports (split blocks). Then read every `unsafe` block under `lessons/platform/` and make sure its SAFETY comment states (a) the invariant, (b) who guarantees it, and (c) for how long. The agent reviews 5 at random. Check: `cargo clippy --all-targets -- -D warnings` and `cargo clippy --all-targets --features c-window -- -D warnings` are both clean; `grep -rn "unsafe" lessons/*.rs lessons/render/ | grep -v -e "^lessons/r[0-9]" -e "^lessons/00_"` prints only the `deny`/`allow` attribute lines in `lib.rs`/`main.rs`.
- [ ] **Step 8: TODO-8 `asm.rs`** (~10 lines). Approach: one `asm!` reading each system register into an `out(reg)` operand, with `options(nomem, nostack, preserves_flags)`, inside a SAFETY-commented `unsafe` block, under `#[cfg(target_arch = "aarch64")]`. HINT 1: `asm!("mrs {t}, cntvct_el0", t = out(reg) ticks, options(…))`. HINT 2: the SAFETY argument: reading this register is allowed at user level on macOS, and it touches no memory. Check: `cargo test counter_ticks`, then `cargo run --release --example r10_4_asm_glimpse` (warm-up W1).
- [ ] **Step 9: Prove the game is untouched.** `shasum -a 256 -c .build/r9-game.sha256` → every line `OK`. `cargo test` and `cargo test --features c-window` both pass; `cargo test --test public_api` includes `api_signatures_unchanged`. Run the manual memory check from Review Focus #2.
- [ ] **Step 10: Agent review and course wrap-up.** Look for `unsafe` blocks wider than one invariant, `transmute` outside `msg_send!`, missing null checks on `alloc`/`init`/`Create` results, retain/release imbalance (every `alloc`/`Create` has exactly one release path, preferably a `Drop`), and anything AppKit called off the main thread. Check-in questions: (1) "`msg_send!` compiles with any argument types you give it. What does the compiler check here, what doesn't it check, and which test would catch a wrong `f64`/`f32`?" (2) "Your C `window.c` and this Rust version do the same Cocoa calls. Name two bugs the C version could have that this version rules out, and one it can still have."
