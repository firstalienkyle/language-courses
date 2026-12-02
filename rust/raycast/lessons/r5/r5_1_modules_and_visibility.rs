// =====================================================================================
//  LESSON R5.1: modules and visibility (mod, use, pub, pub(crate), private fields)
//  Run it: cargo run --example r5_1_modules_and_visibility
// =====================================================================================
//
//  Your main.rs is now about 1000 lines. In C you solved this in M4: you split the game
//  into .c files, and each .h file listed what the others may use (lesson m4_*, "headers
//  and static"). Nothing about WHY you split is new. Rust has the same two needs:
//  "put code in several files" and "say what is public". What differs is HOW.
//
//  ---------------------------------------------------------------------------------
//  1. THE SAME IDEAS, THREE LANGUAGES
//  ---------------------------------------------------------------------------------
//
//      idea               Python              C (M4)                  Rust
//      -----------------  ------------------  ----------------------  -------------------------
//      one file = one     draw.py             draw.c + draw.h         draw.rs   (ONE file)
//        unit
//      tell the build     (nothing: found     add draw.c to the       `mod draw;`  in lib.rs
//        about the file     by `import`)        Makefile / command
//      use it elsewhere   import draw         #include "draw.h"       use crate::draw::rgb;
//      private by         no: all public,     `static` = private      EVERYTHING is private
//        default?           `_name` is a hint   to the .c file          unless you write `pub`
//      the public list    (nothing)           the .h file             the `pub` keywords
//                                                                     themselves (no headers)
//      include guards     (nothing)           #ifndef DRAW_H ...      not needed
//
//  Three differences matter:
//   - NO HEADERS. The `pub` keyword on the item IS the declaration. One file to edit.
//   - PRIVATE IS THE DEFAULT (the opposite of C functions, which are public unless
//     `static`). You open things up on purpose.
//   - THE COMPILER ENFORCES IT. In Python `_name` is a hint. In C a missing `static`
//     leaks silently. In Rust a private item used from outside is a compile ERROR.
//
//  ---------------------------------------------------------------------------------
//  2. `mod` AND FILES
//  ---------------------------------------------------------------------------------
//
//  A MODULE is a named box of items (functions, types, constants). It can be written
//  inline, or live in its own file:
//
//      mod geometry { ... }      inline: the code is right here   (this lesson uses it,
//                                because a lesson program is ONE file)
//      mod draw;                 the code is in the file draw.rs, next to this one
//      mod render;               the code is in render.rs ... and render.rs may say
//          (in render.rs)        `pub mod minimap;`, whose code is in render/minimap.rs.
//                                A module with children keeps its own file (render.rs)
//                                and the children go in a folder of the same name.
//
//  `mod draw;` is the line that ADDS the file to the build (what you did in the C
//  Makefile). A .rs file that no `mod` line mentions is ignored by cargo, silently.
//  The R0 guide told you the same for `mod window;`.
//
//  The modules form a TREE. The top of the tree is the CRATE ROOT: main.rs for a
//  program, lib.rs for a library. Path words:
//
//      crate::draw::rgb      from the root of THIS crate, down.  Works anywhere in it.
//      super::helper         one level UP (the parent module).
//      self::inner::f        from the module I am in (rarely needed).
//
//  `use` brings a path into scope, so you can write the short name:
//
//      use crate::draw::rgb;              then  rgb(1, 2, 3)
//      use crate::draw::{rgb, clear};     several at once
//      use crate::draw::rgb as to_u32;    a different local name
//      use crate::draw::*;                everything public (a "glob"; keep it for tests)
//
//  A `use` is only a shortcut for the reader and the compiler. It does not copy
//  anything, and it does not make anything accessible that was not already.
//
//  ---------------------------------------------------------------------------------
//  3. WHO CAN SEE WHAT
//  ---------------------------------------------------------------------------------
//
//      (nothing)       private: visible in this module and its CHILD modules
//      pub(crate)      visible anywhere in this crate, invisible to other crates
//      pub             visible to everybody who can reach the module
//
//  `pub(crate)` has no C or Python twin. A C function is either `static` (one file)
//  or public to the whole program. Rust adds the middle step: "my whole library may
//  use it, the program that uses my library may not". It is the right level for
//  helpers like `clip_span`.
//
//  STRUCT FIELDS have their own `pub`, separate from the struct's:
//
//      pub struct Point { pub x: i32, y: i32 }      anyone can read and write x; only the
//                                                   module itself can touch y
//
//  A private field has two consequences. Outside code cannot read it, so you add a
//  GETTER (`pub fn y(&self) -> i32`). And it cannot build the struct with `Point { .. }`
//  either (a struct literal names every field), so you add a CONSTRUCTOR
//  (`pub fn new`). That is a good thing: the module keeps control over valid values.
//  (C had the same trick: an opaque `struct Map;` in the .h, the fields in the .c.)
//
//  CRATES. A cargo package can hold a LIBRARY crate (lib.rs) and a BINARY crate (main.rs).
//  They are two separate compilations. The binary uses the library like any other
//  crate (`use raycast::game::Game;`) and sees ONLY `pub` items. That is what makes
//  `pub(crate)` real: your lib.rs code sees it, your main.rs does not. In this
//  lesson everything is one crate, so the demos use modules instead.
//
//  ---------------------------------------------------------------------------------
//  4. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) Using a private function from outside its module:
//          let a = geometry::helper();
//      error[E0603]: function `helper` is private
//        |     let a = geometry::helper();
//        |                       ^^^^^^ private function
//      note: the function `helper` is defined here
//      Fix: add `pub` (or `pub(crate)`) if outsiders really need it; if not, call a
//      public function that uses it.
//
//  (b) Reading a private field:
//          let b = p.y;
//      error[E0616]: field `y` of struct `Point` is private
//        |     let b = p.y;
//        |               ^ private field
//      help: a method `y` also exists, call it with parentheses
//      Fix: use the getter `p.y()`. (If there is no getter and it should be readable,
//      write one. Do not just make the field `pub` "to make it compile".)
//
//  (c) Building a struct with a private field from outside:
//          let q = geometry::Point { x: 1, y: 2 };
//      error[E0451]: field `y` of struct `Point` is private
//        |     let q = geometry::Point { x: 1, y: 2 };
//        |                                     ^ private field
//      Fix: use the constructor, `geometry::Point::new(1, 2)`.
//
//  (d) Forgetting the `use` (or a typo in a path):
//          let t = double(2);
//      error[E0425]: cannot find function `double` in this scope
//      help: consider importing this function
//        |  1 + use crate::geometry::double;
//          let r = geometri::double(3);
//      error[E0433]: cannot find module or crate `geometri` in this scope
//      help: there is a crate or module with a similar name
//        |  15 + let r = geometry::double(3);
//      Fix: copy the suggested `use` line, or fix the spelling. The compiler is usually
//      right about which `use` you want.
//
//  (e) A `mod name;` line without the file:
//      error[E0583]: file not found for module `missing`
//        = help: to create the module `missing`, create file "src/missing.rs" or
//                "src/missing/mod.rs"
//      Fix: create the file (for a child of render.rs: render/minimap.rs).
//
//  Every `BROKEN` line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// ---- Worked example: a module with a public face and a private inside ----------------
mod geometry {
    // `pub` on the struct, `pub` on x, NOT on y.
    #[derive(Debug)]
    pub struct Point {
        pub x: i32,
        y: i32,
    }

    impl Point {
        // The constructor: the only way for outsiders to make a Point.
        pub fn new(x: i32, y: i32) -> Point {
            Point { x, y }
        }

        // The getter for the private field.
        pub fn y(&self) -> i32 {
            self.y
        }
    }

    // Private: only `geometry` and its children can call it.
    fn helper() -> i32 {
        7
    }

    pub fn double(v: i32) -> i32 {
        v * 2 + helper() - 7 // uses the private helper: allowed, we are inside
    }

    // Visible in the whole crate, but (in a library) not to a program that uses it.
    pub(crate) fn area(w: i32, h: i32) -> i32 {
        w * h
    }

    // A CHILD module. It sees the private items of its parent through `super::`.
    pub mod shapes {
        pub fn square_area(side: i32) -> i32 {
            // super::area is pub(crate), super::helper is private: both reachable
            // from a child.
            super::area(side, side) + super::helper() - 7
        }
    }
}

// A `use` makes the short name available. `as` renames.
use geometry::Point;
use geometry::shapes::square_area as sq;

fn example_modules() {
    // Full path: no `use` needed.
    println!("double(21) = {}", geometry::double(21));

    // Through the `use` lines above.
    let p = Point::new(3, 4);
    println!("p = {:?}, x = {}, y = {}", p, p.x, p.y());
    println!("square 5 -> area {}", sq(5));

    // `p.x` works: x is pub. `p.y` would not: y is private.

    // BROKEN (a): add  let a = geometry::helper();
    // BROKEN (b): add  let b = p.y;              (try p.y() after reading the message)
    // BROKEN (c): add  let q = geometry::Point { x: 1, y: 2 };
    // BROKEN (d): add  let t = double(2);        (then: let r = geometri::double(3);)
    // BROKEN (e): add, at the top level of this file:  mod missing;
}

// ---- Your turn -------------------------------------------------------------------------

// W1: a module with a public function and a private helper.
mod temperature {
    // The private helper: nobody outside `temperature` may call it.
    fn ratio() -> f64 {
        1.8
    }

    // TODO(you) W1: replace the todo!() by one line: Celsius to Fahrenheit,
    //   c * ratio() + 32.0
    //   Then remove the `//` from the lines in warmup_1, and run.
    //   Expected:   20 C = 68 F
    //   Then add the BROKEN line there (calling temperature::ratio()) and read E0603.
    //   Remove it again.
    pub fn to_fahrenheit(_c: f64) -> f64 {
        todo!("W1")
    }
}

// W2: a struct with a private field.
mod sensor {
    pub struct Thermometer {
        reading: f64,
    }

    // TODO(you) W2: inside an `impl Thermometer { ... }` block here, write
    //     pub fn new(reading: f64) -> Thermometer       (builds it)
    //     pub fn reading(&self) -> f64                  (the getter)
    //   Then remove the `//` from the lines in warmup_2, and run.
    //   Expected:   reading 21.5
    //   Then add  let t2 = sensor::Thermometer { reading: 1.0 };  in warmup_2 and read
    //   E0451. Remove it again.
}

// Remove the `//` from the two lines below when W1 is done (the `use` goes with it).
// use temperature::to_fahrenheit;
fn warmup_1() {
    // println!("20 C = {} F", to_fahrenheit(20.0));
}

fn warmup_2() {
    // let t = sensor::Thermometer::new(21.5);
    // println!("reading {}", t.reading());
}

fn main() {
    example_modules();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    double(21) = 42
//    p = Point { x: 3, y: 4 }, x = 3, y = 4
//    square 5 -> area 25
//    20 C = 68 F
//    reading 21.5
//
//  Warnings you will see before the warm-ups are done ("function `ratio` is never
//  used", "function `to_fahrenheit` is never used", "struct `Thermometer` is never
//  constructed"): expected; they go away with W1/W2.
// =====================================================================================
