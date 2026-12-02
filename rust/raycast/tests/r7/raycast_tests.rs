// Tests for RaySteps and cast_ray (R7, TODO-4). Don't edit this file.
// The cast_ray tests are the R6 ones, UNCHANGED: the iterator rewrite must not change a
// single result. The new tests are at the bottom (ray_steps_*).
// In lessons/raycast.rs change the include path from tests/r6/ to tests/r7/.
//
// Include it at the bottom of lessons/raycast.rs (next to your own `mod dda_tests`):
//
//     #[cfg(test)]
//     #[path = "../tests/r7/raycast_tests.rs"]
//     mod raycast_tests;
//
// `use super::*;` = everything in raycast.rs (cast_ray, Side, Hit, Step, RaySteps,
// MAX_RAY_DIST). Note `player.pos()`: from outside player.rs the field is private.
// Before TODO-4 the ray_steps tests panic with "not yet implemented"; the cast_ray tests
// of R6 keep passing ONLY if you keep your old cast_ray until you replace it.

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

// ---- RaySteps (R7) -------------------------------------------------------------------

fn step(map_x: i32, map_y: i32, side: Side, dist: f64) -> Step {
    Step {
        map_x,
        map_y,
        side,
        dist,
    }
}

fn assert_steps(got: &[Step], want: &[Step]) {
    assert_eq!(got.len(), want.len(), "got {got:?}");
    for (g, w) in got.iter().zip(want) {
        assert_eq!(
            (g.map_x, g.map_y, g.side),
            (w.map_x, w.map_y, w.side),
            "{g:?}"
        );
        assert!(
            close(g.dist, w.dist),
            "dist {} instead of {}",
            g.dist,
            w.dist
        );
    }
}

#[test]
fn ray_steps_east() {
    // Entering cells (2,1), (3,1), (4,1) from the west: grid lines x = 2, 3, 4.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let steps: Vec<Step> = RaySteps::new(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)).collect();
    assert_steps(
        &steps,
        &[
            step(2, 1, Side::X, 0.5),
            step(3, 1, Side::X, 1.5),
            step(4, 1, Side::X, 2.5),
        ],
    );
}

#[test]
fn ray_steps_stop_outside_map() {
    // The east end is open: after cell (4, 1) the next cell (5, 1) is outside: None.
    let map = test_map_open(&["#####", "#P...", "#####"]);
    let steps: Vec<Step> = RaySteps::new(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)).collect();
    assert_eq!(steps.len(), 3);
    let last = steps.last().unwrap();
    assert_eq!((last.map_x, last.map_y), (4, 1));
}

#[test]
fn ray_steps_diagonal_alternates_sides() {
    // From (1.5, 1.5) with dir (1, 1) both grid lines are 0.5 away: x = 2 and y = 2 tie.
    // Then every further line is 1.0 apart. We only check the first three steps' distances
    // and that BOTH sides occur (the tie goes to either axis: do not depend on which).
    let map = test_map(&[
        "#######", "#P....#", "#.....#", "#.....#", "#.....#", "#.....#", "#######",
    ]);
    let steps: Vec<Step> = RaySteps::new(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 1.0))
        .take(4)
        .collect();
    assert_eq!(steps.len(), 4);
    assert!(close(steps[0].dist, 0.5) && close(steps[1].dist, 0.5));
    assert!(close(steps[2].dist, 1.5) && close(steps[3].dist, 1.5));
    assert!(steps.iter().any(|s| s.side == Side::X));
    assert!(steps.iter().any(|s| s.side == Side::Y));
}

#[test]
fn ray_steps_west_and_north() {
    let map = test_map(&["#####", "#...#", "#.P.#", "#...#", "#####"]);
    // West from (2.5, 2.5): lines x = 2, 1, 0: cells (1,2), (0,2), then outside.
    let steps: Vec<Step> = RaySteps::new(&map, Vec2::new(2.5, 2.5), Vec2::new(-1.0, 0.0)).collect();
    assert_steps(
        &steps,
        &[step(1, 2, Side::X, 0.5), step(0, 2, Side::X, 1.5)],
    );
    // North from (2.5, 2.5): lines y = 2, 1, 0: cells (2,1), (2,0).
    let steps: Vec<Step> = RaySteps::new(&map, Vec2::new(2.5, 2.5), Vec2::new(0.0, -1.0)).collect();
    assert_steps(
        &steps,
        &[step(2, 1, Side::Y, 0.5), step(2, 0, Side::Y, 1.5)],
    );
}

#[test]
fn ray_steps_is_lazy_and_works_with_adaptors() {
    // The iterator does not stop at walls (cast_ray does that), so `take` and `nth` work.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let mut it = RaySteps::new(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0));
    assert_eq!(it.nth(1).map(|s| (s.map_x, s.map_y)), Some((3, 1)));
    assert_eq!(it.next().map(|s| s.map_x), Some(4));
    assert!(it.next().is_none());
    assert!(it.next().is_none(), "keeps returning None once finished");
}

#[test]
fn cast_ray_uses_the_step_distance() {
    // Same wall as ray_steps_east: the Hit's dist is the Step's dist of the wall cell.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let hit = cast_ray(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0)).unwrap();
    assert!(close(hit.dist, 2.5));
    assert_eq!((hit.map_x, hit.map_y, hit.side), (4, 1, Side::X));
    assert!(close(hit.wall_x, 0.5));
}
