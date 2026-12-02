// =====================================================================================
//  R0 GUIDE: YOUR C WINDOW IN A RUST PROGRAM
// =====================================================================================
//
//  This file is only comments. Read sections 1–2, do the lesson programs, then come
//  back and work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  A Rust program that opens the SAME macOS window as your C game, using your C
//  window.c from ~/Desktop/code/c/raycast/lessons/. The window (960 x 600: 320 x 200
//  pixels, each drawn 3 x 3) shows a gradient: black -> red from left to right,
//  black -> blue from top to bottom. Holding W, A, S or D changes the amount of green.
//  Escape or the red close button quits.
//
//  What you write (all new files, all yours):
//
//    lessons/build.rs    a Rust program cargo runs BEFORE compiling the game: it runs
//                        clang on window.c and ar to make libwindow.a, and tells cargo
//                        to link it with the macOS frameworks.
//    lessons/window.rs   the ONLY file allowed to contain `unsafe`. It declares the three
//                        C functions and wraps them in a safe `Window` type that checks
//                        every argument before it crosses into C.
//    lessons/main.rs     the game (for now: the gradient). Safe code only.
//
//  Order of work:
//    a. Lesson programs, in order (each says how to run it):
//         lessons/r0/r0_1_hello_cargo.rs         cargo, println!, Command, build scripts
//         lessons/r0/r0_2_functions_and_types.rs let, fn, types, if, Result / match
//         lessons/r0/r0_3_ffi_unsafe.rs          extern "C", raw pointers, unsafe, slices
//         lessons/r0/r0_4_drop.rs                scopes, Drop, cleanup during a panic
//    b. Section 3 of this guide, steps 1–9.
//    c. Section 5: the checks. Then tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 CRATES AND TARGETS. A "crate" is one thing rustc compiles: a program (binary
//  crate) or a library. Cargo.toml lists the TARGETS of the package: every lesson
//  program is an [[example]] (already there), and in step 1 you add the game as a
//  [[bin]]. The build script is declared with one line in [package].
//
//  2.2 MODULES, IN ONE PARAGRAPH. `mod window;` in main.rs means "the file window.rs
//  (next to me) is a module named window, part of this program". Its items are reached
//  as window::Key, window::Window, or brought in with `use window::{Key, Window};`.
//  Items are PRIVATE to their module unless marked `pub` (anyone may use it) or
//  `pub(crate)` (anything in this crate may use it). R5 is all about modules.
//
//  2.3 ATTRIBUTES. #[...] annotates the item right after it; #![...] (with !) annotates
//  the whole file or module it sits in. You'll write these:
//
//      #![deny(unsafe_code)]                       // in main.rs: `unsafe` is an error…
//      #![deny(clippy::undocumented_unsafe_blocks)]// …and an unsafe block needs SAFETY
//      #[allow(unsafe_code)]                       // …except in the module below
//      #[allow(dead_code)]                         // see 2.8
//      mod window;
//      #[derive(Debug, Clone, Copy, PartialEq, Eq)]// gives a type printing, copying, ==
//      #[repr(i32)]                                // store this enum as a C int
//      #[cfg(test)]                                // only compile this for cargo test
//
//  `derive` writes standard code for you: Debug lets {:?} print the value, Clone/Copy
//  let it be copied like an integer, PartialEq/Eq give ==. R3 explains each one.
//
//  2.4 THE SHAPE OF THE SAFE WRAPPER. Your C API trusts its caller completely. The
//  Rust Window makes misuse impossible or loud:
//
//      C function            what can go wrong in C             Rust's Window prevents it by
//      -------------------   --------------------------------   ------------------------------------
//      window_open(title…)   title not NUL-terminated;          CString (no NUL inside, or Err);
//                            size 0 or overflowing              sizes checked -> Err(BadSize)
//                            opened twice                       a Claim: second open -> Err(AlreadyOpen)
//      window_frame(pixels)  buffer shorter than w*h:           &[u32] carries its length;
//                            C reads past its end               checked -> panic with a clear message
//      window_key_down(k)    k outside 0..13                    Key is an enum: only valid values exist
//
//  2.5 THE CLAIM: "ONE WINDOW PER PROCESS", ENFORCED BY OWNERSHIP.
//
//      static WINDOW_CLAIMED  [false]          one flag for the whole program
//
//      claim()  -- flag was false -->  sets it true, returns Some(Claim)
//               -- flag was true  -->  returns None   (someone already has the window)
//
//      Window::open ---> Window { width, height, _claim: Claim, … }
//                                                  │
//                         the Window OWNS the Claim┘
//
//      window dropped (end of main, early return, or panic)
//          -> its fields are dropped -> Claim's Drop sets the flag back to false
//
//  Why a flag at all, when the C file just has globals? Because opening a second
//  window would silently overwrite C's globals. In Rust the second Window::open returns
//  Err(AlreadyOpen) instead.
//
//  The flag is an AtomicBool, a bool that is safe to read and change from any thread
//  (R9 explains atomics; R0 only needs two methods):
//
//      static WINDOW_CLAIMED: AtomicBool = AtomicBool::new(false);
//      WINDOW_CLAIMED.swap(true, Ordering::SeqCst)   // set to true, return the OLD value,
//                                                    // in one step nobody can interrupt
//      WINDOW_CLAIMED.store(false, Ordering::SeqCst) // set to false
//
//  (Ordering::SeqCst = "the strictest, simplest memory ordering". R9.) A plain
//  `static mut` bool would need unsafe on every access; the atomic needs none.
//
//  Claim has one private field `_private: ()`. () is the empty value (zero bytes). The
//  field exists only so that code outside window.rs can't write `Claim { … }` and
//  forge a claim: a struct with a private field can only be built inside its module.
//
//  2.6 PhantomData<*const ()>: Cocoa may only be used from the main thread. A raw
//  pointer type is "not safe to send to another thread", so a Window holding a field of
//  type PhantomData<*const ()> (zero bytes, a "marker") can't be moved to another thread
//  either: the compiler refuses. You'll see that error on purpose in R9.
//
//      use std::marker::PhantomData;
//      … _main_thread_only: PhantomData,   // the value is written just `PhantomData`
//
//  2.7 Result, ? AND let … else IN Window::open. Window::open returns
//  Result<Window, WindowError>. Inside it:
//
//      let (title, w, h, s) = check_args(title, width, height, scale)?;
//
//  The ? means: if check_args returned Err(e), return Err(e) from open right now;
//  if Ok(v), give me v. (R6 is the full story.) And:
//
//      let Some(claim) = claim() else {
//          return Err(WindowError::AlreadyOpen);
//      };
//
//  means: if claim() is Some(c), name it `claim` and go on; otherwise run the else
//  block, which must leave the function. It's the same as this match (r0_2):
//
//      let claim = match claim() {
//          Some(c) => c,
//          None => return Err(WindowError::AlreadyOpen),
//      };
//
//  2.8 DEAD CODE. A binary crate warns about every item it never uses
//  ("warning: constant `KEY_COUNT` is never used"). Your window.rs is a complete API,
//  and some of it is only used later (Key::ALL in R2) or only by the tests. So, until
//  R5 turns the game into a library, `mod window;` carries #[allow(dead_code)].
//  Nowhere else: in your own code an unused item is usually a mistake worth seeing.
//
//  2.9 WHERE THE TESTS COME FROM. tests/r0/window_tests.rs holds 6 tests written for
//  you. Your game is a single program (a "binary crate"), and only code INSIDE it can
//  test its private functions. So you include the test file as a module at the bottom
//  of window.rs:
//
//      #[cfg(test)]                               // only when compiling for cargo test
//      #[path = "../tests/r0/window_tests.rs"]    // the module's file (relative to window.rs)
//      mod tests;                                 // a child module of window named tests
//
//  The test file starts with `use super::*;`: "everything from my parent module
//  (window.rs), private items included". The tests stay in tests/ (separate from your
//  code), but run as if written inside window.rs. Don't edit them.
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: the game target and an empty main =====
//
//  (a) In Cargo.toml, add this table directly ABOVE the line "# Rule: no crates.":
//
//          [[bin]]
//          name = "raycast"
//          path = "lessons/main.rs"
//
//  (b) Create lessons/main.rs with a main that prints "raycast starts".
//
//  Check:  cargo run      Expected: …Running `.build/debug/raycast`, then raycast starts
//
//  ===== STEP 2: the build script, lessons/build.rs (~25 lines) =====
//
//  (a) In Cargo.toml, under  edition = "2024"  in [package], add:
//          build = "lessons/build.rs"
//  (b) Create lessons/build.rs. Its fn main must:
//
//    1. Work out the paths, all as std::path::PathBuf (an owned file path):
//         manifest  = the env var CARGO_MANIFEST_DIR (cargo sets it to the folder
//                     holding Cargo.toml, i.e. …/rust/raycast)
//         window_c  = manifest joined with "../../c/raycast/lessons/window.c"
//         window_h  = the same folder, "window.h"
//         out_dir   = the env var OUT_DIR (a private folder cargo gives the build script)
//         obj       = out_dir joined with "window.o"
//         lib       = out_dir joined with "libwindow.a"
//       Never write ~ in a path: no shell is involved, so nothing expands it.
//    2. If window_c doesn't exist, panic with exactly:
//         window.c not found at <path>: finish the C course's M12 first
//    3. Run  clang -std=c17 -O2 -c <window_c> -o <obj>; if it didn't succeed, panic
//       with a message naming clang and the file.
//    4. Run  ar rcs <lib> <obj>; same check.
//    5. Print these 8 lines (the first with the real out_dir, the rerun lines with the
//       real paths of window.c and window.h):
//         cargo:rustc-link-search=native=<out_dir>       where to look for libraries
//         cargo:rustc-link-lib=static=window             link libwindow.a
//         cargo:rustc-link-lib=framework=Cocoa           the macOS frameworks window.c uses
//         cargo:rustc-link-lib=framework=CoreGraphics
//         cargo:rustc-link-lib=framework=QuartzCore
//         cargo:rerun-if-changed=<window_c>              rerun this script only when one
//         cargo:rerun-if-changed=<window_h>              of these three files changes
//         cargo:rerun-if-changed=lessons/build.rs
//
//  The tools you need (all from std; `use` them at the top):
//      std::env::var("NAME")              -> Result<String, …>  (.expect("…") it)
//      PathBuf::from(text)                -> a PathBuf
//      path.join("a/b.c")                 -> a new PathBuf
//      path.exists()                      -> bool
//      path.display()                     -> something println!/panic! can print with {}
//      Command::new("clang").arg(&path)   -> .arg accepts a &PathBuf as well as text
//
//  HOW TO APPROACH IT:
//    1. On paper, write the two shell commands you'd type to compile and archive
//       window.c (you did this in the C course's Makefile).
//    2. Turn each into a Command chain, as in r0_1's example_run_command.
//    3. Check .success() and panic with a message that names the program.
//    4. Print the cargo: lines with println!.
//
//  HINT 1 (only read if stuck): every flag is one .arg(…); several fixed ones can go in
//         one .args(["-std=c17", "-O2", "-c"]).
//  HINT 2: the shape for each tool:
//              let status = Command::new(<program>).args([…]).arg(<path>)…
//                  .status().expect(<message>);
//              if !status.success() { panic!(<message>); }
//  HINT 3: println!("cargo:rustc-link-search=native={}", out_dir.display()); and the
//          window_c path: PathBuf::from(manifest_text).join("../../c/raycast/lessons/window.c").
//
//  Check:  cargo build -vv 2>&1 | grep 'cargo:'
//  Expected: your 8 lines, each prefixed with [raycast 0.1.0].
//  (cargo run still prints "raycast starts": nothing USES the library yet.)
//  Rebuild checks:
//    touch ../../c/raycast/lessons/window.c && cargo build -v
//        -> a "Dirty … the file `../../c/raycast/lessons/window.c` has changed" line and
//           "Running `…/build_script_build`": the script ran again.
//    touch lessons/main.rs && cargo build -v
//        -> no build_script_build line: only the game was recompiled.
//    cd /tmp && cargo build --manifest-path ~/Desktop/code/rust/raycast/Cargo.toml; cd -
//        -> works from another folder too (your paths don't depend on where you are).
//
//  ===== STEP 3: lessons/window.rs, part 1: the C functions and the types =====
//
//  Create lessons/window.rs. Start it with a module doc comment (//! lines document the
//  file itself) saying: this is the only file with unsafe code; every unsafe block has
//  a // SAFETY: comment; the C window has no close function, so in R0–R9 dropping the
//  Window only releases the claim (R10's Rust window will close it for real).
//
//  Then write, in this order:
//
//    (a) the `use` lines you need: std::ffi::{CString, c_char, c_int},
//        std::marker::PhantomData, std::sync::atomic::{AtomicBool, Ordering}.
//
//    (b) the `unsafe extern "C"` block with the three C functions from window.h:
//            bool window_open(const char *title, int width, int height, int scale);
//            bool window_frame(const uint32_t *pixels);
//            bool window_key_down(Key key);
//        Rust names them exactly the same. C's bool is Rust's bool.
//        HINT 1: copy the three prototypes into a comment, then translate each type with
//                the table in r0_3 (section 1 and 2).
//        HINT 2: a C enum value travels as a C int, so `key: c_int`.
//        HINT 3: title is *const c_char; pixels is *const u32; the sizes are c_int.
//
//    (c) the key list:
//            pub const KEY_COUNT: usize = 13;
//
//            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//            #[repr(i32)]
//            pub enum Key { W = 0, A, S, D, Up, Down, Left, Right, Space, Tab, M, Escape, F12 }
//
//        A Rust enum like this one is C's enum: named numbers, counting up from W = 0.
//        repr(i32) fixes the storage to a C int, and `key as c_int` gives the number.
//        The ORDER must match window.h exactly: a mismatch compiles and reads the wrong
//        key. Then a list of all keys, in the same order:
//
//            impl Key {
//                pub const ALL: [Key; KEY_COUNT] = [ … all 13, as Key::W, Key::A, … ];
//            }
//
//        `impl Key { … }` attaches things to the type, here a constant reached as
//        Key::ALL. [Key; KEY_COUNT] is an array of exactly 13 keys (r3_2).
//
//    (d) the errors Window::open can report:
//            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//            pub enum WindowError { AlreadyOpen, BadTitle, BadSize, OpenFailed }
//
//    (e) at the bottom of the file, the test include from section 2.9
//        (path "../tests/r0/window_tests.rs").
//
//  And in main.rs, at the very top (before main):
//
//      #![deny(unsafe_code)]
//      #![deny(clippy::undocumented_unsafe_blocks)]
//
//      #[allow(unsafe_code)]
//      #[allow(dead_code)] // until R5: parts of window.rs are only used later or by tests
//      mod window;
//
//  `cargo test` won't compile yet: the tests use claim, check_args and check_frame_len.
//  That's the next three steps.
//
//  ===== STEP 4: check_args (~15 lines) =====
//
//      pub(crate) fn check_args(title: &str, width: usize, height: usize, scale: usize)
//          -> Result<(CString, c_int, c_int, c_int), WindowError>
//
//  Everything open() must validate BEFORE calling C. It returns either the converted
//  arguments, ready for C, or the reason they're bad:
//    - title containing a NUL byte                          -> Err(WindowError::BadTitle)
//    - width, height or scale equal to 0                    -> Err(WindowError::BadSize)
//    - width, height or scale not fitting in a c_int (i32)  -> Err(WindowError::BadSize)
//    - width * scale or height * scale overflowing an i32   -> Err(WindowError::BadSize)
//      (C multiplies them to get the window size in points.)
//    - otherwise Ok((the CString, width, height, scale as c_int))
//  The return type is a TUPLE of four values, written (a, b, c, d): r1_2 has more.
//
//  The tools:
//      CString::new(title)        -> Result<CString, …>  (Err if title contains '\0')
//      c_int::try_from(width)     -> Result<c_int, …>    (Err if it doesn't fit)
//      w.checked_mul(s)           -> Option<c_int>       (None if it overflows)
//
//  HOW TO APPROACH IT: one check per bullet, top to bottom, each returning early with
//  `return Err(…);` when it fails. Only the last line builds the Ok.
//
//  HINT 1: turn a Result into "value or early return" with a match:
//              let w = match c_int::try_from(width) {
//                  Ok(v) => v,
//                  Err(_) => return Err(WindowError::BadSize),
//              };
//          (`_` means "I don't need this value".) The same shape works for CString::new.
//  HINT 2: shorter, with let … else (section 2.7):
//              let Ok(w) = c_int::try_from(width) else { return Err(WindowError::BadSize); };
//  HINT 3: the overflow check:  if w.checked_mul(s).is_none() || … { return Err(…); }
//          and the end:  Ok((title, w, h, s))  (double parentheses: Ok of a tuple).
//
//  Check:  cargo test check_args      (it compiles only after steps 5 and 6 exist in some
//  form; if you want to run it now, write the next two functions with the body
//  todo!() first: todo!() compiles anywhere and panics "not yet implemented" when run.)
//
//  ===== STEP 5: check_frame_len (3 lines) =====
//
//      pub(crate) fn check_frame_len(len: usize, width: usize, height: usize)
//
//  Panics unless len == width * height, with exactly this message (the tests check it):
//      pixel buffer has 63999 pixels, the window needs 64000
//
//  This is a PANIC, not an Err, on purpose: a wrong buffer size is a bug in OUR program,
//  not bad input from a user. (R6 discusses panic vs Result.)
//
//  HINT 1: assert!(condition, "format {}", value) panics with that message when the
//          condition is false.
//  HINT 2: let needed = …; then one assert! with two {}.
//
//  Check:  cargo test frame        Expected: 3 passed (after step 6 exists in some form).
//
//  ===== STEP 6: the claim and the Window (~40 lines) =====
//
//  (a) The claim (section 2.5):
//
//          static WINDOW_CLAIMED: AtomicBool = AtomicBool::new(false);
//          pub(crate) struct Claim { _private: () }
//          pub(crate) fn claim() -> Option<Claim>
//
//      claim(): set the flag to true and look at its OLD value in one swap. If it was
//      already true, someone holds the claim: None. Otherwise Some(Claim { _private: () }).
//      HINT 1: if WINDOW_CLAIMED.swap(true, Ordering::SeqCst) { … } else { … }
//
//  (b) The Window:
//
//          pub struct Window {
//              width: usize,
//              height: usize,
//              _claim: Claim,                          // released when the Window drops
//              _main_thread_only: PhantomData<*const ()>,  // section 2.6
//          }
//
//          impl Window {
//              pub fn open(title: &str, width: usize, height: usize, scale: usize)
//                  -> Result<Window, WindowError>
//              pub fn frame(&mut self, pixels: &[u32]) -> bool
//              pub fn key_down(&self, key: Key) -> bool
//              pub fn width(&self) -> usize
//              pub fn height(&self) -> usize
//          }
//
//      Inside impl, `self` is the Window the method is called on: window.frame(&pixels)
//      runs frame with self = window. &self = "I only read it", &mut self = "I may change
//      it" (frame takes &mut self because showing a frame changes the window). R2 explains.
//
//      open: 1. take the claim (none -> Err(AlreadyOpen));  2. check_args(…)?;
//            3. call window_open in ONE small unsafe block, with a SAFETY comment;
//            4. C returned false -> Err(OpenFailed);
//            5. Ok(Window { width, height, _claim: claim, _main_thread_only: PhantomData }).
//            (In a struct literal, `width` alone means `width: width`.)
//      frame: check_frame_len(pixels.len(), self.width, self.height) BEFORE the unsafe
//            block; then pass pixels.as_ptr() to window_frame; return what C returns.
//      key_down: pass `key as c_int` to window_key_down.
//      width / height: return the field.
//
//  HOW TO APPROACH IT: write open's five steps as five comments first, then fill them.
//  Notice that if open returns early at step 2 or 4, the claim from step 1 is dropped
//  (and released, after step 7): no cleanup code needed.
//
//  HINT 1: a SAFETY comment names the facts the C call relies on. For open: the CString
//          is alive during the call and has no NUL inside; the sizes were checked. For
//          frame: the length was just checked, and C copies the pixels before it
//          returns. For key_down: every Key's number is in 0..13.
//  HINT 2: let (title, w, h, s) = check_args(title, width, height, scale)?;
//          (the new `title`, a CString, hides the old &str one: "shadowing", r1_1.)
//  HINT 3: // SAFETY: …
//          let ok = unsafe { window_open(title.as_ptr(), w, h, s) };
//          if !ok { return Err(…); }
//
//  Check:  cargo test
//  Expected: 5 passed, 1 failed: claim_is_exclusive_and_released ("a second claim must
//  fail…" passes, but after drop(a) claiming again fails, because nothing puts the flag
//  back yet).
//
//  ===== STEP 7: impl Drop for Claim, and E0040 on purpose (3 lines) =====
//
//  First, on purpose: in main, write these two lines and run cargo build:
//          let c = window::claim().unwrap();
//          c.drop();
//  Expected:
//          error[E0040]: explicit use of destructor method
//            |     c.drop();
//            |       ^^^^ explicit destructor calls not allowed
//          help: consider using `drop` function
//  Change it to drop(c); and it compiles. drop(c) MOVES c into the function, so c
//  can't be used afterwards, and Drop runs exactly once. Delete both lines.
//
//  Then write  impl Drop for Claim  so that dropping a claim sets the flag back.
//  HINT 1: look at r0_4's impl Drop for Noisy for the shape.
//  HINT 2: the body is one .store(…) call on WINDOW_CLAIMED.
//
//  Check:  cargo test        Expected:  test result: ok. 6 passed
//  (You'll see "boom (this panic is part of the test)" printed: that's the test
//  proving the claim is released during a panic.)
//
//  ===== STEP 8: the gradient and the main loop, lessons/main.rs (~25 lines) =====
//
//      const WIDTH: usize = 320;
//      const HEIGHT: usize = 200;
//      const SCALE: usize = 3;
//      fn fill_gradient(pixels: &mut [u32], green: u8)
//
//  (const = a named constant, typed, uppercase; r1_1.)
//  fill_gradient: your C fill_gradient from draw.c, with green added: for every pixel,
//  red = x * 255 / (WIDTH - 1), blue = y * 255 / (HEIGHT - 1), green as given, packed as
//  0x00RRGGBB, stored at pixels[y * WIDTH + x].
//    - `pixels: &mut [u32]` is a borrowed, changeable view of main's Vec (r1_3).
//    - Loops:  for y in 0..HEIGHT { for x in 0..WIDTH { … } }   (0..HEIGHT = 0, 1, …, 199)
//    - Packing: (red as u32) << 16 | (green as u32) << 8 | blue as u32. Shifting a u8
//      by 16 would lose its bits, so widen to u32 FIRST. Since x and y are usize, red and
//      blue come out as usize: convert them with `as u32`.
//
//  main:
//    1. use window::{Key, Window};   (next to the mod line)
//    2. let mut window = Window::open("Raycast", WIDTH, HEIGHT, SCALE)
//           .expect("could not open the window");
//    3. let mut pixels = vec![0u32; window.width() * window.height()];
//       (vec![value; n] = a Vec of n copies; a growable array on the heap, r1_3.)
//    4. loop { … } (repeats until `break`):
//         - green: none held -> 0; W -> 64; A -> 128; S -> 192; D -> 255. If several are
//           held, the later one in that list wins.
//         - fill_gradient(&mut pixels, green);
//         - if !window.frame(&pixels) || window.key_down(Key::Escape) { break; }
//
//  HINT 1: let mut green: u8 = 0; then overwrite it once per held key.
//  HINT 2: if window.key_down(Key::W) { green = 64; }   and three more, in order.
//
//  Check: the movement check in section 5.
//
//  ===== STEP 9: the whole step =====
//
//  Run the commands in section 5. Fix whatever fmt / clippy report.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS TO CAUSE ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Before step 2 is finished (or with the `build =` line removed for a moment),
//      after step 6: cargo build. The Rust code compiles, but nobody built libwindow.a:
//          error: linking with `cc` failed: exit status: 1
//            = note: Undefined symbols for architecture arm64:
//                      "_window_frame", referenced from: …
//                      "_window_key_down", referenced from: …
//                      "_window_open", referenced from: …
//      A LINKER error (no E-code, names symbols with a leading _), not a rustc error.
//
//  (2) unsafe outside window.rs. In main, add:
//          let x = 5;
//          let p = &x as *const i32;
//          let y = unsafe { *p };
//      ->  error: usage of an `unsafe` block
//          note: the lint level is defined here
//           1 | #![deny(unsafe_code)]
//      That is your rule "unsafe only in window.rs", enforced by the compiler.
//
//  (3) A missing SAFETY comment. Delete the // SAFETY line above key_down's unsafe block
//      and run cargo clippy:
//          error: unsafe block missing a safety comment
//            = help: consider adding a safety comment on the preceding line
//          note: the lint level is defined here
//           2 | #![deny(clippy::undocumented_unsafe_blocks)]
//      (cargo build doesn't run this check; cargo clippy does.)
//
//  (4) E0040 in step 7.
//
//  (5) What a missing window.c looks like: in build.rs, misspell "window.c" for a moment:
//          error: failed to run custom build command for `raycast v0.1.0 (…)`
//          …
//            thread 'main' (…) panicked at lessons/build.rs:…:…:
//            window.c not found at …/../../c/raycast/lessons/windw.c: finish the C course's M12 first
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        test result: ok. 6 passed; 0 failed; …
//    cargo run
//        MOVEMENT CHECK: a 960 x 600 window titled Raycast. Top-left black, top-right red,
//        bottom-left blue, bottom-right magenta. Hold W: everything gets a little green;
//        A more, S more, D the most (the bottom-right turns almost white). Release: back
//        to no green. Escape quits; so does the red close button. After quitting,
//        `echo $?` prints 0.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        no output from fmt, no clippy warnings, 6 tests pass.
//    grep -rn "unsafe" lessons/*.rs | grep -v -e "^lessons/window.rs" -e "^lessons/00_"
//        only the two deny lines and the allow line of main.rs.
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. If Window::frame took *const u32 instead of &[u32], which bug from the C course
//       could come back, and who would catch it?
//    2. Your program panics inside the game loop. Does the claim get released? Which
//       test proves it?
// =====================================================================================
