// =====================================================================================
//  LESSON R4.2: traits, and operators for your own types (Add, Sub, Mul, AddAssign)
//  Run it:  cargo run --example r4_2_traits_and_operators
// =====================================================================================
//
//  Until now the ray's position was a pair of f64 and every formula was written
//  twice: once for x, once for y. This step introduces `Vec2`, and then
//
//      let hit_point = origin + dir * dist;
//
//  just works. This lesson shows how a type gets `+` and `*`: with TRAITS.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT A TRAIT IS
//  ---------------------------------------------------------------------------------
//
//  A trait is a NAMED LIST OF METHODS that a type promises to have.
//
//      Python                               C                         Rust
//      ----------------------------------   -----------------------   ------------------------------
//      def __add__(self, other): ...        vec_add(a, b)             impl Add for Vec2 { fn add ... }
//      (a "magic method"; any class may     (no operators on your     (the compiler turns  a + b
//       define it, nobody checks the         own types; you call       into  Add::add(a, b) )
//       signature)                           a function)
//
//  `a + b` is NOT built into the language for your types. For numbers the standard
//  library has already written the impls. For Vec2 YOU write them. The operators
//  live in std::ops:
//
//      a + b    Add          fn add(self, rhs) -> Output
//      a - b    Sub          fn sub(self, rhs) -> Output
//      a * b    Mul          fn mul(self, rhs) -> Output
//      a += b   AddAssign    fn add_assign(&mut self, rhs)        (no return value)
//
//  The shape of an impl (read it slowly once; then it is copy and paste):
//
//      use std::ops::Add;
//
//      impl Add for Meters {              // "Meters can be added to Meters"
//          type Output = Meters;          // what `a + b` produces
//          fn add(self, rhs: Meters) -> Meters {
//              Meters(self.0 + rhs.0)
//          }
//      }
//
//  - `type Output` is part of the promise. The result of `+` need not be the same
//    type as the inputs (a Point minus a Point can be a Vector).
//  - `Add` with no `<...>` means `Add<Self>`: the right side is the same type.
//  - The RIGHT side may be a different type. `Mul<f64> for Meters` means
//    "Meters * f64 gives Meters": the angle brackets name the right-hand type:
//
//      impl Mul<f64> for Meters {
//          type Output = Meters;
//          fn mul(self, k: f64) -> Meters { Meters(self.0 * k) }
//      }
//
//    One type can have several `Mul` impls (Mul<f64>, Mul<Meters>, ...). The compiler
//    picks by the type on the right.
//  - `+=` is a SEPARATE trait. `a += b` does NOT use Add: write AddAssign if you want
//    it. It takes `&mut self` and returns nothing, because it changes `a` in place.
//
//  Operators take `self` BY VALUE: `a + b` moves a and b into `add`. For a type
//  that is `Copy` (the derive from r3_2) that costs nothing: a and b are copied and
//  you can still use them. For a non-Copy type, `a + b` USES UP a and b (mistake (b)
//  below). Vec2 is two f64s: always derive Copy for it.
//
//  A trait you define yourself (a preview of R7 and R8, where traits do much more):
//
//      trait Describe { fn describe(&self) -> String; }
//      impl Describe for Celsius { fn describe(&self) -> String { ... } }
//
//  Same idea as an interface in Java, or an abstract base class in Python. Each type
//  gives its own body. Calling `c.describe()` works once the impl exists.
//
//  ---------------------------------------------------------------------------------
//  2. THE MISTAKES YOU WILL MEET (real messages, trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) You used `+` and never wrote the impl:
//          error[E0369]: cannot add `Money` to `Money`
//            |     let c = a + b;
//            |             - ^ - Money
//            |             |
//            |             Money
//          note: an implementation of `Add` might be missing for `Money`
//            |  struct Money { cents: i64 }
//            |  ^^^^^^^^^^^^ must implement `Add`
//  (b) The impl exists, but the type is not Copy, and you used `a` again:
//          error[E0382]: borrow of moved value: `a`
//            |     let c = a + b;
//            |             ----- `a` moved due to usage in operator
//            |     println!("{:?} {:?}", c, a);
//            |                             ^ value borrowed here after move
//          note: calling this operator moves the left-hand side
//      Fix: #[derive(Clone, Copy)] on the type.
//  (c) The right-hand type does not match any impl:
//          (only `impl Mul<i64> for Money` exists)
//          error[E0308]: mismatched types
//            |     m * 2.5
//            |         ^^^ expected `i64`, found floating-point number
//          and with the numbers on the LEFT side:
//          error[E0277]: cannot multiply `{integer}` by `Money`
//            |     3 * m
//            |       ^ no implementation for `{integer} * Money`
//          `Money * i64` is NOT the same as `i64 * Money`. The impl is for the type on
//          the LEFT. (Vec2 will only have `Vec2 * f64`, so write `v * 2.0`, never `2.0 * v`.)
//  (d) You forgot `type Output`:
//          error[E0046]: not all trait items implemented, missing: `Output`
//            |  impl Add for Money { fn add(self, o: Money) -> Money { ... } }
//            |  ^^^^^^^^^^^^^^^^^^ missing `Output` in implementation
//          = help: implement the missing item: `type Output = /* Type */;`
//  (e) `+=` on a variable that is not `mut`:
//          error[E0596]: cannot borrow `a` as mutable, as it is not declared as mutable
//          help: consider changing this to be mutable:  let mut a = ...
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::ops::{Add, Mul, Sub};

// ---- Worked example 1: operators on a newtype (a struct with one unnamed field) -----
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters {
        Meters(self.0 + rhs.0)
    }
}

impl Sub for Meters {
    type Output = Meters;
    fn sub(self, rhs: Meters) -> Meters {
        Meters(self.0 - rhs.0)
    }
}

// The right-hand side is a plain f64 here: "Meters times a number".
impl Mul<f64> for Meters {
    type Output = Meters;
    fn mul(self, k: f64) -> Meters {
        Meters(self.0 * k)
    }
}

fn example_operators() {
    let a = Meters(2.5);
    let b = Meters(1.0);
    let sum = a + b;
    // a and b are Copy, so they are still usable after being "moved" into add.
    println!("{:?} + {:?} = {:?}", a, b, sum);
    println!("{:?} - {:?} = {:?}", a, b, a - b);
    println!("{:?} * 3.0 = {:?}", a, a * 3.0);
    // Operators chain, and * binds tighter than +, as for numbers:
    println!("a + b * 2.0 = {:?}", a + b * 2.0);

    // BROKEN (a): add  let c = a * b;      (there is no Mul<Meters>)  read the error
    // BROKEN (b): add  let d = 2.0 * a;    (the number is on the left)
    // BROKEN (c): delete `type Output = Meters;` in the Sub impl.
}

// ---- Worked example 2: a trait of your own ------------------------------------------
trait Describe {
    fn describe(&self) -> String;
}

struct Celsius(f64);

impl Describe for Celsius {
    fn describe(&self) -> String {
        if self.0 < 0.0 {
            format!("{} C: freezing", self.0)
        } else {
            format!("{} C", self.0)
        }
    }
}

impl Describe for Meters {
    fn describe(&self) -> String {
        format!("{} m", self.0)
    }
}

fn example_own_trait() {
    println!("{}", Celsius(-4.0).describe());
    println!("{}", Celsius(21.5).describe());
    println!("{}", Meters(2.5).describe());
}

// ---- Your turn ----------------------------------------------------------------------

// Money in cents. Derive Copy: operators take self by value.
// (cargo warns "never used" about Money until you do W1: that is expected.)
#[derive(Debug, Clone, Copy, PartialEq)]
struct Money {
    cents: i64,
}

impl Money {
    // 475 -> "EUR 4.75".   {:02} pads with a zero to two digits: 5 -> 05.
    fn show(self) -> String {
        format!("EUR {}.{:02}", self.cents / 100, self.cents % 100)
    }
}

// TODO(you) W1: below this comment write
//     impl Add for Money     (adds the cents)
//     impl AddAssign for Money     (needs `use std::ops::AddAssign;` at the top: add it)
//   Copy the shape of `impl Add for Meters` above. AddAssign:
//     fn add_assign(&mut self, rhs: Money)     no `type Output`, no return value
//   Then remove the `//` from the lines in warmup_1.
//   Expected:   EUR 3.50 + EUR 1.25 = EUR 4.75
//               wallet EUR 4.75
//
// TODO(you) W2: write  impl Mul<i64> for Money  (cents times a count). Then remove the
//   `//` from the lines in warmup_2.
//   Expected:   EUR 1.25 * 3 = EUR 3.75

fn warmup_1() {
    // let a = Money { cents: 350 };
    // let b = Money { cents: 125 };
    // println!("{} + {} = {}", a.show(), b.show(), (a + b).show());
    // let mut wallet = Money { cents: 0 };
    // wallet += a;
    // wallet += b;
    // println!("wallet {}", wallet.show());
}

fn warmup_2() {
    // let price = Money { cents: 125 };
    // println!("{} * 3 = {}", price.show(), (price * 3).show());
}

fn main() {
    example_operators();
    example_own_trait();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    Meters(2.5) + Meters(1.0) = Meters(3.5)
//    Meters(2.5) - Meters(1.0) = Meters(1.5)
//    Meters(2.5) * 3.0 = Meters(7.5)
//    a + b * 2.0 = Meters(4.5)
//    -4 C: freezing
//    21.5 C
//    2.5 m
//    EUR 3.50 + EUR 1.25 = EUR 4.75
//    wallet EUR 4.75
//    EUR 1.25 * 3 = EUR 3.75
// =====================================================================================
