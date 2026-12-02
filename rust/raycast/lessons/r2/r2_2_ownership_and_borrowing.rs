// =====================================================================================
//  LESSON R2.2: ownership and borrowing (the borrow checker)
//  Run it:  cargo run --example r2_2_ownership_and_borrowing
// =====================================================================================
//
//  This is THE idea of Rust. In the C course you met bugs that compile and then corrupt
//  memory: a pointer used after free(), a pointer kept into an array that realloc()
//  moved, two pointers changing one buffer. Rust refuses these at COMPILE time. The
//  price: you learn three rules and read some error messages. You'll cause each of
//  the errors below on purpose, so they are old friends later.
//
//  ---------------------------------------------------------------------------------
//  1. OWNERSHIP: THREE RULES
//  ---------------------------------------------------------------------------------
//
//    1. Every value has exactly ONE owner (a variable).
//    2. When the owner goes out of scope (the closing }), the value is dropped
//       (r0_4): a Vec frees its memory, exactly once.
//    3. Assigning the value, or passing it to a function, MOVES it to the new owner.
//       The old variable can't be used any more.
//
//      Python                      C                            Rust
//      -------------------------   --------------------------   -----------------------------
//      a = [1, 2]                  int *a = malloc(8);          let a = vec![1, 2];
//      b = a   # both names        int *b = a;  /* two          let b = a;  // MOVED: a is
//              share ONE list      pointers, one block:                    // now unusable
//                                  who calls free()? */
//
//  A move copies only the small handle (pointer, length, capacity: 3 words), not the
//  heap data, and then the compiler forgets the old name. So there is never a second
//  owner, never a double free, never a use after free.
//
//  COPY TYPES. Small plain values (integers, f64, bool, char, and tuples of them)
//  are COPIED instead of moved. `let b = a;` leaves both usable. That's why r1's
//  numbers never gave trouble. Rule of thumb: if it owns heap memory (Vec, String),
//  it moves; if it is just bits, it copies.
//
//  .clone() makes a real second copy (a new heap block). It is explicit, so you can SEE
//  the cost. Using .clone() only to silence the compiler is usually a sign you want a
//  borrow instead.
//
//  ---------------------------------------------------------------------------------
//  2. BORROWING: LEND IT, DON'T GIVE IT
//  ---------------------------------------------------------------------------------
//
//      &v       a SHARED borrow: read-only.   Any number may exist at once.
//      &mut v   an EXCLUSIVE borrow: read and write.   Only ONE, and no & beside it.
//
//  You've used both already: r1_3's sum(&[i32]) reads, double_all(&mut [i32]) writes.
//  The rule is "many readers OR one writer, never both at once". A borrow lasts from
//  where it is created until its LAST USE (not until the end of the block).
//
//  C CONTRAST. This C compiles without a warning:
//
//      int *first = &v[0];       // pointer INTO the array
//      v = realloc(v, 4000);     // the array may MOVE
//      printf("%d", *first);     // reads freed memory: undefined behaviour
//
//  The Rust version is  let first = &v[0]; v.push(9); println!("{first}");  and the
//  compiler stops it: push may reallocate, which would leave `first` dangling.
//  Likewise, two `&mut` to one buffer is the C bug "two writers, one buffer", and
//  using a Vec after passing it away is "use after free".
//
//  PYTHON CONTRAST. Python has none of these problems because everything is garbage
//  collected, but aliasing surprises are normal there: b = a; b.append(1) changes a
//  too. In Rust that sharing has to be visible in the types (& and &mut).
//
//  ---------------------------------------------------------------------------------
//  3. WHY FUNCTIONS TAKE &[T], &mut [T] (r1_3 told you; now you see why)
//  ---------------------------------------------------------------------------------
//
//      fn measure(v: &[i32]) -> usize     borrows: the caller keeps the Vec
//      fn consume(v: Vec<i32>) -> usize   takes ownership: the caller loses the Vec
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Using a value after it moved:
//          error[E0382]: borrow of moved value: `v`
//            |     let v = vec![1, 2, 3];
//            |         - move occurs because `v` has type `Vec<i32>`, which does not implement the `Copy` trait
//            |     let n = consume(v);
//            |                     - value moved here
//            |     println!("{}", v.len());
//            |                    ^ value borrowed here after move
//          note: consider changing this parameter type in function `consume` to borrow instead
//      Reading: "you gave v away on line X; you used it on line Y."
//  (b) A reader that is still alive when you change the Vec:
//          error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
//            |     let first = &v[0];
//            |                  - immutable borrow occurs here
//            |     v.push(9);
//            |     ^^^^^^^^^ mutable borrow occurs here
//            |     println!("{}", first);
//            |                    ----- immutable borrow later used here
//      Reading: three lines to look at: where the reader began, where you changed v,
//      and where the reader is used AGAIN. Remove the last one and the error vanishes.
//  (c) Two writers at once:
//          error[E0499]: cannot borrow `v` as mutable more than once at a time
//            |     let a = &mut v;
//            |             ------ first mutable borrow occurs here
//            |     let b = &mut v;
//            |             ^^^^^^ second mutable borrow occurs here
//            |     a.push(1);
//            |     - first borrow later used here
//  (d) Lending a Vec mutably when it isn't `mut`:
//          error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable
//            |     add_one(&mut v);
//            |             ^^^^^^ cannot borrow as mutable
//          help: consider changing this to be mutable
//  (e) Giving away a Vec while a borrow is alive:
//          error[E0505]: cannot move out of `v` because it is borrowed
//            |     let r = &v;
//            |             -- borrow of `v` occurs here
//            |     let n = consume(v);
//            |                     ^ move out of `v` occurs here
//            |     println!("{}", r.len());
//            |                    - borrow later used here
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// Takes ownership: the caller's Vec is gone after the call.
fn consume(v: Vec<i32>) -> usize {
    v.len()
}

// Borrows: the caller keeps the Vec.
fn measure(v: &[i32]) -> usize {
    v.len()
}

// Borrows exclusively: may change the elements.
fn add_one(v: &mut [i32]) {
    for x in v.iter_mut() {
        *x += 1;
    }
}

fn example_move_vec() {
    let v = vec![1, 2, 3];
    println!("measure: {}, still have {} items", measure(&v), v.len());
    let n = consume(v); // v moves into consume here
    println!("consume: {}", n);
    // BROKEN (a): println!("{}", v.len());   // v was moved
    let w = vec![4, 5];
    let w2 = w.clone(); // an explicit second copy: both usable
    println!("clone: {:?} and {:?}", w, w2);
}

fn example_copy_vs_move() {
    let a = 5; // i32 is Copy
    let b = a;
    println!("copy: a = {}, b = {}", a, b); // both fine
    let s = (1.5, true); // a tuple of Copy types is Copy
    let t = s;
    println!("tuples copy too: {:?} {:?}", s, t);
}

fn example_two_readers() {
    let v = vec![10, 20, 30];
    let a = &v; // two shared borrows at once: fine
    let b = &v;
    println!("two readers: {} and {}", a.len(), b[0]);
}

fn example_one_writer() {
    let mut v = vec![1, 2, 3];
    add_one(&mut v);
    println!("one writer: {:?}", v);
    // BROKEN (d): let fixed = vec![1]; add_one(&mut fixed);
    // BROKEN (c): let a = &mut v; let b = &mut v; a.push(1); b.push(2);
}

fn example_push_after_last_use() {
    let mut v = vec![5, 6, 7];
    let first = &v[0];
    println!("first is {}", first); // the reader's LAST use
    v.push(9); // fine: no reader is alive any more
    println!("after push: {:?}", v);

    // BROKEN (b): swap the two lines marked A and B below and run.
    // let mut w = vec![5, 6, 7];
    // let f = &w[0];
    // w.push(9);                       // A
    // println!("first is {}", f);      // B
    //
    // GOOD fix when you only need the NUMBER: i32 is Copy, so copy it out:
    let mut w = vec![5, 6, 7];
    let f = w[0]; // no borrow, just a copy of the value
    w.push(9);
    println!("copied first = {}, w = {:?}", f, w);
    // BROKEN (e): let r = &w; let n = consume(w); println!("{}", r.len());
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: this program does not compile (error E0382):
//
//     fn total(scores: Vec<i32>) -> i32 { scores.iter().sum() }
//     let scores = vec![5, 3, 4];
//     let t = total(scores);
//     println!("total {}, still have {} scores", t, scores.len());
//
//   Type it into warmup_1 and read the error. Then change ONLY the signature of total
//   (to a slice) and the call (to a borrow) so it works. Do not use .clone().
//   Expected:   total 12, still have 3 scores

fn warmup_1() {}

// TODO(you) W2: this program does not compile (error E0502):
//
//     let mut scores = vec![5, 3, 4];
//     let best = &scores[0];
//     scores.push(9);
//     println!("best was {}, now {} scores", best, scores.len());
//
//   Type it into warmup_2, read the error, and fix it by copying the NUMBER out
//   instead of borrowing it (see example_push_after_last_use).
//   Expected:   best was 5, now 4 scores

fn warmup_2() {}

// TODO(you) W3: write  fn add_bonus(scores: &mut [i32], bonus: i32)  that adds
//   `bonus` to every element. In warmup_3: make  let mut s = vec![5, 6, 7];  call
//   add_bonus(&mut s, 1) twice, one call after the other (each &mut ends when its
//   call ends, so this is fine), and print s with {:?}.
//   Expected:   [7, 8, 9]

fn warmup_3() {}

fn main() {
    example_move_vec();
    example_copy_vs_move();
    example_two_readers();
    example_one_writer();
    example_push_after_last_use();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1, W2 and W3)
//
//    measure: 3, still have 3 items
//    consume: 3
//    clone: [4, 5] and [4, 5]
//    copy: a = 5, b = 5
//    tuples copy too: (1.5, true) (1.5, true)
//    two readers: 3 and 10
//    one writer: [2, 3, 4]
//    first is 5
//    after push: [5, 6, 7, 9]
//    copied first = 5, w = [5, 6, 7, 9]
//    total 12, still have 3 scores
//    best was 5, now 4 scores
//    [7, 8, 9]
// =====================================================================================
