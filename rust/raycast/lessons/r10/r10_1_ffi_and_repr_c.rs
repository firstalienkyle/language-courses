// =====================================================================================
//  LESSON R10.1: C layout (`#[repr(C)]`), structs by value, frameworks, RAII over C
//  Run it:  cargo run --example r10_1_ffi_and_repr_c
// =====================================================================================
//
//  In R0 you called three C functions with simple arguments (r0_3). The Rust window of
//  R10 talks to macOS directly, and macOS wants more:
//
//    - STRUCTS passed and returned BY VALUE (a `CGRect` is four `f64` in one argument),
//    - functions that live in FRAMEWORKS (CoreGraphics, CoreFoundation, ...),
//    - global VARIABLES exported by a framework (`kCGColorSpaceSRGB`),
//    - C objects you must RELEASE exactly once (a `CGImage`, a `CFString`).
//
//  Already taught, not repeated: `unsafe extern "C"`, raw pointers, `CString`, SAFETY
//  comments (r0_3); `Drop` and RAII (r0_4); how arm64 passes arguments in x0..x7 and
//  d0..d7 (assembly course, A2). What is NEW here is the list in the title.
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python (ctypes)              C                         Rust
//      ---------------------------  ------------------------  --------------------------------
//      class P(Structure):          struct P {                #[repr(C)]
//        _fields_ = [("a", c_ubyte),   uint8_t a;             struct P { a: u8, b: u32, c: u8 }
//                    ("b", c_uint),    uint32_t b;
//                    ("c", c_ubyte)]   uint8_t c; };
//      sizeof(P) -> 12              sizeof(struct P) -> 12    size_of::<P>() -> 12
//      (ctypes always uses C's     (C never reorders)         WITHOUT repr(C) Rust may reorder
//       layout)                                                the fields, so it can be 8!
//      None                         NULL                      std::ptr::null(),  p.is_null()
//      b"text\0"                    "text"                    c"text"   (a `&CStr`, ends in NUL)
//      (the GC frees it)            CFRelease(s);             `impl Drop`: you cannot forget it
//
//  ---------------------------------------------------------------------------------
//  2. THE NEW IDEAS
//  ---------------------------------------------------------------------------------
//
//  (a) LAYOUT. C lays out a struct in declaration order, each field at a multiple of
//      its own alignment, and pads the end to the biggest alignment:
//
//            struct { u8 a; u32 b; u8 c; }        byte:  0  1 2 3  4 5 6 7  8  9 10 11
//                                                        a  . . .  b b b b  c  .  .  .
//            size 12, align 4        (. = padding: wasted bytes)
//
//      RUST'S OWN LAYOUT (the default) is NOT specified. The compiler may put the
//      fields in any order to save padding: `b`, `a`, `c` is 4 + 1 + 1 = 6, padded to
//      8 bytes. Fine inside Rust. But C code reads the struct by C's rules, so a struct
//      that crosses the border must say so:
//
//            #[repr(C)]
//            struct P { a: u8, b: u32, c: u8 }
//
//      You can ask the compiler (all in std::mem):
//            size_of::<P>()              total bytes
//            align_of::<P>()             the alignment
//            offset_of!(P, b)            where field `b` starts
//      A test that pins `size_of::<CGRect>() == 32` and `offset_of!(CGRect, size) == 16`
//      is how you keep a layout honest. `#[repr(C)]` is on all of your CGPoint, CGSize
//      and CGRect (TODO-3).
//
//  (b) STRUCTS BY VALUE. A C function `div_t div(int, int)` RETURNS a struct. Declare a
//      `#[repr(C)]` struct with the same fields and use it as the return type. (On
//      arm64 a struct of two ints comes back in x0; a `CGRect`, four doubles, travels in
//      d0..d3: you saw "homogeneous float aggregates" in the assembly course. You never
//      write that: the compiler follows the C ABI for any `repr(C)` struct.)
//      Without `repr(C)` rustc warns, see mistake (1).
//
//  (c) FRAMEWORKS. A macOS framework is a library with headers. To link one you tell
//      rustc, on the extern block that needs it:
//
//            #[link(name = "CoreFoundation", kind = "framework")]
//            unsafe extern "C" { ... }
//
//      It is the `-framework CoreFoundation` of your C Makefile (M12). (`libSystem`,
//      with `div`, `strlen`, `abs`, is linked for you: that is why r0_3 needed no
//      `#[link]`.) Forgetting it is a LINKER error, mistake (2).
//
//  (d) EXTERN STATICS. A framework can export a global variable:
//
//            C:     extern const CFStringRef kCGColorSpaceSRGB;
//            Rust:  static kCGColorSpaceSRGB: CFStringRef;     (inside the extern block)
//
//      Reading it is `unsafe`, because the compiler cannot know what is behind it:
//      mistake (3). It is a constant the framework fills in before `main` runs.
//
//  (e) `c"text"` is a C string LITERAL: a `&'static CStr` that already ends in NUL. No
//      `CString::new`, no allocation. `c"text".as_ptr()` is the `*const c_char` that C
//      wants. (`CString` from r0_3 is for text you build at run time.)
//
//  (f) RAII OVER A C RESOURCE. Every C `Create` function gives you something you must
//      `Release` once. In Rust the wrapper struct owns the pointer and its `Drop` does
//      the release (r0_4). Three rules for the wrapper:
//        - make it in ONE function that returns `Option<Wrapper>`: `None` when C
//          returned NULL (`ptr.is_null()`), so a wrapper never holds a null pointer;
//        - no way to copy it (no `Clone`/`Copy`): two owners would release twice;
//        - the `Drop` releases exactly what `new` created, once.
//
//  (g) WHAT A `// SAFETY:` COMMENT MUST SAY. r0_3: "explain WHY". Be precise, three
//      parts: the INVARIANT the call needs, WHO guarantees it, and FOR HOW LONG it holds.
//        // SAFETY: `self.0` came from CFStringCreateWithCString and was not NULL
//        // (checked in `new`, the only way to make a CfString), and nothing has released
//        // it yet: `drop` runs once. After this call `self` is gone.
//      invariant = "non-null, created by Create, not yet released";  who = `new`'s
//      check + Rust's rule that Drop runs once;  how long = until this call.
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) A struct without `#[repr(C)]` in an extern signature (BROKEN (1) below: delete
//      the `#[repr(C)]` line above `DivT`). It is only a warning, but a real bug:
//          warning: `extern` block uses type `DivT`, which is not FFI-safe
//           --> r10_1.rs:3:59
//            | unsafe extern "C" { fn div(numer: c_int, denom: c_int) -> DivT; }
//            |                                                           ^^^^ not FFI-safe
//            = help: consider adding a `#[repr(C)]` or `#[repr(transparent)]` attribute to this struct
//            = note: this struct has unspecified layout
//            = note: `#[warn(improper_ctypes)]` on by default
//
//  (2) A framework function without `#[link(name = "...", kind = "framework")]`.
//      rustc is happy (it cannot see C); the LINKER fails (compare r0_3 (d)):
//          error: linking with `cc` failed: exit status: 1
//            = note: Undefined symbols for architecture arm64:
//                      "_CFStringCreateWithCString", referenced from: ...
//                      "_CFStringGetLength", referenced from: ...
//                    ld: symbol(s) not found for architecture arm64
//      Fix: the `#[link]` line. Try it: delete the `#[link...]` line of the block below.
//
//  (3) Reading an extern static outside `unsafe` (BROKEN (3) in `example_cfstring`):
//          error[E0133]: use of extern static is unsafe and requires unsafe block
//           |     let a = kCFAllocatorDefault;
//           |             ^^^^^^^^^^^^^^^^^^^ use of extern static
//           = note: extern statics are not controlled by the Rust type system: invalid data,
//                   aliasing violations or data races will cause undefined behavior
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#![allow(unsafe_code)] // lesson programs are not the game (see r0_3)

use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::{align_of, offset_of, size_of};

// ---- Worked example 1: layout -----------------------------------------------------------

// Same fields, two layouts. Rust's default may reorder; `repr(C)` never does.
#[allow(dead_code)] // the fields are only here to be measured
struct RustLayout {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
#[allow(dead_code)]
struct CLayout {
    a: u8,
    b: u32,
    c: u8,
}

fn example_layout() {
    println!(
        "default layout: size {} align {}",
        size_of::<RustLayout>(),
        align_of::<RustLayout>()
    );
    println!(
        "repr(C) layout: size {} align {}  (b at {}, c at {})",
        size_of::<CLayout>(),
        align_of::<CLayout>(),
        offset_of!(CLayout, b),
        offset_of!(CLayout, c)
    );
}

// ---- Worked example 2: a struct returned by value ---------------------------------------

// C: typedef struct { int quot; int rem; } div_t;   div_t div(int numer, int denom);
// BROKEN (1): delete the next line (`#[repr(C)]`), then run `cargo build --example r10_1_ffi_and_repr_c`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct DivT {
    quot: c_int,
    rem: c_int,
}

unsafe extern "C" {
    fn div(numer: c_int, denom: c_int) -> DivT;
}

fn example_div() {
    // SAFETY: div reads only its two int arguments and returns a struct by value (arm64:
    // in x0). The one bad input would be a zero divisor, and we pass 5.
    let r = unsafe { div(17, 5) };
    println!("div(17, 5) = {r:?}");
}

// ---- Worked example 3: a C object, a framework, RAII -------------------------------------

type CFAllocatorRef = *const c_void;
type CFStringRef = *const c_void;
type CFIndex = isize; // C's `long`: 64 bits on a Mac
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100; // CFString.h: kCFStringEncodingUTF8

// BROKEN (2): delete the `#[link...]` line below and run `cargo build --example r10_1_ffi_and_repr_c`.
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    // extern const CFAllocatorRef kCFAllocatorDefault;   (an exported global)
    static kCFAllocatorDefault: CFAllocatorRef;
    fn CFStringCreateWithCString(
        alloc: CFAllocatorRef,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    fn CFStringGetLength(s: CFStringRef) -> CFIndex;
    // Used by your W2. The allow goes away when you have written the Drop.
    #[allow(dead_code)]
    fn CFRelease(object: *const c_void);
}

/// Owns one CFString (a C object). Never null. Released in `drop` (your W2).
struct CfString(CFStringRef);

impl CfString {
    fn new(text: &CStr) -> Option<CfString> {
        // SAFETY: kCFAllocatorDefault is a constant the framework fills in before
        // `main`; it is valid for the whole program.
        let alloc = unsafe { kCFAllocatorDefault };
        // BROKEN (3): replace the line above by   let alloc = kCFAllocatorDefault;
        // SAFETY: `text` is a CStr: a NUL-terminated string that outlives the call.
        // `alloc` is a valid allocator. The function copies the text and returns a new
        // object that WE own (or NULL), so the pointer is ours until we release it.
        let s =
            unsafe { CFStringCreateWithCString(alloc, text.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
        if s.is_null() { None } else { Some(CfString(s)) }
    }

    fn len(&self) -> usize {
        // SAFETY: `self.0` is non-null (checked in `new`, the only constructor) and
        // not yet released (only `drop` releases, and `self` is alive here).
        let n = unsafe { CFStringGetLength(self.0) };
        n as usize
    }
}

impl Drop for CfString {
    fn drop(&mut self) {
        // TODO(you) W2: release the string and print "released". See warmup_2.
    }
}

fn example_cfstring() {
    let s = CfString::new(c"raycast").expect("CFString");
    println!("example: the string has {} characters", s.len());
    // `s` is dropped here: with your W2 that prints "released" after the line above.
}

// ---- Your turn ----------------------------------------------------------------------------

// A second struct for W3. Both are complete; you only measure them.
#[allow(dead_code)]
struct Mixed {
    flag: u8,
    big: f64,
    small: u8,
}

#[repr(C)]
#[allow(dead_code)]
struct MixedC {
    flag: u8,
    big: f64,
    small: u8,
}

// TODO(you) W1: a struct of TWO 64-bit numbers by value.
//   libc has   ldiv_t ldiv(long numer, long denom);   with   typedef struct { long quot; long rem; } ldiv_t;
//   In warmup_1: declare a `#[repr(C)]` struct `LDivT { quot: c_long, rem: c_long }`
//   (the Rust side of ldiv_t; c_long is 64 bits on a Mac) and an `unsafe extern "C"`
//   block with `fn ldiv(numer: c_long, denom: c_long) -> LDivT;`. Call `ldiv(17, 5)`
//   and print it. (A 16-byte struct travels in x0 AND x1: the compiler knows.)
//   Add `c_long` to the `use std::ffi::{...}` line at the top. Don't forget the SAFETY
//   comment.
//   Expected:
//       ldiv: quot 3 rem 2
//   (HINT, only if stuck: items such as a struct and an extern block may be written
//   INSIDE a function body, before the lines that use them.)
fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: finish `CfString`'s Drop (above, the `impl Drop for CfString`).
//   Call `CFRelease(self.0)` in ONE unsafe block with a SAFETY comment that names the
//   three things of section 2 (g): the invariant, who guarantees it, for how long. Then
//   print "released" (so you SEE the drop happen). Then run clippy, which refuses an
//   unsafe block without a comment:
//       cargo clippy --example r10_1_ffi_and_repr_c -- -D clippy::undocumented_unsafe_blocks
//   Now `example_cfstring` prints "released" right after its own line. In warmup_2
//   make one more `CfString` from c"Rust and Cocoa", print its length, and let it go
//   out of scope.
//   Expected (warmup_2's part):
//       length 14
//       released
//   and clippy finishes with no findings.
fn warmup_2() {
    // your code goes here
}

// TODO(you) W3: measure the two layouts of `Mixed` / `MixedC` (above) with `size_of`.
//   Predict first on paper (f64 needs alignment 8): in declaration order, `flag` at 0,
//   7 bytes of padding, `big` at 8, `small` at 16, then padding to a multiple of 8.
//   Print the sizes, then `offset_of!(MixedC, big)`.
//   Expected:
//       Mixed 16 MixedC 24
//       MixedC.big at 8
fn warmup_3() {
    // your code goes here
}

fn main() {
    example_layout();
    example_div();
    example_cfstring();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups)
//
//    default layout: size 8 align 4
//    repr(C) layout: size 12 align 4  (b at 4, c at 8)
//    div(17, 5) = DivT { quot: 3, rem: 2 }
//    example: the string has 7 characters
//    released
//    ldiv: quot 3 rem 2
//    length 14
//    released
//    Mixed 16 MixedC 24
//    MixedC.big at 8
//
//  Before the warm-ups: it builds without warnings; the line "released" is missing
//  and so are the three warm-up outputs.
// =====================================================================================
