// =====================================================================================
//  LESSON R7.1: closures and iterators
//  Run it:  cargo run --example r7_1_closures_and_iterators
// =====================================================================================
//
//  Today's game code reads a PPM file three bytes at a time, counts wall tiles, walks
//  one screen column of a pixel buffer, and finds the first wall a ray meets. In C each
//  of those is a `for (i = 0; i < n; i++)` loop with index arithmetic. In Rust each is
//  ONE chain of iterator calls. This lesson teaches the two ideas behind the chains:
//  a closure (a small function you write in the middle of a line) and an iterator
//  (a thing that hands out values one at a time).
//  You already met both in small doses: `chars()` and `lines()` (r6_1), `env::args()`
//  (r6_2), `.map(|c| ...)` in the R6 hints.
//
//  ---------------------------------------------------------------------------------
//  1. CLOSURES: a function without a name, that can see the variables around it
//  ---------------------------------------------------------------------------------
//
//      Python                     C                              Rust
//      -------------------------  -----------------------------  --------------------------
//      add = lambda x: x + 1      int add(int x) { return x+1;}  let add = |x| x + 1;
//                                 (a named function, defined    let add = |x: i32| -> i32 {
//                                  OUTSIDE the current one)          x + 1 };
//      limit = 3                  C has no closures. You pass    let limit = 3;
//      big = lambda x: x > limit  a function pointer AND a       let big = |x| x > limit;
//      (lambda sees `limit`)      `void *context` by hand, and
//                                 cast it back inside.
//      a lambda has ONE           a function has a full body     a closure is one expression,
//      expression                                                or a { block } of many lines
//
//  The part between the bars `|...|` is the parameter list. Types of parameters and of
//  the result are usually inferred. A closure may USE variables of the function around it:
//  it CAPTURES them. Rust picks the cheapest way that works:
//
//      read it only        -> captures a shared reference   (&)       `|x| x > limit`
//      change it           -> captures a mutable reference  (&mut)    `|x| { calls += 1; x }`
//      needs to own it     -> `move |x| ...`  copies or moves the variable INTO the closure
//
//  The capture is a BORROW, so the borrow rules of r2_2 apply: while a closure that
//  changes `calls` is alive, you cannot read `calls` yourself (mistake 4 below).
//  (`move` matters when a closure must outlive the function that made it, e.g. in a
//  thread: R9. Today nothing needs it.)
//
//  ---------------------------------------------------------------------------------
//  2. ITERATORS: values handed out one at a time
//  ---------------------------------------------------------------------------------
//
//      Python                          C                          Rust
//      ------------------------------  -------------------------  ----------------------------
//      for x in items:                 for (i = 0; i < n; i++)    for x in items.iter() {
//          ...                             { x = items[i]; ... }      ...  }
//      squares = [x * x for x in xs]   a loop that fills a        let squares: Vec<i32> =
//                                      second array                   xs.iter().map(|x| x * x)
//                                                                     .collect();
//      generators (`yield`): lazy      (nothing like it)          iterators are lazy
//      n = sum(1 for x in xs if x > 3) a loop with a counter      xs.iter().filter(|x| **x > 3)
//                                                                    .count()
//
//  An iterator is anything with a method `next()` that returns `Some(item)` until it is
//  finished, then `None` (r7_2 builds one yourself). A `for` loop just calls `next()`
//  until `None`. Three families of calls:
//
//    START an iterator from a collection:
//        v.iter()         items are &T       (look, don't touch: v stays usable)
//        v.iter_mut()     items are &mut T   (change the items in place)
//        v.into_iter()    items are T        (CONSUMES v: it is moved, r2_2)
//        0..5, 1..=5      ranges are iterators; (1..) never ends
//        text.chars(), text.lines(), s.split(','), slice.chunks_exact(3)
//
//    ADAPTORS turn an iterator into another iterator. They are LAZY: they do nothing yet.
//        map(f)           each item -> f(item)
//        filter(f)        keep the items for which f(&item) is true
//        zip(other)       pairs (a, b); stops when the SHORTER one ends
//        enumerate()      (0, a), (1, b), ...
//        skip(n), take(n), step_by(n)   drop the first n / keep only n / every n-th
//        take_while(f)    stop at the first item where f is false
//        flat_map(f)      each item -> several items (f returns something iterable)
//        copied()         &T -> T for Copy types  (cloned() for Clone types)
//
//    CONSUMERS run the chain and give a result.
//        collect()        into a Vec, a String, ...  (the TYPE says which: annotate it)
//        count(), sum()   how many / the total
//        find(f)          the first item for which f is true: Option
//        find_map(f)      like find, but f returns Option<B>: the first Some(b) -> b
//        any(f), all(f), min(), max(), last(), fold(...), for_each(f), a `for` loop
//
//  `chunks_exact(n)` is a slice method: it cuts a slice into pieces of exactly n items
//  (the leftover is dropped). `bytes.chunks_exact(3)` gives every [r, g, b] of a PPM file.
//
//  Why not a C-style `for i in 0..v.len()` with `v[i]`? You can. But an iterator chain
//  has no index to get wrong, no bounds check per item, and it says WHAT you want
//  ("the squares of the even numbers") instead of HOW to count. Speed is the same: the
//  compiler turns the chain into the same loop you would write by hand.
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (1) Building a chain and never running it:
//          v.iter().map(|x| println!("{x}"));
//      warning: unused `Map` that must be used
//        = note: iterators are lazy and do nothing unless consumed
//      help: use `let _ = ...` to ignore the resulting value
//      (also: warning: `Iterator::map` call that discard the iterator's values ... help: you
//      might have meant to use `Iterator::for_each`). Nothing was printed! `map` only
//      describes the work. Fix: end the chain with a consumer, or write a `for` loop.
//
//  (2) The `&&` in `filter`:
//          let big: Vec<&i32> = v.iter().filter(|x| x > 3).collect();
//      error[E0308]: mismatched types
//        |     ... .filter(|x| x > 3) ...
//        |                      ^ expected `&&_`, found integer
//      `iter()` hands out `&i32`, and `filter` hands the closure a reference to THAT item:
//      `&&i32`. Fixes: `|x| **x > 3` (dereference twice), or `|&&x| x > 3` (take the
//      references apart in the parameter pattern), or `.copied()` before the filter.
//
//  (3) Collecting references into a Vec of values:
//          let col: Vec<u32> = grid.iter().step_by(4).collect();
//      error[E0277]: a value of type `Vec<u32>` cannot be built from an iterator over
//                    elements of type `&u32`
//        = help: for that trait implementation, expected `u32`, found `&u32`
//      Same cause: `iter()` gives `&u32`. Fix: `.copied()` (or `.cloned()`) before
//      `collect()`, or ask for `Vec<&u32>`.
//
//  (4) Reading a variable while a closure that changes it is still alive:
//          let mut calls = 0;
//          let mut count = |x: i32| { calls += 1; x + 1 };
//          println!("{}", count(1));
//          println!("{}", calls);        // <- here
//          println!("{}", count(2));
//      error[E0502]: cannot borrow `calls` as immutable because it is also borrowed as mutable
//        |     let mut count = |x: i32| { calls += 1; x + 1 };
//        |                     --------   ----- first borrow occurs due to use of `calls` in closure
//        |                     |
//        |                     mutable borrow occurs here
//        |     println!("{}", calls);
//        |                    ^^^^^ immutable borrow occurs here
//        |     println!("{}", count(2));
//        |                    ----- mutable borrow later used here
//      The closure holds `&mut calls` for as long as it is USED. Fix: read `calls` after
//      the last use of `count`.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// ---- Worked example: a 3 x 2 picture, from raw bytes to a pixel count -----------------
//
// The same steps as the game: PPM bytes -> pixels (TODO-3), one screen column (TODO-5),
// a closure that captures a variable (TODO-4), and `filter` + `count` (TODO-6).
fn example_pixels() {
    // The data bytes of a 3 x 2 P6 file: r, g, b for each pixel, row by row.
    let bytes: [u8; 18] = [
        255, 0, 0, /**/ 0, 255, 0, /**/ 0, 0, 255, // row 0: red, green, blue
        255, 255, 255, /**/ 0, 0, 0, /**/ 128, 128, 128, // row 1: white, black, grey
    ];

    // 1. chunks_exact + map + collect: every 3 bytes become one 0x00RRGGBB pixel.
    //    The closure gets a `&[u8]` of length 3. `as u32` BEFORE the shift (r1_2).
    let pixels: Vec<u32> = bytes
        .chunks_exact(3)
        .map(|c| (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)
        .collect();
    println!("pixels: {} of them, first {:#08x}", pixels.len(), pixels[0]);

    // 2. One COLUMN of a row-major buffer: skip to (x, 0), then jump a whole row at a time.
    //    Here width = 3 and column x = 1. `copied()` because iter() gives &u32.
    let width = 3;
    let x = 1;
    let column: Vec<u32> = pixels.iter().skip(x).step_by(width).copied().collect();
    println!("column 1: {column:06x?}");

    // 3. A closure that CAPTURES `min_red` (read only: a shared borrow), used by filter.
    //    `filter` gives the closure `&&u32`: the pattern `|&&p|` takes both & apart.
    let min_red = 128;
    let reddish = pixels
        .iter()
        .filter(|&&p| (p >> 16) as u8 >= min_red)
        .count();
    println!("pixels with red >= {min_red}: {reddish}");

    // 4. zip pairs two iterators and stops at the shorter one (here 3 names, 6 pixels).
    let names = ["red", "green", "blue"];
    for (name, p) in names.iter().zip(pixels.iter()) {
        println!("  {name} = {p:06x}");
    }

    // 5. A closure that CHANGES a captured variable (a mutable borrow). `calls` can be
    //    read again only after the closure's last use.
    let mut calls = 0;
    let mut brighten = |p: u32| {
        calls += 1;
        p | 0x0F0F0F
    };
    let a = brighten(0x101010);
    let b = brighten(0x202020);
    println!("brightened {a:06x} and {b:06x}, {calls} calls");

    // BROKEN (1): add   pixels.iter().map(|p| println!("{p}"));   and read the warning.
    //             Then run: nothing is printed by that line.
    // BROKEN (2): add   let big: Vec<&u32> = pixels.iter().filter(|x| x > 3).collect();
    // BROKEN (3): in step 2, delete `.copied()`: error[E0277].
    // BROKEN (4): between the two brighten calls add   println!("{calls}");
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: the squares of the multiples of `k` up to `max`.
//   One chain: the range 1..=max, `filter` the numbers that `k` divides (a closure that
//   CAPTURES `k`), `map` each to its square, `collect` into a Vec<u32>.
//   Then remove the `//` in warmup_1 and run.
//   Expected:
//       squares_of_multiples(10, 2) = [4, 16, 36, 64, 100]
//       squares_of_multiples(10, 3) = [9, 36, 81]
//       squares_of_multiples(2, 5) = []
//   (HINT, only if stuck: `n % k == 0` says "k divides n". In the filter closure the
//   parameter is a `&u32`, because filter lends the item: see mistake 2.)
fn squares_of_multiples(_max: u32, _k: u32) -> Vec<u32> {
    todo!("W1")
}

// TODO(you) W2: bytes -> big-endian u16 numbers.
//   `[1, 2, 3, 4]` is two numbers: 1 * 256 + 2 = 258 and 3 * 256 + 4 = 772.
//   One chain: `chunks_exact(2)`, `map` each pair to a u16, `collect`. A trailing
//   odd byte is ignored (that is what chunks_exact does).
//   Then remove the `//` in warmup_2 and run.
//   Expected:
//       pairs_to_u16([1, 2, 3, 4]) = [258, 772]
//       pairs_to_u16([0, 7, 9]) = [7]
//       pairs_to_u16([]) = []
//   (HINT, only if stuck: `(pair[0] as u16) << 8 | pair[1] as u16`. The cast to u16
//   BEFORE the shift: a u8 shifted left by 8 would overflow, r1_2.)
fn pairs_to_u16(_bytes: &[u8]) -> Vec<u16> {
    todo!("W2")
}

fn warmup_1() {
    // println!("squares_of_multiples(10, 2) = {:?}", squares_of_multiples(10, 2));
    // println!("squares_of_multiples(10, 3) = {:?}", squares_of_multiples(10, 3));
    // println!("squares_of_multiples(2, 5) = {:?}", squares_of_multiples(2, 5));
}

fn warmup_2() {
    // println!("pairs_to_u16([1, 2, 3, 4]) = {:?}", pairs_to_u16(&[1, 2, 3, 4]));
    // println!("pairs_to_u16([0, 7, 9]) = {:?}", pairs_to_u16(&[0, 7, 9]));
    // println!("pairs_to_u16([]) = {:?}", pairs_to_u16(&[]));
}

fn main() {
    example_pixels();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    pixels: 6 of them, first 0xff0000
//    column 1: [00ff00, 000000]
//    pixels with red >= 128: 3
//      red = ff0000
//      green = 00ff00
//      blue = 0000ff
//    brightened 1f1f1f and 2f2f2f, 2 calls
//    squares_of_multiples(10, 2) = [4, 16, 36, 64, 100]
//    squares_of_multiples(10, 3) = [9, 36, 81]
//    squares_of_multiples(2, 5) = []
//    pairs_to_u16([1, 2, 3, 4]) = [258, 772]
//    pairs_to_u16([0, 7, 9]) = [7]
//    pairs_to_u16([]) = []
//
//  Before the warm-ups: warnings "function is never used" for squares_of_multiples and
//  pairs_to_u16: expected. The program does not panic: the warm-up calls are commented out.
// =====================================================================================
