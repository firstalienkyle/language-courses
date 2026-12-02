// =====================================================================================
//  LESSON R8.3: Rc and RefCell (shared ownership), and why the game does NOT use them
//  Run it:  cargo run --example r8_3_rc_and_refcell
// =====================================================================================
//
//  A guard raises the ALARM, and then ALL the guards chase you. So several things need
//  to read and change ONE shared value. Rust's rule (r2_2) says: one owner, and either
//  many readers or one writer. How do you share a value then?
//  Two tools exist: `Rc<RefCell<T>>` (this lesson) and "pass it in as a parameter" (the
//  second half). The game uses the second one. You need to know the first anyway: you will
//  meet it in every Rust program you read. Section 4 says when to choose which.
//
//  ---------------------------------------------------------------------------------
//  1. Rc<T>: several owners, counted
//  ---------------------------------------------------------------------------------
//
//      Python                     C (window.c, Cocoa)               Rust
//      -------------------------  --------------------------------  -----------------------------
//      a = Alarm()                [obj retain];  // count + 1       let a = Rc::new(Alarm { .. });
//      b = a      # same object   [obj release]; // count - 1       let b = Rc::clone(&a);
//      (every object has a                                          Rc::strong_count(&a)  // 2
//       reference count, and      (YOU call retain/release; a       (the count goes down when
//       the GC frees it at 0)      missing one leaks or crashes)     a clone is dropped: Drop)
//
//  `Rc` = "reference counted". `Rc::new(x)` puts `x` on the heap with a counter.
//  `Rc::clone(&a)` does NOT copy the value: it adds 1 to the counter and gives a second
//  pointer. When the last Rc is dropped (r0_4) the value is freed. No manual retain or
//  release, and it is checked: you cannot forget. But an Rc gives only SHARED access
//  (`&T`): no writing (mistake 1). `Rc` is the same idea as Python's every-object
//  scheme, as an opt-in type. Nothing else in Rust works this way.
//
//  ---------------------------------------------------------------------------------
//  2. RefCell<T>: the borrow rules, checked while the program RUNS
//  ---------------------------------------------------------------------------------
//
//  To change a value that sits behind a shared pointer, put it in a `RefCell`:
//
//      let cell = RefCell::new(5);
//      *cell.borrow_mut() += 1;         // a temporary &mut i32
//      let r = cell.borrow();           // a temporary &i32
//
//  It enforces the SAME rules as the compiler (many readers OR one writer), but at RUN
//  time. Break them and the program PANICS (mistake 2), where a plain `&mut` would not
//  compile. `try_borrow_mut()` returns an `Err` instead of panicking. The guards that
//  `borrow()` and `borrow_mut()` return stop the borrow when they are dropped, at the end
//  of the block or statement (that is how W2 is fixed).
//
//  THE PATTERN: `Rc<RefCell<T>>` = shared AND changeable. Every owner holds a clone; every
//  access is `x.borrow()` or `x.borrow_mut()`.
//
//  Two warnings: (a) a cycle of Rc's (A holds an Rc to B, B holds an Rc to A) never
//  reaches count 0: a LEAK. The fix is `Weak<T>`, a pointer that does not count
//  (`Rc::downgrade`, `upgrade()` gives an Option). (b) `Rc` is not thread-safe: the
//  compiler refuses to send one to another thread (mistake 3, a preview of R9).
//
//  ---------------------------------------------------------------------------------
//  3. THE OTHER WAY: context passing (what the game does)
//  ---------------------------------------------------------------------------------
//
//  Do the guards really need to OWN the alarm? No. The game loop owns it, and passes it to
//  each guard for the duration of one call:
//
//      fn update(&mut self, world: &World, shared: &mut Shared, dt: f64)
//
//  Same effect, and: no counts, no `borrow()` panics (the compiler checks the borrows
//  before the program runs), no cycles, and the data is plain (R9's threads can use it).
//  The price: the loop must hand the context to every call, and the types of the
//  functions say what they touch. That is a price worth paying: a signature that says
//  "I change the Shared" is documentation.
//
//  ---------------------------------------------------------------------------------
//  4. WHEN TO USE WHICH
//  ---------------------------------------------------------------------------------
//    - Can the data be PASSED IN as `&` or `&mut`? Do that. (Almost always.)
//    - Can things refer to each other by INDEX or by name (an id into a Vec or a HashMap)
//      instead of by pointer? Do that. (Graphs, "this entity follows that one".)
//    - Really many owners with no single boss (a GUI widget tree, a cache shared by
//      parts that live different times)? Then `Rc<RefCell<T>>`, with a clear idea of who
//      holds a `Weak`. Single-threaded only.
//
//  ---------------------------------------------------------------------------------
//  5. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (1) Writing through an Rc:
//          let a = Rc::new(Alarm { raised: false });   a.raised = true;
//      error[E0594]: cannot assign to data in an `Rc`
//        |     a.raised = true;
//        |     ^^^^^^^^^^^^^^^ cannot assign
//        = help: trait `DerefMut` is required to modify through a dereference, but it is
//                not implemented for `Rc<Alarm>`
//      Fix: `Rc<RefCell<Alarm>>` and `a.borrow_mut().raised = true;`
//
//  (2) Overlapping borrows (a RUN-time panic; it compiles):
//          let cell = Rc::new(RefCell::new(0));
//          let r = cell.borrow();             // a reader is alive...
//          *cell.borrow_mut() += 1;           // ...and here comes a writer
//          println!("{r}");
//      thread 'main' panicked at src/main.rs:4:15:
//      RefCell already borrowed
//      Fix: end the first borrow first: put it in its own `{ ... }` block, or copy the
//      value out (`let n = *cell.borrow();`). This is the price of RefCell: a mistake
//      that the compiler catches for `&mut` becomes a crash that you find by running.
//
//  (3) Sending an Rc to a thread:
//          let b = Rc::clone(&a);
//          std::thread::spawn(move || println!("{b}"));
//      error[E0277]: `Rc<i32>` cannot be sent between threads safely
//        |     std::thread::spawn(move || println!("{b}")).join().unwrap();
//        |     ------------------ -------^^^^^^^^^^^^^^^^
//        |     |                  |
//        |     |                  `Rc<i32>` cannot be sent between threads safely
//        |     required by a bound introduced by this call
//        = help: within `{closure}`, the trait `Send` is not implemented for `Rc<i32>`
//      The Rc's counter is not atomic: two threads adding 1 at once could lose a count.
//      R9 gives you `Arc` (the same idea, with an atomic counter).
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

struct Alarm {
    raised: bool,
}

// ---- Worked example 1: two sensors share one alarm with Rc<RefCell<..>> ----------------

struct Sensor {
    alarm: Rc<RefCell<Alarm>>,
}

impl Sensor {
    fn trigger(&self) {
        // A temporary `&mut Alarm`; it ends at the semicolon.
        self.alarm.borrow_mut().raised = true;
    }
    fn sees_alarm(&self) -> bool {
        self.alarm.borrow().raised
    }
}

fn example_rc() {
    let alarm = Rc::new(RefCell::new(Alarm { raised: false }));
    let s1 = Sensor {
        alarm: Rc::clone(&alarm),
    };
    let s2 = Sensor {
        alarm: Rc::clone(&alarm),
    };
    println!("strong count: {}", Rc::strong_count(&alarm)); // alarm, s1, s2
    s1.trigger();
    println!("sensor 2 sees alarm: {}", s2.sees_alarm());
    drop(s2); // a clone is dropped: the count goes down
    println!("strong count after drop: {}", Rc::strong_count(&alarm));

    // BROKEN (1): add   let plain = Rc::new(Alarm { raised: false });   plain.raised = true;
    // BROKEN (3): add   let b = Rc::clone(&alarm);
    //                   std::thread::spawn(move || println!("{}", b.borrow().raised));
}

// ---- Worked example 2: the run-time borrow panic ---------------------------------------

fn example_runtime_borrow_panic() {
    let cell = Rc::new(RefCell::new(Alarm { raised: false }));

    // A reader is alive, so try_borrow_mut says no (an Err, no panic):
    {
        let reader = cell.borrow();
        println!(
            "while a reader lives, try_borrow_mut fails: {}",
            cell.try_borrow_mut().is_err()
        );
        println!("(the reader sees {})", reader.raised);
    } // the reader ends here

    // The same mistake with borrow_mut: a panic. Caught here so the program can go on
    // (the message goes to stderr). `AssertUnwindSafe` tells catch_unwind we know.
    let result = catch_unwind(AssertUnwindSafe(|| {
        let reader = cell.borrow();
        cell.borrow_mut().raised = true; // PANIC: `reader` is still alive
        println!("never printed: {}", reader.raised);
    }));
    println!("overlapping borrow panicked: {}", result.is_err());

    // BROKEN (2) is the code above. To see the panic UNCAUGHT, run the lines inside the
    // closure without `catch_unwind` (the program then stops there).
}

// ---- Worked example 3: the same logic with context passing -----------------------------

struct Lookout;

impl Lookout {
    // No Rc, no RefCell: the alarm comes IN as a parameter.
    fn trigger(&self, alarm: &mut Alarm) {
        alarm.raised = true;
    }
    fn sees_alarm(&self, alarm: &Alarm) -> bool {
        alarm.raised
    }
}

fn example_context_passing() {
    let mut alarm = Alarm { raised: false }; // the caller owns it
    let lookouts = [Lookout, Lookout];
    lookouts[0].trigger(&mut alarm);
    println!("lookout 2 sees alarm: {}", lookouts[1].sees_alarm(&alarm));
}

// ---- Your turn -------------------------------------------------------------------------

struct Watcher {
    alarm: Rc<RefCell<Alarm>>,
}

impl Watcher {
    // TODO(you) W1 (part 1): `raise` sets `raised` to true (through the RefCell).
    fn raise(&self) {
        todo!("W1 raise")
    }

    // TODO(you) W1 (part 2): `sees` returns `raised`.
    fn sees(&self) -> bool {
        todo!("W1 sees")
    }
}

// TODO(you) W1 (part 3), in warmup_1: make ONE `Rc<RefCell<Alarm>>` (not raised) in a
//   variable `alarm`; two Watchers, each holding a clone; watcher 1 raises; print what
//   watcher 2 sees and the strong count of `alarm`.
//   Expected:
//       watcher 2 sees alarm: true
//       strong count: 3
//   (HINT, only if stuck: the count is 3 because `alarm` itself, watcher 1 and watcher 2
//   each hold one. `Watcher { alarm: Rc::clone(&alarm) }`.)
fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: provoke the panic, read it, fix it.
//   Step 1: in warmup_2 make a `Rc<RefCell<Alarm>>`. Write
//         let reader = alarm.borrow();
//         alarm.borrow_mut().raised = true;
//         println!("{}", reader.raised);
//   and run. Expected: `RefCell already borrowed` (a panic: the program stops).
//   Step 2: fix it WITHOUT removing the lines' meaning: the reader must end before the
//   writer starts. Put the reader in a block `{ ... }` that finishes before the writer,
//   then read the value again afterwards (a fresh `alarm.borrow()`).
//   Expected (after the fix):
//       fixed: true
//   Step 3 (a comment, one sentence): which tool would have caught this mistake before the
//   program ran? (HINT: the compiler's own `&` and `&mut`, in the version of W3.)
fn warmup_2() {
    // your code goes here
}

// TODO(you) W3: W1 again, WITHOUT Rc and RefCell: the context-passing version.
//   `LookoutW` is a struct with no fields. `raise` takes `&mut Alarm`, `sees` takes
//   `&Alarm`. In warmup_3 make a plain `Alarm`, two lookouts; lookout 1 raises it;
//   print what lookout 2 sees. No `Rc`, no `RefCell`, no `borrow` anywhere in W3.
//   Expected:
//       watcher 2 sees alarm: true
//   (HINT, only if stuck: it is `Lookout` of example 3, with the `W` names. Compare the
//   two versions in a comment: which one cannot panic at run time, and why?)
struct LookoutW;

impl LookoutW {
    fn raise(&self, _alarm: &mut Alarm) {
        todo!("W3 raise")
    }

    fn sees(&self, _alarm: &Alarm) -> bool {
        todo!("W3 sees")
    }
}

fn warmup_3() {
    // your code goes here
}

fn main() {
    example_rc();
    example_runtime_borrow_panic();
    example_context_passing();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 to W3)
//
//    strong count: 3
//    sensor 2 sees alarm: true
//    strong count after drop: 2
//    while a reader lives, try_borrow_mut fails: true
//    (the reader sees false)
//    overlapping borrow panicked: true
//    lookout 2 sees alarm: true
//    watcher 2 sees alarm: true
//    strong count: 3
//    fixed: true
//    watcher 2 sees alarm: true
//
//  The panic of example 2 also prints a message on stderr (`RefCell already borrowed`):
//  expected. In W2, step 1 stops the program on purpose: that is the lesson.
//
//  Before the warm-ups: warnings "struct `Watcher` is never constructed", "struct
//  `LookoutW` is never constructed" and "methods are never used": expected. The program
//  does not panic: the stubs are never called.
// =====================================================================================
