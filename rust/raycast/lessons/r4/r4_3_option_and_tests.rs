// =====================================================================================
//  LESSON R4.3: Option (a value that may be missing), and unit tests
//  Run it:        cargo run --example r4_3_option_and_tests
//  Run its tests: cargo test --example r4_3_option_and_tests
// =====================================================================================
//
//  A ray can leave the map without hitting anything. A map lookup can fall outside
//  the map. "There is no answer" is not an error, it is a normal result. This lesson
//  shows how Rust says it. (You met Option in passing: v.get(i) in r1_3, and
//  Option<(f64, f64)> in the R3 from_rows hint. Today it gets its own lesson.)
//
//  ---------------------------------------------------------------------------------
//  1. "MAYBE A VALUE": Option<T>
//  ---------------------------------------------------------------------------------
//
//      Python                          C                              Rust
//      -----------------------------   ----------------------------   ------------------------------
//      def find(v):                    int find(int *v, int n) {      fn find(v: &[i32]) -> Option<usize> {
//          for i, x in enumerate(v):     for (...) if (...) return i;      for (i, &x) in v.iter()...
//              if x < 0: return i        return -1;   // sentinel         { if x < 0 { return Some(i); } }
//          return None                 }                                None
//                                                                      }
//      r = find(v)                     int r = find(v, n);            let r = find(&v);
//      r + 1   # TypeError at run      r + 1;   // 0 if r was -1!      r + 1   // COMPILE ERROR
//
//  Option is an enum (r3_1) with two variants:
//
//      enum Option<T> { Some(T), None }
//
//  `Some(5)` holds a value, `None` holds nothing. It is in the prelude: no import,
//  no `Option::` prefix needed. The point: an Option<i32> is NOT an i32. You cannot
//  use it as one until you have looked inside, so you cannot forget the "not found"
//  case. In C the sentinel (-1, NULL) is just a normal int or pointer: forget the
//  check and the bug runs silently. That is why cast_ray returns Option<Hit> and not a
//  Hit with `dist = -1.0`.
//
//  Looking inside, from most to least common in this course:
//
//      match r { Some(v) => ..., None => ... }       both cases spelled out (r3_1)
//      if let Some(v) = r { ... }                    only the Some case matters (r3_1)
//      let Some(v) = r else { return ...; };         bail out on None (r3_1)
//      r.unwrap_or(default)                          the value, or this default
//      r.is_some() / r.is_none()                     just a bool
//      r?                                            inside a function that returns Option:
//                                                    on None, return None right here
//      r.unwrap()                                    the value, or PANIC on None
//      r.expect("why it can't be None")              same, with your message
//
//  Use `unwrap` only where None is a bug (tests, or after a check that proves Some).
//  In game code you will use `match`, `if let`, `unwrap_or` and `?`.
//
//  Where Options come from: slices and Vecs have `.get(i)`, which returns
//  Option<&T> (None when i is out of range) where `v[i]` would panic. The reference
//  inside is awkward; `.copied()` turns Option<&u8> into Option<u8> for Copy types.
//
//  ---------------------------------------------------------------------------------
//  2. UNIT TESTS: #[test] FUNCTIONS IN THE SAME FILE
//  ---------------------------------------------------------------------------------
//
//  You have been running tests since R0. Now you WRITE them (TODO-7).
//
//      #[cfg(test)]                 // this module only exists for `cargo test`
//      mod tests {
//          use super::*;            // see everything of the parent file, private items too
//
//          #[test]                  // a test is a function without arguments with this mark
//          fn halves() {
//              assert_eq!(safe_div(6, 3), Some(2));     // fails the test if left != right
//          }
//      }
//
//  A test PASSES if it returns normally and FAILS if it panics. The checks:
//
//      assert!(cond)                      assert!(x > 0, "x was {x}")     // message after
//      assert_eq!(left, right)            assert_ne!(left, right)
//
//  assert_eq! needs `Debug` (to print both sides) and `PartialEq` on the type: the
//  derives from r3_2. For floats write  assert!(close(a, b))  (r4_1), unless the value
//  is exact (0.5, 2.75, ...).
//  A test that SHOULD panic: put  #[should_panic(expected = "part of the message")]
//  under #[test].
//
//  Running:
//      cargo test                         every test
//      cargo test safe_div                only tests with "safe_div" in their name
//      cargo test -- --nocapture          let println! in tests print (hidden by default)
//      cargo test --example NAME          the tests inside a lesson program (this file)
//
//  Python: pytest finds `def test_...`. C: you had assert() and your own main. Rust:
//  the #[test] mark, built into cargo, in the same file as the code.
//
//  ---------------------------------------------------------------------------------
//  3. THE MISTAKES YOU WILL MEET (real messages, trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) Using an Option as if it were the value:   let n: i32 = safe_div(6, 3);
//          error[E0308]: mismatched types
//            |     let n: i32 = safe_div(6, 3);
//            |            ---   ^^^^^^^^^^^^^^ expected `i32`, found `Option<i32>`
//          help: consider using `Option::expect` to unwrap the `Option<i32>` value,
//                panicking if the value is an `Option::None`
//      (Read the help: it offers the lazy fix. Think before taking it: what should
//      happen on None?) Arithmetic gives a similar wall:  safe_div(6, 3) + 1
//          error[E0369]: cannot add `{integer}` to `Option<i32>`
//  (b) The lazy fix when the value IS None:   safe_div(1, 0).unwrap()
//          thread 'main' panicked at ...:
//          called `Option::unwrap()` on a `None` value
//      A runtime crash with no hint about why. That is why game code avoids unwrap.
//  (c) A test module without `use super::*;`:
//          error[E0425]: cannot find function `safe_div` in this scope
//            |     fn t() { assert_eq!(safe_div(6, 3), Some(2)); }
//            |                         ^^^^^^^^ not found in this scope
//          help: consider importing this function:  use crate::safe_div;
//  (d) A test function WITHOUT #[test]: it compiles, and it is silently NOT run. The
//      only trace is "running 2 tests" when you wrote 3, and often a warning:
//          warning: function `forgot_attribute` is never used
//      If your new test "passes" suspiciously fast, check that the count went up.
//  (e) A match that forgets None:   match r { Some(v) => ... }
//          error[E0004]: non-exhaustive patterns: `None` not covered
//      (the same compiler check as r3_1 (a).)
//  (f) `?` in a function that does not return Option or Result:
//          error[E0277]: the `?` operator can only be used in a function that returns
//          `Result` or `Option` (or another type that implements `FromResidual`)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// Index of the first negative number, or None.
fn find_first_negative(v: &[i32]) -> Option<usize> {
    for (i, &x) in v.iter().enumerate() {
        if x < 0 {
            return Some(i);
        }
    }
    None
}

// Integer division that says "no answer" instead of crashing on 0.
fn safe_div(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

// `?` : if the thing before it is None, this function returns None at once.
fn first_two_sum(v: &[i32]) -> Option<i32> {
    let a = v.first()?; // v.first() is Option<&i32>, the item 0; `?` gives the &i32 or returns None
    let b = v.get(1)?;
    Some(a + b)
}

// A bounds-safe read, the idea behind Map::get: negative or too large -> None.
fn byte_at(row: &[u8], i: i32) -> Option<u8> {
    if i < 0 {
        return None; // check the sign while it is still an i32 (`-1 as usize` is huge)
    }
    row.get(i as usize).copied()
}

fn example_options() {
    let v = [4, 7, -2, 9];
    println!("first negative: {:?} / {:?}", find_first_negative(&v), find_first_negative(&[1, 2]));
    println!("6 / 3 = {:?}, 1 / 0 = {:?}", safe_div(6, 3), safe_div(1, 0));

    // match: both cases
    match safe_div(7, 2) {
        Some(q) => println!("7 / 2 = {q}"),
        None => println!("cannot divide"),
    }
    // if let: only the Some case
    if let Some(i) = find_first_negative(&v) {
        println!("negative at index {i}");
    }
    // unwrap_or: a default for None, one line
    println!("sum {:?} / {:?}", first_two_sum(&v), first_two_sum(&[5]));
    println!("1 / 0 or -1: {}", safe_div(1, 0).unwrap_or(-1));

    let row = b"#.P";
    // (35 is the ASCII number of '#', r3_2)
    println!("bytes: {:?} {:?} {:?}", byte_at(row, 0), byte_at(row, 3), byte_at(row, -1));
    // The "outside is a wall" trick of the map, in one line:
    println!("outside reads as: {}", byte_at(row, 99).unwrap_or(b'#') as char);

    // BROKEN (a): let n: i32 = safe_div(6, 3);
    // BROKEN (b): println!("{}", safe_div(1, 0).unwrap());
    // BROKEN (c): match safe_div(7, 2) { Some(q) => println!("{q}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_evenly() {
        assert_eq!(safe_div(6, 3), Some(2));
    }

    #[test]
    fn truncates() {
        assert_eq!(safe_div(7, 2), Some(3));
    }

    #[test]
    fn zero_divisor_is_none() {
        assert_eq!(safe_div(1, 0), None);
    }
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write the body of
//     fn first_wall(row: &[u8]) -> Option<usize>
//   the index of the first b'#' in the row, or None if there is none.
//   (Copy the shape of find_first_negative.) The stub below panics until you do.
//   Expected:   Some(2)
//               None

fn first_wall(_row: &[u8]) -> Option<usize> {
    todo!("W1")
}

fn warmup_1() {
    println!("{:?}", first_wall(b"..#.#"));
    println!("{:?}", first_wall(b"...."));
}

// TODO(you) W2: write three tests in the module below, one #[test] each:
//     finds_wall          first_wall(b"..#.#") is Some(2)
//     none_when_no_wall   first_wall(b"....") is None
//     empty_row_is_none   first_wall(b"") is None
//   Then run:  cargo test --example r4_3_option_and_tests
//   Expected:  test result: ok. 6 passed   (your 3 plus the 3 above)
//   Then BREAK first_wall on purpose (return Some(0) always) and see which test fails
//   and how the message reads. Undo it.

#[cfg(test)]
mod warmup_tests {
    #[allow(unused_imports)]
    use super::*;
}

fn main() {
    example_options();
    warmup_1();
}

// =====================================================================================
//  EXPECTED OUTPUT of `cargo run` (after W1)
//
//    first negative: Some(2) / None
//    6 / 3 = Some(2), 1 / 0 = None
//    7 / 2 = 3
//    negative at index 2
//    sum Some(11) / None
//    1 / 0 or -1: -1
//    bytes: Some(35) None None
//    outside reads as: #
//    Some(2)
//    None
// =====================================================================================
