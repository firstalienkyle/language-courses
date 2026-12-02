// Tests for the R1 square (step, next_pulse, describe). Don't edit this file.
//
// R1 only: include it at the bottom of lessons/main.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r1/square_tests.rs"]
//     mod square_tests;
//
// In R2 the square is gone: delete these three lines together with the functions.

use super::*;

#[test]
fn step_clamps_to_screen() {
    assert_eq!(step((0, 0), -3, 0), (0, 0));
    // The largest x is 320 - 20 = 300, the largest y 200 - 20 = 180.
    assert_eq!(step((300, 180), 5, 5), (300, 180));
    assert_eq!(step((100, 100), 2, -2), (102, 98));
    assert_eq!(step((299, 0), 4, 0), (300, 0));
}

#[test]
fn pulse_wraps() {
    assert_eq!(next_pulse(7), 8);
    assert_eq!(next_pulse(254), 255);
    assert_eq!(next_pulse(255), 0);
}

#[test]
fn describe_formats_position() {
    assert_eq!(describe((10, -3)), "square at (10, -3)");
}
