// =====================================================================================
//  LESSON R5.2: documentation (///, //!, doc tests), clippy and rustfmt
//  Run it:   cargo run --example r5_2_docs_clippy_fmt
//  Lint it:  cargo clippy --example r5_2_docs_clippy_fmt -- -D warnings
// =====================================================================================
//
//  Three tools that come with Rust and that every Rust project uses. In C you had
//  clang-format, -Wall -Wextra and AddressSanitizer (M2/M11) as separate things you
//  wired up yourself. Here they are one command each, and they know your project.
//
//  ---------------------------------------------------------------------------------
//  1. DOCUMENTATION COMMENTS
//  ---------------------------------------------------------------------------------
//
//      Python                       C                          Rust
//      ---------------------------  -------------------------  ---------------------------
//      def f(x):                    /* ... */ in the .h, or    /// documents the item
//          """Doc string."""        Doxygen (a separate        BELOW it (the next line)
//                                   tool, ///< and @param)     //! documents the item that
//                                                              CONTAINS it (a module or
//                                                              the crate: the first lines
//                                                              of the file)
//
//  Doc comments are Markdown. One short sentence first (it becomes the summary in the
//  lists), then more if it helps. Conventional sections, each a `# Heading`:
//
//      # Examples     code the reader can copy      (and cargo RUNS it: see below)
//      # Panics       when the function panics      (write it when it can)
//      # Errors       when it returns Err           (from R6 on)
//
//  The best doc says WHAT and (only if it is not obvious) WHY. A doc that repeats the
//  signature ("takes a u8 and returns a u32") is noise.
//
//  DOC TESTS. A fenced code block (three backticks) inside a `# Examples` section is a
//  real test: `cargo test --doc` compiles and runs it. Documentation that cannot go
//  out of date. Two limits:
//    - it only works for the LIBRARY crate (lib.rs). A lesson program like this file
//      is a binary, so its `///` blocks are not run. You write the real ones in R5,
//      TODO-5: on `rgb` and `Vec2::length` in your library.
//    - the test sees your code from OUTSIDE, as a user: `raycast::draw::rgb(..)`, and
//      only `pub` items. That makes it a free check of your public API.
//
//  `cargo doc --no-deps --open` builds the documentation of YOUR crate as web pages and
//  opens them (the same pages as doc.rust-lang.org, for your code). For a lesson file:
//      cargo doc --example r5_2_docs_clippy_fmt --document-private-items --no-deps --open
//  (--document-private-items: this file has only private items, and docs hide those.)
//
//  FORCING DOCS. At the top of lib.rs,   #![deny(missing_docs)]   turns every undocumented
//  `pub` item into a compile error. It is the same idea as `deny(unsafe_code)` from R0:
//  a rule of the project, enforced by the compiler.
//
//  ---------------------------------------------------------------------------------
//  2. CLIPPY: A SECOND OPINION ON YOUR CODE
//  ---------------------------------------------------------------------------------
//
//  The compiler checks that your code is CORRECT. `cargo clippy` checks that it is
//  GOOD: about 700 "lints" for code that works but is clumsy, slow, or usually a bug.
//  Each lint has a name and a LEVEL:
//
//      allow   silent        warn   a warning        deny   an error
//
//  `-D warnings` after `--` means "treat every warning as an error". We use it in this
//  course: the build is either clean or it is red, there is no "I'll fix the warnings
//  later".
//
//  How to read a clippy message: the first line says WHAT is wrong, the arrow shows
//  WHERE, `help:` shows what to write INSTEAD (often the exact code), and the URL links
//  to a page that explains the lint. Read the `help:`. 90 percent of the time it is
//  the fix.
//
//  `#[allow(clippy::lint_name)]` silences one lint on one item. Rarely justified: only
//  when clippy is wrong about your code AND you write a comment saying why. In this
//  course: never.
//
//  ---------------------------------------------------------------------------------
//  3. RUSTFMT: ONE FORMATTING FOR EVERYBODY
//  ---------------------------------------------------------------------------------
//
//  `cargo fmt` rewrites every file of the project to the standard layout (4 spaces,
//  line width 100, where the braces go). `cargo fmt --check` changes nothing and just
//  says whether any file would change (no output = already formatted). Nobody argues
//  about style in Rust: the tool decides, in every project, so you can read anybody's
//  code. (In C you picked a clang-format style file; here there is a default.)
//
//  ---------------------------------------------------------------------------------
//  4. MISTAKES, WITH THE REAL MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) A doc test whose example is wrong (here: 0xFF8801 instead of 0xFF8800):
//          ---- src/lib.rs - rgb (line 8) stdout ----
//          Test executable failed (exit status: 101).
//          assertion `left == right` failed
//            left: 16746496
//           right: 16746497
//      The test name carries the file and the LINE of the example. Fix the example (or
//      the code).
//
//  (b) An undocumented public item under #![deny(missing_docs)]:
//          error: missing documentation for a function
//            |  pub fn undocumented() {}
//            |  ^^^^^^^^^^^^^^^^^^^^^
//          note: the lint level is defined here:  #![deny(missing_docs)]
//      Fix: a `///` line above it. Constants, struct fields, enum variants and modules
//      ("missing documentation for a module") are items too.
//
//  (c) Three clippy lints you will meet in your own code:
//          error: the loop variable `i` is only used to index `v`
//            |  for i in 0..v.len() { t += v[i]; }
//          help: consider using an iterator:  for <item> in &v
//          (lint: needless_range_loop. Counting an index just to read v[i] is C style.)
//
//          error: manual `RangeInclusive::contains` implementation
//            |  f >= 0.0 && f <= 1.0
//          help: use: `(0.0..=1.0).contains(&f)`
//          (lint: manual_range_contains. Also for  x >= a && x < b : `(a..b).contains(&x)`.)
//
//          error: length comparison to zero
//            |  keys.len() == 0
//          help: using `is_empty` is clearer and more explicit: `keys.is_empty()`
//          (lint: len_zero.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// ---- Worked example 1: a documented function ------------------------------------------

/// Limits a number to the range 0 to 100, for use as a percentage.
///
/// Values below 0 give 0 and values above 100 give 100.
///
/// # Examples
///
/// ```
/// // In a library this block would be a real test. Here it is just the shape to copy.
/// assert_eq!(clamp_percent(150), 100);
/// assert_eq!(clamp_percent(-5), 0);
/// assert_eq!(clamp_percent(42), 42);
/// ```
fn clamp_percent(v: i32) -> u8 {
    v.clamp(0, 100) as u8
}

fn example_docs() {
    println!("clamp_percent(150) = {}", clamp_percent(150));
    println!("clamp_percent(-5) = {}", clamp_percent(-5));
    println!("clamp_percent(42) = {}", clamp_percent(42));
}

// ---- Worked example 2: the same three jobs, clippy-clean ------------------------------
// Each function below is the CLEAN form of one of the lints in section 4(c). Compare
// with the lint-triggering form in the comment under it.

fn sum_clean(v: &[i32]) -> i32 {
    let mut t = 0;
    for x in v {
        t += x;
    }
    t
    // linty:  for i in 0..v.len() { t += v[i]; }
}

fn is_fraction_clean(f: f64) -> bool {
    (0.0..=1.0).contains(&f)
    // linty:  f >= 0.0 && f <= 1.0
}

fn is_empty_clean(keys: &[u8]) -> bool {
    keys.is_empty()
    // linty:  keys.len() == 0
}

fn example_clean() {
    println!("sum_clean = {}", sum_clean(&[1, 2, 3]));
    println!("is_fraction_clean(0.5) = {}", is_fraction_clean(0.5));
    println!("is_empty_clean(&[]) = {}", is_empty_clean(&[]));
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: write a `///` doc comment for `average` (the function has none):
//   a one-line summary, then a `# Examples` section with a code block that uses it:
//       /// Returns the average of two numbers.
//       ///
//       /// # Examples
//       ///
//       /// ```
//       /// assert_eq!(average(2.0, 4.0), 3.0);
//       /// ```
//   Then run
//       cargo doc --example r5_2_docs_clippy_fmt --document-private-items --no-deps --open
//   and find `average` in the page: your example is shown there.
//   Expected output of the program:   average(2, 4) = 3
fn average(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

// TODO(you) W2: run
//       cargo clippy --example r5_2_docs_clippy_fmt -- -D warnings
//   It reports exactly three errors, one per function below. Fix each by following its
//   `help:` line (no #[allow]). The output of the program must stay the same.
//   Expected: clippy prints no error for this file (it may still say nothing at all).
//   Expected output:   total = 6
//                      in_unit(0.5) = true
//                      no_keys = true
fn total(v: &[i32]) -> i32 {
    let mut t = 0;
    for i in 0..v.len() {
        t += v[i];
    }
    t
}

fn in_unit(f: f64) -> bool {
    f >= 0.0 && f <= 1.0
}

fn no_keys(keys: &[u8]) -> bool {
    keys.len() == 0
}

// TODO(you) W3: this function is formatted badly on purpose. Run
//       rustfmt --edition 2024 lessons/r5/r5_2_docs_clippy_fmt.rs
//   (one file; `cargo fmt` would do the same to the whole project) and look at the file:
//   `shout` has changed. Then run
//       rustfmt --edition 2024 --check lessons/r5/r5_2_docs_clippy_fmt.rs
//   Expected: no output (nothing left to change).
//   Expected output of the program:   HELLO!
fn shout(word: &str) -> String {
let upper = word.to_uppercase();
    let mut s = String::new();
        s.push_str(&upper);
 s.push('!');
    s
}

fn main() {
    example_docs();
    example_clean();
    println!("average(2, 4) = {}", average(2.0, 4.0));
    println!("total = {}", total(&[1, 2, 3]));
    println!("in_unit(0.5) = {}", in_unit(0.5));
    println!("no_keys = {}", no_keys(&[]));
    println!("{}", shout("hello"));
}

// =====================================================================================
//  EXPECTED OUTPUT
//
//    clamp_percent(150) = 100
//    clamp_percent(-5) = 0
//    clamp_percent(42) = 42
//    sum_clean = 6
//    is_fraction_clean(0.5) = true
//    is_empty_clean(&[]) = true
//    average(2, 4) = 3
//    total = 6
//    in_unit(0.5) = true
//    no_keys = true
//    HELLO!
//
//  The program prints the same before and after the warm-ups: the warm-ups change how
//  the code LOOKS (docs, lints, layout), not what it does.
// =====================================================================================
