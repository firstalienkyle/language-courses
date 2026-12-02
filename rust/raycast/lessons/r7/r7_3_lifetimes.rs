// =====================================================================================
//  LESSON R7.3: lifetimes (how the compiler knows a borrow is still safe)
//  Run it:  cargo run --example r7_3_lifetimes
// =====================================================================================
//
//  `TextureView<'a>` in TODO-1 and `RaySteps<'a>` in TODO-4 both hold a REFERENCE inside
//  a struct. You have met borrowing (r2_2) and returning a borrow from a function (r6
//  TODO-4: `map_path_from_args(&[String]) -> Result<&str, _>`, with E0106 and E0515).
//  Today you learn what the `'a` in those types means, and when you must write it.
//
//  ---------------------------------------------------------------------------------
//  1. THE IDEA: a reference must not outlive the thing it points to
//  ---------------------------------------------------------------------------------
//
//      Python                       C                              Rust
//      ---------------------------  -----------------------------  ---------------------------
//      view = pixels[4:8]           uint32_t *view = buf + 4;      let view = &pixels[4..8];
//      (a COPY, or an object that   free(buf);                     drop(pixels);
//       keeps `pixels` alive: the   use(view);   // DANGLING:      use(view);
//       garbage collector does      // compiles, crashes later,    // does NOT compile:
//       the thinking)               // or worse: shows old data    // error[E0505] / E0597
//
//  In C a pointer into a buffer that is freed or realloc'ed is the classic dangling pointer
//  (C M4, M9). Python avoids it with a garbage collector. Rust avoids it AT COMPILE TIME:
//  every reference has a LIFETIME, the stretch of the program where it is valid, and the
//  compiler checks that a reference is never used outside the lifetime of its owner.
//  Nothing is checked or counted at run time: the whole thing disappears after compiling.
//
//  A lifetime parameter, written `'a` (an apostrophe and a name), NAMES a lifetime so a
//  signature can say how several references are related. It never changes how long
//  anything lives. It only TELLS the compiler a fact it cannot guess.
//
//      fn longest<'a>(a: &'a str, b: &'a str) -> &'a str
//
//  reads: "the result borrows from a and b, and is valid only while BOTH are". Without the
//  `'a`s the compiler cannot know whether the result comes from `a` or from `b`.
//
//  ---------------------------------------------------------------------------------
//  2. WHEN DO YOU HAVE TO WRITE IT? Less often than you think: "elision"
//  ---------------------------------------------------------------------------------
//
//  The compiler fills in the lifetimes for you by three rules:
//    1. every reference PARAMETER gets its own lifetime;
//    2. if there is exactly ONE input lifetime, the result gets it;
//    3. if one parameter is `&self` or `&mut self`, the result gets the lifetime of self.
//  So these need no annotation:
//      fn first_word(s: &str) -> &str                 (rule 2)
//      fn pixels(&self) -> &[u32]                     (rule 3)
//      fn path_from_args(args: &[String]) -> &str     (rule 2: R6's function)
//  and this one does, because two inputs and no self fit none of the rules:
//      fn longest(a: &str, b: &str) -> &str           error[E0106] (mistake 4)
//
//  And you must ALWAYS write it on a struct that holds a reference:
//
//      struct TextureView<'a> { pixels: &'a [u32] }      // "a TextureView borrows for 'a"
//      impl<'a> TextureView<'a> { ... }                  // 'a is declared after `impl`
//      fn view(&self) -> TextureView<'_>                 // '_ = "the lifetime elision would pick"
//
//  `'_` is "an anonymous lifetime": write it when the compiler can work it out and you
//  just need a placeholder. Read `TextureView<'_>` as "a view that borrows from something
//  I need not name". `'static` is the lifetime of the whole program: string literals
//  ("abc") have type `&'static str`, because their bytes are inside the executable.
//
//  A METHOD CAN RETURN A LONGER BORROW THAN `&self`:
//
//      impl<'a> Grid<'a> {
//          fn row(&self, y: usize) -> &'a [u8]      // 'a, NOT the lifetime of &self
//      }
//
//  `self` is only borrowed for a moment, but the DATA it points to (`cells: &'a [u8]`)
//  lives for 'a. Returning `&'a` says "this row stays valid even after the Grid value is
//  gone". That is how `TextureView::pixels` and `Image::tile_view` work. With the
//  elided form `-> &[u8]` the row would be tied to the borrow of `self`, and the compiler
//  would refuse to let you keep the row longer (the worked example shows both).
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (1) A reference field with no lifetime:
//          struct View { pixels: &[u32] }
//      error[E0106]: missing lifetime specifier
//        |     struct View { pixels: &[u32] }
//        |                           ^ expected named lifetime parameter
//      help: consider introducing a named lifetime parameter
//        | struct View<'a> { pixels: &'a [u32] }
//      Fix: do what the help line says. (You do this on purpose in the guide, step 2.)
//
//  (2) Keeping a view after its owner is gone:
//          let v;
//          {
//              let owner = vec![1u32, 2];
//              v = View { pixels: &owner };
//          }                                   // `owner` dies here
//          println!("{}", v.pixels[0]);        // v still points at it
//      error[E0597]: `owner` does not live long enough
//        |         let owner = vec![1u32, 2];
//        |             ----- binding `owner` declared here
//        |         v = View { pixels: &owner };
//        |                            ^^^^^^ borrowed value does not live long enough
//        |     }
//        |     - `owner` dropped here while still borrowed
//        |     println!("{}", v.pixels[0]);
//        |                    ----------- borrow later used here
//      Read it like a story: declared here, borrowed here, dropped here, used after.
//      In C this program compiles and reads freed memory. Fix: let `owner` live as long
//      as `v` (move its declaration out of the block).
//
//  (3) Returning a borrow of a local variable:
//          fn make(n: u32) -> &'static str {
//              let s = format!("ray {n}");
//              &s[..3]
//          }
//      error[E0515]: cannot return value referencing local variable `s`
//        |     &s[..3]
//        |     ^-^^^^^
//        |     ||
//        |     |`s` is borrowed here
//        |     returns a value referencing data owned by the current function
//      (Without the `'static` you would first get E0106, as in R6.) C: returning a pointer
//      to a local array. Fix: return an owned String instead.
//
//  (4) Two inputs, no self, a reference result:
//          fn longest(a: &str, b: &str) -> &str { ... }
//      error[E0106]: missing lifetime specifier
//        = help: this function's return type contains a borrowed value, but the signature
//                does not say whether it is borrowed from `a` or `b`
//      help: consider introducing a named lifetime parameter
//        | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
//
//  (5) Promising a longer lifetime than you have:
//          struct Img { pixels: Vec<u32> }
//          impl Img { fn view<'a>(&self) -> View<'a> { View { pixels: &self.pixels } } }
//      error: lifetime may not live long enough
//        |     fn view<'a>(&self) -> View<'a> { View { pixels: &self.pixels } }
//        |             --  -                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
//        |             |   let's call the lifetime of this reference `'1`
//        |             lifetime `'a` defined here
//        = method was supposed to return data with lifetime `'a` but it is returning
//          data with lifetime `'1`
//      An Img OWNS its pixels, so a view can live only as long as the borrow of the Img.
//      The right signature is `fn view(&self) -> View<'_>` (this is `Image::view`).
//      `'a` only works when the data comes from a reference that already has `'a`.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// ---- Worked example: a grid that BORROWS its cells -------------------------------------
// The data (a Vec<u8>) is owned by someone else. The Grid only looks at it: no copy.
struct Grid<'a> {
    cells: &'a [u8],
    width: usize,
}

impl<'a> Grid<'a> {
    // Returns `&'a [u8]`: the row is valid as long as the DATA is, not just as long as
    // this borrow of `self`.
    fn row(&self, y: usize) -> &'a [u8] {
        &self.cells[y * self.width..(y + 1) * self.width]
    }

    // For comparison: the elided signature. The result is tied to `&self` (rule 3).
    fn row_tied(&self, y: usize) -> &[u8] {
        &self.cells[y * self.width..(y + 1) * self.width]
    }

    fn rows(&self) -> usize {
        self.cells.len() / self.width
    }
}

// Two inputs: we must say how the result relates to them.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn example() {
    let data: Vec<u8> = vec![1, 2, 3, 4, 5, 6];

    // The row outlives the Grid value that produced it: fine, because `row` returns `&'a`.
    let second;
    {
        let grid = Grid {
            cells: &data,
            width: 3,
        };
        println!("grid: {} rows of {}", grid.rows(), grid.width);
        println!("row 0: {:?}", grid.row(0));
        println!("row 0, tied to the grid: {:?}", grid.row_tied(0)); // fine while `grid` lives
        second = grid.row(1);
    } // `grid` is gone; `data` is not, and `second` points into `data`.
    println!("second row, after the grid is gone: {second:?}");

    println!("longest: {}", longest("raycast", "ray"));

    // A string literal is `&'static str`: valid for the whole program.
    let literal: &'static str = "texture";
    println!("literal: {literal}");

    // BROKEN (1): add   struct View { pixels: &[u32] }   at the top level.
    // BROKEN (2): inside this function, add
    //       let grid2;
    //       { let local = vec![1u8, 2]; grid2 = Grid { cells: &local, width: 1 }; }
    //       println!("{}", grid2.rows());
    // BROKEN (3): add at the top level
    //       fn make(n: u32) -> &'static str { let s = format!("ray {n}"); &s[..3] }
    // BROKEN (4): in `longest`, delete the three `'a`s and the `<'a>`.
    // BROKEN (5): add at the top level
    //       struct View<'a> { pixels: &'a [u32] }
    //       struct Img { pixels: Vec<u32> }
    //       impl Img { fn view<'a>(&self) -> View<'a> { View { pixels: &self.pixels } } }
    // BROKEN (6): the elided `row_tied` ties the row to the Grid. Add, in this function:
    //       let tied;
    //       { let grid = Grid { cells: &data, width: 3 }; tied = grid.row_tied(1); }
    //       println!("{tied:?}");       // E0597: `grid` does not live long enough
}

// ---- Your turn -------------------------------------------------------------------------

// A line of text, borrowed from somewhere else.
struct Line<'a> {
    text: &'a str,
}

impl<'a> Line<'a> {
    // TODO(you) W1: the first word of the line (up to the first space, or the whole text
    //   if there is no space; an empty text gives ""). Return type `&'a str`: the word
    //   must stay valid after the Line value is gone (warmup_1 checks it: it drops the
    //   Line before printing the word).
    //   Then remove the `//` in warmup_1 and run.
    //   Expected:
    //       first word: ray
    //       empty: []
    //   (HINT, only if stuck: `split_whitespace()` gives an iterator over the words;
    //   `.next()` is an Option<&str>: use `unwrap_or("")`. Then, as an experiment, change
    //   the return type to `&str` and read error[E0597] in warmup_1: why does it fail?)
    fn first_word(&self) -> &'a str {
        todo!("W1")
    }
}

fn warmup_1() {
    // let text = String::from("ray tracing is fun");
    // let word;
    // {
    //     let line = Line { text: &text };
    //     word = line.first_word();
    // } // `line` is dropped here
    // println!("first word: {word}");
    // println!("empty: [{}]", Line { text: "" }.first_word());
}

// TODO(you) W2: fix a dangling borrow.
//   This is the E0597 program of mistake 2, with Line instead of View:
//
//       let line;
//       {
//           let owner = String::from("ray tracing");
//           line = Line { text: &owner };
//       }
//       println!("{}", line.first_word());
//
//   Step 1: paste it into warmup_2 (uncommented) and read the error. Which line is
//   "declared here", "borrowed here", "dropped here", "used later"?
//   Step 2: fix it WITHOUT changing the Line type: move `owner`'s declaration to before
//   the `{`, so that it lives longer than `line`. Run.
//   Expected:
//       ray
//   Step 3 (write one sentence in a comment): in C, what would the broken version have done?
fn warmup_2() {
    // your code goes here
}

fn main() {
    example();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    grid: 2 rows of 3
//    row 0: [1, 2, 3]
//    row 0, tied to the grid: [1, 2, 3]
//    second row, after the grid is gone: [4, 5, 6]
//    longest: raycast
//    literal: texture
//    first word: ray
//    empty: []
//    ray
//
//  Before the warm-ups: warnings "struct `Line` is never constructed" and "method
//  `first_word` is never used": expected. The program does not panic:
//  the warm-up calls are commented out.
// =====================================================================================
