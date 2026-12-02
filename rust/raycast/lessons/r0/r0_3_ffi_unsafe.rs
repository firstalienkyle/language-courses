// =====================================================================================
//  LESSON R0.3: calling C from Rust: extern "C", raw pointers, unsafe, slices
//  Run it:  cargo run --example r0_3_ffi_unsafe
// =====================================================================================
//
//  In R0 your Rust game calls the three functions of your C window.c. This lesson shows
//  every piece of that, using functions from the C library (libc) that every Mac has.
//
//  ---------------------------------------------------------------------------------
//  1. THE C ABI: HOW TWO LANGUAGES AGREE
//  ---------------------------------------------------------------------------------
//
//  You know from the assembly course how a C call works on arm64: integer and pointer
//  arguments in x0…x7, doubles in d0…d7, the result in x0 (or d0), then `bl _name`.
//  That agreement is the C ABI ("application binary interface"). Rust uses its own,
//  unspecified convention between Rust functions, but it can call (and be called by)
//  anything that follows the C ABI. All you must do is DECLARE the C function with
//  Rust types that match the C types exactly:
//
//      C (in a header)                        Rust declaration
//      -------------------------------------  ------------------------------------------
//      int abs(int x);                        unsafe extern "C" {
//      size_t strlen(const char *s);              fn abs(x: c_int) -> c_int;
//                                                 fn strlen(s: *const c_char) -> usize;
//                                             }
//
//    - extern "C" = "these functions follow the C ABI; the linker will find them".
//    - The block itself is written `unsafe extern "C"` (required since Rust 2024):
//      by writing `unsafe` YOU promise that the declarations are correct. The compiler
//      cannot read the C header, so it cannot check them. A wrong type compiles fine
//      and passes garbage in the wrong register.
//    - std::ffi has the C types: c_int (C's int), c_char (C's char), c_double, …
//      On a Mac c_int is i32, but writing c_int says "this is C's int".
//
//  ---------------------------------------------------------------------------------
//  2. RAW POINTERS
//  ---------------------------------------------------------------------------------
//
//      C                        Rust              meaning
//      ----------------------   ---------------   ----------------------------------
//      const uint32_t *p        *const u32        address of u32(s) you may only read
//      uint32_t *p              *mut u32          address of u32(s) you may change
//      NULL                     std::ptr::null()  nothing
//      p[2]  or  *(p + 2)       *p.add(2)         the third element
//
//  A raw pointer is exactly a C pointer: an address, with NO promise that anything
//  valid is there, nor how many elements there are. Making one is safe
//  (`let p = v.as_ptr();`). READING or WRITING through it is unsafe.
//
//  ---------------------------------------------------------------------------------
//  3. unsafe { … }: WHAT IT ALLOWS, WHAT IT DOESN'T
//  ---------------------------------------------------------------------------------
//
//  Inside an unsafe block you may do a few extra things, the ones the compiler can't
//  check:
//      - call an unsafe function (every foreign function is one)
//      - read or write through a raw pointer
//      - (a few more you'll meet in R9/R10)
//  Everything else is STILL checked inside the block: types, borrowing, bounds of
//  normal indexing. unsafe doesn't switch the checker off; it says "for these few
//  operations, I (the programmer) guarantee what the compiler can't".
//
//  So the rule of this course: unsafe blocks are TINY, they live in one file (your
//  window.rs), and each one has a comment directly above it:
//
//      // SAFETY: <why this is OK: which facts the operation relies on, and why they hold>
//      let n = unsafe { strlen(name.as_ptr()) };
//
//  A good SAFETY comment explains WHY, not WHAT: "`name` is a CString, so it ends in a
//  NUL, and it lives until the end of this function, after the call returns" is good;
//  "calls strlen" is useless. clippy can insist that every unsafe block has one
//  (warm-up W3).
//
//  ---------------------------------------------------------------------------------
//  4. TEXT FOR C: CString
//  ---------------------------------------------------------------------------------
//
//  A Rust string knows its length and is NOT terminated by a NUL byte. C needs the NUL.
//  CString makes a NUL-terminated copy:
//
//      let title = CString::new("Raycast").expect("no NUL inside");   // owns "Raycast\0"
//      let p: *const c_char = title.as_ptr();                          // borrow it for C
//
//  CString::new returns a Result, because text that CONTAINS a NUL ("a\0b") can't be
//  passed to C (C would see only "a"). That's an Err you can turn into a nice error
//  instead of a silently cut-off title. Your window.rs does exactly that.
//
//  The pointer is only valid while `title` exists. Keep the CString in a variable for
//  as long as C uses the pointer (mistake (c) below).
//
//  ---------------------------------------------------------------------------------
//  5. SLICES: A POINTER THAT KNOWS ITS LENGTH
//  ---------------------------------------------------------------------------------
//
//  C CONTRAST. A C function given  const uint32_t *pixels  cannot know how many
//  elements are behind the pointer. window_frame trusts that there are width*height of
//  them. Pass a shorter buffer and C reads past its end: the bug you hunted with
//  AddressSanitizer.
//
//  A Rust SLICE  &[u32]  is a pointer PLUS a length (two machine words, like a C struct
//  { const uint32_t *ptr; size_t len; }). So the Rust side can CHECK before calling C:
//
//      fn show(pixels: &[u32]) {
//          assert!(pixels.len() == 64_000, "wrong size");  // checked here, in Rust
//          let p = pixels.as_ptr();                          // only now hand C the address
//          // SAFETY: … the length was checked just above …
//          unsafe { c_function(p) };
//      }
//
//  &v gives a slice of a Vec or an array; slices get a whole lesson in r1_3.
//
//  ---------------------------------------------------------------------------------
//  6. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Calling a foreign function outside unsafe:
//          error[E0133]: call to unsafe function `abs` is unsafe and requires unsafe block
//          note: consult the function's documentation for information on how to avoid
//                undefined behavior
//  (b) Forgetting `unsafe` in front of extern "C":
//          error: extern blocks must be unsafe
//  (c) A pointer into a CString that is dropped at once (a WARNING, but a real bug:
//      the pointer points at freed memory, like C's use-after-free):
//          warning: this creates a dangling pointer because temporary `CString` is
//                   dropped at end of statement
//          help: bind the `CString` to a variable such that it outlives the pointer
//                returned by `as_ptr`
//  (d) A misspelled C function name. rustc is happy (it can't see C); the LINKER fails:
//          error: linking with `cc` failed: exit status: 1
//          note: Undefined symbols for architecture arm64:
//                  "_abss", referenced from: …
//                ld: symbol(s) not found for architecture arm64
//      How to tell them apart: a rustc error has an error[E…] code and points at your
//      line with ^^^. A linker error says "linking with `cc` failed" and names a SYMBOL
//      (with the _ prefix macOS adds, as in the assembly course). In R0, before your
//      build script exists, `cargo build` fails exactly like this for _window_open.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// The game forbids unsafe everywhere except window.rs. This lesson program isn't part
// of the game, so it says "unsafe is allowed in this file" at the top. (`#!` = applies
// to the whole file.)
#![allow(unsafe_code)]

use std::ffi::{CString, c_char, c_int};

// Our declarations of three functions from the C library.
unsafe extern "C" {
    // int abs(int x);
    fn abs(x: c_int) -> c_int;
    // size_t strlen(const char *s);
    fn strlen(s: *const c_char) -> usize;
    // BROKEN (d): add a declaration   fn abss(x: c_int) -> c_int;
    //             and call it in example_abs:   unsafe { abss(-7) }
}

// BROKEN (b): uncomment these three lines:
// extern "C" {
//     fn labs(x: i64) -> i64;
// }

fn example_abs() {
    // SAFETY: abs takes any int and returns a value; it touches no memory. The only
    // risk would be -2147483648 (its absolute value doesn't fit), which we don't pass.
    let a = unsafe { abs(-7) };
    println!("abs(-7) = {}", a);

    // BROKEN (a): let b = abs(-3);
}

fn example_strlen() {
    let name = CString::new("window").expect("no NUL inside");
    // SAFETY: `name` is a CString, so the bytes end in a NUL that strlen stops at, and
    // `name` stays alive until the end of this function, after strlen returns.
    let n = unsafe { strlen(name.as_ptr()) };
    println!("strlen(\"window\") = {}", n);

    // CString::new refuses text with a NUL inside: Err, not a cut-off string.
    let bad = CString::new("win\0dow");
    println!("CString::new with a NUL inside is_err: {}", bad.is_err());

    // BROKEN (c): let p = CString::new("x").unwrap().as_ptr();
    //             println!("{:?}", p);
}

fn example_read_through_pointer() {
    let v = [10u32, 20, 30]; // an array of 3 u32 (r3_2 explains arrays)
    let slice: &[u32] = &v; // a slice: pointer + length 3
    let p: *const u32 = slice.as_ptr(); // just the pointer: the length is gone

    println!("the slice knows its length: {}", slice.len());
    // SAFETY: p points at the first of the 3 elements of `v`, which is still alive,
    // so p.add(2) is the third element: in bounds. Nobody writes to `v` meanwhile.
    let third = unsafe { *p.add(2) };
    println!("*p.add(2) = {}", third);
    // *p.add(3) would compile too, and read whatever is after v: C's bug, now in Rust.
    // That's why unsafe blocks must be rare, small and explained.
}

// ---- Your turn ----------------------------------------------------------------------

fn warmup_1() {
    // TODO(you) W1: declare C's    int toupper(int c);    in an `unsafe extern "C"`
    //   block (put it at the top of this function or next to the one above), call it
    //   with 'a' and print the result as a character.
    //   Conversions: 'a' as c_int  turns the char into its number (97);
    //                result as u8 as char  turns 65 back into 'A'.
    //   Don't forget the SAFETY comment.
    //   Expected:   toupper('a') = A
}

fn warmup_2() {
    // TODO(you) W2: declare C's    int atoi(const char *s);    yourself, make a CString
    //   from "320", call atoi with its pointer, and print:
    //   Expected:   atoi("320") = 320
}

fn warmup_3() {
    // TODO(you) W3: this unsafe block has no SAFETY comment. Run
    //     cargo clippy --example r0_3_ffi_unsafe -- -D clippy::undocumented_unsafe_blocks
    //   and read the error ("unsafe block missing a safety comment"). Then write a
    //   // SAFETY: comment on the line above the `let` and run clippy again.
    //   Expected: clippy finishes with no error.
    let five = unsafe { abs(-5) };
    println!("abs(-5) = {}", five);
}

fn main() {
    example_abs();
    example_strlen();
    example_read_through_pointer();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    abs(-7) = 7
//    strlen("window") = 6
//    CString::new with a NUL inside is_err: true
//    the slice knows its length: 3
//    *p.add(2) = 30
//    toupper('a') = A
//    atoi("320") = 320
//    abs(-5) = 5
// =====================================================================================
