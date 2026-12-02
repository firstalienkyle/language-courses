// Tests for the R2 player code. Don't edit this file.
//
// R2-R4: include it at the bottom of lessons/main.rs (next to R1's draw_tests):
//
//     #[cfg(test)]
//     #[path = "../tests/r2/player_tests.rs"]
//     mod player_tests;
//
// `use super::*;` = everything in main.rs, private items included. These tests need
// Key, Input, Player, the constants, input_from_keys, clamp_dt and draw_player.
//
// Which tests pass when (guide steps):
//   step 3 (input_from_keys):  input_from_keys_cases
//   step 4 (impl Player):      player_new_sets_fields, turn_wraps_angle,
//                              walk_follows_facing, clamp_to_room_keeps_inside,
//                              update_uses_speed_and_dt
//   step 5 (clamp_dt):         clamp_dt_limits
//   step 6 (draw_player):      draw_player_marks_body_and_line  (needs R1's fill_rect)

use super::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn input(forward: f64, strafe: f64, turn: f64, sprint: bool) -> Input {
    Input {
        forward,
        strafe,
        turn,
        sprint,
    }
}

#[test]
fn input_from_keys_cases() {
    assert_eq!(input_from_keys(&[]), input(0.0, 0.0, 0.0, false));
    assert_eq!(
        input_from_keys(&[Key::W, Key::D, Key::Right]),
        input(1.0, 1.0, 1.0, false)
    );
    // Opposite keys cancel.
    assert_eq!(input_from_keys(&[Key::W, Key::S]), input(0.0, 0.0, 0.0, false));
    assert_eq!(input_from_keys(&[Key::A, Key::D]), input(0.0, 0.0, 0.0, false));
    assert_eq!(
        input_from_keys(&[Key::Left, Key::Right]),
        input(0.0, 0.0, 0.0, false)
    );
    // The arrow keys Up / Down are aliases of W / S.
    assert_eq!(input_from_keys(&[Key::Up]), input(1.0, 0.0, 0.0, false));
    assert_eq!(input_from_keys(&[Key::Down]), input(-1.0, 0.0, 0.0, false));
    assert_eq!(
        input_from_keys(&[Key::Down, Key::A, Key::Left, Key::Space]),
        input(-1.0, -1.0, -1.0, true)
    );
    // Other keys change nothing.
    assert_eq!(
        input_from_keys(&[Key::Escape, Key::M, Key::Tab]),
        input(0.0, 0.0, 0.0, false)
    );
}

#[test]
fn player_new_sets_fields() {
    let p = Player::new(5.0, 6.0, 1.0);
    assert_eq!(p.x, 5.0);
    assert_eq!(p.y, 6.0);
    assert_eq!(p.angle, 1.0);
}

#[test]
fn turn_wraps_angle() {
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.turn(-0.5);
    assert!(close(p.angle, TAU - 0.5), "got {}", p.angle);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.turn(3.0 * TAU + 0.25);
    assert!(close(p.angle, 0.25), "got {}", p.angle);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.turn(TAU);
    assert!(p.angle >= 0.0 && p.angle < TAU, "got {}", p.angle);
    assert!(close(p.angle, 0.0), "got {}", p.angle);

    let mut p = Player::new(5.0, 5.0, 1.0);
    p.turn(-5.0 * TAU - 0.5);
    assert!(close(p.angle, 0.5), "got {}", p.angle);
}

#[test]
fn walk_follows_facing() {
    // y grows DOWN the screen. Angle 0 faces right (east).
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.walk(1.0, 0.0);
    assert!(close(p.x, 6.0) && close(p.y, 5.0), "east: {} {}", p.x, p.y);

    // Angle PI/2 faces DOWN the screen.
    let mut p = Player::new(5.0, 5.0, FRAC_PI_2);
    p.walk(1.0, 0.0);
    assert!(close(p.x, 5.0) && close(p.y, 6.0), "down: {} {}", p.x, p.y);

    // Strafing right of east is DOWN the screen.
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.walk(0.0, 1.0);
    assert!(close(p.x, 5.0) && close(p.y, 6.0), "strafe: {} {}", p.x, p.y);

    let mut p = Player::new(5.0, 5.0, PI);
    p.walk(1.0, 0.0);
    assert!(close(p.x, 4.0) && close(p.y, 5.0), "west: {} {}", p.x, p.y);

    // Backwards is negative forward.
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.walk(-2.0, 0.0);
    assert!(close(p.x, 3.0) && close(p.y, 5.0), "back: {} {}", p.x, p.y);
}

#[test]
fn clamp_to_room_keeps_inside() {
    let mut p = Player::new(-3.0, 50.0, 0.0);
    p.clamp_to_room();
    assert!(close(p.x, PLAYER_RADIUS), "x = {}", p.x);
    assert!(close(p.y, ROOM_H - PLAYER_RADIUS), "y = {}", p.y);

    let mut p = Player::new(99.0, -1.0, 0.0);
    p.clamp_to_room();
    assert!(close(p.x, ROOM_W - PLAYER_RADIUS), "x = {}", p.x);
    assert!(close(p.y, PLAYER_RADIUS), "y = {}", p.y);

    // A player already inside does not move.
    let mut p = Player::new(7.0, 4.0, 0.0);
    p.clamp_to_room();
    assert_eq!((p.x, p.y), (7.0, 4.0));
}

#[test]
fn update_uses_speed_and_dt() {
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.update(input(1.0, 0.0, 0.0, false), 0.5);
    assert!(close(p.x, 5.0 + MOVE_SPEED * 0.5), "x = {}", p.x);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.update(input(1.0, 0.0, 0.0, true), 0.5);
    assert!(close(p.x, 5.0 + MOVE_SPEED * SPRINT * 0.5), "x = {}", p.x);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.update(input(0.0, 0.0, 1.0, false), 0.2);
    assert!(close(p.angle, TURN_SPEED * 0.2), "angle = {}", p.angle);

    // No input: nothing changes.
    let mut p = Player::new(5.0, 5.0, 1.0);
    p.update(input(0.0, 0.0, 0.0, false), 0.1);
    assert!(close(p.x, 5.0) && close(p.y, 5.0) && close(p.angle, 1.0));

    // update also keeps the player inside the room.
    let mut p = Player::new(0.3, 5.0, PI);
    p.update(input(1.0, 0.0, 0.0, false), 1.0);
    assert!(close(p.x, PLAYER_RADIUS), "x = {}", p.x);
}

#[test]
fn clamp_dt_limits() {
    assert!(close(clamp_dt(Duration::from_millis(16)), 0.016));
    assert!(close(clamp_dt(Duration::from_secs(5)), MAX_DT));
    assert!(close(clamp_dt(Duration::ZERO), 0.0));
    assert!(close(clamp_dt(Duration::from_millis(100)), 0.1));
}

#[test]
fn draw_player_marks_body_and_line() {
    let mut p = vec![0u32; WIDTH * HEIGHT];
    let player = Player::new(10.0, 6.0, 0.0); // pixel (160, 96)
    draw_player(&mut p, &player);
    assert_eq!(p[96 * WIDTH + 160], PLAYER_COLOR, "the body at the centre");
    assert_eq!(p[96 * WIDTH + 158], PLAYER_COLOR, "the body's left edge");
    assert_eq!(p[94 * WIDTH + 162], PLAYER_COLOR, "the body's corner (162, 94)");
    assert_eq!(p[96 * WIDTH + 168], DIR_COLOR, "the line to the right");
    assert_eq!(p[96 * WIDTH + 150], 0, "nothing left of the body");
    assert_eq!(p[90 * WIDTH + 160], 0, "nothing above the body");
}
