// Tests for the R4 player: R3's tests moved to Vec2, plus the camera and the diagonal
// speed. Don't edit this file.
//
// This file REPLACES tests/r3/player_tests.rs. In lessons/main.rs delete the R3 include
// and add (guide, step 1):
//
//     #[cfg(test)]
//     #[path = "../tests/r4/player_tests.rs"]
//     mod player_tests;
//
// `use super::*;` = everything in main.rs. Needs Key, Input, Player { pos: Vec2, angle }
// with new(pos, angle) / dir / plane / turn / update / try_move(delta: Vec2, map), Map,
// Vec2, KeyEdge, blocked, clamp_dt, draw_player and the R2 constants. `walk` and
// `direction` are gone at the end: update does the moving.
//
// Which tests pass when:
//   after step 2 (the mechanical move to Vec2; `walk` still exists): input_from_keys_cases,
//       player_new_sets_fields, turn_wraps_angle, clamp_dt_limits,
//       draw_player_marks_body_and_line, try_move_slides, key_edge_fires_once, and also
//       update_moves_along_facing, update_uses_speed_and_dt, walls_block_movement,
//       slides_along_wall, cannot_cut_corner (R3's behaviour, moved). Those last five
//       must STILL pass after TODO-2 rewrites update: they guard against breaking it.
//   TODO-1 + TODO-2:  camera_vectors, diagonal_not_faster
//       (turn_wraps_angle gets slow: the case with -1e9 spins a `while` loop 160
//       million times, about a second in a debug build, until `turn` uses rem_euclid.)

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

// 20 x 12, closed border, all floor inside. Open enough for players around (5, 5).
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

// ---- R2's and R3's tests, moved to Vec2 ---------------------------------------------------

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
    let p = Player::new(Vec2::new(5.0, 6.0), 1.0);
    assert_eq!(p.pos, Vec2::new(5.0, 6.0));
    assert_eq!(p.angle, 1.0);
}

#[test]
fn turn_wraps_angle() {
    let at = Vec2::new(5.0, 5.0);
    let mut p = Player::new(at, 0.0);
    p.turn(-0.5);
    assert!(close(p.angle, TAU - 0.5), "got {}", p.angle);

    let mut p = Player::new(at, 0.0);
    p.turn(3.0 * TAU + 0.25);
    assert!(close(p.angle, 0.25), "got {}", p.angle);

    let mut p = Player::new(at, 0.0);
    p.turn(TAU);
    assert!(p.angle >= 0.0 && p.angle < TAU, "got {}", p.angle);
    assert!(close(p.angle, 0.0), "got {}", p.angle);

    // New in R4: rem_euclid copes with any size in one step (a `while` loop would spin
    // 160 million times here).
    let mut p = Player::new(at, 0.0);
    p.turn(-1.0e9);
    assert!(p.angle >= 0.0 && p.angle < TAU, "got {}", p.angle);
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
    let player = Player::new(Vec2::new(10.0, 6.0), 0.0);
    draw_player(&mut p, &player);
    assert_eq!(p[96 * WIDTH + 160], PLAYER_COLOR, "the body at the centre");
    assert_eq!(p[96 * WIDTH + 158], PLAYER_COLOR, "the body's left edge");
    assert_eq!(p[94 * WIDTH + 162], PLAYER_COLOR, "the body's corner (162, 94)");
    assert_eq!(p[96 * WIDTH + 168], DIR_COLOR, "the line to the right");
    assert_eq!(p[96 * WIDTH + 150], 0, "nothing left of the body");
    assert_eq!(p[90 * WIDTH + 160], 0, "nothing above the body");
}

#[test]
fn try_move_slides() {
    // try_move now takes a Vec2. The y part of this move runs into the top wall (the box
    // would reach y = 0.8, inside the wall row), the x part is free: slide.
    let map = test_map(&["#######", "#P....#", "#######"]);
    let mut p = Player::new(map.start(), 0.0);
    p.try_move(Vec2::new(1.0, -0.5), &map);
    assert_eq!(p.pos, Vec2::new(2.5, 1.5));
    // A move into a wall in x: stays (the wall tile starts at x = 6).
    let mut p = Player::new(Vec2::new(5.5, 1.5), 0.0);
    p.try_move(Vec2::new(1.0, 0.0), &map);
    assert_eq!(p.pos, Vec2::new(5.5, 1.5));
}

#[test]
fn key_edge_fires_once() {
    let mut edge = KeyEdge::default();
    let seq = [false, true, true, false, true];
    let got: Vec<bool> = seq.iter().map(|&down| edge.pressed(down)).collect();
    assert_eq!(got, vec![false, true, false, false, true]);
}

// ---- New in R4: the camera, and movement without walk ------------------------------------

#[test]
fn camera_vectors() {
    let p = Player::new(Vec2::new(5.0, 5.0), 0.0);
    assert_eq!(p.dir(), Vec2::new(1.0, 0.0));
    assert_eq!(p.plane(), Vec2::new(0.0, FOV_PLANE));
    assert_eq!(FOV_PLANE, 0.66);

    // Facing down the screen (angle PI/2): the plane points to the LEFT of the screen.
    let p = Player::new(Vec2::new(5.0, 5.0), FRAC_PI_2);
    assert!(close(p.dir().x, 0.0) && close(p.dir().y, 1.0), "dir {:?}", p.dir());
    assert!(
        close(p.plane().x, -0.66) && close(p.plane().y, 0.0),
        "plane {:?}",
        p.plane()
    );

    // dir is a unit vector, and the plane is square to it and FOV_PLANE long.
    let p = Player::new(Vec2::new(0.0, 0.0), 1.0);
    assert!(close(p.dir().length(), 1.0));
    assert!(close(p.plane().length(), FOV_PLANE));
    assert!(close(p.dir().x * p.plane().x + p.dir().y * p.plane().y, 0.0));
}

#[test]
fn update_moves_along_facing() {
    // dt = 1.0 and MOVE_SPEED = 3.0: one input unit moves the player 3 units.
    let map = open_map();
    let at = Vec2::new(5.0, 5.0);
    let go = |angle: f64, forward: f64, strafe: f64| {
        let mut p = Player::new(at, angle);
        p.update(input(forward, strafe, 0.0, false), 1.0, &map);
        p.pos
    };
    let east = go(0.0, 1.0, 0.0);
    assert!(close(east.x, 8.0) && close(east.y, 5.0), "east: {east:?}");
    let down = go(FRAC_PI_2, 1.0, 0.0);
    assert!(close(down.x, 5.0) && close(down.y, 8.0), "down: {down:?}");
    let right = go(0.0, 0.0, 1.0);
    assert!(close(right.x, 5.0) && close(right.y, 8.0), "strafe right: {right:?}");
    let left = go(0.0, 0.0, -1.0);
    assert!(close(left.x, 5.0) && close(left.y, 2.0), "strafe left: {left:?}");
    let west = go(PI, 1.0, 0.0);
    assert!(close(west.x, 2.0) && close(west.y, 5.0), "west: {west:?}");
    let back = go(0.0, -1.0, 0.0);
    assert!(close(back.x, 2.0) && close(back.y, 5.0), "back: {back:?}");
}

#[test]
fn update_uses_speed_and_dt() {
    let map = open_map();
    let at = Vec2::new(5.0, 5.0);
    let mut p = Player::new(at, 0.0);
    p.update(input(1.0, 0.0, 0.0, false), 0.5, &map);
    assert!(close(p.pos.x, 5.0 + MOVE_SPEED * 0.5), "x = {}", p.pos.x);

    let mut p = Player::new(at, 0.0);
    p.update(input(1.0, 0.0, 0.0, true), 0.5, &map);
    assert!(close(p.pos.x, 5.0 + MOVE_SPEED * SPRINT * 0.5), "x = {}", p.pos.x);

    let mut p = Player::new(at, 0.0);
    p.update(input(0.0, 0.0, 1.0, false), 0.2, &map);
    assert!(close(p.angle, TURN_SPEED * 0.2), "angle = {}", p.angle);

    let mut p = Player::new(at, 1.0);
    p.update(input(0.0, 0.0, 0.0, false), 0.1, &map);
    assert!(close(p.pos.x, 5.0) && close(p.pos.y, 5.0) && close(p.angle, 1.0));
}

#[test]
fn diagonal_not_faster() {
    // W and D together: the move vector (1, 1) is sqrt(2) long. It must be scaled down
    // to length 1 first, so the distance walked in one second is MOVE_SPEED (3.0), not 4.24.
    let map = open_map();
    let at = Vec2::new(5.0, 5.0);
    let mut p = Player::new(at, 0.0);
    p.update(input(1.0, 1.0, 0.0, false), 1.0, &map);
    let walked = (p.pos - at).length();
    assert!(close(walked, 3.0), "walked {walked}");
    // Sprint still doubles it (dt halved to stay inside the room).
    let mut p = Player::new(at, 0.0);
    p.update(input(1.0, 1.0, 0.0, true), 0.5, &map);
    assert!(close((p.pos - at).length(), 3.0), "sprint diagonal");
    // A half-strength input (never produced by the keys, but legal) is NOT scaled up.
    let mut p = Player::new(at, 0.0);
    p.update(input(0.5, 0.0, 0.0, false), 1.0, &map);
    assert!(close((p.pos - at).length(), 1.5), "half input");
}

// ---- Walls: R3's tests, through update ----------------------------------------------------

#[test]
fn walls_block_movement() {
    let map = test_map(&["#####", "#P..#", "#####"]);
    let start = map.start();
    let mut p = Player::new(start, PI); // facing left, the wall is 0.5 away
    for _ in 0..10 {
        p.update(input(1.0, 0.0, 0.0, false), 0.05, &map);
    }
    assert!(p.pos.x >= 1.2 - 1e-9, "went into the wall: x = {}", p.pos.x);
    assert!(p.pos.x < 1.45, "did not move at all: x = {}", p.pos.x);
    assert!(close(p.pos.y, start.y), "y changed: {}", p.pos.y);
}

#[test]
fn slides_along_wall() {
    let map = test_map(&["#######", "#P....#", "#######"]);
    let mut p = Player::new(map.start(), 7.0 * PI / 4.0); // up and to the right
    for _ in 0..5 {
        p.update(input(1.0, 0.0, 0.0, false), 0.1, &map);
    }
    assert!(p.pos.y >= 1.2 - 1e-9, "went into the top wall: y = {}", p.pos.y);
    assert!(p.pos.x > 2.4, "stuck to the wall instead of sliding: x = {}", p.pos.x);
    assert!(!blocked(&map, p.pos.x, p.pos.y));
}

#[test]
fn cannot_cut_corner() {
    // From P the way on is right or down. The diagonal tile (2, 2) is a wall.
    let map = test_map(&["####", "#P.#", "#.##", "####"]);
    let mut p = Player::new(map.start(), PI / 4.0); // down and to the right, at the corner
    for step in 0..20 {
        p.update(input(1.0, 0.0, 0.0, false), 0.1, &map);
        assert!(
            !blocked(&map, p.pos.x, p.pos.y),
            "in a wall after step {step}: ({}, {})",
            p.pos.x,
            p.pos.y
        );
    }
}
