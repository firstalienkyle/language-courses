// Tests for cast_ray (R5: part of the R4 ray_tests.rs, moved with the code; R6: the one
// test that needs a map with a hole uses test_map_open). Don't edit this file.
// In lessons/raycast.rs change the include path from tests/r5/ to tests/r6/.
//
// Include it at the bottom of lessons/raycast.rs (next to your own `mod dda_tests`):
//
//     #[cfg(test)]
//     #[path = "../tests/r6/raycast_tests.rs"]
//     mod raycast_tests;
//
// `use super::*;` = everything in raycast.rs (cast_ray, Side, Hit, MAX_RAY_DIST).
// Note `player.pos()`: from outside player.rs the field is private, so the getter is used.

use super::*;
use crate::map::{test_map, test_map_open};
use crate::player::Player;
use crate::vec2::Vec2;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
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
    assert!(
        close(point.x, 4.0) && close(point.y, 1.5),
        "hit point {point:?}"
    );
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
    // test_map would refuse this map (R6 checks the border): test_map_open does not.
    let map = test_map_open(&["#####", "#P..#"]);
    assert_eq!(
        cast_ray(&map, Vec2::new(1.5, 1.5), Vec2::new(0.0, 1.0)),
        None
    );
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
    assert_eq!(
        cast_ray(&far, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)),
        None
    );
}

#[test]
fn fisheye_free() {
    // A flat wall at x = 7 (the east wall of this room). The player stands at (3.5, 2.5)
    // facing it. Rays to the left and right of the middle of the screen must report the
    // SAME perpendicular distance, 3.5, or the wall would bulge (fisheye).
    let map = test_map(&["########", "#......#", "#..P...#", "#......#", "########"]);
    let player = Player::new(map.start(), 0.0);
    for camera_x in [-0.5, -0.25, 0.0, 0.25, 0.5] {
        let ray = player.dir() + player.plane() * camera_x;
        let hit = cast_ray(&map, player.pos(), ray).expect("east wall");
        assert_eq!(hit.side, Side::X, "camera_x {camera_x}");
        assert!(
            close(hit.dist, 3.5),
            "camera_x {camera_x}: dist = {}",
            hit.dist
        );
    }
}
