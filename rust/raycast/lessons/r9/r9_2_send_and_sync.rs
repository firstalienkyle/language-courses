// =====================================================================================
//  LESSON R9.2: `Send` and `Sync`: which values may cross to another thread
//  Run it:  cargo run --example r9_2_send_and_sync
// =====================================================================================
//
//  In r9_1 the compiler stopped two threads from writing the same Vec. But it also has to
//  stop quieter dangers: a counter that is not safe to change from two threads (r8_3's
//  `Rc`), or a handle that must stay on the main thread (R0's window: Cocoa only works
//  there). How does it know? Two MARKER TRAITS, with no methods:
//
//      Send   "a value of this type may be MOVED to another thread"
//      Sync   "a `&T` to this type may be SHARED with other threads"
//             (`T` is Sync exactly when `&T` is Send)
//
//  `thread::spawn` and `s.spawn` require the closure to be `Send`. A closure is Send when
//  everything it captures is. That is the whole mechanism.
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python                      C                                 Rust
//      --------------------------  --------------------------------  --------------------------------
//      the GIL makes every         the man page says "MT-Safe" or    the TYPE says it: Send / Sync,
//      bytecode safe; you never    "not thread-safe": a sentence     checked by the compiler at every
//      ask the question            you must READ and OBEY            `spawn`
//      (and get no speed-up)       (a mistake = a rare crash)        (a mistake = a compile error)
//
//  ---------------------------------------------------------------------------------
//  2. THEY ARE AUTOMATIC
//  ---------------------------------------------------------------------------------
//
//  You do not write `impl Send`. A struct is Send when ALL its fields are, and Sync when
//  all its fields are. One bad field makes the whole struct bad: like `Copy` and the
//  derives of r3_2, but the compiler does it for you.
//
//      type                          Send   Sync   why
//      ----------------------------  -----  -----  --------------------------------------------
//      u32, f64, bool, String, Vec   yes    yes    plain owned data
//      &T                            if T:Sync     shared read access
//      &mut T                        if T:Send     (one writer: moving it is fine)
//      Rc<T>                         NO     NO     its counter is not atomic (r8_3)
//      Arc<T>                        yes    yes    atomic counter (r9_3); needs T: Send + Sync
//      Cell<T>, RefCell<T>           yes    NO     change through `&` with NO lock
//      Mutex<T>, AtomicU64, ...      yes    yes    they lock / use atomic instructions
//      *const T, *mut T (raw)        NO     NO     the compiler knows nothing about them
//      Box<dyn Trait>                NO     NO     `dyn Trait` hides the type: it might be an Rc
//      Box<dyn Trait + Send + Sync>  yes    yes    you PROMISE it in the type
//
//  Where this matters in YOUR game:
//    - R0's `Window` has a `PhantomData<*const ()>` field. That field is a raw pointer, so
//      `Window` is neither Send nor Sync. On purpose: Cocoa must run on the main thread.
//      You will try to send it to a thread in the guide (step 1) and read the error.
//    - R8's `Vec<Box<dyn Entity>>` is not Sync: rustc cannot know a guard has no `Rc`
//      inside. The renderer does not need the entities, only WHERE to draw sprites and
//      WHICH picture: that is plain data (`SpriteDraw`, R8). So the renderer's `Scene`
//      holds references to the map, the player and the pictures, and a `Vec<SpriteDraw>`,
//      and nothing else. All of that is Sync, so every thread may share `&Scene`.
//      (You could ALSO write `Box<dyn Entity + Sync>` and change the trait: more work and
//      less freedom. Passing plain data is simpler.)
//
//  `unsafe impl Send for T {}` exists: a promise to the compiler that YOU checked. We never
//  write it in this course (all `unsafe` stays in the window, R0 and R10).
//
//  ---------------------------------------------------------------------------------
//  3. HOW TO ASK THE COMPILER
//  ---------------------------------------------------------------------------------
//
//  A generic function with a bound and an empty body: it only compiles for types that
//  have the trait.
//
//      fn assert_send<T: Send>() {}          assert_send::<Vec<u32>>();   // fine
//      fn assert_sync<T: Sync>() {}          assert_sync::<Rc<u32>>();    // error[E0277]
//
//  (`::<T>` names the type by hand: the "turbofish" of r7_2.)
//
//  ---------------------------------------------------------------------------------
//  4. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) A reference to an Rc shared with a scoped thread:
//          let a = Rc::new(5u32);
//          thread::scope(|s| { s.spawn(|| println!("{a}")); });
//      error[E0277]: `Rc<u32>` cannot be shared between threads safely
//        |     thread::scope(|s| { s.spawn(|| println!("{a}")); });
//        |                         ----- ^^^^^^^^^^^^^^^^^^ `Rc<u32>` cannot be shared between threads safely
//        |                         |
//        |                         required by a bound introduced by this call
//        = help: the trait `Sync` is not implemented for `Rc<u32>`
//        = note: required for `&Rc<u32>` to implement `Send`
//      (With `thread::spawn(move || ..)` the same mistake says "cannot be SENT": r8_3, 3.)
//      Fix: `Arc` (r9_3), or do not share it.
//
//  (2) A RefCell shared:
//          let a = RefCell::new(5u32);
//          thread::scope(|s| { s.spawn(|| println!("{}", a.borrow())); });
//      error[E0277]: `RefCell<u32>` cannot be shared between threads safely
//        = help: the trait `Sync` is not implemented for `RefCell<u32>`
//        = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead
//        = note: required for `&RefCell<u32>` to implement `Send`
//      RefCell checks borrows with a plain counter that two threads could corrupt. Fix: `Mutex`.
//
//  (3) A trait object shared:
//          let shapes: Vec<Box<dyn Shape>> = ...;
//          thread::scope(|s| { s.spawn(|| println!("{}", shapes[0].area())); });
//      error[E0277]: `dyn Shape` cannot be shared between threads safely
//        = help: the trait `Sync` is not implemented for `dyn Shape`
//        = note: required for `std::ptr::Unique<dyn Shape>` to implement `Sync`
//        note: required because it appears within the type `Box<dyn Shape>`
//        ... (several `required because it appears within the type` lines: Vec, RawVec ...)
//        = note: required for `&Vec<Box<dyn Shape>>` to implement `Send`
//      The chain of "required because ..." notes is how you find WHICH field is the
//      culprit: read it from the bottom up. Fix: `Box<dyn Shape + Sync>`, or pass plain data.
//
//  (4) A raw pointer sent (this is what happens with your `Window`):
//          let p: *const u8 = &5u8;
//          std::thread::spawn(move || { let _q = p; });
//      error[E0277]: `*const u8` cannot be sent between threads safely
//        |     std::thread::spawn(move || { let _q = p; }).join().unwrap();
//        |     ------------------ -------^^^^^^^^^^^^^^^^
//        |     |                  |
//        |     |                  `*const u8` cannot be sent between threads safely
//        |     |                  within this `{closure@..}`
//        |     required by a bound introduced by this call
//        = help: within `{closure@..}`, the trait `Send` is not implemented for `*const u8`
//      With the Window (a struct holding `PhantomData<*const ()>`) it is `*const ()`, and
//      two more notes say "required because it appears within the type `Window`".
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

// ---- Worked example 1: ask the compiler (the lines that compile) -----------------------

// A struct is Send/Sync when all its fields are. Nothing to write.
struct Frame {
    pixels: Vec<u32>,
    number: u64,
}

fn example_asking() {
    assert_send::<Vec<u32>>();
    assert_sync::<&[u32]>();
    assert_send::<Mutex<u32>>();
    assert_sync::<Mutex<u32>>();
    assert_send::<Frame>();
    assert_sync::<Frame>();
    println!("Vec, &[u32], Mutex and Frame are all fine");

    // BROKEN: uncomment ONE line at a time, read the error, comment it again.
    // assert_send::<Rc<u32>>();
    // assert_sync::<RefCell<u32>>();
    // assert_send::<*const u8>();
    //
    // And this one: a struct is as bad as its worst field. Add to `Frame` a field
    //     handle: *const u8,
    // Then `assert_send::<Frame>();` fails, with a note "required because it appears
    // within the type `Frame`".
}

// ---- Worked example 2: Sync data shared, Send data moved -------------------------------

fn example_sharing() {
    let table: Vec<u32> = (0..8).collect(); // Sync: many threads may READ it
    let total = thread::scope(|s| {
        // Both threads hold `&table` at once (Sync).
        let a = s.spawn(|| table[..4].iter().sum::<u32>());
        let b = s.spawn(|| table[4..].iter().sum::<u32>());
        a.join().unwrap() + b.join().unwrap()
    });
    println!("shared table, total {total}");

    let owned = Cell::new(7u32); // Cell: Send (it may MOVE) but not Sync (not shared)
    let moved = thread::spawn(move || owned.get() + 1).join().unwrap();
    println!("Cell moved to a thread: {moved}");
    // BROKEN (2): share the cell instead of moving it:
    //     let c = RefCell::new(1);
    //     thread::scope(|s| { s.spawn(|| println!("{}", c.borrow())); });
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: predict, then check with the compiler.
//   For each type write "send/sync" as yes or no in the comment (your prediction), BEFORE
//   you uncomment anything. Then, in warmup_1, uncomment each `assert_` line and see if
//   it builds. A line that says "no" in your prediction must FAIL when uncommented: read
//   its message and comment it again. At the end, only the lines that really compile are
//   uncommented. The types:
//       String   Rc<String>   Arc<String>   Cell<u8>   &str   Mutex<Vec<u8>>
//   Expected (the right answers, send/sync):
//       String yes/yes, Rc<String> no/no, Arc<String> yes/yes, Cell<u8> yes/no,
//       &str yes/yes, Mutex<Vec<u8>> yes/yes
//   (HINT, only if stuck: look at the table in section 2. `Cell` can be MOVED, not SHARED.)
fn warmup_1() {
    // Your prediction here (comment):
    //
    // assert_send::<String>();          assert_sync::<String>();
    // assert_send::<Rc<String>>();      assert_sync::<Rc<String>>();
    // assert_send::<Arc<String>>();     assert_sync::<Arc<String>>();
    // assert_send::<Cell<u8>>();        assert_sync::<Cell<u8>>();
    // assert_send::<&str>();            assert_sync::<&str>();
    // assert_send::<Mutex<Vec<u8>>>();  assert_sync::<Mutex<Vec<u8>>>();
    println!("W1 done: every uncommented line compiles");
}

// TODO(you) W2: make a type cross a thread, by changing ONE thing.
//   In warmup_2 write (from scratch):
//       a struct `Job { name: Rc<String> }`,
//       `let job = Job { name: Rc::new("render".to_string()) };`
//       a `thread::scope` with one `s.spawn` that prints `job: render` using `job.name`.
//   It does NOT build. Read the E0277 (mistake 1 above: "cannot be shared"). Which
//   FIELD is the culprit? Fix it by changing ONLY the field's type and the line that makes
//   it (`Rc` -> `Arc`). Do not add a Mutex: nothing is changed, only read (that is why
//   Arc alone is enough).
//   Expected:
//       job: render
//   (HINT, only if stuck: `Arc::new(...)` and `use std::sync::Arc;` (already imported
//   above). Write a comment: why can Arc be shared when Rc cannot?)
fn warmup_2() {
    // your code goes here
}

fn main() {
    example_asking();
    example_sharing();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    Vec, &[u32], Mutex and Frame are all fine
//    shared table, total 28
//    Cell moved to a thread: 8
//    W1 done: every uncommented line compiles
//    job: render
//
//  Before the warm-ups: warnings "unused imports: RefCell, Rc, Arc" (and "fields never read" for
//  Frame) are expected: the BROKEN lines and the warm-ups use them. It builds and runs.
// =====================================================================================
