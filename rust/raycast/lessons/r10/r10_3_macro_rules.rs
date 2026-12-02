// =====================================================================================
//  LESSON R10.3: `macro_rules!`: code that writes code
//  Run it:  cargo run --example r10_3_macro_rules
// =====================================================================================
//
//  In r10_2 every message shape needed its own helper, with its own `transmute`
//  written out. A call can have 0, 1, 2, ... arguments of any types, so there would be
//  dozens of helpers. A FUNCTION cannot fix that, because the TYPES change from call to
//  call, and types are not values. A MACRO can: it receives pieces of source code and
//  writes new source code. In TODO-1 you write `msg_send!`, in about ten lines.
//
//  Not repeated: `fn`, expressions, function-pointer types (r10_2), `as` (R1), modules
//  and `pub(crate)` (R5).
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python                  C                              Rust
//      ----------------------  -----------------------------  ------------------------------------
//      def square(x):          #define SQUARE(x) x*x          macro_rules! square {
//          return x * x                                           ($x:expr) => { $x * $x };
//                                                             }
//      square(1 + 2) -> 9      SQUARE(1 + 2) -> 1+2*1+2 -> 5  square!(1 + 2) -> 9
//      (no macros: a        `#define` is TEXT substitution.   `macro_rules!` works on parsed pieces
//       function is it)     The preprocessor does not know    of code (token trees). `$x:expr`
//                           what an expression is.            means "one whole expression".
//
//      In C you repair it with brackets, `((x)*(x))`, everywhere, and still `SQUARE(i++)`
//      runs `i++` twice. In Rust `$x:expr` is one unit, and hygiene (below) keeps names
//      apart.
//
//  ---------------------------------------------------------------------------------
//  2. THE NEW IDEAS
//  ---------------------------------------------------------------------------------
//
//  (a) THE SHAPE. A macro is a list of RULES: a pattern, `=>`, an expansion.
//
//          macro_rules! name {
//              (pattern 1) => { expansion 1 };
//              (pattern 2) => { expansion 2 };
//          }
//
//      The call `name!(...)` is matched against the patterns from the top; the first one
//      that fits is used, and the call is REPLACED by its expansion before the compiler
//      checks types. In the pattern, `$x:expr` captures something and calls it `$x`; in
//      the expansion `$x` pastes it back. Anything else in the pattern (a comma, `=>`, a
//      keyword) must appear literally in the call.
//
//  (b) FRAGMENT KINDS (the word after the colon):
//          expr     an expression               3 + 4,  f(x),  "text"
//          ident    a name                      width,  my_fn
//          ty       a type                      i32,  Vec<u8>,  unsafe extern "C" fn(Id) -> Id
//          literal  a literal                   5,  "a",  c"b"
//          tt       one "token tree": a single token or one bracketed group: the
//                   catch-all, for macros that pass anything along
//
//  (c) REPETITION. `$( ... ),*` means "zero or more of this, separated by commas";
//      `$( ... ),+` one or more. The same shape in the expansion repeats the matching
//      captures. `$(,)?` is "an optional trailing comma".
//
//          ($($x:expr),*)   =>   [$( $x * 2 ),*]       // vec of doubles: one `* 2` per capture
//
//  (d) FOLLOW-SET RULES. After some fragments only a few tokens may follow, so that the
//      macro can never be ambiguous. After `expr`: only `=>`, `,` or `;`. After `ty`:
//      `=>`, `,`, `=`, `|`, `;`, `:`, `>`, `[`, `{`, `as`, `where`. After `ident`: ANYTHING.
//      That is why `msg_send!` takes its arguments as `name: Type` with the NAME an
//      `ident`: `$arg:ident : $ty:ty` is allowed, `$arg:expr : $ty:ty` is not (mistake
//      (2)). The price: arguments must be plain names, so you write `let frame = ...;`
//      first and then pass `frame: CGRect`.
//
//  (e) HYGIENE. A name the macro creates for itself (`tmp` in `double_it!` below) lives
//      in its own world: it cannot clash with a `tmp` in the code that calls the macro. A
//      C `#define` with a local variable has no such protection.
//
//  (f) USING A MACRO IN ANOTHER FILE. A macro can be used only BELOW its definition
//      (mistake (3)). To share it with other modules of the crate:
//
//          macro_rules! msg_send { ... }
//          pub(crate) use msg_send;       // now `use super::objc::msg_send;` works
//
//      And paths INSIDE the expansion must be absolute (`$crate::platform::objc::Id`,
//      where `$crate` is the root of the crate that DEFINES the macro), because the
//      expansion is pasted where the macro is CALLED, and the names there may differ.
//
//  (g) DEBUGGING: there is no compiler flag on stable Rust to print an expansion. Do
//      what you did in r10_2: WRITE THE EXPANSION BY HAND for one call, make that
//      compile, then turn what varies into fragments. The error messages point at the
//      macro call, and "no rules expected `,`" says which token did not fit.
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) A call that no pattern fits (BROKEN (1): `square!(1, 2)`):
//          error: no rules expected `,`
//           |  macro_rules! square { ($x:expr) => { $x * $x }; }
//           |  ------------------- when calling this macro
//           |  fn main() { println!("{}", square!(1, 2)); }
//           |                                     ^ no rules expected this token in macro call
//          note: while trying to match meta-variable `$x:expr`
//
//  (2) Breaking a follow-set rule (BROKEN (2): a macro with `$a:expr : $t:ty`):
//          error: `$a:expr` is followed by `:`, which is not allowed for `expr` fragments
//           |  macro_rules! typed { ($f:expr, $($a:expr : $t:ty),* => $r:ty) => { 0 }; }
//           |                                           ^ not allowed after `expr` fragments
//           = note: allowed there are: `=>`, `,` or `;`
//      Fix: make it `$a:ident : $t:ty`.
//
//  (3) Using a macro above its definition (BROKEN (3): move `square!` into `main` above
//      the `macro_rules!`; here it is in a small file where the call comes first):
//          error: cannot find macro `square` in this scope
//           |  fn main() { println!("{}", square!(3)); }
//           |                             ^^^^^^ consider moving the definition of `square` before this call
//          note: a macro with the same name exists, but it appears later
//
//  (4) Two repetitions that do not match, e.g. `pairs!(1, 2 ; 3)` for
//      `[$( ($a, $b) ),*]`:
//          error: meta-variable `a` repeats 2 times, but `b` repeats 1 time
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::cmp::max;

// ---- Worked example 1: your first macro, and the C trap ------------------------------------

macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

// BROKEN (3): copy this whole macro to the bottom of the file (below `main`) and run.

fn example_square() {
    // C: SQUARE(1 + 2) is 1 + 2 * 1 + 2 = 5. Here `$x` is ONE expression: 3 * 3.
    println!("square!(1 + 2) = {}", square!(1 + 2));
    // BROKEN (1): println!("{}", square!(1, 2));
}

// ---- Worked example 2: several rules, recursion, repetition ----------------------------------

// Rule 1: one value is its own maximum. Rule 2: the first value against the maximum of
// the rest (the macro calls itself on the rest). `$(,)?` allows `max_of!(1, 2,)`.
macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => { max($x, max_of!($($rest),+)) };
}

// One `* 2` for every captured expression, collected in an array.
macro_rules! doubled {
    ($($x:expr),*) => { [$( $x * 2 ),*] };
}

fn example_max_and_repeat() {
    // By hand, the second call is:  max(3, max(9, 4))
    println!("max_of!(3, 9, 4) = {}", max_of!(3, 9, 4));
    println!("doubled! = {:?}", doubled!(1, 2, 3));
}

// ---- Worked example 3: hygiene and sharing a macro with a module ---------------------------------

macro_rules! double_it {
    ($x:expr) => {{
        let tmp = 2; // the macro's own `tmp`
        $x * tmp
    }};
}

mod shapes {
    pub(crate) fn loud(text: &str) -> String {
        text.to_uppercase()
    }

    // `$crate` is the root of this crate, so the path works wherever the macro is called.
    macro_rules! shout {
        ($text:expr) => {
            $crate::shapes::loud($text)
        };
    }
    pub(crate) use shout; // (f): now other modules can `use shapes::shout;`
}
use shapes::shout;

fn example_hygiene() {
    let tmp = 10; // the caller's `tmp`: not touched by the macro's `tmp`
    println!("double_it!(tmp) = {}", double_it!(tmp)); // 20, not 4
    println!("shout! = {}", shout!("cocoa"));
}

// ---- Worked example 4: the shape of `msg_send!`, without Objective-C -----------------------------
//
// `typed_call!(add, a: i32, b: f64 => f64)` means: treat `add` as exactly `fn(i32, f64)
// -> f64`, then call it with `a` and `b`. The pattern is the one of `msg_send!`: a thing
// to call, then `name: Type` pairs, then `=> ReturnType`. (Written by hand, the expansion
// of the call above is:   { let f = add as fn(i32, f64) -> f64; f(a, b) }.)
fn double_add(a: i32, b: f64) -> f64 {
    a as f64 * 2.0 + b
}

macro_rules! typed_call_demo {
    ($f:expr $(, $arg:ident : $ty:ty)* => $ret:ty) => {{
        let f = $f as fn($($ty),*) -> $ret;
        f($($arg),*)
    }};
}

fn example_typed_call() {
    let a = 3;
    let b = 0.5;
    let r = typed_call_demo!(double_add, a: i32, b: f64 => f64);
    println!("double_add({a}, {b}) = {r}");
}

// ---- Your turn -------------------------------------------------------------------------------

// TODO(you) W1: write `min_of!`, the twin of `max_of!`. Put it ABOVE warmup_1 (a macro
//   works only below its definition): the same two rules, with `std::cmp::min` instead of
//   `max`. Then in warmup_1 print `min_of!(8, 3, 5)`.
//   Expected:
//       min 3
//   (HINT, only if stuck: copy `max_of!` and change two words. Add `use std::cmp::min;`
//   at the top, or write `std::cmp::min` in the expansion.)
fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: finish `typed_call!`. The pattern is given: a function, then `name: Type`
//   pairs, then `=> ReturnType`. Write the EXPANSION so that
//   `typed_call!(add, a: i32, b: f64 => f64)` first turns `add` into the exact function
//   pointer type `fn(i32, f64) -> f64` with `as`, then calls it with `a` and `b`.
//   Do the expansion by hand for this one call first, then replace what varies by
//   `$( ... )*` repetitions. (Worked example 4, `typed_call_demo!`, is the same shape.
//   Read it first, then close your eyes to it and write yours from the by-hand version.)
//   Expected:
//       add(2, 0.5) = 2.5
//   (HINT 1, only if stuck: the type of the pointer is  fn($($ty),*) -> $ret.
//   HINT 2: the arguments are  f($($arg),*).
//   HINT 3: wrap the two statements in an extra pair of braces: `{{ ... }}`, so that the
//   macro is ONE expression and `let r = typed_call!(...);` works.)
macro_rules! typed_call {
    ($f:expr $(, $arg:ident : $ty:ty)* => $ret:ty) => {{
        // your expansion goes here (it must produce a value of type $ret).
        // The next two lines are a placeholder that keeps the compiler quiet: replace them.
        let _ = ($f $(, $arg)*);
        <$ret>::default()
    }};
}

fn add(a: i32, b: f64) -> f64 {
    a as f64 + b
}

fn warmup_2() {
    let a = 2;
    let b = 0.5;
    let result: f64 = typed_call!(add, a: i32, b: f64 => f64);
    println!("add({a}, {b}) = {result}");
}

fn main() {
    example_square();
    example_max_and_repeat();
    example_hygiene();
    example_typed_call();
    warmup_1();
    // Until W2 is done this prints  add(2, 0.5) = 0  (the placeholder value).
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    square!(1 + 2) = 9
//    max_of!(3, 9, 4) = 9
//    doubled! = [2, 4, 6]
//    double_it!(tmp) = 20
//    shout! = COCOA
//    double_add(3, 0.5) = 6.5
//    min 3
//    add(2, 0.5) = 2.5
//
//  Before the warm-ups: it builds with no warning, prints the first six lines and then
//  "add(2, 0.5) = 0" (the placeholder value of W2).
// =====================================================================================
