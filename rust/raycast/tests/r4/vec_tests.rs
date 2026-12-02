// Tests for Vec2 (R4, TODO-1). Don't edit this file.
//
// Include it at the bottom of lessons/main.rs (the guide, step 1):
//
//     #[cfg(test)]
//     #[path = "../tests/r4/vec_tests.rs"]
//     mod vec_tests;
//
// `use super::*;` = everything in main.rs. Needs Vec2 (Debug, Copy, PartialEq) with
// new / from_angle / length / perp and the operators Add, Sub, Mul<f64>, AddAssign.
//
// Which tests pass when:
//   TODO-1: vec_add_sub, vec_mul_and_add_assign, vec_length, vec_from_angle, vec_chain
//   (vec_perp passes at once: perp is provided.)

use super::*;
use std::f64::consts::{FRAC_PI_2, PI};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn vec_add_sub() {
    assert_eq!(Vec2::new(1.0, 2.0) + Vec2::new(3.0, 4.0), Vec2::new(4.0, 6.0));
    assert_eq!(Vec2::new(1.0, 2.0) - Vec2::new(3.0, 4.0), Vec2::new(-2.0, -2.0));
}

#[test]
fn vec_mul_and_add_assign() {
    assert_eq!(Vec2::new(1.0, -2.0) * 3.0, Vec2::new(3.0, -6.0));
    assert_eq!(Vec2::new(1.0, 2.0) * 0.5, Vec2::new(0.5, 1.0));
    let mut v = Vec2::new(1.0, 1.0);
    v += Vec2::new(0.5, -1.0);
    assert_eq!(v, Vec2::new(1.5, 0.0));
    // Copy: the operands are still usable after the operators.
    let a = Vec2::new(1.0, 2.0);
    let b = a + a;
    assert_eq!(a, Vec2::new(1.0, 2.0));
    assert_eq!(b, Vec2::new(2.0, 4.0));
}

#[test]
fn vec_length() {
    assert_eq!(Vec2::new(3.0, 4.0).length(), 5.0);
    assert_eq!(Vec2::new(0.0, 0.0).length(), 0.0);
    assert_eq!(Vec2::new(-3.0, 4.0).length(), 5.0);
    assert!(close(Vec2::new(1.0, 1.0).length(), 2.0_f64.sqrt()));
}

#[test]
fn vec_from_angle() {
    assert_eq!(Vec2::from_angle(0.0), Vec2::new(1.0, 0.0));
    let down = Vec2::from_angle(FRAC_PI_2);
    assert!(close(down.x, 0.0) && close(down.y, 1.0), "got {down:?}");
    let left = Vec2::from_angle(PI);
    assert!(close(left.x, -1.0) && close(left.y, 0.0), "got {left:?}");
    // Always a unit vector.
    assert!(close(Vec2::from_angle(0.7).length(), 1.0));
}

#[test]
fn vec_perp() {
    assert_eq!(Vec2::new(1.0, 0.0).perp(), Vec2::new(0.0, 1.0));
    assert_eq!(Vec2::new(0.0, 1.0).perp(), Vec2::new(-1.0, 0.0));
}

#[test]
fn vec_chain() {
    // origin + dir * dist - offset, the shape of the ray formulas. All values exact.
    let origin = Vec2::new(0.5, 0.5);
    let dir = Vec2::new(1.0, 0.5);
    let p = origin + dir * 2.0 - Vec2::new(1.0, 1.0);
    assert_eq!(p, Vec2::new(1.5, 0.5));
}
