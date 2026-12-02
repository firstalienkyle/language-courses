// =====================================================================================
//  R10 GUIDE: THE LAST FILE: A RUST WINDOW (replace the C window layer)
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the lesson programs, then work
//  through section 3 step by step. Section 7 is the end of the whole course.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  Since R0 the only code in the project that was not Rust was your C window.c (the one
//  you rewrote in the C course, M12). R10 replaces it. The window now talks to macOS
//  from Rust:
//
//    - Cocoa (windows, events, layers) through `objc_msgSend`, with a `msg_send!`
//      macro that YOU write,
//    - CoreGraphics (the picture) through `extern` blocks and two RAII wrappers,
//    - one line of `asm!` to read the CPU's timer.
//
//  And NOTHING ELSE CHANGES. You see exactly the game of R9: the same window, the same
//  60 fps, the same keys. The proof is that not one game file is edited: the safe
//  `Window` API (`open`, `frame`, `key_down`, `width`, `height`) keeps its signatures
//  character for character. Three things ARE better:
//
//    - The window really CLOSES. R0's C window had no close function, so dropping the
//      `Window` only released the claim. Now Escape and the red button end the program
//      at once, with `echo $?` = 0, and the window disappears.
//    - Memory cannot leak per frame: a pool and an image clean themselves up (`Drop`).
//    - Every `unsafe` block is small, in `lessons/platform/`, and says why it is right.
//
//  The old C backend stays, behind a cargo FEATURE, so you can compare the two:
//
//      cargo run --release -- lessons/assets/level2.txt                       Rust window
//      cargo run --release --features c-window -- lessons/assets/level2.txt   the C window
//
//  You also get a small program that tests the window WITHOUT the game:
//
//      cargo run --release --example r10_smoke_window
//
//  What you already know and is NOT taught again: the Objective-C runtime, selectors and
//  why every `objc_msgSend` call needs its own cast (C course, M12: lessons m12_1 and
//  m12_2; your own window.c is the reference you port), `extern "C"`, raw pointers,
//  `CString`, SAFETY comments, `Drop`/RAII (R0: r0_3, r0_4), `Result` and `?` (R0, R6),
//  iterators (R7), `thread::sleep` and `Instant` (R2, R9), the arm64 calling convention
//  (assembly A2), and atomics (R9: the claim of R0 is the same `AtomicBool`).
//
//  The NEW ideas, one lesson program each (do them in order, before the steps):
//
//    a. lessons/r10/r10_1_ffi_and_repr_c.rs      `#[repr(C)]` and layout, structs by value,
//                                                framework linking, extern statics, `c"..."`
//                                                literals, RAII over C objects, what a
//                                                SAFETY comment must say
//    b. lessons/r10/r10_2_objc_and_transmute.rs  function-pointer types and
//                                                `std::mem::transmute`: the message call
//                                                written out by hand
//    c. lessons/r10/r10_3_macro_rules.rs         `macro_rules!`: how `msg_send!` is built
//    d. lessons/r10/r10_4_asm_glimpse.rs         `asm!` (after TODO-8)
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 THE WINDOW BECOMES A FOLDER. `window.rs` turns into `lessons/platform/`:
//
//        mod.rs        the shared types of R0 (Key, WindowError, Claim, check_args,
//                      check_frame_len), moved unchanged; picks the backend
//        c_window.rs   R0-R9's C-backed Window, moved unchanged; only built with
//                      `--features c-window`
//        objc.rs       the Objective-C runtime in Rust: `msg_send!`, class, sel, nsstring,
//                      AutoreleasePool                                      (TODO-1, TODO-2)
//        cg.rs         CGPoint/CGSize/CGRect, the CoreGraphics calls, ColorSpace, CgImage
//                                                                           (TODO-3)
//        cocoa.rs      the Rust Window: open, frame, keys, pacing, Drop     (TODO-4, 5, 6)
//        asm.rs        counter_ticks / counter_frequency with `asm!`        (TODO-8)
//
//      `lib.rs` says `pub mod platform; pub use platform as window;`, so every
//      `use crate::window::...` in the game still resolves. That one line is why the
//      game does not change.
//
//  2.2 FROM C GLOBALS TO A STRUCT. Your C file kept its state in `static` globals (`app`,
//      `window`, `layer`, `colorspace`, `keys`, `next_frame`). In Rust that state is the
//      fields of the `Window` value, and a `Window` that holds raw pointers is
//      automatically `!Send` and `!Sync` (the compiler's refusal in R9, experiment 1,
//      now needs no `PhantomData`). The claim of R0 stays: still one window per process.
//
//  2.3 WHO RELEASES WHAT. In C you wrote `drain`, `CGImageRelease`, `CFRelease` by hand and
//      could forget one, especially on an early `return`. Here every owned thing has ONE
//      owner whose `Drop` releases it:
//
//        made by                              owned by              released by
//        -----------------------------------  --------------------  -------------------------------
//        objc_autoreleasePoolPush             AutoreleasePool       its Drop (pop)             TODO-2
//        CFDataCreate                         from_pixels (local)   from_pixels, after CGImageCreate TODO-3
//        CGDataProviderCreateWithCFData       from_pixels (local)   from_pixels, after CGImageCreate TODO-3
//          (the image keeps its OWN reference to both, so releasing yours is safe)
//        CGImageCreate                        CgImage               its Drop (CGImageRelease)  TODO-3
//        CGColorSpaceCreateWithName           ColorSpace            its Drop                   (provided)
//        [[NSWindow alloc] init...            Window                its Drop (close + release) TODO-6
//        autoreleased objects (strings, ...)  the nearest pool      the pool's Drop
//        NSApplication, the layer             (shared / the view)   nobody: we do not own them
//
//      The review at the end looks for exactly this: every `alloc`/`Create` has ONE release
//      path, preferably a `Drop`.
//
//  2.4 THE DESIGN OF `msg_send!` (fixed, so that all files use it alike):
//
//          msg_send!(receiver, c"selector:with:", a: TypeA, b: TypeB => ReturnType)
//
//      - the selector is a `c"..."` literal; the arguments are plain NAMES with their
//        TYPES (because of the follow-set rule of r10_3 (d): bind a value to a local first);
//      - it expands to `transmute` of `objc_msgSend` to exactly
//        `unsafe extern "C" fn(Id, Sel, TypeA, TypeB) -> ReturnType`, and a call;
//      - it contains NO `unsafe` itself: each call site writes `// SAFETY:` and
//        `unsafe { msg_send!(...) }`. Why? So that the person who READS the call site sees
//        the promise being made, where the promise is made. (And so that clippy checks
//        that every site has its comment.)
//      The compiler checks that your argument VALUES match the types you wrote. It does
//      NOT check that those types match the Objective-C method: that is checked by Apple's
//      header (you read it, M12) and by the tests (`msg_send_with_args`).
//
//  2.5 PURE LOGIC IS TESTED, COCOA IS WATCHED. Opening a window cannot be a test (AppKit
//      works only on the main thread; `cargo test` uses worker threads). So the logic
//      around the Cocoa calls is pulled out into small pure functions, and those have tests:
//        key_for_code      a macOS key code -> a `Key`
//        classify          what to do with one event (set a key / swallow it / pass it on)
//        pace              the 60 fps frame clock: how long to sleep, when to restart
//      The tests also ask CoreGraphics what it made of your arguments (`CgImage`: bits
//      per pixel, bytes per row, the bytes) and measure memory growth (a leaked image).
//      The Cocoa calls themselves are checked by the SMOKE PROGRAM
//      (`lessons/r10/r10_smoke_window.rs`): a checklist (a) to (g) at its top.
//
//  2.6 WHAT CHANGES IN YOUR PROJECT
//
//        lessons/window.rs          MOVES to lessons/platform/c_window.rs, and is split
//        lessons/platform/mod.rs    NEW   the shared R0 types + the backend choice
//        lessons/platform/objc.rs   NEW   (TODO-1, TODO-2)
//        lessons/platform/cg.rs     NEW   (TODO-3)
//        lessons/platform/cocoa.rs  NEW   (TODO-4, TODO-5, TODO-6)
//        lessons/platform/asm.rs    NEW   (TODO-8)
//        lessons/lib.rs             `pub mod platform;` + `pub use platform as window;`
//        lessons/build.rs           compiles window.c only with the feature
//        Cargo.toml                 `[features] c-window = []`, the [[test]] `api_pin`,
//                                   the examples r10_smoke_window and r10_4
//        NO game file changes. (Step 12 proves it with a checksum.)
//
//      All the ready-made code and the stubs are in lessons/r10/provided/r10_starter.rs
//      (BLOCKS A to E). Same way of working as in R5 to R9.
//
//  2.7 THE TESTS. In tests/r10/:
//
//        objc_tests.rs (7)     class_lookup, sel_is_stable, autorelease_pools_nest,
//                              nsstring_round_trip, nsstring_rejects_nul, msg_send_with_args,
//                              msg_send_bool_and_object_args
//        cg_tests.rs (5)       cgrect_layout, cg_image_has_the_right_shape,
//                              cg_image_holds_a_copy_of_the_pixels, cg_image_does_not_leak,
//                              cg_image_wrong_length_panics
//        cocoa_tests.rs (11)   key_for_code_table, key_codes_are_unique, classify_* (5),
//                              pace_* (4)
//        asm_tests.rs (2)      counter_frequency_is_plausible, counter_ticks_track_time
//        api_pin.rs (2)        integration test: the public API is unchanged, and `Window`
//                              is neither `Send` nor `Sync`
//
//      The first four are INCLUDED into your files (the three lines at the bottom of each
//      starter block), like R0's window_tests.rs: they run as unit tests, with access to
//      private items. `api_pin.rs` is an integration test (a separate crate, only `pub`).
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: baseline, the fingerprint, the lessons, the wiring =====
//
//  (a) cargo test 2>&1 | grep "test result"        Write the numbers down (R9: guide, section 5).
//  (b) THE FINGERPRINT of the game, to prove in step 12 that no game file changed:
//
//        shasum -a 256 lessons/{main,game,map,player,input,raycast,render,draw,vec2,entity,texture,ppm,resources,error,cli,stats}.rs lessons/render/*.rs > .build/r9-game.sha256
//
//      (Use the names of YOUR files; drop a name that you do not have. `lib.rs` is not in
//      the list: it changes by one line, on purpose.)
//  (c) Do the lessons r10_1, r10_2 and r10_3 now (each says how to run it). r10_4 comes
//      after TODO-8.
//  (d) THE WIRING, BLOCK A of lessons/r10/provided/r10_starter.rs: move window.rs into
//      lessons/platform/, split it into mod.rs and c_window.rs, change lib.rs, Cargo.toml
//      and build.rs exactly as the block says. Remove the `# ` from the three lines of
//      `r10_smoke_window` in Cargo.toml.
//
//  Check:  cargo test --features c-window       Expected: the SAME numbers as (a).
//          cargo run --release --features c-window -- lessons/assets/level2.txt
//                                               Expected: exactly the game of R9, with the C window.
//          (Without the feature there is no Rust `Window` yet: wait for step 2.)
//
//  ===== STEP 2: the new files, and what fails =====
//
//  BLOCK B -> lessons/platform/objc.rs, BLOCK C -> cg.rs, BLOCK D -> cocoa.rs,
//  BLOCK E -> asm.rs (new files, copy each block whole). Add nothing else.
//
//  Check:  cargo build          Expected: builds, with no warnings (each stub file starts
//                               with `#![allow(dead_code)]`: step 11 removes it). If your
//                               own mod.rs / c_window.rs report an unused import, fix that.
//          cargo test           Expected: R0's 6 window tests pass, `key_codes_are_unique`
//                               and `cgrect_layout` pass, the other 23 of the new tests
//                               fail with "not yet implemented: TODO-n" (the leak and the
//                               `should_panic` ones fail differently: read their messages).
//          cargo test --test api_pin     Expected: 2 passed.
//          cargo run --release --example r10_smoke_window
//                               Expected: the window opens for a split second and the
//                               program panics "not yet implemented: TODO-4 open".
//                               (Rust's default `Window` is the stub now.)
//
//  ===== STEP 3: TODO-2a the five runtime declarations (5 lines) =====
//
//  In objc.rs, the `unsafe extern "C"` block: declare the five functions of libobjc.
//  The block has the C prototypes and the approach. First do it WRONG on purpose: write
//  `fn objc_msgSend(obj: Id, sel: Sel) -> Id;` (a signature, as you might guess). It
//  compiles. Nothing is wrong yet. r10_2 section 2c says why this is a trap: every call must
//  say its OWN signature, so the declaration has none. Change it to `fn objc_msgSend();`.
//
//  Check:  cargo build     Expected: builds, no warnings.
//
//  ===== STEP 4: TODO-1 `msg_send!` (~10 lines) =====
//
//  The block in objc.rs has the approach and three hints. On paper first: the expansion for
//  `length` (no argument) and for `numberWithDouble:` (one `f64`), as in r10_2. Then
//  the macro. THREE MISTAKES TO MAKE ON PURPOSE (each costs a minute, and you will meet
//  every one of them for real later):
//
//  (1) Write the pattern with `$arg:expr : $ty:ty`. Expected (trimmed):
//          error: `$arg:expr` is followed by `:`, which is not allowed for `expr` fragments
//           = note: allowed there are: `=>`, `,` or `;`
//      Make it `$arg:ident : $ty:ty`.
//
//  (2) Write the expansion with a bare `Id` and `objc_msgSend` (no `$crate::...` path)
//      and use the macro from cocoa.rs or a test. Expected (trimmed):
//          error[E0425]: cannot find type `Id` in this scope
//          error[E0425]: cannot find type `Sel` in this scope
//          error[E0425]: cannot find value `objc_msgSend` in this scope
//          error[E0425]: cannot find function `sel` in this scope
//      The expansion is pasted where the macro is CALLED. Use the absolute paths
//      (`$crate::platform::objc::...`). (In objc.rs's own tests it may seem to work: it
//      works there only because those names happen to be in scope. cocoa.rs is the real
//      test.)
//
//  (3) Call it without `unsafe`. Expected (trimmed): errors that point at the call and at the
//      macro (two if your macro uses the safe `sel`, three if it calls `sel_registerName`):
//          error[E0133]: call to unsafe function `std::intrinsics::transmute` is unsafe and requires unsafe block
//          error[E0133]: call to unsafe function is unsafe and requires unsafe block
//      That is the design working: the caller must write `unsafe` and its SAFETY comment.
//
//  Check:  cargo build     Expected: builds (the stub macro is replaced).
//          cargo test msg_send   Expected: the two `msg_send` tests still fail, but now
//                                 with "not yet implemented: TODO-2 ..." from `class` /
//                                 the pool: the macro is not the problem any more.
//
//  ===== STEP 5: TODO-2b `class`, `sel`, `AutoreleasePool`, `nsstring` (~30 lines) =====
//
//  Do them in this order and run the test after each:
//
//    class         cargo test class_lookup        Expected: 1 passed.
//    sel           cargo test sel_is_stable       Expected: 1 passed.
//    pool          cargo test autorelease         Expected: 1 passed.
//    nsstring      cargo test nsstring            Expected: 2 passed.
//    all of them   cargo test objc                Expected: 7 passed.
//
//  `msg_send_with_args` and `msg_send_bool_and_object_args` check your macro's TYPES, which
//  the compiler does not: they need an integer in x2 and a double in d0, a `bool` result,
//  an `Id` argument.
//
//  EXPERIMENT ON PURPOSE (do it, read the result, undo it). In tests/r10/objc_tests.rs, in
//  `msg_send_with_args`, change `let double_value: f64 = 2.5;` and the `double_value: f64`
//  of the next call to `f32` / `2.5f32`. It compiles. Expected (trimmed):
//          assertion `left == right` failed
//            left: 5.315350785e-315
//           right: 2.5
//  You told the macro "a 32-bit float" and Objective-C read a 64-bit double from the same
//  register: garbage, without a single compiler complaint. (r10_2, mistake 3.) Put it back.
//
//  QUESTION (answer in a comment): `let _ = AutoreleasePool::new();` and
//  `let _pool = AutoreleasePool::new();` look the same. What is different, when does the
//  pool end in each, and why does the struct carry `#[must_use]`?
//
//  ===== STEP 6: TODO-3 `cg.rs`: repr(C), `from_pixels`, `Drop` (~25 lines) =====
//
//  (a) TODO-3a: `#[repr(C)]` on the three structs. `cargo test cgrect_layout` passes before
//      AND after (see the comment in the test): the attribute is a PROMISE, the test pins
//      the result.
//  (b) TODO-3b: `CgImage::from_pixels`. Follow the approach in the block: happy path first,
//      then the null checks and the releases. Do NOT write the image's `Drop` yet.
//      Check:  cargo test cg_image_has_the_right    Expected: 1 passed.
//              cargo test cg_image_holds             Expected: 1 passed.
//              cargo test cg_image_wrong             Expected: 1 passed.
//              cargo test cg_image_does_not_leak     Expected: FAILS, on purpose:
//                  memory grew by 150 MB: a CFData or a CgImage is not released
//      The image is created and never released: 600 images of 256 KB, all still there.
//  (c) TODO-3c: `impl Drop for CgImage`. Check:
//              cargo test cg_              Expected: 5 passed, including the leak test.
//
//  EXPERIMENT ON PURPOSE (after the leak test passes): comment out your `CFRelease(data)`
//  line and run the leak test again. Expected: it fails again (150 MB): the data stays
//  alive because you still hold a reference to it. Every `Create` has ONE `Release`. Put the
//  line back. (The test cannot see a forgotten provider release: that object is small. The
//  review looks for it.)
//
//  ===== STEP 7: TODO-5a the three pure functions (~20 lines) =====
//
//  In cocoa.rs: `key_for_code`, `classify`, `pace`. Each has its approach and hints. On paper
//  first: `pace` with numbers (FRAME = 16.7 ms: last due at 0, now at 5 -> next due 16.7, sleep
//  11.7; now at 25 -> due 16.7, no sleep; now at 40 -> restart at 40).
//
//  Check:  cargo test key_for_code      Expected: 1 passed
//          cargo test classify          Expected: 5 passed
//          cargo test pace              Expected: 4 passed
//          cargo test cocoa             Expected: 11 passed (with `key_codes_are_unique`).
//
//  `pace_does_not_drift` is the interesting one: 600 frames, each with 3 ms of work. A
//  clock that sleeps a fresh FRAME after every frame (`now + FRAME`) would run at about 51
//  fps, because the work adds up. Using `next_frame + FRAME` keeps the schedule on a grid.
//
//  ===== STEP 8: TODO-4 `Window::open` (~40 lines) =====
//
//  Port your C `window_open` (SECTION 3) with `msg_send!`, line by line. The block in
//  cocoa.rs has the nine steps, the approach and hints. Do it in three goes, and after each
//  run the smoke program (it will panic at `frame`'s `todo!`: that is expected):
//
//      go 1: claim, check_args, pool, sharedApplication, activation policy, finishLaunching
//      go 2: the NSWindow (a `CGRect` BY VALUE in the init call!)
//      go 3: title, center, the layer, nearest-neighbour filter, show it, colour space
//
//  Check:  cargo run --release --example r10_smoke_window
//          Expected after go 3: a 960 x 600 window titled "R10 smoke" appears in the middle of
//          the screen, black, for a moment; then the terminal shows the `todo!` panic and the
//          window disappears (the panic unwinds and drops everything: the `Window` has
//          no `Drop` body yet, so it is the process exit that removes it).
//
//  EXPERIMENT ON PURPOSE (do it, read it, undo it): misspell one selector, e.g. `c"setTitl:"`.
//  Expected (trimmed): the program dies at once with
//          fatal runtime error: Rust cannot catch foreign exceptions, aborting
//  (exit code 134). Cocoa raised an "unrecognized selector" exception and Rust cannot
//  catch it. The C version would print Cocoa's own message; in Rust, `lldb` or a
//  `println!` before each call is how you find the culprit. (r10_2, mistake 4.)
//
//  ===== STEP 9: TODO-5 b, c, d, e: `show_pixels`, `pump_events`, `frame`, `wait_for_next_frame` =====
//
//  In this order (each has its approach and hints in cocoa.rs):
//
//    5b show_pixels          CgImage + CATransaction + layer contents
//        (now a TEMPORARY `frame` that only calls `show_pixels` and returns `true`: run the
//         smoke program and look at the eight colour bars: smoke check (b), sharp bars)
//    5c pump_events          the event loop, using `classify`; then the ⌘-Tab part
//    5d frame                the real one: pool, pump, show, pool ends, wait
//    5e wait_for_next_frame  three lines around `pace`
//
//  Check:  cargo run --release --example r10_smoke_window     The smoke checklist (a) to (f).
//          Expected at the end:  frames 600, fps 60.0   with   SMOKE_FRAMES=600
//          (59.0 to 61.0 is fine). Escape closes it; `echo $?` prints 0. (The window itself
//          disappears only after step 10: before it, the `Window` is dropped but never
//          closed, and only the process exit removes it.)
//
//  ===== STEP 10: TODO-6 `impl Drop for Window` (~8 lines) =====
//
//  `close`, then `release`. The block has the reason for each and the three hints. The
//  window you made with `alloc` is YOURS (r10_2 (e)): nobody else releases it.
//
//  Check:  cargo run --release --example r10_smoke_window      Escape: the window is GONE at once,
//          and `echo $?` prints 0. The red button: the same.
//          cargo run --release -- lessons/assets/level2.txt   THE MOVEMENT CHECK (section 5).
//          cargo test --test api_pin     Expected: 2 passed (the API is unchanged).
//
//  ===== STEP 11: TODO-7 the unsafe audit =====
//
//  (a) Delete every `#![allow(dead_code)]` of platform/ (and the two `#[allow(...)]` lines
//      above `msg_send!`). Fix what the compiler then reports (delete what is unused; if an
//      item is used only by tests, ask yourself why it is not private to them).
//  (b) Add to platform/mod.rs, below the `//!` doc comment:
//          #![deny(clippy::multiple_unsafe_ops_per_block)]
//      and fix what clippy reports. It means: one unsafe OPERATION per block (a call, a
//      read of an extern static, a dereference), each with its own comment. A call of
//      `msg_send!` counts as one (the macro's insides are not counted), but
//          let (a, b) = unsafe { (f(), g()) };
//      is two. Typical report:
//          error: this `unsafe` block contains 2 unsafe operations, expected only one
//          note: unsafe function call occurs here   (twice)
//  (c) READ every `unsafe` block under lessons/platform/ (also the provided ones: judge
//      them). Each SAFETY comment must say (a) the INVARIANT the operation needs, (b) WHO
//      guarantees it, (c) for HOW LONG it holds (r10_1 section 2 (g)). "Calls
//      setTitle:" is not a SAFETY comment; "`self.window` is the live NSWindow made in `open`;
//      setTitle: takes one NSString (checked against NSWindow.h); we are on the main thread
//      because `Window` is !Send" is. Claude reviews five at random.
//
//  Check:  cargo clippy --all-targets -- -D warnings
//          cargo clippy --all-targets --features c-window -- -D warnings      both clean.
//          grep -rn "unsafe" lessons/*.rs lessons/render/ | grep -v -e "^lessons/r[0-9]" -e "^lessons/00_"
//             Expected: ONLY the `deny(unsafe_code...)` / `allow(unsafe_code)` attribute lines
//             of lib.rs and main.rs: no `unsafe` in game code. (The same grep over
//             lessons/platform/ shows every block: they are all there.)
//
//  ===== STEP 12: TODO-8 `asm.rs`, then prove the game is untouched =====
//
//  (a) TODO-8: counter_ticks and counter_frequency (~10 lines). Remove the `# ` from the three
//      lines of `r10_4_asm_glimpse` in Cargo.toml. Do the lesson r10_4's warm-ups.
//      Check:  cargo test counter          Expected: 2 passed.
//              cargo run --release --example r10_4_asm_glimpse    Expected: see its end comment.
//  (b) THE GAME IS UNTOUCHED:
//          shasum -a 256 -c .build/r9-game.sha256        Expected: every line `OK`.
//          cargo test                                    Expected: R9's numbers + 25 new unit
//                                                        tests + `api_pin` 2.
//          cargo test --features c-window                Expected: the same (the new Rust-side
//                                                        tests do not need the C window).
//  (c) MEMORY: run the game a minute (`cargo run --release -- lessons/assets/level2.txt`),
//      then in another terminal twice, 30 seconds apart:
//          ps -o rss= -p $(pgrep -n raycast)
//      The two numbers (kilobytes) differ by less than 5000. (A pool or an image that leaks
//      per frame grows by megabytes in 30 seconds.)
//
//  ===== STEP 13: fmt, clippy, review =====
//
//      cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//
//  Expected: nothing from fmt, no clippy errors, every test passes. Then tell Claude in the chat:
//  Claude reviews the step and the whole course. It looks for: an `unsafe` block wider than one
//  invariant; `transmute` anywhere outside `msg_send!`; a missing null check after `alloc`/`init`/
//  `Create`; a retain/release imbalance (every `alloc`/`Create` one release path, preferably a
//  `Drop`); a data provider that is not released; anything from AppKit that could run off the
//  main thread; a SAFETY comment that says WHAT the call does instead of WHY it is right.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 3: `objc_msgSend` declared with a signature: compiles, and is wrong by design.
//  (2) Step 4: `$arg:expr : $ty:ty`: the follow-set error.
//  (3) Step 4: bare names in the macro expansion: E0425 (cannot find type `Id`).
//  (4) Step 4: `msg_send!` without `unsafe`: E0133, three times.
//  (5) Step 5: `f32` where `f64` belongs: compiles, wrong number (5.3e-315).
//  (6) Step 6: no Drop for the image, or no release of the CFData: the leak test, 150 MB.
//  (7) Step 8: a misspelled selector: "Rust cannot catch foreign exceptions, aborting".
//  (8) Any time: put a `Window` into `std::thread::spawn(move || ...)`: E0277 as in R9, now
//      because of the raw pointers (`*mut c_void` cannot be sent between threads safely)
//      instead of the `PhantomData` marker. The compiler enforces what Cocoa demands.
//  (9) Step 8: call `Window::open` from a spawned thread (e.g. in a scratch example). It
//      compiles. Cocoa aborts at run time: AppKit must run on the main thread. Rust's
//      types keep a `Window` on its thread AFTER `open`, but they cannot stop `open` itself
//      from being called on the wrong one. (Name one way to make that impossible. Tip: the
//      C function `pthread_main_np()`.)
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        R9's tests + the 25 new unit tests of platform/ + `api_pin` (2).
//    cargo run --release --example r10_smoke_window
//        The checklist (a) to (g) at the top of that file.
//    cargo run --release -- lessons/assets/level2.txt
//        MOVEMENT CHECK: identical to R9: walk, strafe, turn, sprint, collide, coins, guards,
//        M, Tab, F12 (screenshot), crisp square pixels (no blur), about 60 fps in the stats
//        line. Hold D, press ⌘-Tab, release D, come back: the player does not keep walking.
//        Escape, then `echo $?`: 0 and the window is gone. The red close button: the same.
//    cargo run --release --features c-window -- lessons/assets/level2.txt
//        The same game with the C window. It looks and plays the same; only inside it differs
//        (R0's C window cannot close its window before the process ends).
//    shasum -a 256 -c .build/r9-game.sha256
//        All `OK`: not one game file changed.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings
//    cargo clippy --all-targets --features c-window -- -D warnings
//        clean (both backends).
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. `msg_send!` compiles with any argument types you give it. What does the compiler
//       check here, what does it NOT check, and which test would catch a wrong `f64` / `f32`?
//    2. Your C `window.c` and this Rust version make the same Cocoa calls. Name two bugs the C
//       version could have that this version rules out, and one it can still have.
//    3. `Window` has raw-pointer fields. What does that do to `Send` and `Sync`, and why is
//       that exactly what AppKit needs? Why did R0 need `PhantomData<*const ()>` for the
//       same result?
//    4. Why is `transmute` allowed only inside `msg_send!`? What would you lose if every file
//       wrote its own?
//    5. `pace` returns a tuple instead of sleeping. What did that make possible?
//    6. `from_pixels` releases the CFData right after creating the image. Why is that not a
//       use-after-free? (Who else holds the data?)
//
//  ---------------------------------------------------------------------------------
//  7. THE END OF THE COURSE: WHAT YOU BUILT, R0 TO R10
//  ---------------------------------------------------------------------------------
//
//  You started with a C window and a gradient. You end with a raycaster in which every line
//  that touches the machine is Rust that you wrote and can defend. Step by step:
//
//    R0   a Rust program that opens your C window; the first `unsafe`, `CString`, `Drop`,
//         a build script, and a safe `Window` that checks every argument.
//    R1   a square you move with WASD: variables, numbers, `Vec`, slices, and drawing.
//    R2   a player that walks and turns, with speed from real time: structs, methods,
//         ownership and borrowing, `Instant`.
//    R3   a map you walk around in: enums, `match`, constant arrays, derives, collision with
//         sliding.
//    R4   the 3D view: floats, `Vec2` with operator traits, DDA ray casting, `Option`, tests.
//    R5   modules and a library crate with a thin `main`, visibility, docs, clippy and fmt,
//         and a mini-map.
//    R6   maps from text files, `String` and `&str`, `Result` and your own error type, a
//         command line, error messages for every mistake.
//    R7   textured walls: closures, iterators (your own `Iterator`), generics, lifetimes, a PPM
//         reader and writer, F12 screenshots.
//    R8   barrels, coins and guards: trait objects, `HashMap`, sorting, `Rc` and `RefCell`,
//         sprites hidden correctly behind walls.
//    R9   all CPU cores: threads, `thread::scope`, `Send` and `Sync`, `Arc`, `Mutex`,
//         atomics, a live stats line, a benchmark.
//    R10  the window itself, in Rust: `#[repr(C)]`, FFI to Cocoa and CoreGraphics,
//         `transmute`, `macro_rules!`, RAII over C objects, a pool per frame, and one `asm!`.
//
//  Together with the other courses it is one picture. In C you made the game, and the
//  window.c that talks to macOS. In assembly you wrote the hot loops by hand and learned
//  what the compiler really produces. In Rust you rebuilt the whole game with the compiler
//  checking ownership, borrowing, threads and visibility for you. In the OS course you
//  build what runs under all of it. The two ends meet in R10: the same `objc_msgSend` call
//  that you cast by hand in C (M12) is now a macro whose every use carries a written
//  reason that it is safe.
//
//  What Rust gave you, in one list: bugs that C let through and Rust refuses (a use after
//  free, two writers to one buffer, a data race, a forgotten release, a value used after it
//  moved), and a language where the few things it cannot check, the `unsafe` blocks, are
//  few, small, in one folder and explained. A few hundred lines in `lessons/platform/` carry
//  the risk of thousands of lines of game.
//
//  Where to go next (your choice): (1) make `Window::open` impossible to call off the main
//  thread (experiment 9); (2) write a second backend, a software-only one that writes a PPM
//  per frame, so that the whole game can run inside a test; (3) read the source of the
//  `objc2` crate to see what a finished `msg_send!` looks like; (4) the OS course, if you
//  have not finished it.
//
//  Tell Claude in the chat when step 13 is clean. Then the course is done.
// =====================================================================================
