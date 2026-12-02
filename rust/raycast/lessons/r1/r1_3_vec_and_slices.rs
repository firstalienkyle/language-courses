// =====================================================================================
//  LESSON R1.3: Vec, slices, ranges, and bounds checks
//  Run it:  cargo run --example r1_3_vec_and_slices
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. Vec<T>: A GROWABLE ARRAY ON THE HEAP
//  ---------------------------------------------------------------------------------
//
//      C                                       Python               Rust
//      -------------------------------------   ------------------   ------------------------------
//      uint32_t *p = calloc(64000, 4);         p = [0] * 64000      let mut p = vec![0u32; 64000];
//      (grow: realloc + your own length var)   p.append(7)          p.push(7);
//      (you track the length yourself)         len(p)               p.len()
//      free(p);                                (garbage collector)  nothing: dropped at the }
//
//  Vec::new() makes an empty Vec; vec![value; n] makes n copies of value; vec![1, 2, 3]
//  lists them. A Vec<u32> holds u32s only. It owns its heap memory and frees it when
//  dropped (r0_4), so there is no free() to forget and none to call twice.
//
//  INDEXING uses usize only: v[i] with i: usize. Not i32, not u8. That's deliberate:
//  an index can't be negative, and Rust won't guess how you want a negative i32 handled.
//
//  ---------------------------------------------------------------------------------
//  2. BOUNDS CHECKS: THE C BUG THAT CAN'T HAPPEN SILENTLY
//  ---------------------------------------------------------------------------------
//
//  C CONTRAST. In C,  pixels[64000] = 0;  on a 64000-element array writes into whatever
//  memory comes next. Nothing stops it; the C course needed AddressSanitizer to catch it.
//  In Rust every v[i] checks i < v.len(). If not, the program stops at once:
//
//      thread 'main' (…) panicked at file.rs:LINE:COL:
//      index out of bounds: the len is 3 but the index is 10
//
//  A panic is a crash, but a CLEAN one: it names the length, the bad index and the line.
//  (The check costs about one comparison, and the optimiser removes it when it can prove
//  the index is in range, e.g. in `for i in 0..v.len()`.)
//
//  v.get(i) is the non-panicking version: it returns an Option (Some(&value) or None).
//  R4 uses it.
//
//  ---------------------------------------------------------------------------------
//  3. RANGES
//  ---------------------------------------------------------------------------------
//
//      0..5      0, 1, 2, 3, 4           Python range(0, 5)
//      0..=5     0, 1, 2, 3, 4, 5        (end included)
//      ..3       from the start to 2     (in slices)
//      3..       from 3 to the end       (in slices)
//
//  for i in 0..n { … } is C's  for (int i = 0; i < n; i++).
//
//  ---------------------------------------------------------------------------------
//  4. SLICES: A BORROWED VIEW OF PART OF A Vec (OR ARRAY)
//  ---------------------------------------------------------------------------------
//
//      &v          a view of all of v           type &[u32]       (read only)
//      &v[2..5]    a view of elements 2, 3, 4   type &[u32]
//      &mut v      a changeable view of all     type &mut [u32]
//      &mut v[4..8]  a changeable view of 4..8  type &mut [u32]
//
//  A slice is a pointer plus a length (r0_3, section 5). It doesn't own anything; it
//  BORROWS the Vec's elements for a while. Indexes in a slice start at 0 again:
//  (&v[2..5])[0] is v[2].
//
//      the Vec v (owns the heap memory)      heap:  [ a | b | c | d | e | f | g ]
//                                                          ^-----------^
//      let s = &v[2..5];                           s = (pointer to c, length 3)
//
//  WHY FUNCTIONS TAKE SLICES. Write a drawing function as
//      fn clear(pixels: &mut [u32], color: u32)
//  not as  fn clear(pixels: Vec<u32>, …)  (that would TAKE the Vec away from the caller:
//  R2 explains "moves") and not as  &mut Vec<u32>  (that would also allow push/realloc,
//  which drawing never needs, and wouldn't accept an array or a part of a Vec).
//  The caller writes  clear(&mut pixels, 0);  and the &mut Vec<u32> turns into a
//  &mut [u32] automatically. The same function works in the game and in a test.
//
//  Changing every element:
//
//      for x in values.iter_mut() {    // x is a &mut i32 pointing at each element
//          *x = *x * 2;                // * goes "through" the reference, like C's *p
//      }
//      values.fill(0);                 // set every element (a ready-made method)
//
//  ---------------------------------------------------------------------------------
//  5. A 2D GRID IN A 1D Vec (as in the C course)
//  ---------------------------------------------------------------------------------
//
//  Rows one after the other:  index = y * width + x.   A 4 x 3 grid:
//
//      index:   0  1  2  3 |  4  5  6  7 |  8  9 10 11
//               row 0      |  row 1      |  row 2
//
//  Row y is the slice  &grid[y * width .. (y + 1) * width].
//
//  ---------------------------------------------------------------------------------
//  6. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Indexing with an i32:
//          error[E0277]: the type `[i32]` cannot be indexed by `i32`
//            |     println!("{}", v[i]);
//            |                      ^ slice indices are of type `usize` or ranges of `usize`
//  (b) Passing the Vec itself where a slice is expected:
//          error[E0308]: mismatched types
//            ^^^^^^ expected `&mut [u32]`, found `Vec<u32>`
//          help: consider mutably borrowing here
//            |     clear_u32(&mut pixels, 7);
//            |               ++++
//  (c) Changing a Vec that isn't mut:
//          error[E0596]: cannot borrow `fixed` as mutable, as it is not declared as mutable
//          help: consider changing this to be mutable
//  (d) An index past the end (compiles; panics when run):
//          index out of bounds: the len is 3 but the index is 10
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// Reads the elements: a shared slice is enough.
fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for v in values {
        // looping over a &[i32] gives a &i32 each time; *v reads the number
        total += *v;
    }
    total
}

// Changes the elements: needs a mutable slice.
fn double_all(values: &mut [i32]) {
    for x in values.iter_mut() {
        *x *= 2;
    }
}

fn clear_u32(pixels: &mut [u32], color: u32) {
    pixels.fill(color);
}

fn example_vec_basics() {
    let mut v = Vec::new(); // empty; the element type comes from the first push
    v.push(10);
    v.push(20);
    v.push(30);
    println!("v = {:?}, len {}", v, v.len());
    println!("v[1] = {}", v[1]);
    println!("sum(&v) = {}", sum(&v));
    println!("sum(&v[1..]) = {}", sum(&v[1..])); // a part of v
    double_all(&mut v);
    println!("after double_all: {:?}", v);

    let i: i32 = 1;
    // BROKEN (a): println!("{}", v[i]);
    // GOOD:
    println!("v[i as usize] = {}", v[i as usize]);

    let mut pixels = vec![0u32; 4];
    // BROKEN (b): clear_u32(pixels, 7);
    clear_u32(&mut pixels, 7);
    println!("pixels = {:?}", pixels);

    let fixed: Vec<i32> = Vec::from([1, 2, 3]); // another way to make a Vec
    // BROKEN (c): fixed[0] = 1;
    // BROKEN (d): println!("{}", fixed[10]);
    println!("fixed.get(10) = {:?}", fixed.get(10));
}

fn example_grid_row() {
    let width = 4;
    let height = 3;
    let mut grid = vec!['.'; width * height];

    // Fill row 1 through a slice of just that row.
    let row1 = &mut grid[width..2 * width];
    row1.fill('#');

    // Print the grid, one slice per row.
    for y in 0..height {
        let row = &grid[y * width..(y + 1) * width];
        let text: String = row.iter().collect(); // chars -> String (R7 explains collect)
        println!("{}", text);
    }
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write   fn count_zeros(v: &[u8]) -> usize   (loop over the slice, count
//   the zeros). In warmup_1, call it with  &[0, 5, 0, 0, 9]  and print:
//   Expected:   zeros: 3

fn warmup_1() {}

// TODO(you) W2: write   fn fill_column(grid: &mut [char], width: usize, col: usize, c: char)
//   that sets column `col` of every row to c (the number of rows is grid.len() / width;
//   the index of (col, y) is y * width + col). In warmup_2, make a 5 x 3 grid of '.',
//   fill column 2 with '#', and print the rows as in example_grid_row.
//   Expected:
//     ..#..
//     ..#..
//     ..#..

fn warmup_2() {}

// TODO(you) W3: in warmup_2, after printing, add a line that reads grid[15] (one past the
//   end of the 15 elements) and prints it. Run it and read the panic.
//   Expected (after the three grid lines):
//     thread 'main' (…) panicked at lessons/r1/r1_3_vec_and_slices.rs:…:…:
//     index out of bounds: the len is 15 but the index is 15
//   Then comment that line out again.

fn main() {
    example_vec_basics();
    example_grid_row();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    v = [10, 20, 30], len 3
//    v[1] = 20
//    sum(&v) = 60
//    sum(&v[1..]) = 50
//    after double_all: [20, 40, 60]
//    v[i as usize] = 40
//    pixels = [7, 7, 7, 7]
//    fixed.get(10) = None
//    ....
//    ####
//    ....
//    zeros: 3
//    ..#..
//    ..#..
//    ..#..
// =====================================================================================
