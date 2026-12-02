// Integration test: the PUBLIC window API did not change in R10. Don't edit this file.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "api_pin"
//     path = "tests/r10/api_pin.rs"
//
// Run:  cargo test --test api_pin       Expected: 2 passed.
//       cargo test --test api_pin --features c-window       the same, for the C backend.
//
// This is a separate crate: it sees only what is `pub`. The point of R10 is that the game
// does not notice that the window is now Rust. If one of these lines stops compiling,
// the signature of a public item changed.

use raycast::window::{KEY_COUNT, Key, Window, WindowError};

#[test]
fn api_signatures_unchanged() {
    // Each line is a compile-time check: this function pointer type must match EXACTLY.
    let _: fn(&str, usize, usize, usize) -> Result<Window, WindowError> = Window::open;
    let _: fn(&mut Window, &[u32]) -> bool = Window::frame;
    let _: fn(&Window, Key) -> bool = Window::key_down;
    let _: fn(&Window) -> usize = Window::width;
    let _: fn(&Window) -> usize = Window::height;
    // `raycast::window` is `raycast::platform` under a second name: the same type.
    let _: fn(&Window, Key) -> bool = raycast::platform::Window::key_down;
    // The key list is as R0 defined it.
    assert_eq!(KEY_COUNT, 13);
    assert_eq!(Key::ALL.len(), KEY_COUNT);
    assert_eq!(Key::ALL[0], Key::W);
    assert_eq!(Key::F12 as i32, 12);
    // Errors still print.
    assert!(!WindowError::AlreadyOpen.to_string().is_empty());
}

// A `Window` must stay on the main thread (Cocoa). Rust guarantees that by making it
// `!Send`: this is the "ambiguous trait" trick: the call below compiles ONLY if `Window`
// is NOT `Send`. (With a Send `Window` there would be two matching impls: error E0283.)
trait AmbiguousIfSend<A> {
    fn check() {}
}
impl<T: ?Sized> AmbiguousIfSend<()> for T {}
impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}

trait AmbiguousIfSync<A> {
    fn check() {}
}
impl<T: ?Sized> AmbiguousIfSync<()> for T {}
impl<T: ?Sized + Sync> AmbiguousIfSync<u8> for T {}

#[test]
fn window_stays_on_the_main_thread() {
    <Window as AmbiguousIfSend<_>>::check();
    <Window as AmbiguousIfSync<_>>::check();
}
