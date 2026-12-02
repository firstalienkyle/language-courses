// =====================================================================================
//  LESSON R9.1: threads, `thread::scope` and `chunks_mut`
//  Run it:  cargo run --example r9_1_threads_and_scope
// =====================================================================================
//
//  Your computer has several CPU cores. So far your program used ONE. A THREAD is a
//  second (third, ...) line of execution inside the same program: the OS runs them on
//  different cores at the same time. The 3D view is 320 independent columns: perfect
//  work to share out. This lesson is about HOW Rust lets you share it out safely.
//
//  (How a CPU runs one instruction after another was A1-A2. Timing a function honestly
//  was A9.2: r9_4 reuses its rules. Closures, `move` and iterators were R7: not repeated.)
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python                          C (pthreads)                     Rust
//      ------------------------------  -------------------------------  --------------------------------
//      t = Thread(target=f, args=(a,)) pthread_create(&t, NULL, f, &a); let h = thread::spawn(move || f(a));
//      t.start()                       (it starts at once)              (it starts at once)
//      t.join()                        pthread_join(t, NULL);           let r = h.join().unwrap();
//      (the GIL: only ONE thread      f takes a `void *`: no type      the closure is checked; `a` is
//       runs Python at a time, so      check, and two threads writing   MOVED in, or the compiler says no
//       CPU work gets NO speed-up)     the same memory = data race:
//                                      it compiles, and breaks at run
//                                      time (undefined behaviour)
//
//  In Rust a data race is a COMPILE error. That is the point of this whole lesson.
//
//  ---------------------------------------------------------------------------------
//  2. THREE TOOLS
//  ---------------------------------------------------------------------------------
//
//  (a) `thread::spawn(closure)` starts a thread and returns a `JoinHandle`. The thread may
//      live LONGER than the function that started it (like a pthread you never join). So
//      the closure may not borrow the caller's locals: they could be gone. The closure
//      must OWN what it uses (`move`), or only use `'static` data (r7_3). `h.join()` waits
//      and returns `Result<T, ..>`: `Err` if the thread panicked. Forget `join` and main
//      may end first: the thread is cut off, and its output is lost.
//
//  (b) `thread::scope(|s| { s.spawn(|| ..); })` is the safe way to BORROW. Every thread
//      started with `s.spawn` is joined before `scope` returns. So the compiler knows the
//      threads cannot outlive the locals, and lets them borrow: no `move`, no copying, no
//      Arc. Use this whenever the work is "split it up, wait for all, go on". The game's
//      renderer does exactly that, once per frame.
//
//  (c) `chunks(n)` and `chunks_mut(n)` cut a slice into pieces of `n` items (the last one
//      may be shorter). They are iterators over NON-OVERLAPPING `&[T]` / `&mut [T]`. The
//      rule from r2_2 says "one `&mut` at a time". Each chunk is its own `&mut`, to its
//      own part of the memory, so handing one to each thread is allowed. (`split_at_mut`
//      is the same idea for two parts.) You cannot do this with plain indexing: two threads
//      both holding `v` and writing `v[i]` is the E0499 below.
//
//  How many items per chunk when you have `len` items and `t` threads? Round UP, or the
//  rest is lost: `len.div_ceil(t)`. 10 items, 3 threads: 4 each -> chunks of 4, 4, 2.
//  (Rust's `usize::div_ceil` is the `(len + t - 1) / t` trick of C, made readable.)
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) `spawn` with a closure that BORROWS a local:
//          let v = vec![1, 2, 3];
//          let h = thread::spawn(|| v.len());
//      error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
//        |     let h = thread::spawn(|| v.len());
//        |                           ^^ - `v` is borrowed here
//        |                           |
//        |                           may outlive borrowed value `v`
//        note: function requires argument type to outlive `'static`
//        help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
//      Fix: `move ||` (the thread then owns `v`), or use `thread::scope` (borrow).
//
//  (2) Two scoped threads that both write the same Vec:
//          thread::scope(|s| {
//              s.spawn(|| v[0] = 1);
//              s.spawn(|| v[1] = 2);
//          });
//      error[E0499]: cannot borrow `v` as mutable more than once at a time
//        |         s.spawn(|| v[0] = 1);
//        |         --------------------
//        |         |       |  |
//        |         |       |  first borrow occurs due to use of `v` in closure
//        |         |       first mutable borrow occurs here
//        |         argument requires that `v` is borrowed for `'1`
//        |         s.spawn(|| v[1] = 2);
//        |                 ^^ - second borrow occurs due to use of `v` in closure
//        |                 second mutable borrow occurs here
//      The compiler cannot know that `v[0]` and `v[1]` are different places. Fix: give
//      each thread its OWN piece with `chunks_mut(1)` (or `split_at_mut`).
//
//  (3) The same Vec moved into two `move` closures:
//          let a = thread::spawn(move || v.len());
//          let b = thread::spawn(move || v.len());
//      error[E0382]: use of moved value: `v`
//        |     let a = thread::spawn(move || v.len());
//        |                           ------- - variable moved due to use in closure
//        |                           value moved into closure here
//        |     let b = thread::spawn(move || v.len());
//        |                           ^^^^^^^ - use occurs due to use in closure
//        |                           value used here after move
//        help: consider cloning the value before moving it into the closure
//      A value has ONE owner (r2_2). Two owners need a copy (`clone`), or sharing: `Arc`
//      (r9_3), or a scope that borrows.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::thread;

// ---- Worked example 1: spawn, move, join -----------------------------------------------

fn example_spawn_join() {
    let data: Vec<u64> = (1..=10).collect();
    // Split the Vec in two OWNED halves: `spawn` needs data it owns.
    let second = data[5..].to_vec();
    let first = data[..5].to_vec();
    let h1 = thread::spawn(move || first.iter().sum::<u64>()); // `first` is moved in
    let h2 = thread::spawn(move || second.iter().sum::<u64>());
    // `join` waits and gives back what the closure returned.
    let total = h1.join().unwrap() + h2.join().unwrap();
    println!("spawn/join total: {total}");

    // BROKEN (1): replace the first `spawn(move || ...)` by   thread::spawn(|| data.len())
    // BROKEN (3): after the two spawns add   thread::spawn(move || first.len());
}

// ---- Worked example 2: scope lets threads BORROW ---------------------------------------

fn example_scoped_sum() {
    let data: Vec<u64> = (1..=100).collect();
    // `chunks(25)`: four shared slices of 25 numbers. No clone, no move: the scoped threads
    // just borrow pieces of `data`.
    let mut sums = Vec::new();
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(25)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        for h in handles {
            sums.push(h.join().unwrap());
        }
    });
    println!("scoped sums: {sums:?}, total {}", sums.iter().sum::<u64>());
}

// ---- Worked example 3: every thread fills its OWN chunk_mut ----------------------------

fn example_scoped_fill() {
    let mut data = vec![9u32; 10];
    thread::scope(|s| {
        // 10 items in chunks of 3: chunks of 3, 3, 3 and 1: four threads.
        for (index, chunk) in data.chunks_mut(3).enumerate() {
            s.spawn(move || {
                for item in chunk.iter_mut() {
                    *item = index as u32;
                }
            });
        }
    }); // all four are joined HERE; the borrow of `data` ends
    println!("scoped fill: {data:?}");

    // BROKEN (2): replace the loop by two separate lines inside the scope:
    //     s.spawn(|| data[0] = 1);
    //     s.spawn(|| data[1] = 2);
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: square every number IN PLACE, with 4 scoped threads (one per chunk).
//   `data` has 8 numbers; use `chunks_mut(2)`: each thread squares its own two.
//   (`square_all` is called from warmup_1 below.)
//   Expected:
//       squares: [1, 4, 9, 16, 25, 36, 49, 64]
//   (HINT, only if stuck: it is example 3 with `*item = *item * *item;` in the loop. The
//   closure needs `move` so that it takes the CHUNK by value, not `chunk` by reference.)
fn square_all(_data: &mut [u64]) {
    todo!("W1 square_all")
}

fn warmup_1() {
    let mut data: Vec<u64> = (1..=8).collect();
    square_all(&mut data);
    println!("squares: {data:?}");
}

// TODO(you) W2: how a slice is cut up. `plan(len, threads)` answers, for each chunk of
//   `len.div_ceil(threads)` items, the pair (start index, length). Use a REAL
//   `thread::scope` with one thread per chunk of a Vec of `len` zeros; each thread returns
//   `(start, chunk.len())` where `start` is `chunk index * items per chunk` (not the sum
//   of earlier lengths: the last chunk is shorter!). Collect the results in order: keep
//   the handles in a Vec and `join` them in that order.
//   Expected for (10, 3), printed as `start:len`:
//       0:4 4:4 8:2
//   (HINT, only if stuck: `let per = len.div_ceil(threads);`, `data.chunks(per).enumerate()`,
//   `s.spawn(move || (index * per, chunk.len()))`, then `handles.into_iter().map(|h|
//   h.join().unwrap()).collect()`. If threads = 4, 10 items: per = 3 -> 0:3 3:3 6:3 9:1.)
fn plan(_len: usize, _threads: usize) -> Vec<(usize, usize)> {
    todo!("W2 plan")
}

fn warmup_2() {
    let parts: Vec<String> = plan(10, 3)
        .iter()
        .map(|(start, len)| format!("{start}:{len}"))
        .collect();
    println!("{}", parts.join(" "));
}

fn main() {
    println!(
        "this computer can run {} threads at once",
        thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    );
    example_spawn_join();
    example_scoped_sum();
    example_scoped_fill();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    this computer can run 8 threads at once      (your number: this Mac has 8)
//    spawn/join total: 55
//    scoped sums: [325, 950, 1575, 2200], total 5050
//    scoped fill: [0, 0, 0, 1, 1, 1, 2, 2, 2, 3]
//    squares: [1, 4, 9, 16, 25, 36, 49, 64]
//    0:4 4:4 8:2
//
//  Before the warm-ups: the program builds without warnings, then PANICS with "not yet
//  implemented: W1 square_all" at warmup_1. That is the stub: write it.
//
//  Threads run in any order. Every print above comes from `main`, AFTER the joins, so
//  the output is always the same. A `println!` inside a thread would come out in a
//  different order from run to run.
// =====================================================================================
