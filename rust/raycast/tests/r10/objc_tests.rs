// Tests for lessons/platform/objc.rs (R10, TODO-1 and TODO-2). Don't edit this file.
//
// It is part of objc.rs: the starter has these three lines at the very bottom of the file.
//
//     #[cfg(test)]
//     #[path = "../../tests/r10/objc_tests.rs"]
//     mod tests;
//
// (The path is relative to the folder of objc.rs, lessons/platform/.) `use super::*;`
// below means "everything in objc.rs", private items included.
//
// None of these tests opens a window or touches AppKit: `cargo test` runs tests on worker
// threads, and AppKit works only on the main thread. They use only Foundation objects
// (NSString, NSNumber), which may be used from any thread.
//
// Run:  cargo test objc      Which tests pass when:
//   TODO-2a, TODO-2b `class`, `sel`:       class_lookup, sel_is_stable
//   TODO-2b `AutoreleasePool`:             autorelease_pools_nest
//   TODO-1 `msg_send!` + `nsstring`:       nsstring_round_trip, nsstring_rejects_nul
//   TODO-1:                                msg_send_with_args, msg_send_bool_and_object_args
//
// Until TODO-1 is done the macro is a stub that panics with "not yet implemented: TODO-1":
// the tests that use it fail with that message, which is the intended start. The stub
// never returns, so the compiler would warn about unreachable code and unused names in
// these tests: the line below silences exactly those, for the tests only.
#![allow(unreachable_code, unused_unsafe, unused_variables)]

use super::*;
use std::ffi::{CStr, c_char};

#[test]
fn class_lookup() {
    assert!(class(c"NSString").is_some(), "Foundation must be linked");
    assert!(class(c"NSNumber").is_some());
    assert!(class(c"NSWindow").is_some(), "AppKit must be linked");
    assert!(
        class(c"CATransaction").is_some(),
        "QuartzCore must be linked"
    );
    assert!(class(c"NoSuchClass123").is_none());
}

#[test]
fn sel_is_stable() {
    // The runtime hands out ONE pointer per method name.
    assert_eq!(sel(c"length"), sel(c"length"));
    assert_ne!(sel(c"length"), sel(c"count"));
    assert!(!sel(c"setTitle:").is_null());
}

#[test]
fn autorelease_pools_nest() {
    // 1000 pools, one inside the other, each with a temporary object. Must finish quickly.
    for _ in 0..1000 {
        let _outer = AutoreleasePool::new();
        {
            let _inner = AutoreleasePool::new();
            let s = nsstring("x");
            assert!(s.is_some());
        }
    }
}

#[test]
fn nsstring_round_trip() {
    let _pool = AutoreleasePool::new();
    let s = nsstring("héllo").expect("a plain string converts");
    // `length` counts UTF-16 units: h é l l o = 5. (`é` is 2 bytes in UTF-8.)
    // SAFETY: `s` is a live NSString and `length` returns an NSUInteger.
    let len: NSUInteger = unsafe { msg_send!(s, c"length" => NSUInteger) };
    assert_eq!(len, 5);
    // SAFETY: `s` is a live NSString and `UTF8String` returns a `const char *`.
    let p: *const c_char = unsafe { msg_send!(s, c"UTF8String" => *const c_char) };
    assert!(!p.is_null());
    // SAFETY: `p` is NUL-terminated and valid while the pool is alive.
    let back = unsafe { CStr::from_ptr(p) };
    assert_eq!(back.to_str(), Ok("héllo"));
}

#[test]
fn nsstring_rejects_nul() {
    let _pool = AutoreleasePool::new();
    assert!(
        nsstring("a\0b").is_none(),
        "C would cut the text at the NUL"
    );
    assert!(nsstring("").is_some(), "the empty string is fine");
}

#[test]
fn msg_send_with_args() {
    // A wrong argument or return TYPE compiles and returns garbage: that is the whole
    // point of this test. An integer goes through x2, a double through d0.
    let _pool = AutoreleasePool::new();
    let number = class(c"NSNumber").expect("NSNumber");

    let int_value: NSInteger = 42;
    // SAFETY: the class object accepts `numberWithInteger:` (one NSInteger, returns an NSNumber).
    let n: Id = unsafe { msg_send!(number, c"numberWithInteger:", int_value: NSInteger => Id) };
    assert!(!n.is_null());
    // SAFETY: `n` is a live NSNumber; `integerValue` returns an NSInteger.
    let back: NSInteger = unsafe { msg_send!(n, c"integerValue" => NSInteger) };
    assert_eq!(back, 42);

    let double_value: f64 = 2.5;
    // SAFETY: `numberWithDouble:` takes one double (in d0) and returns an NSNumber.
    let d: Id = unsafe { msg_send!(number, c"numberWithDouble:", double_value: f64 => Id) };
    // SAFETY: `d` is a live NSNumber; `doubleValue` returns a double (in d0).
    let back_d: f64 = unsafe { msg_send!(d, c"doubleValue" => f64) };
    assert_eq!(back_d, 2.5);

    // Negative numbers and a big value: the sign and all 64 bits must survive.
    let big: NSInteger = -9_000_000_000_000;
    // SAFETY: as above.
    let b: Id = unsafe { msg_send!(number, c"numberWithInteger:", big: NSInteger => Id) };
    // SAFETY: as above.
    let back_b: NSInteger = unsafe { msg_send!(b, c"integerValue" => NSInteger) };
    assert_eq!(back_b, -9_000_000_000_000);
}

#[test]
fn msg_send_bool_and_object_args() {
    // An object argument (`Id`) and a BOOL result (`bool`).
    let _pool = AutoreleasePool::new();
    let text = nsstring("raycast").unwrap();
    let ray = nsstring("ray").unwrap();
    let cast = nsstring("cast").unwrap();
    // SAFETY: `text` is a live NSString; `hasPrefix:` takes one NSString and returns a BOOL.
    let yes: bool = unsafe { msg_send!(text, c"hasPrefix:", ray: Id => bool) };
    // SAFETY: as above.
    let no: bool = unsafe { msg_send!(text, c"hasPrefix:", cast: Id => bool) };
    assert!(yes, "raycast starts with ray");
    assert!(!no, "raycast does not start with cast");

    // The receiver changes per call: `ray` compared with itself.
    // SAFETY: `ray` is a live NSString; `isEqualToString:` takes one NSString, returns a BOOL.
    let same: bool = unsafe { msg_send!(ray, c"isEqualToString:", ray: Id => bool) };
    assert!(same);
}
