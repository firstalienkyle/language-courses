// Tests for the R3 player: R2's tests moved onto the map, plus the new collision tests.
// Don't edit this file.
//
// This file REPLACES tests/r2/player_tests.rs. In lessons/main.rs, delete the R2 include
// and add this one (the guide, step 9, says when):
//
//     #[cfg(test)]
//     #[path = "../tests/r3/player_tests.rs"]
//     mod player_tests;
//
// `use super::*;` = everything in main.rs. Needs Key, Input, Player (with the new
// walk / update signatures and try_move), Map, blocked, clamp_dt, draw_player and the
// R2 constants (PLAYER_RADIUS, MOVE_SPEED, ...). clamp_to_room and ROOM_W / ROOM_H are
// gone: there is no test for them any more.
//
// Which tests pass when:
//   R2 code, unchanged:   input_from_keys_cases, player_new_sets_fields, turn_wraps_angle,
//                         clamp_dt_limits, draw_player_marks_body_and_line
//   step 9 (try_move, walk, update):
//                         walk_follows_facing, update_uses_speed_and_dt,
//                         walls_block_movement, slides_along_wall, cannot_cut_corner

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

fn test_map(rows: &[&str]) -> Map {
    let rows: Vec<&[u8]> = rows.iter().map(|r| r.as_bytes()).collect();
    Map::from_rows(&rows)
}

// 20 x 12, closed border, all floor inside. Open enough for the R2 tests (players
// around (5, 5)).
fn open_map() -> Map {
    let border = "####################";
    let middle = "#..................#";
    let start = "#.........P........#";
    let mut rows = vec![border];
    for y in 1..11 {
        rows.push(if y == 6 { start } else { middle });
    }
    rows.push(border);
    test_map(&rows)
}

// ---- R2's tests (unchanged, except for the map argument) ------------------------------

#[test]
fn input_from_keys_cases() {
    assert_eq!(input_from_keys(&[]), input(0.0, 0.0, 0.0, false));
    assert_eq!(
        input_from_keys(&[Key::W, Key::D, Key::Right]),
        input(1.0, 1.0, 1.0, false)
    );
    assert_eq!(input_from_keys(&[Key::W, Key::S]), input(0.0, 0.0, 0.0, false));
    assert_eq!(input_from_keys(&[Key::A, Key::D]), input(0.0, 0.0, 0.0, false));
    assert_eq!(
        input_from_keys(&[Key::Left, Key::Right]),
        input(0.0, 0.0, 0.0, false)
    );
    assert_eq!(input_from_keys(&[Key::Up]), input(1.0, 0.0, 0.0, false));
    assert_eq!(input_from_keys(&[Key::Down]), input(-1.0, 0.0, 0.0, false));
    assert_eq!(
        input_from_keys(&[Key::Down, Key::A, Key::Left, Key::Space]),
        input(-1.0, -1.0, -1.0, true)
    );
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
}

#[test]
fn walk_follows_facing() {
    let map = open_map();
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.walk(1.0, 0.0, &map);
    assert!(close(p.x, 6.0) && close(p.y, 5.0), "east: {} {}", p.x, p.y);

    let mut p = Player::new(5.0, 5.0, FRAC_PI_2);
    p.walk(1.0, 0.0, &map);
    assert!(close(p.x, 5.0) && close(p.y, 6.0), "down: {} {}", p.x, p.y);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.walk(0.0, 1.0, &map);
    assert!(close(p.x, 5.0) && close(p.y, 6.0), "strafe: {} {}", p.x, p.y);

    let mut p = Player::new(5.0, 5.0, PI);
    p.walk(1.0, 0.0, &map);
    assert!(close(p.x, 4.0) && close(p.y, 5.0), "west: {} {}", p.x, p.y);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.walk(-2.0, 0.0, &map);
    assert!(close(p.x, 3.0) && close(p.y, 5.0), "back: {} {}", p.x, p.y);
}

#[test]
fn update_uses_speed_and_dt() {
    let map = open_map();
    let mut p = Player::new(5.0, 5.0, 0.0);
    p.update(input(1.0, 0.0, 0.0, false), 0.5, &map);
    assert!(close(p.x, 5.0 + MOVE_SPEED * 0.5), "x = {}", p.x);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.update(input(1.0, 0.0, 0.0, true), 0.5, &map);
    assert!(close(p.x, 5.0 + MOVE_SPEED * SPRINT * 0.5), "x = {}", p.x);

    let mut p = Player::new(5.0, 5.0, 0.0);
    p.update(input(0.0, 0.0, 1.0, false), 0.2, &map);
    assert!(close(p.angle, TURN_SPEED * 0.2), "angle = {}", p.angle);

    let mut p = Player::new(5.0, 5.0, 1.0);
    p.update(input(0.0, 0.0, 0.0, false), 0.1, &map);
    assert!(close(p.x, 5.0) && close(p.y, 5.0) && close(p.angle, 1.0));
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
    let player = Player::new(10.0, 6.0, 0.0);
    draw_player(&mut p, &player);
    assert_eq!(p[96 * WIDTH + 160], PLAYER_COLOR, "the body at the centre");
    assert_eq!(p[96 * WIDTH + 158], PLAYER_COLOR, "the body's left edge");
    assert_eq!(p[94 * WIDTH + 162], PLAYER_COLOR, "the body's corner (162, 94)");
    assert_eq!(p[96 * WIDTH + 168], DIR_COLOR, "the line to the right");
    assert_eq!(p[96 * WIDTH + 150], 0, "nothing left of the body");
    assert_eq!(p[90 * WIDTH + 160], 0, "nothing above the body");
}

// ---- New in R3: walls ------------------------------------------------------------------

#[test]
fn walls_block_movement() {
    let map = test_map(&["#####", "#P..#", "#####"]);
    let (sx, sy) = map.start();
    let mut p = Player::new(sx, sy, PI); // facing left, the wall is 0.5 away
    for _ in 0..10 {
        p.update(input(1.0, 0.0, 0.0, false), 0.05, &map);
    }
    assert!(p.x >= 1.2 - 1e-9, "went into the wall: x = {}", p.x);
    assert!(p.x < 1.45, "did not move at all: x = {}", p.x);
    assert!(close(p.y, sy), "y changed: {}", p.y);
}

#[test]
fn slides_along_wall() {
    let map = test_map(&["#######", "#P....#", "#######"]);
    let (sx, sy) = map.start();
    let mut p = Player::new(sx, sy, 7.0 * PI / 4.0); // up and to the right
    for _ in 0..5 {
        p.update(input(1.0, 0.0, 0.0, false), 0.1, &map);
    }
    assert!(p.y >= 1.2 - 1e-9, "went into the top wall: y = {}", p.y);
    assert!(p.x > 2.4, "stuck to the wall instead of sliding: x = {}", p.x);
    assert!(!blocked(&map, p.x, p.y));
}

#[test]
fn cannot_cut_corner() {
    // From P the way on is right or down. The diagonal tile (2, 2) is a wall.
    let map = test_map(&["####", "#P.#", "#.##", "####"]);
    let (sx, sy) = map.start();
    let mut p = Player::new(sx, sy, PI / 4.0); // down and to the right, at the corner
    for step in 0..20 {
        p.update(input(1.0, 0.0, 0.0, false), 0.1, &map);
        assert!(
            !blocked(&map, p.x, p.y),
            "in a wall after step {step}: ({}, {})",
            p.x,
            p.y
        );
    }
}
