// Tests for lessons/platform/asm.rs (R10, TODO-8). Don't edit this file.
//
// It is part of asm.rs: the starter has these three lines at the very bottom of the file.
//
//     #[cfg(test)]
//     #[path = "../../tests/r10/asm_tests.rs"]
//     mod tests;
//
// Run:  cargo test counter      Expected at the end: 2 passed.

use super::*;
use std::thread;
use std::time::Duration;

#[test]
fn counter_frequency_is_plausible() {
    let f = counter_frequency();
    // Apple Silicon: 24,000,000. Anything from 1 MHz to 1 GHz is a sane timer; 0 is a bug.
    assert!((1_000_000..=1_000_000_000).contains(&f), "frequency {f}");
}

#[test]
fn counter_ticks_track_time() {
    let freq = counter_frequency();
    let t0 = counter_ticks();
    thread::sleep(Duration::from_millis(10));
    let t1 = counter_ticks();
    assert!(t1 > t0, "the counter must go up");
    let ms = (t1 - t0) as f64 * 1000.0 / freq as f64;
    // A 10 ms sleep takes 10 ms plus a little: between 8 and 50 ms on any machine.
    assert!((8.0..50.0).contains(&ms), "10 ms sleep measured as {ms} ms");
    // Reading twice in a row never goes back.
    let a = counter_ticks();
    let b = counter_ticks();
    assert!(b >= a);
}
