// =====================================================================================
//  LESSON R7.2: writing your own Iterator, and generics (functions that work for many types)
//  Run it:  cargo run --example r7_2_iterator_trait_and_generics
// =====================================================================================
//
//  Two ideas, because the game needs both in the same step:
//    - TODO-4: the DDA loop becomes `RaySteps`, a struct that IMPLEMENTS Iterator, so
//      `take_while` and `find_map` (r7_1) work on rays for free.
//    - TODO-2 and TODO-5: `sample<T: Texture>` and `draw_textured_column<T: Texture>` work
//      for an Image, a TextureView and a Checker, with ONE definition each.
//  You know traits from r4_2 (`impl Add for Vec2`) and `impl Texture for ...` is the same
//  thing. What is new: a trait with an associated TYPE (Iterator), and traits used as
//  BOUNDS on a type parameter.
//
//  ---------------------------------------------------------------------------------
//  1. WRITING AN ITERATOR: a struct with a `next` method
//  ---------------------------------------------------------------------------------
//
//      Python                        C                             Rust
//      ----------------------------  ----------------------------  ----------------------------
//      class Countdown:              typedef struct { int n; }     struct Countdown { n: u32 }
//        def __init__(s, n): ...     Countdown;
//        def __iter__(s): return s   bool countdown_next(          impl Iterator for Countdown {
//        def __next__(s):                Countdown *c, int *out) {     type Item = u32;
//          if s.n == 0:                  if (c->n == 0) return false;  fn next(&mut self)
//              raise StopIteration       *out = c->n--;                    -> Option<u32> {
//          s.n -= 1; return s.n + 1      return true; }                   if self.n == 0 { None }
//      (or a generator with `yield`)   caller: while (countdown_next(    else { ...; Some(v) } } }
//                                          &c, &x)) { ... }
//
//  The loop state (the DDA's cell, `side_dist`, ...) lives in the STRUCT. Each call to
//  `next` does one step and returns `Some(item)`, or `None` when it is finished. That is
//  all. `type Item = u32;` names the type of the items. `&mut self` is needed because
//  every call changes the state.
//  Then you get ALL of r7_1's adaptors and consumers without writing them: `map`,
//  `filter`, `zip`, `take_while`, `find_map`, `collect`, `sum`, `count`, and `for`.
//  (Python's StopIteration exception is `None` here: no exception, just a value.)
//
//  ---------------------------------------------------------------------------------
//  2. GENERICS: one function, many types, checked at compile time
//  ---------------------------------------------------------------------------------
//
//      Python                      C                              Rust
//      --------------------------  -----------------------------  ---------------------------
//      def largest(v):             int largest_int(int *v, ...)   fn largest<T: PartialOrd + Copy>
//        best = v[0]               double largest_dbl(double *v,         (v: &[T]) -> T {
//        for x in v:                  ...)    (one copy per type,    let mut best = v[0];
//          if x > best: ...           by hand, or a macro,           for &x in v {
//        return best                  or void * and a callback     if x > best { best = x; } }
//      (duck typing: any type       (the compiler does not         best }
//       that has `>` works; a        check the types behind
//       wrong one fails at RUN       the void *)
//       time)
//
//  `<T: PartialOrd + Copy>` reads: "for any type T that can be compared with `>` AND is
//  cheap to copy". The part after the colon is the BOUND. Inside the function you may
//  only do what the bounds allow: `x > best` needs PartialOrd, `best = v[0]` needs Copy.
//  Without the bound the compiler refuses (mistake 1). It checks the CALLER too: a type
//  that lacks the bound is refused at the call (mistake 3), not at run time.
//
//  Three spellings of the same thing:
//
//      fn total<T: Shape>(shapes: &[T]) -> f64               bound after the name
//      fn total<T>(shapes: &[T]) -> f64 where T: Shape       `where`: easier to read when long
//      fn show(item: impl Display)                           `impl Trait` in a parameter:
//                                                            "some type that is Display"
//  `impl Iterator<Item = u32>` as a parameter type means "any iterator of u32s".
//
//  HOW FAST IS IT? The compiler makes one copy of the function for each type you call it
//  with (monomorphisation: largest::<i32>, largest::<f64>, largest::<char>). Each copy is
//  as fast as if you had written it by hand: no `void *`, no function-pointer call, no
//  run-time type check. The price: a little more machine code. This is why a generic
//  `sample<T: Texture>` costs nothing per pixel. (R8 shows the other way, `dyn Trait`:
//  one copy, a run-time lookup, and different types in one list.)
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (1) Using `>` on a type that has no bound:
//          fn largest<T>(v: &[T]) -> &T { ... if x > best { ... } ... }
//      error[E0369]: binary operation `>` cannot be applied to type `&T`
//        |     for x in v { if x > best { best = x; } }
//        |                     - ^ ---- &T
//        |                     |
//        |                     &T
//      help: consider restricting type parameter `T` with trait `PartialOrd`
//        | fn largest<T: std::cmp::PartialOrd>(v: &[T]) -> &T {
//      Fix: add the bound the `help:` line suggests.
//
//  (2) An `impl Iterator` without `next`:
//          impl Iterator for Count { type Item = u32; }
//      error[E0046]: not all trait items implemented, missing: `next`
//        |     impl Iterator for Count {
//        |     ^^^^^^^^^^^^^^^^^^^^^^^ missing `next` in implementation
//        = help: implement the missing item: `fn next(&mut self) -> Option<<Self as Iterator>::Item> { todo!() }`
//
//  (3) Calling a generic function with a type that lacks the bound:
//          struct Point { x: i32 }
//          largest(&[Point { x: 1 }, Point { x: 2 }]);
//      error[E0277]: can't compare `Point` with `Point`
//        |     largest(&p);
//        |     ------- ^^ no implementation for `Point < Point` and `Point > Point`
//        |     |
//        |     required by a bound introduced by this call
//        = help: the trait `PartialOrd` is not implemented for `Point`
//      note: required by a bound in `largest`
//      help: consider annotating `Point` with `#[derive(PartialOrd)]`
//      Fix: derive it (r3_2), or write the impl (r4_2).
//
//  (4) Mixing two types in a list of ONE type parameter (a preview of R8):
//          fn total<T: Shape>(v: &[T]) -> f64 { ... }
//          total(&[Square(1.0), Circle(1.0)]);
//      error[E0308]: mismatched types
//        |     total(&[a, b]);
//        |                  ^ expected `Square`, found `Circle`
//      `T` is ONE type per call, and an array has one element type. To mix shapes in one
//      list you need trait objects: `Vec<Box<dyn Shape>>`, which is R8.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::fmt::Display;

// ---- Worked example, part A: an Iterator ----------------------------------------------
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None // finished: `for`, `collect`, `sum` ... all stop here
        } else {
            let value = self.n;
            self.n -= 1; // the state changes: that is why it is `&mut self`
            Some(value)
        }
    }
}

// `impl Iterator<Item = u32>` as a PARAMETER type: any iterator that gives u32s.
fn sum_all(items: impl Iterator<Item = u32>) -> u32 {
    items.sum()
}

// ---- Worked example, part B: generics --------------------------------------------------
// Two bounds, joined with `+`. `Copy` lets us copy items out of the slice with `&x`.
fn largest<T: PartialOrd + Copy>(v: &[T]) -> T {
    let mut best = v[0];
    for &x in v {
        if x > best {
            best = x;
        }
    }
    best
}

// A generic function over YOUR trait. `where` is the same bound, written after the signature.
trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0 // pi rounded to 3: it keeps the output short
    }
}

fn total_area<T>(shapes: &[T]) -> f64
where
    T: Shape,
{
    shapes.iter().map(|s| s.area()).sum()
}

fn show(label: &str, item: impl Display) {
    println!("{label}: {item}");
}

fn example() {
    // A for loop calls `next` until it gives None.
    print!("countdown:");
    for n in (Countdown { n: 3 }) {
        print!(" {n}");
    }
    println!();
    // And every adaptor of r7_1 works on it, though we never wrote one.
    let threes: Vec<u32> = Countdown { n: 10 }.filter(|n| n % 3 == 0).collect();
    println!("multiples of 3 below 11: {threes:?}");
    println!("sum_all(Countdown {{ n: 4 }}) = {}", sum_all(Countdown { n: 4 }));
    println!("sum_all(1..=4) = {}", sum_all(1..=4)); // a range is an iterator of u32 too

    // The same `largest`, compiled once per type:
    show("largest of [3, 9, 2]", largest(&[3, 9, 2]));
    show("largest of [1.5, 0.2]", largest(&[1.5, 0.2]));
    show("largest of ['x', 'b']", largest(&['x', 'b']));
    println!(
        "total area of 2 squares: {:.1}",
        total_area(&[Square(2.0), Square(3.0)])
    );
    println!("area of a circle: {:.1}", total_area(&[Circle(1.0)]));

    // BROKEN (1): add the function below the example and read the error:
    //     fn largest_ref<T>(v: &[T]) -> &T {
    //         let mut best = &v[0];
    //         for x in v { if x > best { best = x; } }
    //         best
    //     }
    // BROKEN (2): add   struct Count { n: u32 }
    //                   impl Iterator for Count { type Item = u32; }
    // BROKEN (3): add   struct Point { x: i32 }   and call   largest(&[Point { x: 1 }]);
    //             (you get TWO E0277 errors: one for PartialOrd, one for Copy)
    // BROKEN (4): add   total_area(&[Square(1.0), Circle(1.0)]);
}

// ---- Your turn -------------------------------------------------------------------------

// A range with a step: pos, pos + step, pos + 2 * step, ... while pos < end.
struct Stride {
    pos: u32,
    end: u32,
    step: u32,
}

// TODO(you) W1: implement Iterator for Stride.
//   `type Item = u32;`. `next`: if `self.pos` has reached `self.end` return None; otherwise
//   remember `self.pos`, move `self.pos` forward by `self.step`, and return the
//   remembered value. (Same shape as Countdown.)
//   Then remove the `//` in warmup_1 and run.
//   Expected:
//       stride 0..10 by 3: 0 3 6 9
//       sum of squares: 126
//   (The second line uses adaptors you did NOT write: `map` and `sum`.)
//   (HINT, only if stuck: the order matters. Read pos, THEN add step, THEN return.)
impl Iterator for Stride {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!("W1")
    }
}

// TODO(you) W2: a generic counter.
//   How many items of `v` equal `x`? `T` needs `PartialEq` for `==`. Use a loop, or one
//   iterator chain (`filter` and `count`: compare `**item == *x`; see r7_1 mistake 2 for
//   why the references pile up). Then remove the `//` in warmup_2 and run.
//   Expected:
//       2 2
//   (the first number counts 1s in [1, 2, 1, 3], the second counts 'a's in ['a', 'b', 'a']).
//   Then, as an experiment: delete `: PartialEq` from the signature and read E0369.
fn count_equal<T: PartialEq>(_v: &[T], _x: &T) -> usize {
    todo!("W2")
}

fn warmup_1() {
    // print!("stride 0..10 by 3:");
    // for n in (Stride { pos: 0, end: 10, step: 3 }) {
    //     print!(" {n}");
    // }
    // println!();
    // let squares: u32 = Stride { pos: 0, end: 10, step: 3 }.map(|n| n * n).sum();
    // println!("sum of squares: {squares}");
}

fn warmup_2() {
    // println!("{} {}", count_equal(&[1, 2, 1, 3], &1), count_equal(&['a', 'b', 'a'], &'a'));
}

fn main() {
    example();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    countdown: 3 2 1
//    multiples of 3 below 11: [9, 6, 3]
//    sum_all(Countdown { n: 4 }) = 10
//    sum_all(1..=4) = 10
//    largest of [3, 9, 2]: 9
//    largest of [1.5, 0.2]: 1.5
//    largest of ['x', 'b']: x
//    total area of 2 squares: 13.0
//    area of a circle: 3.0
//    stride 0..10 by 3: 0 3 6 9
//    sum of squares: 126
//    2 2
//
//  Before the warm-ups: warnings "struct `Stride` is never constructed" and "function
//  `count_equal` is never used": expected. The program does not panic: the warm-up calls are
//  commented out.
// =====================================================================================
