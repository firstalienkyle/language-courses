// =====================================================================================
//  LESSON R3.2: arrays, byte strings, and #[derive]
//  Run it:  cargo run --example r3_2_const_arrays_and_derive
// =====================================================================================
//
//  Your map will be written in the source code as rows of characters, and the map
//  needs to compare tiles (`tile == Tile::Floor`) and copy one out of a Vec. This
//  lesson gives you the pieces: arrays, byte strings, and derive.
//
//  (`const` you know from r1_1: a typed, CAPITAL-named value pasted wherever it is
//  used, like C's #define but with a type. Today it holds an array.)
//
//  ---------------------------------------------------------------------------------
//  1. ARRAY [T; N] OR Vec<T>?
//  ---------------------------------------------------------------------------------
//
//      C                             Python                 Rust
//      ---------------------------   --------------------   -----------------------------
//      int a[4] = {1, 2, 3, 4};      a = [1, 2, 3, 4]       let a: [i32; 4] = [1, 2, 3, 4];
//      int z[5] = {0};               z = [0] * 5            let z = [0; 5];      // value; count
//      sizeof a / sizeof a[0]        len(a)                 a.len()
//      (malloc'd, grows by realloc)  list (always grows)    Vec<i32>: vec![1, 2, 3]  (r1_3)
//
//    [T; N]   N is part of the TYPE and must be known when compiling. [i32; 3] and
//             [i32; 4] are different types. It lives where you declare it (the stack,
//             or the program's read-only data for a `const`), never on the heap. It
//             cannot grow. Indexing past the end panics (r1_3).
//    Vec<T>   length known only when running; its items live on the heap; it can push.
//
//  Rule of thumb: the size is fixed and known (a 20 x 12 map written in the source)
//  -> array. Built or changed while running -> Vec. Functions that only read a list
//  take a SLICE, `&[T]` (r1_3), which accepts both: `&array` and `&vec` both work.
//
//  The length in `[0; N]` must be a constant, not a `let` variable:
//          error[E0435]: attempt to use a non-constant value in a constant
//            |     let a = [0u8; n];
//            |                    ^ non-constant value
//          help: consider using `const` instead of `let`
//
//  ---------------------------------------------------------------------------------
//  2. BYTE STRINGS: TEXT AS u8, LIKE C's char *
//  ---------------------------------------------------------------------------------
//
//      C                          Python                  Rust
//      ------------------------   ---------------------   ---------------------------
//      char c = '#';              c = ord('#')            let c: u8 = b'#';     // one byte
//      const char *s = "#.#";     s = b"#.#"              let s: &[u8; 3] = b"#.#";
//      s[1]                       s[1]  (an int)          s[1]                  // a u8
//
//    '#'   (no b)  is a `char`: a Unicode character, 4 bytes. NOT the same type as u8.
//    b'#'          is ONE byte, a u8 with the ASCII number of '#' (35).
//    b"#.#"        is a byte string: a reference to an array of u8, here a &[u8; 3].
//                  Only ASCII characters are allowed inside.
//
//  Comparing a byte with a char is an error:
//          error[E0308]: mismatched types
//            |     println!("{}", b == c);
//            |                    -    ^ expected `u8`, found `char`
//  Convert on purpose: `byte as char` (always fine for ASCII) or `c as u8`.
//
//  A MAP IN THE SOURCE CODE. Each row is a byte string; the whole map is an array of
//  rows. The rows are `&[u8]` (slices), NOT `&[u8; 3]`, because an array's length is
//  part of its type and we want one type for rows of any length:
//
//      const ROWS: [&[u8]; 3] = [
//          b"#.#",        // the compiler turns &[u8; 3] into &[u8] here
//          b"...",
//          b"#.#",
//      ];
//
//  Written WITHOUT the type, rows of different lengths are different types:
//          let rows = [b"###", b"##"];
//          error[E0308]: mismatched types
//            |     let rows = [b"###", b"##"];
//            |                         ^^^^^ expected an array with a size of 3, found one with a size of 2
//  With the `[&[u8]; 3]` annotation both rows are slices, and the compiler accepts
//  them. (Then YOUR code must check that every row has the same length. Task for
//  `from_rows`: a ragged map should panic with a clear message.)
//
//  Wrong length in the annotation is also an error:
//          let a: [u8; 3] = [1, 2];
//          error[E0308]: mismatched types
//            |     expected an array with a size of 3, found one with a size of 2
//
//  ---------------------------------------------------------------------------------
//  3. #[derive(...)]: LET THE COMPILER WRITE THE BORING CODE
//  ---------------------------------------------------------------------------------
//
//  A new struct or enum can do almost NOTHING by itself: you can't print it, copy it,
//  or compare it. You turn each ability on by putting a TRAIT name in `derive`. A trait
//  is a named ability (R4 shows how to write your own). Each one below is code the
//  compiler writes for you, field by field:
//
//      Debug       println!("{:?}", x) prints it         (r2_1)
//      Clone       x.clone() makes an independent copy, written out by you
//      Copy        the value is copied on `let b = a;` and when passed to a function,
//                  and `a` is STILL USABLE. No move (r2_2). Needs Clone too.
//      PartialEq   `a == b` and `a != b`
//      Eq          "== is a real equality" (every value equals itself). Free to add when
//                  PartialEq is there and no field is a float; some APIs ask for it.
//
//      #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//      enum Tile { Floor, Wall }
//
//  Copy is what C does for every struct and Python for ints: copying bytes. In Rust
//  it is opt-in, and only allowed if EVERY field is Copy. Numbers, bool, char, tuples
//  of those, and shared references `&T` are Copy. A Vec or String is NOT: it owns heap
//  memory, and two owners would free it twice (r0_4's Drop; the C double free).
//  So `Tile` may be Copy, but a `Map` that holds a `Vec<Tile>` may not.
//
//  WHY IT MATTERS: indexing a Vec gives the item in place, but `let t = tiles[0];`
//  tries to MOVE it out of the Vec, which would leave a hole. Allowed only for Copy.
//
//  ---------------------------------------------------------------------------------
//  4. THE MISTAKES YOU WILL MEET (real messages, trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) `==` on a type without PartialEq:
//          error[E0369]: binary operation `==` cannot be applied to type `Tile`
//            |     if t == Tile::Floor {
//            |        - ^^ ----------- Tile
//          note: an implementation of `PartialEq` might be missing for `Tile`
//          help: consider annotating `Tile` with `#[derive(PartialEq)]`
//  (b) Taking an item out of a Vec when it is not Copy:
//          error[E0507]: cannot move out of index of `Vec<Tile>`
//            |     let t = tiles[0];
//            |             ^^^^^^^^ move occurs because value has type `Tile`, which does not implement the `Copy` trait
//          help: consider borrowing here:  let t = &tiles[0];
//      Two fixes: derive Copy (then `tiles[0]` copies the tile), or borrow it with &.
//  (c) Copy on a type that owns heap memory:
//          error[E0204]: the trait `Copy` cannot be implemented for this type
//            |     #[derive(Clone, Copy)]
//            |                     ---- in this derive macro expansion
//            |     struct Bag { items: Vec<u8> }
//            |                  -------------- this field does not implement `Copy`
//  (d) Eq without PartialEq: error[E0277]: can't compare `S` with `S`
//          help: consider annotating `S` with `#[derive(PartialEq)]`
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// A tiny map: rows of bytes, like LEVEL1 will be.
const ROWS: [&[u8]; 3] = [b"#.#", b"...", b"#.#"];

fn example_rows() {
    println!("{} rows, the first has {} bytes", ROWS.len(), ROWS[0].len());
    for row in ROWS {
        // A row is a slice of numbers; `b as char` turns each into a character again.
        let mut line = String::new();
        for &b in row {
            line.push(b as char);
        }
        println!("{line}");
    }
    let walls = ROWS
        .iter()
        .map(|row| row.iter().filter(|&&b| b == b'#').count())
        .sum::<usize>();
    // (that `.iter().map().filter()` chain is R7: for now, read it as "count the b'#'")
    println!("{walls} wall bytes");
    println!("'#' is byte {}, '.' is byte {}", b'#', b'.');
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Cell {
    solid: bool,
}

fn example_derive() {
    let cells = vec![Cell { solid: true }, Cell { solid: false }];
    let first = cells[0]; // allowed: Cell is Copy, so this COPIES (no E0507)
    let again = cells[0]; // and cells[0] is still there
    println!("{:?} == {:?}? {}", first, again, first == again);
    println!("first == second? {}", first == cells[1]);
    println!("cells still has {} items", cells.len());

    // BROKEN (a): delete PartialEq from the derive above.
    // BROKEN (b): delete `Copy` (keep Clone) from the derive above.
    // BROKEN (c): add  #[derive(Clone, Copy)] struct Bag { items: Vec<u8> }
}

fn example_array_vs_vec() {
    let a = [7u8; 4]; // [T; N]: length 4, part of the type
    let mut v = vec![7u8; 4]; // Vec: length decided while running
    v.push(8);
    println!("array len {}, vec len {}", a.len(), v.len());
    let total = |s: &[u8]| s.iter().map(|&b| b as u32).sum::<u32>();
    println!("sum a = {}, sum v = {}", total(&a), total(&v)); // both lend a slice
    let sizes = (std::mem::size_of::<[u8; 4]>(), std::mem::size_of::<Vec<u8>>());
    println!("size of [u8; 4] = {} bytes, size of a Vec header = {} bytes", sizes.0, sizes.1);
    // BROKEN (e): let n = 4usize; let b = [0u8; n];
    // BROKEN (f): let c: [u8; 3] = [1, 2];
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write your own  const GARDEN: [&[u8]; 4]  of byte-string rows. All
//   rows have the same length (your choice). '*' is a flower and '.' is grass. The four
//   rows must hold 0, 2, 1 and 3 flowers, in this order.
//   In warmup_1, for each row print "row N: K flowers" (N counts from 1).
//   `for (i, row) in GARDEN.iter().enumerate()` gives you the index i and the row;
//   count K with an inner loop that tests `b == b'*'`.
//   Expected:
//       row 1: 0 flowers
//       row 2: 2 flowers
//       row 3: 1 flowers
//       row 4: 3 flowers

fn warmup_1() {}

// TODO(you) W2: here is a Coin (below). Do these in order:
//   1. In warmup_2 build
//          let coins = vec![Coin { value: 5 }, Coin { value: 5 }, Coin { value: 9 }];
//      then write  let first = coins[0];  and  let same = coins[0] == coins[1];
//      Run it. Read E0507 and E0369 (mistakes (a) and (b) above).
//   2. Add #[derive(Debug, Clone, Copy, PartialEq)] above the struct. Both lines work.
//   3. Make three copies with  let copies = [coins[0], coins[0], coins[0]];  and print
//          same: true, copies: 3
//      with  println!("same: {}, copies: {}", same, copies.len());
//   Expected:   same: true, copies: 3

struct Coin {
    value: u8,
}

fn warmup_2() {
    let _ = Coin { value: 0 }.value; // remove this line when you use Coin
}

fn main() {
    example_rows();
    example_derive();
    example_array_vs_vec();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    3 rows, the first has 3 bytes
//    #.#
//    ...
//    #.#
//    4 wall bytes
//    '#' is byte 35, '.' is byte 46
//    Cell { solid: true } == Cell { solid: true }? true
//    first == second? false
//    cells still has 2 items
//    array len 4, vec len 5
//    sum a = 28, sum v = 36
//    size of [u8; 4] = 4 bytes, size of a Vec header = 24 bytes
//    row 1: 0 flowers          (W1: your garden)
//    row 2: 2 flowers
//    row 3: 1 flowers
//    row 4: 3 flowers
//    same: true, copies: 3     (W2)
// =====================================================================================
