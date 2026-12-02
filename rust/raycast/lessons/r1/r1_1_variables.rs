// =====================================================================================
//  LESSON R1.1: variables: let, mut, shadowing, blocks, const
//  Run it:  cargo run --example r1_1_variables
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. let AND let mut
//  ---------------------------------------------------------------------------------
//
//      C                         Python           Rust
//      -----------------------   --------------   -----------------------------
//      const int w = 320;        W = 320          let w = 320;        (can't change)
//      int x = 0;  x = 5;        x = 0; x = 5     let mut x = 0;  x = 5;
//      int n;  /* garbage */     (no such thing)  let n: i32;   must be given a value
//                                                               before it's read
//
//  Variables are IMMUTABLE unless declared `mut`. Why make the safe choice the default?
//    - Reading code: `let speed = 2;` is still 2 at the bottom of the function. Only the
//      `mut` ones need watching.
//    - The compiler WARNS when a `mut` is never needed ("variable does not need to be
//      mutable"), so `mut` always means "this really changes".
//    - In R2 you'll see it matters even more: you can't change something through a
//      shared (&) reference either.
//
//  C reads an uninitialised `int n;` and gets garbage. Rust refuses to compile any read
//  of a variable that might not have a value yet (mistake (c)).
//
//  ---------------------------------------------------------------------------------
//  2. TYPE INFERENCE
//  ---------------------------------------------------------------------------------
//
//  Rust works out types from how values are used, so most `let`s have no type:
//
//      let a = 5;            // i32 (the default for whole numbers)
//      let b = 2.5;          // f64 (the default for decimals)
//      let c: u8 = 200;      // you say u8
//      let d = 200u8;        // the same, written on the number
//      let e = vec![0u32; 4] // Vec<u32>
//
//  Function signatures are the exception: there you always write the types. So types
//  are written at the boundaries (where the C header would be) and inferred inside.
//
//  ---------------------------------------------------------------------------------
//  3. SHADOWING: A NEW VARIABLE WITH THE SAME NAME
//  ---------------------------------------------------------------------------------
//
//      let size = "42";                          // a piece of text
//      let size: i32 = size.parse().expect("number");   // a NEW variable, an i32
//
//  The second `let` makes a brand-new variable that hides the first one from then on.
//  That's different from `mut`:
//    - mut: the SAME variable gets a new value of the SAME type.
//    - shadowing: a NEW variable (it may even have a different type, like above);
//      both are immutable.
//  Typical use: transform a value step by step without inventing names like size_str,
//  size_num, size_clamped.
//
//  Python allows rebinding a name to anything at any time (size = int(size)), without
//  telling you. C refuses:  int size = 1; int size = 2;  ->  error: redefinition of 'size'.
//  Rust allows it, but only with an explicit `let`, so you can see it happening.
//
//  A shadow inside a { } block ends at the block's }: the outer variable comes back.
//
//  ---------------------------------------------------------------------------------
//  4. BLOCKS ARE EXPRESSIONS
//  ---------------------------------------------------------------------------------
//
//  A block { … } has a value: the last expression in it (without ;). The same rule as
//  a function body (r0_2):
//
//      let area = {
//          let w = 3;
//          let h = 4;
//          w * h          // no ; -> this is the block's value
//      };                 // area = 12; w and h don't exist out here
//
//  Use it to compute a value with temporary helpers that then disappear.
//
//  ---------------------------------------------------------------------------------
//  5. const
//  ---------------------------------------------------------------------------------
//
//      const WIDTH: usize = 320;     // type REQUIRED, name in CAPITALS, any place in a file
//
//  A const is a value fixed at compile time and pasted wherever it's used (like C's
//  #define, but typed and checked). R3 says more.
//
//  ---------------------------------------------------------------------------------
//  6. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Changing a variable that isn't mut:
//          error[E0384]: cannot assign twice to immutable variable `x`
//            |     let x = 1;
//            |         - first assignment to `x`
//            |     x = 2;
//            |     ^^^^^ cannot assign twice to immutable variable
//          help: consider making this binding mutable
//            |     let mut x = 1;
//            |         +++
//      The help: line shows the fix with + marks under the text to add.
//  (b) A mut that is never needed (a WARNING; your code still runs):
//          warning: variable does not need to be mutable
//          = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default
//  (c) Reading a variable before it has a value:
//          error[E0381]: used binding `n` isn't initialized
//            |     let n: i32;
//            |         - binding declared here but left uninitialized
//            |     println!("{}", n);
//            |                    ^ `n` used here but it isn't initialized
//
// =====================================================================================
//  THE CODE
// =====================================================================================

const STEPS: i32 = 3;

fn example_counter() {
    let mut count = 0;
    // 1..=3 is the range 1, 2, 3 (=3 included). 1..3 would be 1, 2. More in r1_3.
    for i in 1..=STEPS {
        count += i; // count = count + i
        println!("after step {}: count = {}", i, count);
    }

    // BROKEN (a): let x = 1;
    //             x = 2;
    //             println!("{}", x);

    // BROKEN (b): let mut unchanged = 5;
    //             println!("{}", unchanged);

    // BROKEN (c): let n: i32;
    //             println!("{}", n);
}

fn example_shadow_parse() {
    let size = "42"; // text
    let size: i32 = size.parse().expect("size must be a number"); // now a number
    println!("size + 1 = {}", size + 1);

    let speed = 2;
    {
        let speed = speed * 10; // shadows only inside this block
        println!("inside the block: speed = {}", speed);
    }
    println!("after the block:  speed = {}", speed); // the outer one is back
}

fn example_block_value() {
    let area = {
        let w = 3;
        let h = 4;
        w * h
    };
    println!("area = {}", area);

    // if/else is an expression too, so it can also give a let its value:
    let label = if area > 10 { "big" } else { "small" };
    println!("label = {}", label);
}

// ---- Your turn ----------------------------------------------------------------------

fn warmup_1() {
    let fast = true;
    // TODO(you) W1: write  let speed = 2;  then, ONLY IF fast is true, shadow it with a
    //   new speed that is 3 times the old one. Use an if/else expression in a second
    //   let (both branches give a value). No `mut` allowed. Then print it.
    //   Expected:   speed 6
    let _ = fast; // remove this line when you use `fast`
}

fn warmup_2() {
    // TODO(you) W2: a `mut` total that adds up the numbers 1 to 4 with a for loop over
    //   1..=4, then prints it.
    //   Expected:   total 10
}

fn main() {
    example_counter();
    example_shadow_parse();
    example_block_value();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    after step 1: count = 1
//    after step 2: count = 3
//    after step 3: count = 6
//    size + 1 = 43
//    inside the block: speed = 20
//    after the block:  speed = 2
//    area = 12
//    label = big
//    speed 6
//    total 10
// =====================================================================================
