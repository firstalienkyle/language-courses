// =====================================================================================
//  LESSON R2.1: structs and methods
//  Run it:  cargo run --example r2_1_structs_and_methods
// =====================================================================================
//
//  In R1 the square's position was a tuple (i32, i32), and you had to remember that .0
//  is x. The player needs a position AND an angle, so we give the pieces NAMES.
//
//  ---------------------------------------------------------------------------------
//  1. struct: NAMED FIELDS IN ONE VALUE
//  ---------------------------------------------------------------------------------
//
//      C                                  Python                          Rust
//      --------------------------------   -----------------------------   ---------------------------
//      struct Rect { double w, h; };      class Rect:                     struct Rect { w: f64, h: f64 }
//                                             def __init__(self, w, h):
//                                                 self.w = w; self.h = h
//      struct Rect r = { 2.0, 3.0 };      r = Rect(2.0, 3.0)              let r = Rect { w: 2.0, h: 3.0 };
//      r.w                                r.w                             r.w
//      double area(const Rect *r)         def area(self): ...             fn area(&self) -> f64
//      area(&r)                           r.area()                        r.area()
//
//  A Rust struct is a C struct: the fields sit one after the other in memory, no hidden
//  header, no garbage collector. A Python class is a dictionary of attributes; this is
//  not. Fields are PRIVATE to their module unless marked `pub` (R5); inside one file
//  you can see all of them.
//
//  Field-init shorthand: if a variable has the same name as the field, write it once:
//      let w = 2.0; let h = 3.0;
//      let r = Rect { w, h };            // the same as Rect { w: w, h: h }
//
//  ---------------------------------------------------------------------------------
//  2. impl: FUNCTIONS THAT BELONG TO THE TYPE
//  ---------------------------------------------------------------------------------
//
//  In C you write area(const Rect *r) next to the struct and pass a pointer. In Rust
//  those functions go inside an `impl Rect { ... }` block. Two kinds:
//
//    ASSOCIATED FUNCTION: no `self`. Called with ::   Rect::square(2.0)
//        Python's @classmethod / @staticmethod; C's "make_rect()" constructor.
//        There is no special constructor in Rust. By habit it is called `new`.
//    METHOD: first parameter is `self` in one of three forms. Called with a dot.
//
//        fn area(&self) -> f64       "I only LOOK at the Rect"     C: const Rect *r
//        fn scale(&mut self, k: f64) "I may CHANGE the Rect"       C: Rect *r
//        fn into_w(self) -> f64      "I TAKE the Rect away"        (rare; R2.2 explains)
//
//    `self` is the value the method was called on: r.scale(2.0) runs scale with
//    self = r. `Self` (capital) is shorthand for the type of the impl block: inside
//    impl Rect, `Self` means `Rect`.
//
//  r.scale(2.0) is sugar for Rect::scale(&mut r, 2.0). You will see that second form
//  in the compiler's messages.
//
//  WHICH self? Use &self if the method only reads, &mut self if it changes a field.
//  The compiler enforces it: a &self method cannot assign to a field. This is the same
//  idea as C's `const Rect *` versus `Rect *`, but checked and never optional.
//
//  ---------------------------------------------------------------------------------
//  3. #[derive(Debug)]: PRINTING A STRUCT
//  ---------------------------------------------------------------------------------
//
//  Put #[derive(Debug)] above a struct and println!("{:?}", r) prints
//  `Rect { w: 2.0, h: 3.0 }`; {:#?} prints it over several lines. The compiler writes
//  the printing code for you. That's all you need today: R3 explains derive.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Calling a &mut self method on a variable that is not `mut`:
//          error[E0596]: cannot borrow `r` as mutable, as it is not declared as mutable
//            |     r.scale(2.0);
//            |     ^ cannot borrow as mutable
//          help: consider changing this to be mutable
//            |     let mut r = Rect::square(2.0);
//            |         +++
//  (b) Forgetting a field:
//          error[E0063]: missing field `h` in initializer of `Rect`
//            |     let r = Rect { w: 2.0 };
//            |             ^^^^ missing `h`
//      Every field must get a value: there is no "uninitialised" (C would leave
//      garbage; Python would raise an error much later).
//  (c) Calling an associated function with a dot:
//          error[E0599]: no method named `square` found for struct `Rect` in the current scope
//            |     let q = r.square(2.0);
//            |               ^^^^^^ this is an associated function, not a method
//          help: use associated function syntax instead
//            |     let q = Rect::square(2.0);
//  (d) Printing with {:?} when there is no derive:
//          error[E0277]: `Rect` doesn't implement `Debug`
//            = help: the trait `Debug` is not implemented for `Rect`
//          help: consider annotating `Rect` with `#[derive(Debug)]`
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}

impl Rect {
    // Associated function: no self. Self is Rect here.
    fn square(side: f64) -> Self {
        Self { w: side, h: side } // field names and values differ: write both
    }

    // Method that reads.
    fn area(&self) -> f64 {
        self.w * self.h
    }

    // Method that changes. Needs `&mut self`.
    fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }
}

struct Counter {
    n: u32,
}

impl Counter {
    // Changes the field AND hands back a value.
    fn tick(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}

fn example_rect() {
    let mut r = Rect::square(2.0); // `mut`: we call scale below
    println!("area = {}", r.area());
    r.scale(3.0);
    println!("after scale(3.0): {:?}, area = {}", r, r.area());
    println!("{:#?}", r);

    // BROKEN (a): let fixed = Rect::square(1.0); fixed.scale(2.0);
    // BROKEN (b): let bad = Rect { w: 2.0 };
    // BROKEN (c): let q = r.square(2.0);
    // BROKEN (d): delete the line  #[derive(Debug)]  above struct Rect, then run.
}

fn example_counter() {
    let mut c = Counter { n: 0 };
    let first = c.tick();
    let second = c.tick();
    println!("ticks: {} then {}, n is now {}", first, second, c.n);
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write  struct Thermostat { target: f64 }  with two methods:
//     fn raise(&mut self, by: f64)       adds `by` to target
//     fn reading(&self) -> String        returns text like "target 21.5"  (format!, r1_2)
//   In warmup_1: make a Thermostat with target 20.0 (a struct literal), raise it by
//   1.5, and print reading().
//   Expected:   target 21.5

fn warmup_1() {}

// TODO(you) W2: add an associated function  fn new(t: f64) -> Thermostat  to the
//   Thermostat impl, and add #[derive(Debug)] above the struct. In warmup_2, build
//   one with Thermostat::new(18.0) and print it with {:?}.
//   Expected:   Thermostat { target: 18.0 }

fn warmup_2() {}

fn main() {
    example_rect();
    example_counter();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    area = 4
//    after scale(3.0): Rect { w: 6.0, h: 6.0 }, area = 36
//    Rect {
//        w: 6.0,
//        h: 6.0,
//    }
//    ticks: 1 then 2, n is now 2
//    target 21.5
//    Thermostat { target: 18.0 }
// =====================================================================================
