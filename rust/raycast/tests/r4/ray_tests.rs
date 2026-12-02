// Tests for cast_ray, column_span, shade and render_3d (R4, TODO-4 to TODO-6).
// Don't edit this file. (Your own tests are the ones you write in `mod dda_tests`.)
//
// Include it at the bottom of lessons/main.rs (the guide, step 1):
//
//     #[cfg(test)]
//     #[path = "../tests/r4/ray_tests.rs"]
//     mod ray_tests;
//
// `use super::*;` = everything in main.rs. Needs Vec2, Map, Tile, WallKind, Side, Hit,
// cast_ray, column_span, shade, render_3d, Player, FOV_PLANE, MAX_RAY_DIST,
// Y_SIDE_SHADE, CEILING_COLOR, GROUND_COLOR, WIDTH, HEIGHT.
//
// Which tests pass when:
//   provided:  shade_scales_channels
//   TODO-5:    column_span_cases
//   TODO-4:    ray_west_and_dist_units, ray_negative_steps, ray_leaving_south_is_none,
//              ray_gives_up_at_max_dist, fisheye_free
//   TODO-6:    render_3d_draws_wall_column, render_3d_every_column_has_a_wall,
//              render_3d_y_side_is_darker, render_3d_open_map_no_panic
//   (all the ray tests also need TODO-1 and TODO-2, which they use.)
//
// All numbers below are exact in binary (multiples of 0.25), so most checks use assert_eq!.

use super::*;
use std::f64::consts::FRAC_PI_2;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn test_map(rows: &[&str]) -> Map {
    let rows: Vec<&[u8]> = rows.iter().map(|r| r.as_bytes()).collect();
    Map::from_rows(&rows)
}

#[test]
fn shade_scales_channels() {
    assert_eq!(shade(0x808080, 0.5), 0x404040);
    assert_eq!(shade(0xFF8040, 1.0), 0xFF8040);
    assert_eq!(shade(0x102030, 0.0), 0x000000);
    assert_eq!(shade(0xFF0000, 0.5), 0x7F0000, "cut, not rounded");
}

#[test]
fn column_span_cases() {
    assert_eq!(column_span(1.0), (0, 200));
    assert_eq!(column_span(2.0), (50, 150));
    assert_eq!(column_span(4.0), (75, 125));
    assert_eq!(column_span(0.5), (0, 200), "taller than the screen: clamped");
    // The extremes: no overflow, no panic, no NaN surprise.
    assert_eq!(column_span(0.0), (0, 200));
    assert_eq!(column_span(1e-300), (0, 200));
    assert_eq!(column_span(f64::INFINITY), (100, 100));
}

#[test]
fn ray_west_and_dist_units() {
    let map = test_map(&["#####", "#P..#", "#####"]);
    // West from (3.5, 1.5): the wall tile (0, 1) has its east face at x = 1: 2.5 away.
    let hit = cast_ray(&map, Vec2::new(3.5, 1.5), Vec2::new(-1.0, 0.0)).expect("west wall");
    assert!(close(hit.dist, 2.5), "dist = {}", hit.dist);
    assert_eq!(hit.side, Side::X);
    assert_eq!((hit.map_x, hit.map_y), (0, 1));
    assert!(close(hit.wall_x, 0.5), "wall_x = {}", hit.wall_x);

    // `dist` counts in units of the ray's own length: a ray twice as long reaches the
    // same wall (x = 4, 2.5 away) at dist 1.25, and the hit point is origin + dir * dist.
    let origin = Vec2::new(1.5, 1.5);
    let dir = Vec2::new(2.0, 0.0);
    let hit = cast_ray(&map, origin, dir).expect("east wall");
    assert!(close(hit.dist, 1.25), "dist = {}", hit.dist);
    assert_eq!(hit.side, Side::X);
    assert_eq!((hit.map_x, hit.map_y), (4, 1));
    let point = origin + dir * hit.dist;
    assert!(close(point.x, 4.0) && close(point.y, 1.5), "hit point {point:?}");
}

#[test]
fn ray_negative_steps() {
    // From (2.5, 3.5) shoot up and to the left, (-1, -0.5). The ray crosses x = 2, then
    // y = 3, then x = 1 and reaches the wall tile (0, 2) on its east face (x = 1).
    let map = test_map(&["#####", "#...#", "#...#", "#.P.#", "#####"]);
    let hit = cast_ray(&map, Vec2::new(2.5, 3.5), Vec2::new(-1.0, -0.5)).expect("west wall");
    assert!(close(hit.dist, 1.5), "dist = {}", hit.dist);
    assert_eq!(hit.side, Side::X);
    assert_eq!((hit.map_x, hit.map_y), (0, 2));
    assert!(close(hit.wall_x, 0.75), "wall_x = {}", hit.wall_x); // y at the hit: 2.75

    // Straight down from the same spot: the bottom wall, tile (2, 4), hit on its top face.
    let hit = cast_ray(&map, Vec2::new(2.5, 3.5), Vec2::new(0.0, 1.0)).expect("south wall");
    assert!(close(hit.dist, 0.5), "dist = {}", hit.dist);
    assert_eq!(hit.side, Side::Y);
    assert_eq!((hit.map_x, hit.map_y), (2, 4));
    assert!(close(hit.wall_x, 0.5), "wall_x = {}", hit.wall_x);
}

#[test]
fn ray_leaving_south_is_none() {
    // A map with no wall row at the bottom: a ray going down leaves the map: None.
    let map = test_map(&["#####", "#P..#"]);
    assert_eq!(cast_ray(&map, Vec2::new(1.5, 1.5), Vec2::new(0.0, 1.0)), None);
    // And going up it hits the wall as usual.
    let hit = cast_ray(&map, Vec2::new(2.5, 1.5), Vec2::new(0.0, -1.0)).expect("top wall");
    assert!(close(hit.dist, 0.5));
    assert_eq!(hit.side, Side::Y);
}

#[test]
fn ray_gives_up_at_max_dist() {
    assert_eq!(MAX_RAY_DIST, 64.0);
    // A long corridor, closed at the end. Wall at x = 62: 60.5 away from x = 1.5: found.
    let near_row = format!("#P{}#", ".".repeat(60));
    let wall = "#".repeat(near_row.len());
    let near = test_map(&[wall.as_str(), near_row.as_str(), wall.as_str()]);
    let hit = cast_ray(&near, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)).expect("near wall");
    assert!(close(hit.dist, 60.5), "dist = {}", hit.dist);
    // Wall at x = 67: 65.5 away: more than MAX_RAY_DIST: None.
    let far_row = format!("#P{}#", ".".repeat(65));
    let wall = "#".repeat(far_row.len());
    let far = test_map(&[wall.as_str(), far_row.as_str(), wall.as_str()]);
    assert_eq!(cast_ray(&far, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)), None);
}

#[test]
fn fisheye_free() {
    // A flat wall at x = 7 (the east wall of this room). The player stands at (3.5, 2.5)
    // facing it. Rays to the left and right of the middle of the screen must report the
    // SAME perpendicular distance, 3.5, or the wall would bulge (fisheye).
    let map = test_map(&[
        "########",
        "#......#",
        "#..P...#",
        "#......#",
        "########",
    ]);
    let player = Player::new(map.start(), 0.0);
    for camera_x in [-0.5, -0.25, 0.0, 0.25, 0.5] {
        let ray = player.dir() + player.plane() * camera_x;
        let hit = cast_ray(&map, player.pos, ray).expect("east wall");
        assert_eq!(hit.side, Side::X, "camera_x {camera_x}");
        assert!(close(hit.dist, 3.5), "camera_x {camera_x}: dist = {}", hit.dist);
    }
}

// ---- render_3d --------------------------------------------------------------------------

fn pixel(p: &[u32], x: usize, y: usize) -> u32 {
    p[y * WIDTH + x]
}

#[test]
fn render_3d_draws_wall_column() {
    // Room 5 x 3, player at (1.5, 1.5) facing east: the middle column's ray is (1, 0) and
    // the wall is 2.5 away: slice height 200 / 2.5 = 80 rows, from row 60 to row 139.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &map, &player);
    let stone = WallKind::Stone.color();
    assert_eq!(pixel(&p, 160, 10), CEILING_COLOR, "ceiling above the wall");
    assert_eq!(pixel(&p, 160, 59), CEILING_COLOR, "last ceiling row");
    assert_eq!(pixel(&p, 160, 60), stone, "first wall row");
    assert_eq!(pixel(&p, 160, 100), stone, "the wall faces east: Side::X, not shaded");
    assert_eq!(pixel(&p, 160, 139), stone, "last wall row");
    assert_eq!(pixel(&p, 160, 140), GROUND_COLOR, "first ground row");
    assert_eq!(pixel(&p, 160, 190), GROUND_COLOR, "ground below the wall");
}

#[test]
fn render_3d_every_column_has_a_wall() {
    // In a closed room every ray hits something, so row 100 is a wall in EVERY column.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &map, &player);
    for x in 0..WIDTH {
        let c = pixel(&p, x, 100);
        assert!(c != CEILING_COLOR && c != GROUND_COLOR, "column {x} shows no wall");
    }
    // And the top row of the screen is ceiling and the bottom row is ground, always,
    // in the middle column (the wall there is 80 rows high, not 200).
    assert_eq!(pixel(&p, 160, 0), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, HEIGHT - 1), GROUND_COLOR);
}

#[test]
fn render_3d_y_side_is_darker() {
    // Facing north (angle 3 PI / 2) at the top wall, 0.5 away: the middle column is all
    // wall, and the face is a Side::Y face: shaded by Y_SIDE_SHADE.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let player = Player::new(map.start(), 3.0 * FRAC_PI_2);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &map, &player);
    let stone = WallKind::Stone.color();
    let dark = shade(stone, Y_SIDE_SHADE);
    assert_ne!(dark, stone);
    assert_eq!(pixel(&p, 160, 100), dark);
    assert_eq!(pixel(&p, 160, 0), dark, "0.5 away: the wall fills the whole column");
    assert_eq!(pixel(&p, 160, HEIGHT - 1), dark);
}

#[test]
fn render_3d_open_map_no_panic() {
    // The east end of the corridor is open: the middle ray leaves the map and finds
    // nothing, so that column shows only ceiling and ground. No panic anywhere.
    let map = test_map(&["#####", "#P...", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &map, &player);
    assert_eq!(pixel(&p, 160, 99), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, 100), GROUND_COLOR);
    assert_eq!(pixel(&p, 160, 0), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, HEIGHT - 1), GROUND_COLOR);
}
