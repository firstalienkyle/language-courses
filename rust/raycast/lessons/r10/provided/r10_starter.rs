// =====================================================================================
//  R10 STARTER CODE: the new files of the Rust window (the R10 guide says when)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It holds the text of
//  five pieces. You copy each block into the file named in its title.
//
//      BLOCK A  ->  the wiring: platform/mod.rs, c_window.rs, lib.rs, Cargo.toml, build.rs
//                   (your R0 code MOVES; a few lines are added; no TODO)
//      BLOCK B  ->  lessons/platform/objc.rs     a NEW file   (TODO-1, TODO-2)
//      BLOCK C  ->  lessons/platform/cg.rs       a NEW file   (TODO-3)
//      BLOCK D  ->  lessons/platform/cocoa.rs    a NEW file   (TODO-4, TODO-5, TODO-6)
//      BLOCK E  ->  lessons/platform/asm.rs      a NEW file   (TODO-8)
//
//  Every stub body is `todo!()`: the code builds, and the tests fail with "not yet
//  implemented" until you write the bodies. Each block ends with the three lines that
//  include its tests from tests/r10/ (the same trick as R0's window_tests.rs).
//
//  What is finished and what is yours:
//    finished:  the Cocoa constants and the key-code table, the extern blocks of
//               CoreGraphics / CoreFoundation / AppKit / QuartzCore, `ColorSpace`,
//               the `Window` struct, `key_down`, `width`, `height`, `EventAction`,
//               the smoke program lessons/r10/r10_smoke_window.rs
//    yours:     TODO-1  msg_send!                          (objc.rs)
//               TODO-2  the runtime declarations, class, sel, nsstring, AutoreleasePool (objc.rs)
//               TODO-3  CGPoint/CGSize/CGRect repr(C), CgImage::from_pixels and Drop   (cg.rs)
//               TODO-4  Window::open                       (cocoa.rs)
//               TODO-5  key_for_code, classify, pace, show_pixels, pump_events, frame,
//                       wait_for_next_frame                (cocoa.rs)
//               TODO-6  impl Drop for Window               (cocoa.rs)
//               TODO-7  the unsafe audit                   (every file of platform/)
//               TODO-8  counter_ticks, counter_frequency   (asm.rs)
//
//  Your safe `Window` API does not change at all: not one game file is edited.
//
// =====================================================================================
// =====================================================================================
//  BLOCK A: the wiring   (your R0 code MOVES; nothing here is new logic)
// =====================================================================================
//
//  (1) THE FOLDER. In lessons/ make a folder `platform/` and move your window.rs into it:
//
//          mkdir lessons/platform
//          mv lessons/window.rs lessons/platform/c_window.rs
//
//      Then SPLIT that file in two:
//
//      lessons/platform/mod.rs   (NEW) gets, cut from c_window.rs and unchanged:
//          KEY_COUNT, Key (and `impl Key { ALL }`), WindowError (and its Display impl),
//          WINDOW_CLAIMED, Claim (+ its Drop), claim, check_args, check_frame_len,
//          and the `#[cfg(test)] #[path = ...] mod tests;` lines of R0.
//          Change the path of that test include to
//              #[path = "../../tests/r0/window_tests.rs"]
//          (mod.rs sits in lessons/platform/, so it is two folders from tests/.)
//          Add at the top (below your `//!` doc comment) this, and at the bottom of the
//          `use` lines the ones those items need:
//
//              #![allow(dead_code)] // TODO-7: delete this line
//
//              pub mod asm;
//              pub mod cg;
//              pub mod cocoa;
//              pub mod objc;
//              #[cfg(feature = "c-window")]
//              mod c_window;
//
//              // The Window the rest of the program gets: Rust's, or the old C-backed one.
//              #[cfg(feature = "c-window")]
//              pub use c_window::Window;
//              #[cfg(not(feature = "c-window"))]
//              pub use cocoa::Window;
//
//      lessons/platform/c_window.rs   keeps ONLY: the `unsafe extern "C"` block with the
//          three C functions, the `Window` struct and its `impl` (open, frame, key_down,
//          width, height). It starts with
//              use super::{Claim, Key, WindowError, check_args, check_frame_len, claim};
//          (plus what it already imported: CString, c_char, c_int, PhantomData). The R0
//          `PhantomData<*const ()>` field STAYS there: it is the C backend's way of being
//          main-thread-only. Its module doc says: "R0-R9's window, kept behind
//          `--features c-window`".
//
//  (2) lessons/lib.rs: replace   #[allow(unsafe_code)] pub mod window;   by
//
//          #[allow(unsafe_code)]
//          pub mod platform;
//          pub use platform as window; // the old path keeps working: no game file changes
//
//  (3) Cargo.toml, below the `[dependencies]` table:
//
//          # R10: the old C window, on request: cargo run --features c-window
//          [features]
//          c-window = []
//
//      and in the [[test]] tables:
//
//          [[test]]
//          name = "api_pin"
//          path = "tests/r10/api_pin.rs"
//
//      and in the R10 part of the [[example]] list, remove the `# ` from the new
//      r10_smoke_window lines. (The r10_4 lines stay commented until step 8.)
//
//  (4) lessons/build.rs: the C window is now compiled ONLY when asked. At the very start
//      of `main`, before anything else, add
//
//          if std::env::var_os("CARGO_FEATURE_C_WINDOW").is_none() {
//              // The Rust window needs no C: only tell cargo when to rerun this script.
//              println!("cargo:rerun-if-changed=lessons/build.rs");
//              return;
//          }
//
//      The rest of the script (clang, ar, the 8 `cargo:` lines) stays as it is.
//
//  (5) Check, BEFORE the new files:  cargo test --features c-window  and
//      cargo run --release --features c-window -- lessons/assets/level2.txt
//      Expected: exactly as in R9. (Without the feature nothing links the C library any
//      more, and `Window` is the stub below: do not run the game that way yet.)
//
// =====================================================================================
// =====================================================================================
//  BLOCK B: lessons/platform/objc.rs   (a NEW file: copy everything below down to BLOCK C)
// =====================================================================================
//! The Objective-C runtime, wrapped so that the rest of the window code stays short.
//!
//! What is here: the raw runtime functions (TODO-2), `class` / `sel` / `nsstring` (TODO-2),
//! an RAII `AutoreleasePool` (TODO-2) and the `msg_send!` macro (TODO-1). Every `unsafe`
//! block of this file has a `// SAFETY:` comment.

#![allow(dead_code)] // TODO-7: delete this line, then fix every warning it was hiding

use std::ffi::{CStr, c_void};

/// An Objective-C object (C: `id`). `nil` is a null pointer.
pub type Id = *mut c_void;
/// A method name (C: `SEL`).
pub type Sel = *const c_void;
/// A class object (also an object).
pub type Class = *mut c_void;
/// Objective-C's `NSUInteger`: 64 bits, unsigned.
pub type NSUInteger = usize;
/// Objective-C's `NSInteger`: 64 bits, signed.
pub type NSInteger = isize;

// PROVIDED: link the frameworks whose CLASSES we look up by name. A class that is not
// linked does not exist at run time: `class(c"NSWindow")` would be `None`.
#[link(name = "Foundation", kind = "framework")] // NSString, NSNumber, NSDate, NSAutoreleasePool
unsafe extern "C" {}
#[link(name = "AppKit", kind = "framework")] // NSApplication, NSWindow, NSEvent
unsafe extern "C" {}
#[link(name = "QuartzCore", kind = "framework")] // CATransaction, CALayer
unsafe extern "C" {}

// TODO(you) TODO-2a: the five functions of the Objective-C runtime (libobjc). This is
//   the extern block of your C window.c's includes <objc/runtime.h> and <objc/message.h>
//   turned into Rust. Declare them `pub(crate)`, in this order, inside the block below:
//
//       id    objc_getClass(const char *name);        -> `Class` (a null pointer if unknown)
//       SEL   sel_registerName(const char *name);     -> `Sel`
//       id    objc_msgSend(id, SEL, ...);             -> declare it with NO parameters and no
//                                                        result: `pub(crate) fn objc_msgSend();`
//                                                        (r10_2: every call supplies its own type)
//       void *objc_autoreleasePoolPush(void);         -> `*mut c_void`
//       void  objc_autoreleasePoolPop(void *pool);
//
//   Add `c_char` to the `use std::ffi::{...}` line above.
//
// HOW TO APPROACH IT: r10_2 has all five, written for the lesson program. Copy the types
//   from there, and add `pub(crate)` to each.
// HINT 1 (only read if stuck): `#[link(name = "objc")]` goes on the block, like the
//        `#[link(...)]` lines above (this one is not a framework: no `kind`).
// HINT 2: the block is `unsafe extern "C" { pub(crate) fn objc_getClass(name: *const c_char) -> Class; ... }`.
// HINT 3: do this step BEFORE TODO-1: the macro calls `objc_msgSend` and `sel`.
unsafe extern "C" {
    // your five declarations go here
}

// TODO(you) TODO-1: the `msg_send!` macro (~10 lines). Lesson r10_3 is the tool kit, and
//   r10_2 the expansion you write by hand.
//
//   The call:      msg_send!(receiver, c"selector:with:", a: TypeA, b: TypeB => ReturnType)
//                  msg_send!(receiver, c"length" => NSUInteger)           (no arguments)
//   must mean:     transmute `objc_msgSend` into  unsafe extern "C" fn(Id, Sel, TypeA, TypeB) -> ReturnType
//                  and call it with  (receiver, sel(c"selector:with:"), a, b).
//   Rules of the design (so that every file can use it the same way):
//     - the arguments are IDENTIFIERS (`a: TypeA`), never expressions: the follow-set rule
//       of r10_3 (d). A caller writes `let frame = ...;` first.
//     - the macro contains NO `unsafe { }` itself: every call site writes its own
//       `// SAFETY:` comment and `unsafe { msg_send!(...) }`.
//     - the expansion is ONE expression (a block `{{ ... }}`), so `let n: usize = unsafe { msg_send!(..) };` works.
//
//   Until you write it, the macro below accepts anything and panics with
//   "not yet implemented: TODO-1": the rest of the crate builds, and the tests that need it fail.
//
// HOW TO APPROACH IT:
//   1. By hand, on paper or in a comment, write the expansion for `length` (zero arguments)
//      and for `numberWithDouble:` with `let x = 2.5;` (one argument), as in r10_2.
//   2. Mark what DIFFERS between the two: receiver, selector, the argument names, the
//      argument types, the return type. Only those become fragments.
//   3. Write the pattern, then the expansion with `$( ... )*` around the argument parts.
// HINT 1 (only read if stuck): the pattern is
//        ($obj:expr, $sel:expr $(, $arg:ident : $ty:ty)* => $ret:ty)
// HINT 2: the expansion is a block `{{ ... }}` with two statements:
//        let f = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(ID, SEL $(, $ty)*) -> $ret>(
//                    OBJC_MSGSEND as unsafe extern "C" fn());
//        f($obj, SEL_CALL($sel) $(, $arg)*)
//        where ID, SEL, OBJC_MSGSEND, SEL_CALL are the paths of the four things the macro uses.
// HINT 3: the expansion is pasted into OTHER files, so the four paths are absolute:
//        `$crate::platform::objc::Id`, `$crate::platform::objc::Sel`,
//        `$crate::platform::objc::objc_msgSend`, `$crate::platform::objc::sel`.
//        (`objc_msgSend` and `sel` must be `pub(crate)`: they are.) `transmute` is
//        `std::mem::transmute`, also written in full.
#[allow(unused_macros)] // TODO-7: delete this line
macro_rules! msg_send {
    ($($tokens:tt)*) => {{ todo!("TODO-1 msg_send!") }};
}
#[allow(unused_imports)] // TODO-7: delete this line
pub(crate) use msg_send;

// TODO(you) TODO-2b: `class`, `sel`, `AutoreleasePool`, `nsstring` (~30 lines in all).
//   All four are safe functions around ONE or TWO small `unsafe` blocks each, and every
//   block gets a `// SAFETY:` comment with the three parts of r10_1 (g): the invariant,
//   who guarantees it, for how long. Compare with your C helpers `cls`, `sel` and
//   `nsstring`, and with `window_frame`'s `NSAutoreleasePool` lines.
//
// HOW TO APPROACH IT, in this order (run `cargo test class_lookup` first, then the rest):
//   1. `class`: call `objc_getClass`; a null result is `None`, otherwise `Some`.
//   2. `sel`: one call of `sel_registerName`. (It cannot fail: it registers the name if it is new.)
//   3. `AutoreleasePool::new` = `objc_autoreleasePoolPush()`, kept in the field;
//      `drop` = `objc_autoreleasePoolPop(self.0)`. That is all: RAII (r0_4).
//   4. `nsstring`: `CString::new(s)` first (`.ok()?` turns an interior NUL into `None`),
//      then `[NSString stringWithUTF8String:]` with `msg_send!` on `class(c"NSString")`.
//      The string is AUTORELEASED: it dies with the nearest pool, so the caller needs one.
// HINT 1 (only read if stuck): in your C `nsstring` the cast was
//        id (*)(id, SEL, const char *). The Rust `msg_send!` argument is `utf8: *const c_char`.
// HINT 2: `let p = unsafe { objc_getClass(name.as_ptr()) };  if p.is_null() { None } else { Some(p) }`
// HINT 3: inside `nsstring` bind first: `let c = CString::new(s).ok()?;  let utf8 = c.as_ptr();`
//        and `let cls = class(c"NSString")?;` then
//        `unsafe { msg_send!(cls, c"stringWithUTF8String:", utf8: *const c_char => Id) }`.
//        `c` must live until after the call: do not write `CString::new(s).ok()?.as_ptr()`
//        (that is the dangling pointer of r0_3 (c)). The result may still be NULL: return
//        `None` for it too.

/// Looks up a class by name (`NSString`, `NSWindow`, ...). `None` if there is no such class.
pub fn class(_name: &CStr) -> Option<Class> {
    todo!("TODO-2 class")
}

/// The selector (method name) for `name`, such as `c"setTitle:"`.
pub fn sel(_name: &CStr) -> Sel {
    todo!("TODO-2 sel")
}

/// A new autoreleased `NSString` with the text of `s`. `None` if `s` contains a NUL byte
/// (C would cut it off there). Needs an [`AutoreleasePool`] to be alive.
pub fn nsstring(_s: &str) -> Option<Id> {
    todo!("TODO-2 nsstring")
}

/// An open Objective-C autorelease pool: every autoreleased object made while it is alive
/// is freed when it is dropped. One per frame keeps the memory flat. Keep it in a variable
/// (`let _pool = AutoreleasePool::new();`): `let _ = AutoreleasePool::new();` would drop it
/// on the spot.
#[must_use = "the pool is closed when it is dropped: keep it in a variable"]
pub struct AutoreleasePool(*mut c_void);

impl AutoreleasePool {
    /// Opens a pool on this thread.
    pub fn new() -> AutoreleasePool {
        todo!("TODO-2 AutoreleasePool::new")
    }
}

impl Default for AutoreleasePool {
    fn default() -> AutoreleasePool {
        AutoreleasePool::new()
    }
}

impl Drop for AutoreleasePool {
    fn drop(&mut self) {
        // TODO(you) TODO-2: close the pool (`objc_autoreleasePoolPop`) with a SAFETY comment:
        // `self.0` is the token of the matching push, and a pool is popped once, here.
    }
}

#[cfg(test)]
#[path = "../../tests/r10/objc_tests.rs"]
mod tests;

// =====================================================================================
//  BLOCK C: lessons/platform/cg.rs   (a NEW file: copy everything below down to BLOCK D)
// =====================================================================================
//! CoreGraphics and CoreFoundation: the picture side of the window.
//!
//! What is here: C-layout geometry structs (TODO-3), the raw functions (provided), and RAII
//! wrappers over the C objects: `ColorSpace` (provided) and `CgImage` (TODO-3).

#![allow(dead_code)] // TODO-7: delete this line, then fix every warning it was hiding

use super::objc::Id;
use std::ffi::c_void;

// ---- Geometry: structs that cross into Cocoa BY VALUE -------------------------------------
//
// TODO(you) TODO-3a: add `#[repr(C)]` to each of the three structs. Right now they have
//   Rust's default layout, which is not C's. Apple's header (CGGeometry.h) says:
//       struct CGPoint { CGFloat x; CGFloat y; };       (CGFloat is a double on 64 bits)
//       struct CGSize  { CGFloat width; CGFloat height; };
//       struct CGRect  { CGPoint origin; CGSize size; };
//   The fields below are already in that order and use `f64`.
//
// HOW TO APPROACH IT: r10_1 section 2 (a) and (b). With `repr(C)` the sizes are 16, 16 and 32 bytes
//   and a `CGRect` is passed in d0..d3 (four doubles): `size_of`, `offset_of!`: the test
//   `cgrect_layout` pins them. (Rust's default layout would very probably give the same
//   numbers for these three types, so that test cannot catch a missing `repr(C)`: YOU
//   must put it there. Why does it matter anyway? Because the default layout is allowed to
//   change with the next compiler.)
// HINT 1 (only read if stuck): the attribute goes on the line above `pub struct`.
// HINT 2: keep the `derive` line: the tests compare and copy these values.

/// A point (C: `CGPoint`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CGPoint {
    /// Distance from the left.
    pub x: f64,
    /// Distance from the bottom (Cocoa's y axis points up).
    pub y: f64,
}

/// A size (C: `CGSize`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CGSize {
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
}

/// A rectangle (C: `CGRect`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CGRect {
    /// The corner nearest to the origin.
    pub origin: CGPoint,
    /// The extent.
    pub size: CGSize,
}

// ---- The C declarations (PROVIDED, from the CoreGraphics and CoreFoundation headers) -------

type CFTypeRef = *const c_void;
type CFAllocatorRef = *const c_void;
type CFStringRef = *const c_void;
type CFDataRef = *const c_void;
type CGColorSpaceRef = *mut c_void;
type CGDataProviderRef = *mut c_void;
type CGImageRef = *mut c_void;
type CGFloat = f64;

/// `kCGImageAlphaNoneSkipFirst` (CGImage.h): no alpha channel; the first byte is unused.
pub const K_CG_IMAGE_ALPHA_NONE_SKIP_FIRST: u32 = 6;
/// `kCGBitmapByteOrder32Little` (CGImage.h): each 32-bit pixel is stored little-endian.
pub const K_CG_BITMAP_BYTE_ORDER_32_LITTLE: u32 = 2 << 12;
/// `kCGRenderingIntentDefault` (CGColorSpace.h).
const K_CG_RENDERING_INTENT_DEFAULT: i32 = 0;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    // `length` is a CFIndex (a signed `long`: `isize`). It COPIES the bytes.
    fn CFDataCreate(allocator: CFAllocatorRef, bytes: *const u8, length: isize) -> CFDataRef;
    fn CFRelease(object: CFTypeRef);
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGColorSpaceSRGB: CFStringRef;

    fn CGColorSpaceCreateWithName(name: CFStringRef) -> CGColorSpaceRef;
    fn CGColorSpaceRelease(space: CGColorSpaceRef);

    fn CGDataProviderCreateWithCFData(data: CFDataRef) -> CGDataProviderRef;
    fn CGDataProviderRelease(provider: CGDataProviderRef);

    fn CGImageCreate(
        width: usize,
        height: usize,
        bits_per_component: usize,
        bits_per_pixel: usize,
        bytes_per_row: usize,
        space: CGColorSpaceRef,
        bitmap_info: u32,
        provider: CGDataProviderRef,
        decode: *const CGFloat,
        should_interpolate: bool,
        intent: i32,
    ) -> CGImageRef;
    fn CGImageRelease(image: CGImageRef);
    fn CGImageGetWidth(image: CGImageRef) -> usize;
    fn CGImageGetHeight(image: CGImageRef) -> usize;
}

// ---- ColorSpace (PROVIDED: the model for your CgImage) ---------------------------------------

/// An sRGB colour space. Owns one CoreGraphics object and releases it when dropped.
pub struct ColorSpace(CGColorSpaceRef);

impl ColorSpace {
    /// The sRGB colour space, or `None` if CoreGraphics cannot make it.
    pub fn srgb() -> Option<ColorSpace> {
        // SAFETY: `kCGColorSpaceSRGB` is a constant CFString that CoreGraphics fills in
        // before `main` runs and never changes; it is valid for the whole program.
        let name = unsafe { kCGColorSpaceSRGB };
        // SAFETY: `name` is a valid CFString (above). The function returns a NEW colour
        // space that we own (or NULL), released exactly once in `drop`.
        let space = unsafe { CGColorSpaceCreateWithName(name) };
        if space.is_null() {
            None
        } else {
            Some(ColorSpace(space))
        }
    }

    // The raw pointer, for the C calls of this module. Valid as long as `self` lives.
    fn as_ptr(&self) -> CGColorSpaceRef {
        self.0
    }
}

impl Drop for ColorSpace {
    fn drop(&mut self) {
        // SAFETY: `self.0` is non-null (checked in `srgb`, the only constructor), came from
        // a Create function, and was not released before: `drop` runs once.
        unsafe { CGColorSpaceRelease(self.0) };
    }
}

// ---- CgImage (TODO-3) ---------------------------------------------------------------------------

/// An image CoreGraphics can show (a `CGImage`). Owns one reference; released when dropped.
pub struct CgImage(CGImageRef);

impl CgImage {
    // TODO(you) TODO-3b: from_pixels (~25 lines). Build a CGImage from a COPY of `pixels`
    //   (row-major, `width * height` numbers `0x00RRGGBB`), in the colour space `cs`. This
    //   is your C `show_pixels` (SECTION 4), without the layer part. In order:
    //     1. `check_frame_len(pixels.len(), width, height)` (panics on a wrong size: R0; add
    //        `use super::check_frame_len;` at the top of the file).
    //     2. `CFDataCreate(null, bytes, length)`: COPIES the bytes. `bytes` is
    //        `pixels.as_ptr() as *const u8`; `length` is the byte count, `pixels.len() * 4`,
    //        as an `isize`. NULL result -> `None`.
    //     3. `CGDataProviderCreateWithCFData(data)`: NULL -> release `data`, return `None`.
    //     4. `CGImageCreate(width, height, 8, 32, width * 4, cs.as_ptr(),
    //            K_CG_IMAGE_ALPHA_NONE_SKIP_FIRST | K_CG_BITMAP_BYTE_ORDER_32_LITTLE, provider,
    //            null, false, K_CG_RENDERING_INTENT_DEFAULT)`
    //        (8 bits per component, 32 per pixel, `width * 4` bytes per row: M7 explained why the
    //        flags describe 0x00RRGGBB on a little-endian machine).
    //     5. Release `provider` and `data`: the image keeps its OWN references to what it needs.
    //     6. NULL image -> `None`, otherwise `Some(CgImage(image))`.
    //
    // HOW TO APPROACH IT: first write it with NO error handling, only the happy path, and
    //   run `cargo test cg_image`. Then add the `is_null()` checks and the releases (the
    //   steps 2, 3 and 6 above), one at a time. Every Create has exactly ONE Release.
    //   Hold on: do the `CFRelease`/`CGDataProviderRelease` calls come right after step 4?
    //   Think about when each object is no longer needed by YOU.
    // HINT 1 (only read if stuck): `std::ptr::null()` for the allocator and for `decode`
    //        (NULL means "default decode array"). The `bool` is `should_interpolate`: false.
    // HINT 2: each C call is its own small `unsafe` block with its own SAFETY comment
    //        (`pixels` is valid for `len * 4` bytes because it is a `&[u32]` of that length;
    //        `data` is a non-null CFData we own; and so on).
    // HINT 3: CFRelease wants a `CFTypeRef`: `data` already is one. `CGDataProviderRelease(provider)`
    //        and `CFRelease(data)` after `CGImageCreate`, whether or not it succeeded.
    //        Why is releasing right after creating the image not a use-after-free? The image
    //        retained them: the ownership rule of Core Foundation ("Create" gives +1, a
    //        function that stores the object takes its own +1).
    /// Makes an image from a copy of `pixels` (`width * height` numbers `0x00RRGGBB`, row by
    /// row). `None` if CoreGraphics fails. Panics if `pixels` has the wrong length.
    pub fn from_pixels(
        _pixels: &[u32],
        _width: usize,
        _height: usize,
        _cs: &ColorSpace,
    ) -> Option<CgImage> {
        todo!("TODO-3 from_pixels")
    }

    /// The image as an Objective-C object (a `CGImage` is toll-free: `layer.contents = image`).
    pub fn as_id(&self) -> Id {
        self.0 as Id
    }

    /// Width in pixels.
    pub fn width(&self) -> usize {
        // SAFETY: `self.0` is a live CGImage: made in `from_pixels`, released only in `drop`.
        unsafe { CGImageGetWidth(self.0) }
    }

    /// Height in pixels.
    pub fn height(&self) -> usize {
        // SAFETY: as in `width`.
        unsafe { CGImageGetHeight(self.0) }
    }
}

impl Drop for CgImage {
    fn drop(&mut self) {
        // TODO(you) TODO-3c: release the image: `CGImageRelease(self.0)`, with a SAFETY
        // comment (the three parts of r10_1 (g)). `ColorSpace`'s Drop above is the model.
    }
}

#[cfg(test)]
#[path = "../../tests/r10/cg_tests.rs"]
mod tests;

// =====================================================================================
//  BLOCK D: lessons/platform/cocoa.rs   (a NEW file: copy everything below down to BLOCK E)
// =====================================================================================
//! The Rust window: the same Cocoa calls as your C `window.c`, made with `msg_send!`.
//!
//! The public API is the one of R0, character for character, so not one game file
//! changes. What is different inside: the state lives in the `Window` value instead of C's
//! `static` globals, a C `drain` or `release` you could forget is a `Drop`, and the
//! pure decisions (which key, what to do with an event, how long to sleep) are small
//! functions with tests.

#![allow(dead_code)] // TODO-7: delete this line, then fix every warning it was hiding

use super::cg::ColorSpace;
use super::objc::Id;
use super::{Claim, KEY_COUNT, Key, WindowError};
use std::time::{Duration, Instant};

// ---- Constants (PROVIDED: copied from your window.c SECTION 1, with Apple's names) ---------

const ACTIVATION_POLICY_REGULAR: isize = 0; // NSApplicationActivationPolicyRegular (NSRunningApplication.h)
const STYLE_TITLED: usize = 1 << 0; // NSWindowStyleMaskTitled (NSWindow.h)
const STYLE_CLOSABLE: usize = 1 << 1; // NSWindowStyleMaskClosable
const STYLE_MINIATURIZABLE: usize = 1 << 2; // NSWindowStyleMaskMiniaturizable
const BACKING_STORE_BUFFERED: usize = 2; // NSBackingStoreBuffered (NSGraphics.h)
const EVENT_KEY_DOWN: usize = 10; // NSEventTypeKeyDown (NSEvent.h)
const EVENT_KEY_UP: usize = 11; // NSEventTypeKeyUp
const MODIFIER_COMMAND: usize = 1 << 20; // NSEventModifierFlagCommand

/// One frame at 60 frames per second (the C code's `frame_ns`).
const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);

/// macOS key codes (physical key positions, Events.h `kVK_...`), in the order of `Key::ALL`:
/// W A S D Up Down Left Right Space Tab M Escape F12. PROVIDED, copied from your window.c.
const KEYCODES: [u16; KEY_COUNT] = [13, 0, 1, 2, 126, 125, 123, 124, 49, 48, 46, 53, 111];

// Two NSString constants that AppKit and QuartzCore export (your C `extern id const ...`).
// PROVIDED. Reading an extern static is `unsafe` (r10_1 (d)).
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    static NSDefaultRunLoopMode: Id;
}
#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {
    static kCAFilterNearest: Id;
}

// ---- The window --------------------------------------------------------------------------------

/// The one window of the program. Cocoa may only be used from the main thread, and the raw
/// pointers inside make the compiler keep a `Window` on the thread that made it.
pub struct Window {
    width: usize,
    height: usize,
    app: Id,    // the NSApplication (a shared object: we do not own it)
    window: Id, // the NSWindow: OWNED by us (+1 from alloc), released in `drop`
    layer: Id,  // the CALayer that shows the picture (owned by the window's view)
    colorspace: ColorSpace,
    keys: [bool; KEY_COUNT],
    next_frame: Instant, // when the frame just finished was due (see `pace`)
    _claim: Claim,       // LAST on purpose: released after the window is closed
}

impl Window {
    // TODO(you) TODO-4: open (~40 lines). Your C `window_open` (SECTION 3), line by line, with
    //   `msg_send!`. Every Objective-C line is a comment above the Rust one (as in C). Make the
    //   pieces in THIS order, and return `Err(WindowError::OpenFailed)` when a lookup or `init`
    //   gives null:
    //     1. `let Some(claim) = claim() else { ... AlreadyOpen }` and `check_args(...)?` (R0).
    //     2. `let _pool = AutoreleasePool::new();`. It closes by itself on EVERY return,
    //        also the early ones: in C you had to write `drain` before each `return`.
    //     3. app: `[NSApplication sharedApplication]`; `[app setActivationPolicy:Regular]`;
    //        `[app finishLaunching]`.
    //     4. window: `[[NSWindow alloc] initWithContentRect:frame styleMask:... backing:Buffered defer:NO]`.
    //        `frame` is a `CGRect` BY VALUE: origin (0, 0), size (width * scale, height * scale)
    //        as `f64`. Style = Titled | Closable | Miniaturizable. Null -> `OpenFailed`.
    //     5. `[window setReleasedWhenClosed:NO]` (we own it), `[window setTitle:nsstring(title)]`,
    //        `[window center]`.
    //     6. the layer: `[[window contentView] setWantsLayer:YES]`; `layer = [[window contentView] layer]`;
    //        `[layer setMagnificationFilter:kCAFilterNearest]` (sharp pixels).
    //     7. `[window makeKeyAndOrderFront:nil]`, `[app activateIgnoringOtherApps:YES]`.
    //     8. `ColorSpace::srgb()` (`None` -> `OpenFailed`); `next_frame = Instant::now()`.
    //     9. `Ok(Window { ... })`.
    //   Add the `use` lines you need (`AutoreleasePool`, `class`, `msg_send`, `nsstring`,
    //   `NSUInteger`, `CGPoint`, `CGRect`, `CGSize`, `check_args`, `claim`).
    //
    // HOW TO APPROACH IT: do the steps ONE AT A TIME, in order, and run
    //   `cargo run --example r10_smoke_window` after each group (it opens, then the panic of the
    //   `todo!` in `frame` closes it: that is expected). First 1-3, then 4, then 5-7. A call that
    //   "does nothing" is usually a misspelled selector or class name (the symptom is a
    //   null `Id`: use `println!("{window:?}")` while debugging, `0x0` is nil) or a wrong type
    //   in the `msg_send!` (the symptom is garbage or a crash: compare the type with Apple's header).
    //   Keep each `unsafe` block to ONE Cocoa call, or a few with the same reason, and
    //   give every block its own SAFETY comment: "`app` is the live NSApplication; setTitle: takes
    //   one NSString; we are on the main thread".
    // HINT 1 (only read if stuck): `let Some(cls) = class(c"NSWindow") else { return Err(...) };`
    //        or `class(c"NSWindow").ok_or(WindowError::OpenFailed)?`. A `msg_send!` argument is
    //        always a NAME: `let policy = ACTIVATION_POLICY_REGULAR;` then `policy: isize`.
    // HINT 2: `let frame = CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: ..., height: ... } };`
    //        then   msg_send!(w, c"initWithContentRect:styleMask:backing:defer:",
    //                   frame: CGRect, style: usize, backing: usize, defer: bool => Id)
    //        (`defer` is not a Rust keyword: it is fine as a name). `nil` is `std::ptr::null_mut()`.
    // HINT 3: the extern statics: `let mode = unsafe { NSDefaultRunLoopMode };` and
    //        `let nearest = unsafe { kCAFilterNearest };` each in their own tiny block (SAFETY:
    //        constants the frameworks fill in before `main`). Then pass `nearest: Id` to
    //        `setMagnificationFilter:`. The `title` for `nsstring` is the `&str` argument
    //        of `open` (`check_args` already proved it has no NUL).
    /// Opens the window: `width` x `height` pixels, each drawn `scale` x `scale`. Call it on
    /// the main thread. Fails with [`WindowError`] for bad arguments, a window that is
    /// already open, or when macOS cannot create the window.
    pub fn open(
        _title: &str,
        _width: usize,
        _height: usize,
        _scale: usize,
    ) -> Result<Window, WindowError> {
        todo!("TODO-4 open")
    }

    // TODO(you) TODO-5d: frame (~12 lines). Your C `window_frame`, in this order:
    //     a pool; `pump_events`; `visible` = `[window isVisible]`; if visible, `show_pixels`;
    //     the pool ends (before the wait: the pause must not hold the pool open); if visible,
    //     `wait_for_next_frame`; return `visible`.
    //   HOW TO APPROACH IT: write it LAST (it only calls the pieces below). Test with
    //   `cargo run --example r10_smoke_window`: the eight colour bars appear
    //   and the window closes with Escape.
    // HINT 1 (only read if stuck): `let pool = AutoreleasePool::new();` and later `drop(pool);`
    //        ends it early, on purpose, before the wait.
    // HINT 2: `isVisible` returns a BOOL: `=> bool`.
    // HINT 3: if `frame` returns `false` the game stops: that is how the red button works.
    /// Shows `pixels` (`width * height` numbers `0x00RRGGBB`), handles events, and waits so
    /// that the game runs at 60 frames per second. Returns `false` once the window is closed.
    /// Panics if `pixels` has the wrong length.
    pub fn frame(&mut self, _pixels: &[u32]) -> bool {
        todo!("TODO-5 frame")
    }

    /// Is `key` held down right now?
    pub fn key_down(&self, key: Key) -> bool {
        self.keys[key as usize]
    }

    /// Width of the pixel buffer.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height of the pixel buffer.
    pub fn height(&self) -> usize {
        self.height
    }

    // TODO(you) TODO-5c: pump_events (~20 lines). Your C `pump_events` (SECTION 5):
    //     distant_past = `[NSDate distantPast]`; loop { event =
    //     `[app nextEventMatchingMask:~0 untilDate:distant_past inMode:NSDefaultRunLoopMode dequeue:YES]`;
    //     null -> break; read the event's `type`, `modifierFlags`, `keyCode`; ask `classify`
    //     what to do: SetKey(key, down) -> `self.keys[key as usize] = down`; Swallow -> nothing;
    //     PassOn -> `[app sendEvent:event]` }. After the loop `[app updateWindows]`, and if
    //     `[app isActive]` is false, set every key to false (so a ⌘-Tab never leaves a key stuck).
    //   HOW TO APPROACH IT: write the loop with `classify` first, WITHOUT the "not active"
    //   part, run the smoke example and press keys; then add the "not active" part and try
    //   ⌘-Tab. The mask `~0` is `u64::MAX` as a `NSUInteger` (`usize::MAX`).
    // HINT 1 (only read if stuck): the types: `type` and `modifierFlags` are NSUInteger
    //        (`usize`), `keyCode` is an `unsigned short` (`u16`), `isActive` is `bool`.
    // HINT 2: `msg_send!(self.app, c"nextEventMatchingMask:untilDate:inMode:dequeue:",
    //        mask: usize, until: Id, mode: Id, dequeue: bool => Id)`. Bind `mask`, `until`,
    //        `mode`, `dequeue` as locals first.
    // HINT 3: a `loop { ... if event.is_null() { break; } ... }` and a `match classify(..)`.
    //        `self.app` is a plain `Id` (a `Copy` pointer): copy it into a local `let app = self.app;`
    //        if the borrow checker complains about `self` in the same statement as `self.keys`.
    fn pump_events(&mut self) {
        todo!("TODO-5 pump_events")
    }

    // TODO(you) TODO-5b: show_pixels (~15 lines). Your C `show_pixels` (SECTION 4), now that
    //   `CgImage` does the images: `let image = CgImage::from_pixels(pixels, self.width, self.height,
    //   &self.colorspace)`; if that is `None`, just return (skip this frame's picture). Then
    //   `[CATransaction begin]`, `[CATransaction setDisableActions:YES]` (no fade animation),
    //   `[layer setContents:image.as_id()]`, `[CATransaction commit]`. The image is released when
    //   `image` goes out of scope at the end of the function: no release call here.
    //   HOW TO APPROACH IT: you can write this one BEFORE `pump_events`: call it from `frame`
    //   by hand with a fixed picture and look at the window.
    // HINT 1 (only read if stuck): `CATransaction` is a CLASS: `class(c"CATransaction")` and then
    //        class methods (`begin`, `commit`) return nothing: `=> ()`.
    // HINT 2: `let image = CgImage::from_pixels(pixels, self.width, self.height, &self.colorspace);`
    //        and `let Some(image) = image else { return; };`
    // HINT 3: bind `let contents = image.as_id();` and use `contents: Id`. Do NOT drop `image`
    //        early; the layer keeps its own reference after `setContents:`.
    fn show_pixels(&self, _pixels: &[u32]) {
        todo!("TODO-5 show_pixels")
    }

    // TODO(you) TODO-5e: wait_for_next_frame (~6 lines). `pace` (below) decides; this method
    //   asks it and does what it says:
    //     let (next, sleep) = pace(self.next_frame, Instant::now());
    //     self.next_frame = next;    and if `sleep` is not zero, `std::thread::sleep(sleep)`.
    //   The test is the smoke example: it prints the frames per second at the end (59 to 61).
    // HINT 1 (only read if stuck): `Duration::is_zero()`. HINT 2: three lines, no more.
    // HINT 3: `std::thread::sleep(sleep)` needs `use std::thread;` or the full path.
    fn wait_for_next_frame(&mut self) {
        todo!("TODO-5 wait_for_next_frame")
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // TODO(you) TODO-6: close the window for real. R0's C window could never close; now
        //   `Escape` and the red button end the program and the window disappears at once:
        //     `[window close]`, then `[window release]` (we own it: `alloc` gave +1 and
        //     `setReleasedWhenClosed:NO` told AppKit not to release it for us).
        //   The fields are dropped AFTER this body, in declaration order: the colour space,
        //   then the claim (so a new `Window::open` works only after the old one is gone).
        //
        // HOW TO APPROACH IT: two `msg_send!` calls with `=> ()`, each in its own `unsafe` block with
        //   a SAFETY comment (`self.window` is the live NSWindow made in `open`; this is the
        //   only place that releases it, and `drop` runs once; main thread, because a `Window`
        //   cannot leave it). Put an AutoreleasePool around them: `close` may autorelease things.
        // HINT 1 (only read if stuck): `release` is a method like any other: `c"release"`.
        // HINT 2: a window that was never fully opened cannot exist: `open` returns an `Err`
        //        before it builds the `Window`, so `self.window` is never null here.
        // Check: the smoke example's Escape ends it at once; `echo $?` prints 0.
    }
}

// ---- Pure decisions (TODO-5a): tested, no Cocoa involved -----------------------------------------

/// What `pump_events` does with one event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EventAction {
    /// A key we know changed: set it to `down`. The event is NOT passed on.
    SetKey(Key, bool),
    /// A key event for a key we do not use (or none we know): ignore it, and do NOT pass it
    /// on either (macOS would beep at an "unhandled" key).
    Swallow,
    /// Anything else (mouse clicks, the close button, a key with ⌘ held): `[app sendEvent:]`.
    PassOn,
}

// TODO(you) TODO-5a: key_for_code (~3 lines). The `Key` whose macOS key code is `code`, or
//   `None`. `KEYCODES[i]` is the code of `Key::ALL[i]`: find the position, return the key.
//     13 -> Some(Key::W)    123 -> Some(Key::Left)    12 -> None
// HOW TO APPROACH IT: the position of the first element equal to `code`: an iterator method
//   (r7_1). `?` on an `Option` returns `None` early (r6).
// HINT 1 (only read if stuck): `KEYCODES.iter().position(|&c| c == code)`.
// HINT 2: `let i = ...?;` then `Some(Key::ALL[i])`.
// HINT 3: or in one line: `.map(|i| Key::ALL[i])`.
fn key_for_code(_code: u16) -> Option<Key> {
    todo!("TODO-5 key_for_code")
}

// TODO(you) TODO-5a: classify (~10 lines). Your C `pump_events` decision, as a function:
//   an event of `event_type` with modifier `flags` and key `code`:
//     - a key-down or key-up (`EVENT_KEY_DOWN` / `EVENT_KEY_UP`) WITHOUT the Command flag:
//         the key is known (`key_for_code`)  -> SetKey(key, event_type == EVENT_KEY_DOWN)
//         the key is unknown                 -> Swallow
//     - everything else, including a key event WITH the Command flag -> PassOn
//   (Other flags, shift, option, caps lock, change nothing: only `MODIFIER_COMMAND` counts.)
// HOW TO APPROACH IT: three cases on paper first. Then an `if` for "is it a key event without
//   command", and a `match` on `key_for_code(code)` inside.
// HINT 1 (only read if stuck): the flag test is `flags & MODIFIER_COMMAND != 0`.
// HINT 2: `let is_key = event_type == EVENT_KEY_DOWN || event_type == EVENT_KEY_UP;`
// HINT 3: `match key_for_code(code) { Some(key) => EventAction::SetKey(key, event_type == EVENT_KEY_DOWN), None => EventAction::Swallow }`
fn classify(_event_type: usize, _flags: usize, _code: u16) -> EventAction {
    todo!("TODO-5 classify")
}

// TODO(you) TODO-5a: pace (~8 lines). The frame clock of your C `wait_for_next_frame`
//   (SECTION 6), as a pure function so it can be tested without sleeping.
//   `next_frame` is the moment the frame that just ended was due; `now` is the time now.
//   Return `(due, sleep)`: `due` = `next_frame + FRAME` is when the NEXT frame is due, and
//   `sleep` is how long to wait until then. Rules (the C code's):
//     - `now` before `due`: sleep `due - now`.
//     - `now` after `due`, but by at most one FRAME: do not sleep (`Duration::ZERO`), keep
//       `due`: the next frames run a little fast until we have caught up.
//     - more than one FRAME late (the debugger, a stall): no sleep and RESTART the clock:
//       `due` becomes `now`, so there is no burst of catch-up frames.
//   Using `next + FRAME` every time (not `now + FRAME`) is what keeps 60 fps from drifting.
// HOW TO APPROACH IT: the three cases on paper with numbers (FRAME = 16.7 ms: next_frame = 0,
//   now = 5 -> (16.7, 11.7); now = 25 -> (16.7, 0); now = 40 -> (40, 0)).
// HINT 1 (only read if stuck): `Instant + Duration` is an `Instant`;
//        `due.saturating_duration_since(now)` is zero when `due` is already past.
// HINT 2: "late by more than one frame" is `now > due + FRAME`.
// HINT 3: `if now > due + FRAME { (now, Duration::ZERO) } else { (due, due.saturating_duration_since(now)) }`
fn pace(_next_frame: Instant, _now: Instant) -> (Instant, Duration) {
    todo!("TODO-5 pace")
}

#[cfg(test)]
#[path = "../../tests/r10/cocoa_tests.rs"]
mod tests;

// =====================================================================================
//  BLOCK E: lessons/platform/asm.rs   (a NEW file: copy everything below to the end)
// =====================================================================================
//! A glimpse of inline assembly: the ARM64 generic timer, read with one instruction.
//!
//! `unsafe` code of this file is the smallest in the project: one `asm!` per function.
//! Lesson r10_4 explains the syntax and times a sleep with these two functions.

// TODO(you) TODO-8: counter_ticks and counter_frequency (~10 lines in all). Two reads of an
//   ARM64 "system register" with `core::arch::asm!`:
//       cntvct_el0   the virtual count: a number that goes up at a fixed rate
//       cntfrq_el0   how many counts there are per second (24,000,000 on Apple Silicon)
//   `mrs {t}, cntvct_el0` copies the register into a general register `{t}`.
//   Put both functions under `#[cfg(target_arch = "aarch64")]`, and add one line
//   `#[cfg(not(target_arch = "aarch64"))] compile_error!("the asm glimpse is for Apple Silicon");`
//   so that another chip fails loudly instead of silently.
//
// HOW TO APPROACH IT: r10_4 has the syntax with `add`. Declare `let ticks: u64;` first, then
//   one `unsafe { asm!(...) }` that assigns it with `out(reg)`, then return it. The
//   SAFETY comment's argument: this register may be read from user mode on macOS (EL0),
//   the instruction touches no memory and no flags, so the `options` below are TRUE.
// HINT 1 (only read if stuck): `use std::arch::asm;`
// HINT 2: `asm!("mrs {t}, cntvct_el0", t = out(reg) ticks, options(nomem, nostack, preserves_flags))`
// HINT 3: the same with `cntfrq_el0` for the frequency. Do NOT merge the two into one block
//        (one operation per `unsafe` block: TODO-7).
/// The current value of the virtual counter (ticks since an arbitrary start; it never goes
/// back). Divide a DIFFERENCE by [`counter_frequency`] to get seconds.
pub fn counter_ticks() -> u64 {
    todo!("TODO-8 counter_ticks")
}

/// How many counter ticks pass in one second.
pub fn counter_frequency() -> u64 {
    todo!("TODO-8 counter_frequency")
}

#[cfg(test)]
#[path = "../../tests/r10/asm_tests.rs"]
mod tests;
