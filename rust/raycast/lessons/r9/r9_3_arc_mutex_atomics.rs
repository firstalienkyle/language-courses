// =====================================================================================
//  LESSON R9.3: `Arc`, `Mutex` and atomics: data that threads SHARE and CHANGE
//  Run it:  cargo run --example r9_3_arc_mutex_atomics
// =====================================================================================
//
//  In r9_1 each thread got its OWN piece (`chunks_mut`): no sharing, no waiting, the
//  best case. Some data is really shared: the frame counter that every render thread
//  adds to, the list of render times, the "please stop" flag that the reporter thread
//  watches. Three tools, from the cheapest to the most general:
//
//      atomics     ONE number (or bool) changed by a single CPU instruction. No lock.
//      Mutex<T>    ANY value, one thread at a time (a lock around it).
//      Arc<T>      several OWNERS, for threads that may outlive the function that made them.
//
//  (Rc, RefCell and the "borrow rules at run time" were r8_3. A guard that unlocks when it
//  is dropped is RAII: R0's `Drop`, r0_4. Not repeated.)
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python                      C (pthreads / <stdatomic.h>)          Rust
//      --------------------------  ------------------------------------  ---------------------------------
//      lock = Lock()               pthread_mutex_lock(&m);               let g = m.lock().unwrap();
//      with lock:                    counter++;                          *g += 1;
//          counter += 1            pthread_mutex_unlock(&m);             // `g` dropped at `}`: unlocked.
//      (you can FORGET the         (you can forget the unlock: other     You cannot forget: the unlock is
//       `with` and race)            threads wait for ever)                `Drop`. And you cannot touch the
//                                                                         data WITHOUT the guard: the data
//                                                                         lives INSIDE the Mutex.
//      (nothing: the GIL)          atomic_fetch_add(&n, 1);              n.fetch_add(1, Ordering::Relaxed);
//                                  atomic_bool stop; atomic_store(..)    stop.store(true, Ordering::SeqCst);
//      shared by reference         shared by pointer, lifetime is        let b = Arc::clone(&a);   // +1
//      counting (every object)     YOUR problem                          (counted, freed at the last drop)
//
//  ---------------------------------------------------------------------------------
//  2. THE THREE TOOLS
//  ---------------------------------------------------------------------------------
//
//  (a) `AtomicU64`, `AtomicBool`, ... (in `std::sync::atomic`). They change through `&`
//      (no `mut`!) and are Sync, so any number of threads may hold `&counter`.
//          counter.fetch_add(1, Ordering::Relaxed)   adds, returns the OLD value
//          counter.load(Ordering::Relaxed)           reads
//          counter.swap(0, Ordering::Relaxed)        sets 0, returns the old value: read AND
//                                                    reset in ONE step. (`load` then `store(0)`
//                                                    can lose a count another thread added
//                                                    in between: the stats code needs `swap`.)
//          flag.store(true, Ordering::SeqCst)        for a bool
//      THE ORDERING ARGUMENT says how much the CPU may reorder OTHER memory around this
//      operation. Two rules are enough for this course:
//        - `Relaxed`: "only this number matters". Right for an independent COUNTER: all
//          threads still get exactly the right total.
//        - `SeqCst` (sequentially consistent): the strongest, easiest to reason about.
//          When you are not sure, use it. Use it for flags that other work depends on.
//      (Acquire/Release sit between them. You will meet them in other code; not needed here.)
//
//  (b) `Mutex<T>` holds the data: `Mutex::new(vec![])`. `m.lock()` waits for the lock and
//      returns `Result<MutexGuard<T>, ..>`; the guard acts like `&mut T` (`g.push(1)`).
//      The lock is released when the guard is DROPPED: at the end of the block or the
//      statement. `.lock().unwrap()`: the `Err` case is "poisoned": a thread panicked
//      while holding the lock. Then `unwrap` panics too, which is what you want here.
//          m.lock().unwrap().push(x);        // one statement: locked, pushed, unlocked
//      Keep a lock for as short as you can. A thread that holds it while it computes makes
//      every other thread wait. And NEVER lock the same Mutex twice in one thread while you
//      still hold the first guard: it waits for itself for ever (a DEADLOCK; it does not
//      panic, the program just hangs; Ctrl-C ends it).
//
//  (c) `Arc<T>` ("atomically reference counted") is `Rc` with an atomic counter, so it is
//      Send + Sync (if `T` is). `Arc::clone(&a)` adds 1 and gives a second pointer to the
//      SAME value; when the last Arc is dropped, the value is freed. An Arc gives only `&T`:
//      to change the inside you put a Mutex (or atomics) inside: `Arc<Mutex<Vec<String>>>`.
//
//  WHEN TO USE WHICH
//    - Threads in a `thread::scope` (r9_1): they BORROW. Share `&Mutex<..>` / `&AtomicU64`
//      directly. NO Arc needed.
//    - A thread from `thread::spawn` (it may outlive the function): it must OWN its data.
//      Shared data then goes in an `Arc`, one clone per thread, moved into the closure.
//    - A single number: an atomic. Anything bigger or with several fields: a Mutex.
//    - Best of all: no sharing (`chunks_mut`).
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) Changing what is inside an Arc:
//          let c = Arc::new(0u64);   let c2 = Arc::clone(&c);
//          thread::spawn(move || { *c2 += 1; });
//      error[E0594]: cannot assign to data in an `Arc`
//        |     thread::spawn(move || { *c2 += 1; }).join().unwrap();
//        |                             ^^^^^^^^ cannot assign
//        = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<u64>`
//      The same with a method: `v.push(1)` on an `Arc<Vec<u32>>` gives
//      `error[E0596]: cannot borrow data in an `Arc` as mutable`.
//      Fix: `Arc<AtomicU64>` (and `fetch_add`) or `Arc<Mutex<u64>>`.
//
//  (2) A `Cell` where an atomic is needed:
//          let c = Arc::new(Cell::new(0u64));   let c2 = Arc::clone(&c);
//          thread::spawn(move || c2.set(1));
//      error[E0277]: `Cell<u64>` cannot be shared between threads safely
//        = help: the trait `Sync` is not implemented for `Cell<u64>`
//        = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU64` instead
//        = note: required for `Arc<Cell<u64>>` to implement `Send`
//      (Even an Arc cannot share a thing that is not Sync. rustc suggests the right fix.)
//
//  (3) A spawned thread that BORROWS (the stop flag, the Mutex, ... of the guide's reporter):
//          let stop = AtomicBool::new(false);
//          let h = thread::spawn(|| { while !stop.load(Ordering::Relaxed) {} });
//      error[E0373]: closure may outlive the current function, but it borrows `stop`, which is owned by the current function
//        |     let h = thread::spawn(|| { while !stop.load(Ordering::Relaxed) {} });
//        |                           ^^          ---- `stop` is borrowed here
//        |                           |
//        |                           may outlive borrowed value `stop`
//        help: to force the closure to take ownership of `stop` ..., use the `move` keyword
//      But `move` would move the flag into the thread and main could not set it any more.
//      The cure for "both sides need it": `let stop = Arc::new(AtomicBool::new(false));`,
//      `let stop2 = Arc::clone(&stop);`, move `stop2` in, keep `stop`.
//
//      And a REFERENCE parameter does not help (your `spawn_reporter(stats: &Stats)` if
//      you try it, guide step 6):
//          fn start(stats: &Stats) -> JoinHandle<()> { thread::spawn(move || { stats.frames.load(..); }) }
//      error[E0521]: borrowed data escapes outside of function
//        |     `stats` is only valid in the function body
//        |     thread::spawn(move || { ... })
//        |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
//        |     |
//        |     `stats` escapes the function body here
//        |     argument requires that `'1` must outlive `'static`
//      A `&Stats` lives only as long as its owner; a spawned thread may live for ever
//      (`'static`, r7_3). An `Arc<Stats>` parameter OWNS its share: that is why the
//      signature in the guide takes `stats: Arc<Stats>`.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// ---- Worked example 1: an atomic counter, scoped threads (no Arc) ----------------------

fn example_atomic_counter() {
    let counter = AtomicU64::new(0); // not `mut`: atomics change through `&`
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    // 8 threads x 10,000 = 80,000. With a plain `u64` this would not even compile (E0499);
    // with a C `long` it would compile and print something LESS than 80000, differently
    // every run.
    println!("atomic counter: {}", counter.load(Ordering::Relaxed));
}

// ---- Worked example 2: Arc<Mutex<..>> with `spawn` (the threads OWN a clone) ----------

fn example_mutex_log() {
    let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for id in 0..4 {
        let log = Arc::clone(&log); // one clone per thread: +1 on the counter
        handles.push(thread::spawn(move || {
            // Locked for this one statement only.
            log.lock().unwrap().push(format!("thread {id}"));
        })); // the clone is dropped when the thread ends: -1
    }
    for h in handles {
        h.join().unwrap();
    }
    let mut lines = log.lock().unwrap().clone();
    lines.sort(); // the threads pushed in any order
    println!(
        "log: {lines:?}  (Arc count now {})",
        Arc::strong_count(&log)
    );

    // BROKEN (1): add   let c = Arc::new(0u64);   *c += 1;
}

// ---- Worked example 3: a stop flag, shared between main and a spawned worker -----------

fn example_stop_flag() {
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = Arc::clone(&stop); // the worker gets its own owner
    let worker = thread::spawn(move || {
        let mut ticks = 0u64;
        while !worker_stop.load(Ordering::SeqCst) {
            ticks += 1;
            thread::sleep(Duration::from_millis(1));
        }
        ticks // the thread's result: `join` returns it
    });
    thread::sleep(Duration::from_millis(20));
    stop.store(true, Ordering::SeqCst); // "please stop"
    let ticks = worker.join().unwrap(); // wait until it has really stopped
    println!("worker stopped after some ticks: {}", ticks > 0);

    // BROKEN (3): replace `worker_stop` in the closure by `stop` and delete the clone:
    //     let worker = thread::spawn(|| { while !stop.load(Ordering::SeqCst) {} });
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: atomics AND a Mutex, in one scope.
//   In warmup_1: 4 scoped threads (ids 0..4). Each one adds 1 to an `AtomicU64` 2,500
//   times with `fetch_add(1, Relaxed)`, and then pushes its id into a `Mutex<Vec<u32>>`
//   (`lock().unwrap().push(id)`). No Arc: scoped threads borrow. After the scope: lock the
//   Vec, `sort()` it (the order of the pushes is not fixed), print both.
//   Expected:
//       count 10000
//       ids [0, 1, 2, 3]
//   (HINT, only if stuck: `for id in 0..4u32 { s.spawn(move || { ... }); }`. `move` copies
//   `id` into the thread, but it would also MOVE `counter` and `ids` into the first
//   thread (E0382 for the second). Make two references before the loop:
//   `let counter = &counter; let ids = &ids;`. A `&` is Copy, so every thread gets one.)
fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: a stop flag with `spawn` and Arc (the shape of the game's reporter).
//   In warmup_2: make `stop = Arc::new(AtomicBool::new(false))` and a clone for the
//   worker. `thread::spawn(move || ...)`: the worker loops while `stop` is false, adding 1
//   to a local counter and sleeping 1 ms each turn, and when stopped RETURNS `true`. Main
//   sleeps 30 ms, sets the flag with `store(true, SeqCst)`, joins the worker, and prints
//   what it returned.
//   Expected:
//       worker stopped: true
//   Then write one sentence in a comment: why does this need an `Arc` while W1 did not?
//   (HINT, only if stuck: it is example 3 again. Answer: `thread::spawn` may outlive
//   main's variables, so the worker must own its share; a scope cannot outlive them.)
fn warmup_2() {
    // your code goes here
}

fn main() {
    example_atomic_counter();
    example_mutex_log();
    example_stop_flag();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    atomic counter: 80000
//    log: ["thread 0", "thread 1", "thread 2", "thread 3"]  (Arc count now 1)
//    worker stopped after some ticks: true
//    count 10000
//    ids [0, 1, 2, 3]
//    worker stopped: true
//
//  Before the warm-ups: it builds without warnings and prints the first three lines.
//  `Arc count now 1` because all four clones were dropped when their threads ended.
// =====================================================================================
