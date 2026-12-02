// =====================================================================================
//  LESSON R1.2: integer types, overflow, casts with `as`, tuples, formatting
//  Run it:  cargo run --example r1_2_numbers_and_tuples
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE INTEGER TYPES
//  ---------------------------------------------------------------------------------
//
//      Rust    C (stdint.h)   range
//      -----   ------------   -------------------------------------------------------
//      i8      int8_t         -128 ..= 127
//      i16     int16_t        -32768 ..= 32767
//      i32     int32_t        about ±2.1 billion          (the default: `let n = 5;`)
//      i64     int64_t        about ±9.2 * 10^18
//      u8      uint8_t        0 ..= 255                   (a colour channel, a byte)
//      u16     uint16_t       0 ..= 65535
//      u32     uint32_t       0 ..= about 4.3 billion     (a pixel 0x00RRGGBB)
//      u64     uint64_t       0 ..= about 1.8 * 10^19
//      isize   ptrdiff_t      64 bits on your Mac
//      usize   size_t         64 bits; THE type for lengths and indexes
//
//  Python's int has no size and never overflows (it just grows). C's and Rust's have a
//  fixed size, so a result can be too big for its type: OVERFLOW.
//
//  Every type knows its limits: u8::MAX == 255, i32::MIN == -2147483648.
//  Long numbers may use _ as a separator:  64_000 == 64000.
//
//  ---------------------------------------------------------------------------------
//  2. OVERFLOW: WHAT HAPPENS, AND HOW TO CHOOSE
//  ---------------------------------------------------------------------------------
//
//      expression          C                         Rust debug build     Rust release build
//      -----------------   -----------------------   ------------------   ------------------
//      255u8 + 1 (u8)      wraps to 0                PANIC: attempt to    wraps to 0
//                                                    add with overflow
//      INT_MAX + 1 (int)   UNDEFINED BEHAVIOUR       PANIC                wraps to INT_MIN
//
//  So in Rust an accidental overflow is caught while you develop (debug) and never
//  silently "anything goes" like C's signed overflow. When you WANT a particular
//  behaviour, say so with a method:
//
//      250u8.wrapping_add(10)      ==  4          wrap around (like a clock)
//      250u8.checked_add(10)       ==  None       Option: Some(sum) or None if it overflows
//      250u8.saturating_add(10)    ==  255        stop at the limit
//
//  (Option, None/Some: r0_2 and R4.) In R1 your colour pulse uses wrapping_add on
//  purpose: 254, 255, 0, 1, … is exactly the effect you want.
//
//  ---------------------------------------------------------------------------------
//  3. CASTS WITH as
//  ---------------------------------------------------------------------------------
//
//  Rust never converts number types by itself. `x as T` converts on purpose:
//
//      300i32 as u8        == 44       keeps the low 8 bits (300 = 256 + 44): TRUNCATES
//      -1i32 as u8         == 255      the same bits read as unsigned
//      -1i32 as usize      == 18446744073709551615   (all 64 bits set!)
//      200u8 as i32        == 200      widening is always exact
//      3.99f64 as i32      == 3        float -> int cuts toward zero
//      -3.99f64 as i32     == -3
//      1e20f64 as i32      == 2147483647   SATURATES at the limit (C: undefined behaviour)
//      f64::NAN as i32     == 0
//
//  The -1 as usize line is THE trap of R1: a negative coordinate turned into a huge
//  index. So: check ranges while the number is still signed, cast afterwards.
//
//  Integer division cuts toward zero, as in C:  7 / 2 == 3,  -7 / 2 == -3,  -7 % 2 == -1.
//  Dividing an integer by 0 always panics ("attempt to divide by zero").
//
//  ---------------------------------------------------------------------------------
//  4. TUPLES: SEVERAL VALUES AS ONE
//  ---------------------------------------------------------------------------------
//
//      let p: (i32, i32) = (10, -3);       // a pair; types may differ: (i32, bool, f64)
//      p.0, p.1                            // the parts, by position
//      let (x, y) = p;                     // "destructuring": unpack into two variables
//      fn min_max(a: i32, b: i32) -> (i32, i32)   // return two values at once
//
//  Python has tuples too: (10, -3), p[0], x, y = p. C has nothing built in: you'd
//  declare  struct pair { int x, y; };  or return through pointers (int *out_min).
//  R1 stores the square's position as a tuple (i32, i32); R2 replaces it with a struct.
//
//  ---------------------------------------------------------------------------------
//  5. FORMATTING
//  ---------------------------------------------------------------------------------
//
//      placeholder   shows                              example output
//      -----------   --------------------------------   ----------------------
//      {}            the "display" form                 42
//      {:?}          the "debug" form (tuples, Vecs…)   (10, -3)   [1, 2]   "hi"
//      {:#X}         hex, upper case, with 0x           0xFF8800
//      {:#010X}      the same, padded to 10 characters  0x00FF8800
//      {:>5}         right-aligned in 5 characters          42
//      {:.2}         2 decimals                         3.14
//      {name}        the variable `name`                (any of the above: {name:?})
//
//  println!(…) prints a line. format!(…) takes the same arguments and RETURNS the text
//  as a String instead of printing it (Python's f-string; C's snprintf without the
//  buffer-size worries). R1's describe() uses format!.
//
//  ---------------------------------------------------------------------------------
//  6. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Mixing integer types. Rust won't add a usize and an i32 (which type should the
//      result be? what if the i32 is negative?):
//          error[E0308]: mismatched types
//            ^ expected `usize`, found `i32`
//          error[E0277]: cannot add `i32` to `usize`
//      Fix: convert one side with `as` (after thinking about negatives!).
//  (b) A literal that doesn't fit:
//          error: literal out of range for `u8`
//          = note: the literal `256` does not fit into the type `u8` whose range is `0..=255`
//  (c) {} with a tuple. {} is for values with ONE obvious text form; tuples only have
//      the debug form:
//          error[E0277]: `({integer}, {integer})` doesn't implement `std::fmt::Display`
//          = help: the trait `std::fmt::Display` is not implemented for `({integer}, {integer})`
//          = note: in format strings you may be able to use `{:?}` (or `{:#?}` for
//                  pretty-print) instead
//  (d) An overflow at RUN time (debug build). It compiles; running it stops with:
//          thread 'main' (…) panicked at lessons/r1/r1_2_numbers_and_tuples.rs:LINE:COL:
//          attempt to multiply with overflow
//      LINE:COL points at the exact multiplication. With --release it would wrap instead.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

fn example_overflow_kinds() {
    let a: u8 = 250;
    println!("wrapping   250+10 = {}", a.wrapping_add(10));
    println!("checked    250+10 = {:?}", a.checked_add(10));
    println!("saturating 250+10 = {}", a.saturating_add(10));
    println!("checked    250+5  = {:?}", a.checked_add(5));

    // BROKEN (d): uncomment both lines. `big` comes from a function call at run time,
    //             so the compiler can't see the overflow coming.
    // let big: i32 = "100000".parse().expect("number");
    // println!("{}", big * big);
}

fn example_casts() {
    println!("300i32 as u8 = {}", 300i32 as u8);
    println!("-1i32 as u8 = {}", -1i32 as u8);
    println!("-1i32 as usize = {}", -1i32 as usize);
    println!(
        "3.99 as i32 = {}, -3.99 as i32 = {}",
        3.99f64 as i32, -3.99f64 as i32
    );
    println!("1e20 as i32 = {}", 1e20f64 as i32);
    println!(
        "7 / 2 = {}, -7 / 2 = {}, -7 % 2 = {}",
        7 / 2,
        -7 / 2,
        -7 % 2
    );

    let n: usize = 3;
    let i: i32 = 1;
    // BROKEN (a): println!("{}", n + i);
    // GOOD (we know i isn't negative here):
    println!("n + i = {}", n + i as usize);

    // BROKEN (b): let b: u8 = 256;
}

// Returns two values at once.
fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}

fn example_tuples() {
    let pair = min_max(9, 4);
    println!("min_max(9, 4) = {:?}", pair);
    println!("pair.0 = {}, pair.1 = {}", pair.0, pair.1);
    let (lo, hi) = min_max(-2, 5); // destructure straight away
    println!("lo = {lo}, hi = {hi}");

    // BROKEN (c): println!("{}", (1, 2));
}

fn example_format() {
    let color: u32 = 0x00FF8800;
    println!("{} {:#X} {:#010X}", color, color, color);
    println!("[{:>5}] [{:<5}] [{:.2}]", 42, 42, std::f64::consts::PI);
    let text = format!("{} x {}", 320, 200); // a String, not printed yet
    println!("format! made: {:?}", text);
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write   fn next_hue(h: u8) -> u8   that adds 10 and wraps around.
//   In warmup_1 print  "250 -> " followed by next_hue(250).
//   Then, BEFORE running it, predict what  -2i32 as u8  is, write your guess in a
//   comment, and print it on a second line.
//   Expected:
//     250 -> 4
//     -2 as u8 = 254

fn warmup_1() {}

// TODO(you) W2: write   fn swap_pair(p: (i32, i32)) -> (i32, i32)   that returns the two
//   parts swapped (destructure p first). Print it with {:?}:
//   Expected:   (3, -1) -> (-1, 3)

fn warmup_2() {}

// TODO(you) W3: print the u32 0x00FF8800 with {:#010X}. Then build
//   let s = format!("{} items", 3);   and print  "s.len() = "  followed by s.len().
//   Expected:
//     0x00FF8800
//     s.len() = 7

fn warmup_3() {}

fn main() {
    example_overflow_kinds();
    example_casts();
    example_tuples();
    example_format();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    wrapping   250+10 = 4
//    checked    250+10 = None
//    saturating 250+10 = 255
//    checked    250+5  = Some(255)
//    300i32 as u8 = 44
//    -1i32 as u8 = 255
//    -1i32 as usize = 18446744073709551615
//    3.99 as i32 = 3, -3.99 as i32 = -3
//    1e20 as i32 = 2147483647
//    7 / 2 = 3, -7 / 2 = -3, -7 % 2 = -1
//    n + i = 4
//    min_max(9, 4) = (4, 9)
//    pair.0 = 4, pair.1 = 9
//    lo = -2, hi = 5
//    16746496 0xFF8800 0x00FF8800
//    [   42] [42   ] [3.14]
//    format! made: "320 x 200"
//    250 -> 4
//    -2 as u8 = 254
//    (3, -1) -> (-1, 3)
//    0x00FF8800
//    s.len() = 7
// =====================================================================================
