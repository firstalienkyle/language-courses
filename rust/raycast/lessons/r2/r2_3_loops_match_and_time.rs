// =====================================================================================
//  LESSON R2.3: loop, while, for, match, and measuring time
//  Run it:  cargo run --example r2_3_loops_match_and_time
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE THREE LOOPS
//  ---------------------------------------------------------------------------------
//
//      C                             Python                  Rust
//      ---------------------------   ---------------------   ------------------------------
//      for (;;) { ... break; }       while True: ... break   loop { ... break; }
//      while (n > 1) { ... }         while n > 1: ...        while n > 1 { ... }
//      for (i = 0; i < 5; i++)       for i in range(5):      for i in 0..5 { ... }
//      for each element of an array  for x in items:         for x in &items { ... }
//
//    - `loop` repeats forever until `break`. Your game loop is a `loop`. It can even
//      hand back a value:   let n = loop { ... break 42; };
//    - `while cond` needs a real bool. `while n = 0` (an assignment) is an error.
//    - `for` works on anything that can produce items: a range (0..5, 0..=5), a slice,
//      a Vec. No index variable to mess up. (R7 shows what's behind it.)
//    - `break` leaves the loop, `continue` jumps to the next round. In nested loops
//      they act on the INNERMOST loop.
//    - No parentheses around conditions, but the { } are required.
//
//  ---------------------------------------------------------------------------------
//  2. match: A SWITCH THAT CHECKS YOU MISSED NOTHING
//  ---------------------------------------------------------------------------------
//
//      C                           Python 3.10+          Rust
//      -------------------------   -------------------   ----------------------------
//      switch (n) {                match n:              match n {
//        case 1: s = "one"; break;     case 1: ...           1 => "one",
//        case 2:                       case 2 | 3: ...       2 | 3 => "few",
//        case 3: s = "few"; break;     case _: ...           4..=9 => "several",
//        default: s = "many";                                _ => "many",
//      }                                                  }
//
//    - `match` is an EXPRESSION: it has a value (all arms the same type), so you can
//      write  let name = match n { ... };  and return it from a function.
//    - NO FALLTHROUGH. Only the chosen arm runs. (C's forgotten `break` is a famous
//      bug; here there is nothing to forget.)
//    - Patterns: a value (1), alternatives (2 | 3), an inclusive range (4..=9),
//      and `_` for "anything else".
//    - EXHAUSTIVE: the compiler checks that EVERY possible value is covered. Miss one
//      and it won't compile. That is the point: add a new case to an enum (R3) and the
//      compiler lists every match that needs updating.
//    - An arm can be a statement: `Key::W => forward += 1.0,` or a block { ... }.
//      An arm that does nothing is `_ => {}`.
//
//  ---------------------------------------------------------------------------------
//  3. TIME: std::time::Instant AND Duration
//  ---------------------------------------------------------------------------------
//
//  The game needs "how many seconds since the last frame?" so that walking speed does
//  not depend on how fast the computer is (that number is called dt).
//
//      use std::time::{Duration, Instant};
//      let start = Instant::now();            // a stopwatch start
//      ... work ...
//      let took: Duration = start.elapsed();  // time passed since start
//      took.as_secs_f64()                     // as a decimal number of seconds
//      took.as_millis()                       // whole milliseconds (u128)
//      Duration::from_millis(50)              // build a Duration (also from_secs)
//      now - earlier                          // Instant - Instant = Duration
//
//      C: clock_gettime(CLOCK_MONOTONIC, &ts)    Python: time.perf_counter()
//
//  An Instant is MONOTONIC: it never jumps backwards, even if someone changes the
//  system clock or a daylight-saving change happens. That is why you measure frames
//  with Instant and never with the wall clock (SystemTime).
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) A case you did not cover:
//          error[E0004]: non-exhaustive patterns: `3_u32..=u32::MAX` not covered
//            |     match n {
//            |           ^ pattern `3_u32..=u32::MAX` not covered
//            = note: the matched value is of type `u32`
//          help: ensure that all possible cases are being handled by adding a match arm
//                with a wildcard pattern or an explicit pattern
//      (Note: a guard like `_ if n > 100 =>` does NOT count: "match arms with guards
//      don't count towards exhaustivity".)
//  (b) Arms of different types:
//          error[E0308]: `match` arms have incompatible types
//            |         1 => "one",
//            |              ----- this is found to be of type `&str`
//            |         _ => 2,
//            |              ^ expected `&str`, found integer
//  (c) An `if` used as a value without `else`:
//          error[E0317]: `if` may be missing an `else` clause
//            |     let x = if c { 1 };
//            |             ^^^^^^^-^^
//            |             |      |
//            |             |      found here
//            |             expected integer, found `()`
//            = note: `if` expressions without `else` evaluate to `()`
//  (d) `=` where you meant `==`:
//          error[E0308]: mismatched types
//            |     while n = 0 {
//            |           ^^^^^ expected `bool`, found `()`
//          help: you might have meant to compare for equality
//            |     while n == 0 {
//      (C accepts `while (n = 0)` silently, a classic bug. Rust doesn't.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::time::{Duration, Instant};

// `loop` that hands back a value with `break`.
fn example_first_power_over(limit: u32) -> u32 {
    let mut p = 1;
    loop {
        if p > limit {
            break p; // the value of the whole loop
        }
        p *= 2;
    }
}

// `while`: keep halving until small.
fn example_halve_until_small() {
    let mut x = 100.0;
    let mut steps = 0;
    while x >= 1.0 {
        x /= 2.0;
        steps += 1;
    }
    println!("halved 100 until < 1: {} steps, x = {}", steps, x);
}

// `match` as an expression, with a range and a wildcard.
fn grade(score: u32) -> char {
    match score {
        90..=100 => 'A',
        75..=89 => 'B',
        50..=74 => 'C',
        _ => 'F',
    }
}

// `for` + `continue` + `match` with `|`.
fn example_for_and_match() {
    for n in 1..=6 {
        let word = match n {
            1 => "one",
            2 | 3 => "few",
            4..=5 => "several",
            _ => "many",
        };
        if n == 3 {
            continue; // skip printing 3
        }
        println!("{} is {}", n, word);
    }
    // BROKEN (a): let w = match 5u32 { 0 => "none", 1 => "one", 2 => "two" };
    // BROKEN (b): let x = match 3 { 1 => "one", _ => 2 };
    // BROKEN (c): let x = if true { 1 };
    // BROKEN (d): let mut n = 5; while n = 0 { n += 1; }
}

fn example_timing() {
    let start = Instant::now();
    let mut sum: u64 = 0;
    for i in 1..=1_000_000u64 {
        sum += i;
    }
    let took = start.elapsed();
    // The milliseconds vary from run to run; that's why the expected output
    // below doesn't list them.
    println!("sum = {}, took {} ms", sum, took.as_millis());
    println!("as seconds: {}", took.as_secs_f64() < 1.0);
    let d = Duration::from_millis(1500);
    println!("1500 ms = {} s", d.as_secs_f64());
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: this enum is given. Write  fn turn_right(d: Dir) -> Dir  with a match
//   (North -> East -> South -> West -> North). In warmup_1 start at North and print
//   the direction, turn right four times, printing each, all on ONE line separated by
//   " -> ". (Dir needs #[derive(Debug, Clone, Copy)] to print with {:?} and to be used
//   after it was passed to a function: it's already on the enum below.)
//   Expected:   North -> East -> South -> West -> North

// (rustc warns "enum `Dir` is never used" until you do W1: expected.)
#[derive(Debug, Clone, Copy)]
enum Dir {
    North,
    East,
    South,
    West,
}

fn warmup_1() {}

// TODO(you) W2: write  fn normalise_degrees(d: f64) -> f64  that brings d into
//   0.0 <= d < 360.0 with two `while` loops (add 360 while negative, subtract 360
//   while it is 360 or more). This is exactly what Player::turn does for radians.
//   In warmup_2 print three lines using {} (the decimals vanish for whole f64
//   numbers, so "330" prints as 330).
//   Expected:
//     -30 -> 330
//     725 -> 5
//     360 -> 0

fn warmup_2() {}

// TODO(you) W3: a `loop` that spins, counting iterations, until
//   start.elapsed() >= Duration::from_millis(50), then `break`s. Print whether at
//   least 50 ms passed. (The number of iterations varies, so don't print it.)
//   Expected:   waited at least 50 ms: true

fn warmup_3() {}

fn main() {
    println!("first power of 2 over 1000: {}", example_first_power_over(1000));
    example_halve_until_small();
    println!("grades: {} {} {} {}", grade(95), grade(80), grade(50), grade(10));
    example_for_and_match();
    example_timing();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1, W2 and W3; the milliseconds in the timing line vary)
//
//    first power of 2 over 1000: 1024
//    halved 100 until < 1: 7 steps, x = 0.78125
//    grades: A B C F
//    1 is one
//    2 is few
//    4 is several
//    5 is several
//    6 is many
//    sum = 500000500000, took 1 ms
//    as seconds: true
//    1500 ms = 1.5 s
//    North -> East -> South -> West -> North
//    -30 -> 330
//    725 -> 5
//    360 -> 0
//    waited at least 50 ms: true
// =====================================================================================
