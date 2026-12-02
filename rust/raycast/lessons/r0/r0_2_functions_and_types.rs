// =====================================================================================
//  LESSON R0.2: let, functions, types, if, and a first look at Result
//  Run it:  cargo run --example r0_2_functions_and_types
// =====================================================================================
//
//  Just enough syntax to read and write R0. R1 goes deeper into variables and numbers.
//
//  ---------------------------------------------------------------------------------
//  1. VARIABLES: let
//  ---------------------------------------------------------------------------------
//
//      C                         Python            Rust
//      -----------------------   ---------------   -------------------------------
//      int x = 5;                x = 5             let x = 5;          (type worked out: i32)
//      int x = 5;                x = 5             let x: i32 = 5;     (type written out)
//      x = 6;   /* fine */       x = 6             x = 6;   ERROR: x is immutable
//                                                  let mut y = 5; y = 6;   fine
//
//  A Rust variable can't change unless you say `mut`. That's on purpose: when you read
//  `let width = 320;` you KNOW it is still 320 fifty lines later. (More in r1_1.)
//
//  ---------------------------------------------------------------------------------
//  2. FUNCTIONS
//  ---------------------------------------------------------------------------------
//
//      C:       int larger(int a, int b) { if (a > b) return a; else return b; }
//      Python:  def larger(a, b): return a if a > b else b
//      Rust:    fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
//
//    - Parameter TYPES come AFTER the names:  a: i32.   The return type after  ->.
//      No -> means "returns nothing" (C's void; Rust calls that empty value ()).
//    - THE LAST EXPRESSION, WITHOUT A ;, IS THE RETURN VALUE. That's the normal style.
//      `return x;` exists too, for returning EARLY from the middle of a function.
//    - `if` is an EXPRESSION: it has a value, like Python's  a if c else b  or C's
//      c ? a : b. Both branches must have the same type. No ( ) around the condition,
//      but the { } are required.
//    - The condition must be a real bool. C's  if (n)  with an int doesn't compile.
//    - && (and), || (or), ! (not) as in C. Comparisons: == != < <= > >= as in C.
//
//  A function can be called before or after its definition in the file (unlike C,
//  no prototypes are needed).
//
//  ---------------------------------------------------------------------------------
//  3. THE TYPES YOU NEED IN R0
//  ---------------------------------------------------------------------------------
//
//      Rust     C              Python    what it is
//      ------   ------------   -------   ------------------------------------------------
//      i32      int            int       signed 32-bit integer (the default for 5)
//      u8       uint8_t        int       0..=255, one colour channel
//      u32      uint32_t       int       one pixel 0x00RRGGBB
//      usize    size_t         int       sizes and indexes ("as wide as a pointer": 64 bits)
//      bool     bool           bool      true / false
//      f64      double         float     64-bit floating point (the default for 2.5)
//
//  Rust NEVER converts between number types silently (C does, which hides bugs).
//  You convert on purpose with  as :   let w: usize = 320;  let wi = w as i32;
//  `as` is r1_2's topic; for now: "as = a cast".
//
//  METHOD CALLS. value.method(arguments), as in Python. Many things you'd call a
//  function for in C are methods in Rust:  x.abs(), x.max(y), text.len(), s.trim().
//
//  ---------------------------------------------------------------------------------
//  4. A FIRST LOOK AT Result AND Option (the full story is in R4 and R6)
//  ---------------------------------------------------------------------------------
//
//  Rust has no exceptions and no NULL. A function that can fail returns a Result:
//
//      Ok(value)      it worked, here is the value
//      Err(error)     it failed, here is why
//
//  and a function that may have nothing to give returns an Option:
//
//      Some(value)    here it is
//      None           nothing
//
//  You can't use the value without first deciding what to do about Err / None:
//
//      let n: u32 = "42".parse().expect("not a number");  // Ok -> 42.  Err -> stop, print msg
//
//      match "4x2".parse::<u32>() {                       // look at both cases
//          Ok(n) => println!("got {n}"),
//          Err(e) => println!("error: {e}"),
//      }
//
//  match is like a C switch that also unpacks the value (R2 and R3 go deeper).
//  The ? operator means "if this is Err, return the Err from my function right now":
//  you'll use it in R0 inside Window::open and fully understand it in R6.
//
//  Compare: C's  atoi("4x2")  quietly returns 4. Python's  int("4x2")  raises an
//  exception you can forget to catch. Rust's  "4x2".parse()  gives you an Err you
//  can't forget, because the u32 is locked inside the Result.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) A ; after the value you meant to return. The ; turns the expression into a
//      statement, so the function "returns nothing", which is ():
//          error[E0308]: mismatched types
//          fn larger(a: i32, b: i32) -> i32 {
//             ------                    ^^^ expected `i32`, found `()`
//             implicitly returns `()` as its body has no tail or `return` expression
//          help: remove this semicolon to return this value
//  (b) A number that doesn't fit the parameter type:
//          error: literal out of range for `u8`
//          note: the literal `300` does not fit into the type `u8` whose range is `0..=255`
//  (c) An integer used as a condition:
//          error[E0308]: mismatched types
//          ^ expected `bool`, found `i32`
//  (d) A function that produces a value but has no -> in its signature:
//          error[E0308]: mismatched types
//          ^^^^^ expected `()`, found `u8`
//          help: try adding a return type: `-> u8`
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// Returns the larger of two numbers. The whole body is one if-expression.
fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
    // BROKEN (a): replace the line above with   if a > b { a } else { b };
}

// &'static str means "a fixed piece of text that lives for the whole program", which
// is what a literal like "dark" is. (R6 explains text types properly.)
fn brightness_label(level: u8) -> &'static str {
    if level < 64 {
        return "dark"; // an early return, with the keyword
    }
    if level < 192 { "medium" } else { "bright" }
}

// BROKEN (d): uncomment this function (and its call in main):
// fn double_level(level: u8) {
//     level * 2
// }

// Parses text like "3" into a number. Can fail, so it returns a Result.
// std::num::ParseIntError is the error type that parse() produces for integers.
fn parse_scale(text: &str) -> Result<u32, std::num::ParseIntError> {
    // .parse() already returns exactly this Result, so we just pass it on.
    // The ::<u32> ("turbofish") says which type to parse into.
    text.trim().parse::<u32>()
}

fn example_functions() {
    let a = 7;
    let b = -3;
    println!("larger({}, {}) = {}", a, b, larger(a, b));

    for level in [10, 100, 250] {
        // `for x in [list]` loops over the values (more in R2).
        println!("{} is {}", level, brightness_label(level));
    }
    // BROKEN (b): println!("{}", brightness_label(300));

    let x: i32 = 3;
    // BROKEN (c): if x { println!("x is not zero"); }
    // GOOD:
    if x != 0 {
        println!("x is not zero");
    }
    // BROKEN (d): double_level(4);
}

fn example_result() {
    // .expect: fine when failure would be a bug or a dead end.
    let scale = parse_scale(" 3 ").expect("scale must be a number");
    println!("scale = {}", scale);

    // match: look at both cases.
    for text in ["4", "four"] {
        match parse_scale(text) {
            Ok(n) => println!("{:?} -> Ok({})", text, n),
            Err(e) => println!("{:?} -> Err: {}", text, e),
        }
    }
    // {:?} is the "debug" format: for text it adds the quotes. (Lesson r1_2.)
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write   fn green_level(w: bool, d: bool) -> u8
//   d held -> 255 (d wins over w); else w held -> 64; else 0.
//   Use if / else as an expression (no `return` needed). Then, in warmup_1, print the
//   four combinations (w, d) = (false, false), (true, false), (false, true), (true, true)
//   on one line, separated by spaces.
//   Expected:   0 64 255 255

fn warmup_1() {
    // your println! goes here
}

// TODO(you) W2: write   fn pixel_count(width: u32, height: u32) -> u32
//   and in warmup_2 print the result for 320 x 200.
//   Expected:   pixels: 64000

fn warmup_2() {
    // your println! goes here
}

fn main() {
    example_functions();
    example_result();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    larger(7, -3) = 7
//    10 is dark
//    100 is medium
//    250 is bright
//    x is not zero
//    scale = 3
//    "4" -> Ok(4)
//    "four" -> Err: invalid digit found in string
//    0 64 255 255
//    pixels: 64000
// =====================================================================================
