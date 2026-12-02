// Tests for lessons/window.rs (R0). Don't edit this file.
//
// It becomes part of window.rs when you add these three lines at the very bottom of
// lessons/window.rs (the R0 guide, step 3, explains them):
//
//     #[cfg(test)]
//     #[path = "../tests/r0/window_tests.rs"]
//     mod tests;
//
// `use super::*;` below then means "everything defined in window.rs", private items
// included, because a child module may see its parent's private items.
//
// None of these tests opens a window: Cocoa only works on the main thread, and
// `cargo test` runs each test on a worker thread.
//
// Which tests pass when (guide steps):
//   step 4 (types, check_args):      key_values_match_window_h, check_args_rejects_bad_input
//   step 5 (check_frame_len):        + exact_frame_is_accepted, short_frame_is_rejected,
//                                      long_frame_is_rejected
//   step 7 (impl Drop for Claim):    + claim_is_exclusive_and_released  -> 6 passed

use super::*;

#[test]
fn key_values_match_window_h() {
    // The numbers must be exactly the C enum's: W A S D UP DOWN LEFT RIGHT SPACE TAB M
    // ESCAPE F12 = 0 … 12. A mismatch would compile and silently read the wrong key.
    assert_eq!(Key::W as i32, 0);
    assert_eq!(Key::D as i32, 3);
    assert_eq!(Key::Up as i32, 4);
    assert_eq!(Key::Right as i32, 7);
    assert_eq!(Key::Space as i32, 8);
    assert_eq!(Key::M as i32, 10);
    assert_eq!(Key::Escape as i32, 11);
    assert_eq!(Key::F12 as i32, 12);
    assert_eq!(Key::ALL.len(), KEY_COUNT);
    for (i, key) in Key::ALL.iter().enumerate() {
        assert_eq!(*key as usize, i, "Key::ALL[{i}] is {key:?}");
    }
}

// One test on purpose: the claim is ONE flag for the whole process, and cargo runs
// tests in parallel threads. Two tests taking it at once would disturb each other.
#[test]
fn claim_is_exclusive_and_released() {
    let a = claim();
    assert!(a.is_some(), "the first claim must succeed");
    assert!(
        claim().is_none(),
        "a second claim must fail while the first is alive"
    );
    drop(a);
    let b = claim();
    assert!(
        b.is_some(),
        "after dropping the first claim, claiming again must work"
    );
    drop(b);

    // A panic while holding the claim must still release it (Drop runs during unwinding).
    let result = std::panic::catch_unwind(|| {
        let _c = claim().unwrap();
        panic!("boom (this panic is part of the test)");
    });
    assert!(result.is_err());
    assert!(
        claim().is_some(),
        "the claim must be released after a panic"
    );
}

#[test]
fn check_args_rejects_bad_input() {
    let (title, w, h, s) = check_args("Raycast", 320, 200, 3).expect("valid arguments");
    assert_eq!(title.to_str(), Ok("Raycast"));
    assert_eq!((w, h, s), (320, 200, 3));

    assert_eq!(
        check_args("a\0b", 320, 200, 3).err(),
        Some(WindowError::BadTitle)
    );
    assert_eq!(check_args("x", 0, 200, 3).err(), Some(WindowError::BadSize));
    assert_eq!(check_args("x", 320, 0, 3).err(), Some(WindowError::BadSize));
    assert_eq!(
        check_args("x", 320, 200, 0).err(),
        Some(WindowError::BadSize)
    );
    assert_eq!(
        check_args("x", usize::MAX, 200, 3).err(),
        Some(WindowError::BadSize)
    );
    // 1_000_000_000 fits in an i32, but 1_000_000_000 * 3 doesn't.
    assert_eq!(
        check_args("x", 1_000_000_000, 200, 3).err(),
        Some(WindowError::BadSize)
    );
}

#[test]
fn exact_frame_is_accepted() {
    check_frame_len(64_000, 320, 200); // must simply return
}

#[test]
#[should_panic(expected = "pixel buffer has 63999 pixels, the window needs 64000")]
fn short_frame_is_rejected() {
    check_frame_len(63_999, 320, 200);
}

#[test]
#[should_panic(expected = "pixel buffer has 64001 pixels, the window needs 64000")]
fn long_frame_is_rejected() {
    check_frame_len(64_001, 320, 200);
}
