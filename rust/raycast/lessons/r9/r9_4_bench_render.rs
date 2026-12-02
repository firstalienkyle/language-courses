// =====================================================================================
//  LESSON R9.4: how much faster is it? Benchmarking the renderer
//  Run it:  cargo run --release --example r9_4_bench_render
//  (This one uses YOUR library, so it only builds once Renderer, Stats and the rest of
//  the guide's Block A-D are in. Its Cargo.toml lines are commented out until the guide,
//  step 1, tells you to remove the `# `.)
// =====================================================================================
//
//  You have a parallel renderer that draws the SAME picture as the serial one (the tests
//  prove it). The question now is: is it faster, and by how much? A number you cannot
//  trust is worse than no number, so this lesson is about measuring.
//
//  Assembly A9.2 taught the four rules of honest measuring: throw the first run away,
//  repeat and take the MEDIAN, use the result so the compiler cannot delete the work, and
//  compare the SAME build. They are not repeated. What is different in Rust:
//
//      A9.2 (C / assembly)                  R9.4 (Rust)
//      -----------------------------------  ----------------------------------------------
//      timespec_get(&t0, ..) around a call  `let t0 = Instant::now();`  ...  `t0.elapsed()`
//                                           (a `Duration`; r2_3)
//      build at -O2 yourself                `cargo run --release` (the same as -O2). WITHOUT
//                                           --release (the default `dev` profile) the build is
//                                           unoptimised: slow code AND slow checks.
//      add the result to a global `sink`    `std::hint::black_box(&pixels)`: "pretend this is
//                                           used"
//      sort, take the middle                `times.sort()` (Duration is Ord), then `times[len / 2]`
//
//  ---------------------------------------------------------------------------------
//  1. WHAT TO EXPECT (and why it is not "8 threads = 8x")
//  ---------------------------------------------------------------------------------
//
//  The speed-up is `time with 1 thread / time with N threads`. N threads give at most Nx.
//  You will see less, for three reasons you can measure:
//
//    1. THE FRAME IS SMALL. Drawing 320 columns takes about a millisecond or two. Starting
//       a thread costs time too. Measured on this Mac (Apple Silicon, 8 cores, release
//       build): starting and joining 8 scoped threads takes about 0.1 ms, 4 threads about
//       0.045 ms, 1 thread about 0.02 ms. Your renderer does that EVERY frame. With a frame
//       of 1 ms of work, 0.1 ms of start-up is a tenth of it.
//    2. THE SERIAL PART. The transpose (TODO-2) runs on ONE thread, after the others
//       finish: measured about 0.05 ms in a release build. Work that does not shrink with
//       more threads limits the speed-up (this is Amdahl's law: if 5 % of the work stays
//       serial, the speed-up can never reach 20x, however many cores you have).
//    3. UNEVEN WORK. Columns that see a wall far away cost more than columns in front of a
//       near wall; a thread with the expensive columns finishes last, and the others wait
//       at the end of the scope.
//
//  Also: the window paces the game to 60 frames per second (about 16.7 ms per frame). One
//  thread or eight, the game prints `fps 60`. The gain is in the `render X ms` of the
//  reporter and in how much of the 16.7 ms is left for other work. That is why a benchmark
//  calls the renderer in a tight loop, with NO window.
//
//  And the same warning as A9.2: the SAME program without --release is a different
//  program. Measured here, the transpose loop alone takes about 0.9 ms in a dev build and
//  0.05 ms in a release build (17 times faster); thread start-up does not change. So the
//  dev build makes the threads look LESS important than they are.
//
//  ---------------------------------------------------------------------------------
//  2. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) Dividing a Duration by a count of the wrong type (`usize` is what `len()` gives):
//          let each = total / frames;          // total: Duration, frames: usize
//      error[E0308]: mismatched types
//        |     let each = total / frames;
//        |                        ^^^^^^ expected `u32`, found `usize`
//        help: you can convert a `usize` to a `u32` and panic if the converted value doesn't fit
//        |     let each = total / frames.try_into().unwrap();
//      A `Duration` divides by a `u32`. Fix: `total / frames as u32` (a frame count never
//      comes near 4 billion).
//
//  (2) Dividing one Duration by another to get a ratio:
//          let ratio: f64 = a / Duration::from_millis(50);
//      error[E0308]: mismatched types
//        |     let ratio: f64 = a / Duration::from_millis(50);
//        |                          ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u32`, found `Duration`
//      Two errors come out: it is the same mistake (`Duration / Duration` does not exist).
//      Fix: turn both into numbers first: `a.as_secs_f64() / b.as_secs_f64()`.
//
//  (3) Not a compiler error, a WRONG ANSWER: `cargo run --example r9_4_bench_render`
//      without `--release`. The program runs and prints numbers; they are numbers about
//      the wrong build. Always say `--release` when you measure.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use raycast::game::Game;
use raycast::map::load_map;
use raycast::render::parallel::default_threads;
use raycast::resources::{ASSETS_DIR, Resources};
use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

// ---- Provided: the game to draw (level2, the player at its start) ----------------------

fn make_game() -> Game {
    let dir = Path::new(ASSETS_DIR);
    let map = load_map(&dir.join("level2.txt")).expect("lessons/assets/level2.txt");
    let resources = Resources::load(dir).expect("the assets of R8");
    Game::new(map, resources)
}

// ---- Worked example: timing a piece of code (the pattern of TODO-6) --------------------

fn example_timing() {
    let data: Vec<u64> = (0..1_000_000).collect();
    let rounds = 50;
    let started = Instant::now();
    for _ in 0..rounds {
        // black_box: "the compiler must assume this is used": the sum is not thrown away.
        black_box(data.iter().sum::<u64>());
    }
    let each = started.elapsed() / rounds; // Duration / u32
    println!(
        "summing a million numbers: {:.3} ms per round",
        each.as_secs_f64() * 1000.0
    );
    // Why many rounds and ONE clock reading around all of them? One round takes well under
    // a millisecond: reading the clock around each would measure the clock.
    // BROKEN (1): make `rounds` a `usize` (`let rounds: usize = 50;`) and read E0308.
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: median (~3 lines). The middle value of the sorted times (for an even count
//   take the one at index `len / 2`). The benchmark below calls it on 5 runs. `times`
//   comes in unsorted; sort it IN PLACE (`sort()` works on `Duration`).
//   Expected for the five times 5 ms, 1 ms, 9 ms, 3 ms, 4 ms:
//       median: 4 ms
//   (HINT, only if stuck: `times.sort(); times[times.len() / 2]`. Why the median and not
//   the mean? One run that was slow because Spotlight woke up wrecks a mean. A9.2, rule 2.)
fn median(_times: &mut [Duration]) -> Duration {
    todo!("W1 median")
}

// TODO(you) W2: speedup (~1 line). How many times faster is `now` than `base`?
//   base / now, as an f64 (mistake 2: use `as_secs_f64`). Expected for base 2.0 ms and
//   now 0.5 ms:
//       speedup: 4.00x
//   (HINT, only if stuck: `base.as_secs_f64() / now.as_secs_f64()`. A speedup below 1.00
//   means the version with more threads is SLOWER: it happens when the work is tiny.)
fn speedup(_base: Duration, _now: Duration) -> f64 {
    todo!("W2 speedup")
}

fn warmups() {
    let mut times = [5, 1, 9, 3, 4].map(Duration::from_millis);
    println!("median: {} ms", median(&mut times).as_millis());
    println!(
        "speedup: {:.2}x",
        speedup(Duration::from_micros(2000), Duration::from_micros(500))
    );
}

// TODO(you) TODO-6: time_frames (~10 lines). Draws `frames` frames of the game with a
//   Renderer of `threads` threads and returns the time of ONE frame (the mean over the
//   `frames`). Rules (A9.2): warm up first, measure only the rendering.
//     1. make a game (`make_game()`), a `Renderer::new(threads)`, a pixel buffer
//        `vec![0u32; WIDTH * HEIGHT]` and a `Stats::default()`;
//     2. build the scene ONCE: `let scene = game.scene();` (the entities do not move in this
//        benchmark; building it every frame would measure `sprite_draws`, not the renderer);
//     3. render 20 frames and throw them away (warm-up: caches, CPU clock, thread pool of the OS);
//     4. `let started = Instant::now();`, then `frames` times `renderer.render(&scene, &mut pixels, &stats)`;
//     5. `black_box(&pixels);` and return `started.elapsed() / frames as u32`.
//
// HOW TO APPROACH IT: write it with `threads` = 1 first and run it: you get one ms/frame
//   number. Then let the provided `main` call it for 1, 2, 4, 8 threads.
// HINT 1 (only read if stuck): `let mut game = ...` is NOT needed: `scene()` takes `&self`,
//        and nothing here changes the game.
// HINT 2: warm-up and measurement are two separate `for _ in 0..n` loops.
// HINT 3: `started.elapsed() / frames as u32` (mistake 1: not `/ frames`).
fn time_frames(_threads: usize, _frames: usize) -> Duration {
    todo!("TODO-6 time_frames")
}

fn bench() {
    let frames = 200;
    // 1, 2, 4, 8 threads, and what this computer reports (if it is none of those).
    let mut counts = vec![1, 2, 4, 8];
    if !counts.contains(&default_threads()) {
        counts.push(default_threads());
    }
    let mut base = Duration::ZERO;
    for threads in counts {
        // Five measurements, the MEDIAN of them (A9.2 rule 2).
        let mut runs: Vec<Duration> = (0..5).map(|_| time_frames(threads, frames)).collect();
        let each = median(&mut runs);
        if threads == 1 {
            base = each;
        }
        println!(
            "threads {threads}: {:.2} ms/frame ({:.2}x)",
            each.as_secs_f64() * 1000.0,
            speedup(base, each)
        );
    }
    println!("(the 60 fps budget is 16.7 ms per frame)");
}

fn main() {
    example_timing();
    warmups();
    bench();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1, W2 and TODO-6; the numbers of the last block are YOURS)
//
//    summing a million numbers: <x.xxx> ms per round     (a dev build: several ms; --release: far less)
//    median: 4 ms
//    speedup: 4.00x
//    threads 1: <a ms/frame number> ms/frame (1.00x)
//    threads 2: ...
//    threads 4: ...
//    threads 8: ...
//    (the 60 fps budget is 16.7 ms per frame)
//
//  What you SHOULD see (not exact): the time per frame goes down as the threads go up, the
//  speed-up is clearly above 1.00x but well below the thread count (the reasons of section 1),
//  and past about 4-8 threads the gain flattens or even turns. Write your four numbers and
//  two sentences about them in a comment at the bottom of this file: which of the three
//  reasons do you think limits YOUR speed-up most, and what could you measure to find out?
//  Run it twice: if two runs differ by more than 10-20 %, close other programs.
//
//  Before step 1 of the guide it does not build (the library items are missing). With the
//  stubs it builds with ONE warning, "function `make_game` is never used" (TODO-6 uses it), and
//  panics at W1 ("not yet implemented").
// =====================================================================================
