// Tests for shade, column_span and render_3d (R5: part of the R4 ray_tests.rs, moved with
// the code; R6: one test uses test_map_open for a map with a hole). Don't edit this file.
// In lessons/render.rs change the include path from tests/r5/ to tests/r6/.
//
// Include it at the bottom of lessons/render.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r6/render_tests.rs"]
//     mod render_tests;
//
// `use super::*;` = everything in render.rs (column_span is pub(crate), render_3d, the
// colour constants). The lines below import the rest.

use super::*;
use crate::draw::{HEIGHT, WIDTH, shade};
use crate::map::{WallKind, test_map, test_map_open};
use crate::player::Player;
use std::f64::consts::FRAC_PI_2;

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
    assert_eq!(
        column_span(0.5),
        (0, 200),
        "taller than the screen: clamped"
    );
    // The extremes: no overflow, no panic, no NaN surprise.
    assert_eq!(column_span(0.0), (0, 200));
    assert_eq!(column_span(1e-300), (0, 200));
    assert_eq!(column_span(f64::INFINITY), (100, 100));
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
    assert_eq!(
        pixel(&p, 160, 100),
        stone,
        "the wall faces east: Side::X, not shaded"
    );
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
        assert!(
            c != CEILING_COLOR && c != GROUND_COLOR,
            "column {x} shows no wall"
        );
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
    assert_eq!(
        pixel(&p, 160, 0),
        dark,
        "0.5 away: the wall fills the whole column"
    );
    assert_eq!(pixel(&p, 160, HEIGHT - 1), dark);
}

#[test]
fn render_3d_open_map_no_panic() {
    // The east end of the corridor is open: the middle ray leaves the map and finds
    // nothing, so that column shows only ceiling and ground. No panic anywhere.
    let map = test_map_open(&["#####", "#P...", "#####"]); // a hole: test_map would refuse it
    let player = Player::new(map.start(), 0.0);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &map, &player);
    assert_eq!(pixel(&p, 160, 99), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, 100), GROUND_COLOR);
    assert_eq!(pixel(&p, 160, 0), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, HEIGHT - 1), GROUND_COLOR);
}
