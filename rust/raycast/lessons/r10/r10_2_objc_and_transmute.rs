// =====================================================================================
//  LESSON R10.2: Objective-C messages, function-pointer types and `transmute`
//  Run it:  cargo run --example r10_2_objc_and_transmute
// =====================================================================================
//
//  Cocoa (windows, events, layers) is written in Objective-C. You already reached it
//  from C in M12: lessons m12_1 (objc_msgSend and its casts) and m12_2 (numbers from
//  headers). This lesson is the SAME idea in Rust. What is new is HOW Rust says
//  "treat this function as having that exact type": function-pointer types and
//  `std::mem::transmute`, the most dangerous tool in the language.
//
//  Already taught, not repeated: the objc runtime functions and what a selector is
//  (m12_1), `extern "C"`, raw pointers, SAFETY comments (r0_3), RAII (r0_4), the C
//  calling convention, x0..x7 and d0..d7 (assembly A2).
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Objective-C           Your C (m12)                           Rust (this lesson)
//      [s length]            ((NSUInteger (*)(id, SEL))             transmute::<unsafe extern "C" fn(),
//                              objc_msgSend)(s, sel("length"))          unsafe extern "C" fn(Id, Sel) -> usize>(
//                                                                       objc_msgSend as unsafe extern "C" fn())
//                                                                   (s, sel_registerName(c"length".as_ptr()))
//      Python (PyObjC):      s.length()
//        PyObjC looks up the method's TYPE STRING in the runtime's metadata and builds the
//        call for you. In C and in Rust YOU are the metadata: you write the type, and
//        nobody checks it.
//
//  ---------------------------------------------------------------------------------
//  2. THE NEW IDEAS
//  ---------------------------------------------------------------------------------
//
//  (a) WHY THE TYPE MUST BE EXACT. `objc_msgSend(obj, sel, ...)` is not a normal
//      function. It looks up the method for `sel` in obj's class and then JUMPS to it,
//      leaving every register as it found it. So the caller must have put the arguments
//      where the REAL method expects them (assembly A2): self in x0, the selector in
//      x1, integer and pointer arguments after that in x2..x7, `f64` arguments in
//      d0..d7, a returned integer in x0, a returned `f64` in d0. If you declare the
//      wrong type, the call still happens: the arguments just land in the wrong
//      registers. Nothing warns you. (The honest summary: nobody checks it, so you
//      have a test for every signature: R10 has `msg_send_with_args`.)
//
//  (b) FUNCTION-POINTER TYPES. A Rust function pointer type spells out the signature:
//
//            unsafe extern "C" fn(Id, Sel) -> usize
//
//      `extern "C"` = the C calling convention (so the registers of (a)). `unsafe` = you
//      cannot know what is behind it, so calling it needs an `unsafe` block. A value of
//      this type is just an address, 64 bits, like any function pointer in C.
//
//  (c) `objc_msgSend` HAS NO TYPE. In Rust we declare it with an EMPTY signature:
//
//            unsafe extern "C" { fn objc_msgSend(); }
//
//      and for each call we say what it REALLY is. The tool is `transmute`:
//
//            let f = transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel) -> usize>(
//                        objc_msgSend as unsafe extern "C" fn());
//            let n = f(obj, selector);
//
//      `transmute::<From, To>(x)` takes the BITS of `x` and calls them a `To`. It
//      compiles if `From` and `To` have the same size, and that is ALL it checks.
//      `objc_msgSend as unsafe extern "C" fn()` is the plain cast that turns the
//      function item into a function pointer of the type "takes nothing".
//
//  (d) WHY NOT `as`? `as` allows only a few safe conversions, and changing a function
//      pointer's signature is not one of them: mistake (2). `transmute` is the escape
//      hatch, and the compiler's silence about it is the danger: ANY two 8-byte types
//      fit. `transmute::<fn(), u64>`, `transmute::<f64, *const u8>`, ... all compile.
//      The rules for this course: always write BOTH types with the turbofish
//      (`::<From, To>`), so a wrong one is visible in the code; and keep `transmute`
//      in exactly ONE place: the `msg_send!` macro of R10 (lesson r10_3, TODO-1).
//
//  (e) AUTORELEASE POOLS. Most methods that return an object (`stringWithUTF8String:`,
//      `processInfo`, `layer`, ...) return one that is "autoreleased": it stays valid
//      until the nearest AUTORELEASE POOL is drained, then it is freed. Methods
//      called `alloc`, `new`, `copy...` return an object you OWN and must `release`.
//      A thread with no pool leaks the autoreleased objects. In the window, one pool
//      per frame keeps memory flat. Here:
//            let pool = objc_autoreleasePoolPush();   // open a pool; returns a token
//            ...                                       // temporary objects live in it
//            objc_autoreleasePoolPop(pool);           // free them all
//      In TODO-2 you make that an RAII `AutoreleasePool` (new = push, drop = pop).
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) A transmute between types of different sizes (the ONE thing the compiler checks).
//      BROKEN (1): at the end of `example_number` add
//          let _ = unsafe { transmute::<unsafe extern "C" fn(), u8>(objc_msgSend as unsafe extern "C" fn()) };
//      error[E0512]: cannot transmute between types of different sizes, or dependently-sized types
//       |     transmute::<unsafe extern "C" fn(), u8>(objc_msgSend as unsafe extern "C" fn())
//       |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
//       = note: source type: `unsafe extern "C" fn()` (64 bits)
//       = note: target type: `u8` (8 bits)
//      (Changing only the RETURN type of the target, `-> u8` instead of `-> usize`, is
//      fine for the compiler: a function pointer is 64 bits whatever it returns. That is
//      mistake (3) below.)
//
//  (2) `as` instead of `transmute`:
//          let f = objc_msgSend as unsafe extern "C" fn(Id, Sel) -> Id;
//      error[E0605]: non-primitive cast: `unsafe extern "C" fn() {objc_msgSend}` as
//                    `unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void`
//       |     let f = objc_msgSend as unsafe extern "C" fn(Id, Sel) -> Id;
//       |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invalid cast
//
//  (3) A WRONG TYPE THAT COMPILES: the dangerous one. `doubleValue` returns an `f64`.
//      BROKEN (3): change `-> f64` in `get_f64` to `-> f32`. It builds without a
//      warning and prints (real output):
//          f64 2.5   f32 0
//      Why: the method puts 2.5 in d0 as a 64-bit double; a `f32` reads the low 32 bits
//      of d0, which are zero. The same happens with an argument: sending `2.5f32`
//      where `numberWithDouble:` wants an `f64` makes a number like 1e-315.
//
//  (4) A misspelled selector or a method the object does not have (BROKEN (4): spell
//      "length" as "lenght" in `example_string`). The runtime raises an Objective-C
//      exception, and Rust cannot catch it, so the program ends at once:
//          fatal runtime error: Rust cannot catch foreign exceptions, aborting
//      (exit code 134, SIGABRT; in C you would see Cocoa's own "unrecognized selector
//      sent to instance" text, which Rust's runtime hides). A selector that is correct
//      but sent to a nil object does NOTHING and returns 0: also silent.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#![allow(unsafe_code)] // lesson programs are not the game (see r0_3)

use std::ffi::{CStr, c_char, c_void};
use std::mem::transmute;

type Id = *mut c_void; // an Objective-C object (C: `id`)
type Sel = *const c_void; // a method name (C: `SEL`)
type Class = *mut c_void; // a class object (also an `id`)

// The Objective-C runtime (libobjc) and Foundation, which holds NSString & co.
// Without the second line the class "NSString" would not exist at run time.
#[link(name = "objc")]
#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Class;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_msgSend(); // no signature: the caller supplies it (section 2c)
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

// ---- One helper per message SHAPE: the transmute written out by hand ----------------------
//
// This is the Rust twin of the `send`, `get_uint`, ... helpers of your C window.c. Each
// has ONE exact type. Every new shape needs a new helper: that repetition is what the
// `msg_send!` macro of r10_3 removes. (`unsafe fn`: the CALLER must promise that `obj` is
// a live object that really has a method with this name and this type.)

/// `[obj name]` returning an object.
unsafe fn send(obj: Id, name: &CStr) -> Id {
    // SAFETY: transmuting a function pointer to another function pointer type of
    // the same size; the new type is the real signature of the method (caller's promise).
    let f = unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel) -> Id>(
            objc_msgSend as unsafe extern "C" fn(),
        )
    };
    // SAFETY: `name` is a NUL-terminated string; `obj` is live (caller's promise).
    unsafe { f(obj, sel_registerName(name.as_ptr())) }
}

/// `[obj name: arg]` with a C string argument, returning an object (`stringWithUTF8String:`).
unsafe fn send_cstr(obj: Id, name: &CStr, arg: *const c_char) -> Id {
    // SAFETY: as in `send`; this signature is (Id, Sel, *const c_char) -> Id.
    let f = unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, *const c_char) -> Id>(
            objc_msgSend as unsafe extern "C" fn(),
        )
    };
    // SAFETY: `arg` is a NUL-terminated string valid for the call; the rest as in `send`.
    unsafe { f(obj, sel_registerName(name.as_ptr()), arg) }
}

/// `[obj name: x]` with a double argument, returning an object (`numberWithDouble:`).
unsafe fn send_f64(obj: Id, name: &CStr, x: f64) -> Id {
    // SAFETY: the `f64` goes to d0, not x2: the type MUST say `f64`.
    let f = unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, f64) -> Id>(
            objc_msgSend as unsafe extern "C" fn(),
        )
    };
    // SAFETY: as in `send`.
    unsafe { f(obj, sel_registerName(name.as_ptr()), x) }
}

/// `[obj name]` returning an `NSUInteger` (`length`, `processorCount`).
unsafe fn get_usize(obj: Id, name: &CStr) -> usize {
    // SAFETY: NSUInteger is a 64-bit unsigned integer, returned in x0.
    let f = unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel) -> usize>(
            objc_msgSend as unsafe extern "C" fn(),
        )
    };
    // SAFETY: as in `send`.
    unsafe { f(obj, sel_registerName(name.as_ptr())) }
}

/// `[obj name]` returning a C string pointer (`UTF8String`).
unsafe fn get_cstr(obj: Id, name: &CStr) -> *const c_char {
    // SAFETY: returns a `const char *`, in x0.
    let f = unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel) -> *const c_char>(
            objc_msgSend as unsafe extern "C" fn(),
        )
    };
    // SAFETY: as in `send`.
    unsafe { f(obj, sel_registerName(name.as_ptr())) }
}

/// `[obj name]` returning a double (`doubleValue`).
unsafe fn get_f64(obj: Id, name: &CStr) -> f64 {
    // SAFETY: a returned `f64` comes back in d0. BROKEN (3): write `-> f32` below.
    let f = unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel) -> f64>(
            objc_msgSend as unsafe extern "C" fn(),
        )
    };
    // SAFETY: as in `send`.
    unsafe { f(obj, sel_registerName(name.as_ptr())) }
}

// ---- Worked example: strings, numbers and a pool ---------------------------------------------

fn example_string() {
    // SAFETY: push opens a pool on this thread; the Pop at the end closes THAT pool.
    // Everything autoreleased in between is freed there, and none of it is used after.
    let pool = unsafe { objc_autoreleasePoolPush() };

    // SAFETY: "NSString" is a NUL-terminated name; Foundation is linked, so the class exists.
    let ns_string = unsafe { objc_getClass(c"NSString".as_ptr()) };
    // [NSString stringWithUTF8String:"héllo"]  (an autoreleased NSString copy of the text)
    // SAFETY: `ns_string` is the class object (an `Id`); the argument is a C string.
    let s = unsafe { send_cstr(ns_string, c"stringWithUTF8String:", c"héllo".as_ptr()) };
    // BROKEN (4): replace c"length" below by c"lenght" and run.
    // SAFETY: `s` is a live NSString and `length` returns an NSUInteger.
    let len = unsafe { get_usize(s, c"length") };
    // SAFETY: `UTF8String` returns a C string that lives as long as the pool does.
    let utf8 = unsafe { get_cstr(s, c"UTF8String") };
    // SAFETY: `utf8` is NUL-terminated and valid until the pool is popped below.
    let back = unsafe { CStr::from_ptr(utf8) }
        .to_string_lossy()
        .into_owned();
    // `length` counts UTF-16 units (5 letters), the C string has 6 bytes (é is two).
    println!(
        "string: length {len}, back \"{back}\", {} bytes",
        back.len()
    );
    // [NSString string]: the empty string. `send` is the helper for "no argument".
    // SAFETY: `string` is a class method of NSString taking nothing, returning an NSString.
    let empty = unsafe { send(ns_string, c"string") };
    // SAFETY: `empty` is a live NSString.
    let empty_len = unsafe { get_usize(empty, c"length") };
    println!("string: the empty string has length {empty_len}");

    // SAFETY: `pool` is the token of the matching push; no object of the pool is used again.
    unsafe { objc_autoreleasePoolPop(pool) };
}

fn example_number() {
    // SAFETY: as in example_string: push here, pop at the end.
    let pool = unsafe { objc_autoreleasePoolPush() };
    // SAFETY: "NSNumber" is a NUL-terminated class name; Foundation is linked.
    let ns_number = unsafe { objc_getClass(c"NSNumber".as_ptr()) };
    // [NSNumber numberWithDouble:2.5]: the argument goes in d0 (see section 2a).
    // SAFETY: the class object accepts `numberWithDouble:` with one double.
    let n = unsafe { send_f64(ns_number, c"numberWithDouble:", 2.5) };
    // SAFETY: `n` is a live NSNumber and `doubleValue` returns a double.
    let x = unsafe { get_f64(n, c"doubleValue") };
    println!("number: {x}");
    // SAFETY: the matching pop; `n` is not used afterwards.
    unsafe { objc_autoreleasePoolPop(pool) };
}

// ---- Your turn -------------------------------------------------------------------------------

// TODO(you) W1: a NEW shape. In warmup_1: write two helpers next to the others (copy a
//   helper and change the types; each has its own `transmute` written out):
//       unsafe fn send_i64(obj: Id, name: &CStr, x: i64) -> Id      // numberWithInteger:
//       unsafe fn get_i64(obj: Id, name: &CStr) -> i64              // integerValue
//   (NSInteger is a 64-bit signed integer: `i64`.) Then in warmup_1 do
//   [NSNumber numberWithInteger:7] and print its [integerValue]. Open a pool first and
//   pop it at the end, as the worked example does.
//   Expected:
//       integer: 7
//   (HINT, only if stuck: an integer argument goes in x2, a returned integer in x0: the
//   types `i64` in both places. Compare with send_f64: only the type changes.)
fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: the BOOL shape. NSString has  - (BOOL)hasPrefix:(NSString *)prefix.
//   Write  unsafe fn send_id_bool(obj: Id, name: &CStr, arg: Id) -> bool  (the Objective-C
//   `BOOL` on Apple Silicon is a C `bool`: Rust `bool`). In warmup_2 make the strings
//   "raycast", "ray" and "cast" with `stringWithUTF8String:`, and print
//   whether "raycast" has the prefix "ray" and whether it has the prefix "cast".
//   Expected:
//       hasPrefix ray: true
//       hasPrefix cast: false
//   (HINT, only if stuck: the argument is an object, so its type is `Id`; the selector
//   name keeps its colon: c"hasPrefix:".)
fn warmup_2() {
    // your code goes here
}

// TODO(you) W3: a class method, then an instance method, then a comparison with std.
//   [[NSProcessInfo processInfo] processorCount]:  `send` the class "NSProcessInfo" the
//   message "processInfo" (it returns the shared object), then `get_usize` the message
//   "processorCount". Print it next to std::thread::available_parallelism().
//   Expected: the same number twice (yours may differ from this one):
//       cocoa 10, std 10
//   (HINT, only if stuck: no new helper needed. `available_parallelism()` returns a
//   `Result<NonZero<usize>>`; `.map(|n| n.get()).unwrap_or(1)` is a plain number.)
fn warmup_3() {
    // your code goes here
}

fn main() {
    example_string();
    example_number();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    string: length 5, back "héllo", 6 bytes
//    string: the empty string has length 0
//    number: 2.5
//    integer: 7
//    hasPrefix ray: true
//    hasPrefix cast: false
//    cocoa 10, std 10
//
//  Before the warm-ups: it builds with no warning and prints the first three lines.
//  (The warm-up helpers are used only by you: nothing is missing in the file.)
// =====================================================================================
