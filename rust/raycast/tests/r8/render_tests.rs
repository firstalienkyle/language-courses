// Tests for shade, column_span, tex_u, draw_textured_column, render_3d and wall_count
// (R7, TODO-5 and TODO-6; R8: render_3d also fills the depth buffer). Don't edit this file.
// R6's render tests, with render_3d now taking the atlas (the placeholder one: solid tiles
// 0x111111 / 0x222222 / 0x333333 for stone / brick / wood), plus the new texture tests.
// In lessons/render.rs change the include path from tests/r6/ to tests/r7/.
//
// Include it at the bottom of lessons/render.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r8/render_tests.rs"]
//     mod render_tests;
//
// `use super::*;` = everything in render.rs (column_span is pub(crate), render_3d, tex_u,
// draw_textured_column, wall_count, the colour constants). The lines below import the rest.
// Before TODO-5 / TODO-6 the new tests panic with "not yet implemented".

use super::*;
use crate::draw::{HEIGHT, WIDTH, shade};
use crate::map::{WallKind, test_map, test_map_open};
use crate::player::Player;
use crate::raycast::{Hit, Side};
use crate::resources::Resources;
use crate::texture::Image;
use crate::vec2::Vec2;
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
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &mut [0.0; WIDTH], &map, &player, &walls);
    let stone = 0x111111; // placeholder tile 0: solid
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
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &mut [0.0; WIDTH], &map, &player, &walls);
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
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &mut [0.0; WIDTH], &map, &player, &walls);
    let stone = 0x111111; // placeholder tile 0: solid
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
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &mut [0.0; WIDTH], &map, &player, &walls);
    assert_eq!(pixel(&p, 160, 99), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, 100), GROUND_COLOR);
    assert_eq!(pixel(&p, 160, 0), CEILING_COLOR);
    assert_eq!(pixel(&p, 160, HEIGHT - 1), GROUND_COLOR);
}

// ---- tex_u (R7, TODO-5) --------------------------------------------------------------

fn hit(side: Side, wall_x: f64, dist: f64) -> Hit {
    Hit {
        dist,
        side,
        map_x: 4,
        map_y: 1,
        wall_x,
        kind: WallKind::Stone,
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn tex_u_flips() {
    // The two faces that would read BACKWARDS are flipped: Side::X with dir.x > 0 and
    // Side::Y with dir.y < 0.
    let h = hit(Side::X, 0.25, 1.0);
    assert!(close(tex_u(&h, Vec2::new(1.0, 0.0)), 0.75));
    assert!(close(tex_u(&h, Vec2::new(-1.0, 0.0)), 0.25));
    assert!(
        close(tex_u(&h, Vec2::new(0.3, 0.9)), 0.75),
        "only dir.x counts for Side::X"
    );
    let h = hit(Side::Y, 0.25, 1.0);
    assert!(close(tex_u(&h, Vec2::new(0.0, -1.0)), 0.75));
    assert!(close(tex_u(&h, Vec2::new(0.0, 1.0)), 0.25));
    assert!(
        close(tex_u(&h, Vec2::new(0.9, 0.3)), 0.25),
        "only dir.y counts for Side::Y"
    );
}

// ---- draw_textured_column (R7, TODO-5) -------------------------------------------------

const A: u32 = 0xA00000;
const B: u32 = 0x00B000;
const C: u32 = 0x0000C0;
const D: u32 = 0x808000;
const SENTINEL: u32 = 0x123456;

// A 1-wide, 4-tall texture: its rows are A, B, C, D from top to bottom.
fn column_tex() -> Image {
    Image::new(1, 4, vec![A, B, C, D])
}

// A 4-wide, 1-tall texture: its columns are A, B, C, D from left to right.
fn row_tex() -> Image {
    Image::new(4, 1, vec![A, B, C, D])
}

fn sentinel_buffer() -> Vec<u32> {
    vec![SENTINEL; WIDTH * HEIGHT]
}

#[test]
fn textured_column_rows_follow_v() {
    // dist 2.5: the slice is 200 / 2.5 = 80 rows high, rows 60..140, not clipped.
    let mut p = sentinel_buffer();
    let h = hit(Side::X, 0.5, 2.5);
    draw_textured_column(&mut p, 7, &h, Vec2::new(-1.0, 0.0), &column_tex());
    assert_eq!(pixel(&p, 7, 59), SENTINEL, "above the wall: untouched");
    assert_eq!(pixel(&p, 7, 60), A, "first row = top of the texture");
    assert_eq!(pixel(&p, 7, 79), A);
    assert_eq!(pixel(&p, 7, 80), B, "a quarter of the way down");
    assert_eq!(pixel(&p, 7, 100), C, "the middle");
    assert_eq!(pixel(&p, 7, 139), D, "last row = bottom of the texture");
    assert_eq!(pixel(&p, 7, 140), SENTINEL, "below the wall: untouched");
    // No other column was touched.
    for y in 0..HEIGHT {
        assert_eq!(pixel(&p, 6, y), SENTINEL, "column 6, row {y}");
        assert_eq!(pixel(&p, 8, y), SENTINEL, "column 8, row {y}");
    }
}

#[test]
fn textured_column_clipped_wall_keeps_full_height_v() {
    // dist 0.5: the slice would be 400 rows high, centred: rows -100..300. Only 0..200
    // are visible, so the screen shows the MIDDLE half of the texture: v from 0.25 to 0.75.
    // (Squeezing the whole texture into 200 rows would be the bug.)
    let mut p = sentinel_buffer();
    let h = hit(Side::X, 0.5, 0.5);
    draw_textured_column(&mut p, 0, &h, Vec2::new(-1.0, 0.0), &column_tex());
    assert_eq!(pixel(&p, 0, 0), B, "v = 0.25 at the top row");
    assert_eq!(pixel(&p, 0, 99), B);
    assert_eq!(pixel(&p, 0, 100), C, "v = 0.5 in the middle");
    assert_eq!(pixel(&p, 0, 199), C, "v = 0.7475 at the bottom row");
}

#[test]
fn textured_column_uses_u_for_the_texture_column() {
    // wall_x 0.3, ray going west on a Side::X face: u = 0.3 -> texture column 1 (B).
    // Going east the same hit is mirrored: u = 0.7 -> column 2 (C).
    let mut p = sentinel_buffer();
    draw_textured_column(
        &mut p,
        5,
        &hit(Side::X, 0.3, 2.0),
        Vec2::new(-1.0, 0.0),
        &row_tex(),
    );
    assert_eq!(pixel(&p, 5, 100), B);
    draw_textured_column(
        &mut p,
        5,
        &hit(Side::X, 0.3, 2.0),
        Vec2::new(1.0, 0.0),
        &row_tex(),
    );
    assert_eq!(pixel(&p, 5, 100), C);
}

#[test]
fn textured_column_shades_y_faces() {
    let mut p = sentinel_buffer();
    draw_textured_column(
        &mut p,
        0,
        &hit(Side::Y, 0.1, 2.0),
        Vec2::new(0.0, 1.0),
        &row_tex(),
    );
    assert_eq!(pixel(&p, 0, 100), shade(A, Y_SIDE_SHADE));
    assert_ne!(shade(A, Y_SIDE_SHADE), A);
}

#[test]
fn textured_column_far_wall_is_thin_and_safe() {
    // Extreme distances must not panic or write outside the column.
    let mut p = sentinel_buffer();
    draw_textured_column(
        &mut p,
        3,
        &hit(Side::X, 0.5, 64.0),
        Vec2::new(1.0, 0.0),
        &row_tex(),
    );
    draw_textured_column(
        &mut p,
        3,
        &hit(Side::X, 0.5, 1e-9),
        Vec2::new(1.0, 0.0),
        &row_tex(),
    );
    draw_textured_column(
        &mut p,
        3,
        &hit(Side::X, 0.999999999, 3.0),
        Vec2::new(-1.0, 0.0),
        &row_tex(),
    );
    assert_eq!(pixel(&p, 2, 100), SENTINEL);
    assert_eq!(pixel(&p, 4, 100), SENTINEL);
}

#[test]
fn textured_column_works_with_a_tile_view() {
    // The same function, a different type: T is the borrowed view of tile 1 of an atlas.
    let atlas = Image::new(1, 3, vec![A, B, C]);
    let tile = atlas.tile_view(1).unwrap();
    let mut p = sentinel_buffer();
    draw_textured_column(
        &mut p,
        0,
        &hit(Side::X, 0.5, 2.0),
        Vec2::new(-1.0, 0.0),
        &tile,
    );
    assert_eq!(pixel(&p, 0, 100), B);
}

// ---- render_3d with textures (R7, TODO-5) -----------------------------------------------

#[test]
fn render_3d_picks_the_tile_of_the_wall_kind() {
    // Brick (%) is tile 1: 0x222222; wood (=) is tile 2: 0x333333. The east wall of this
    // room is brick, and the player faces it.
    let map = test_map(&["#####", "#P..%", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    render_3d(&mut p, &mut [0.0; WIDTH], &map, &player, &walls);
    assert_eq!(pixel(&p, 160, 100), 0x222222);
    let map = test_map(&["#####", "#P..=", "#####"]);
    let player = Player::new(map.start(), 0.0);
    render_3d(&mut p, &mut [0.0; WIDTH], &map, &player, &walls);
    assert_eq!(pixel(&p, 160, 100), 0x333333);
}

// ---- wall_count (R7, TODO-6) ------------------------------------------------------------

#[test]
fn wall_count_counts_walls() {
    let map = test_map(&["#####", "#P..#", "#####"]);
    assert_eq!(wall_count(&map), 12);
    let map = test_map(&["#####", "#P%.#", "#=..#", "#####"]);
    // The perimeter of a 5 x 4 map is 14 tiles; the % and the = make 16.
    assert_eq!(wall_count(&map), 16);
}

// ---- the depth buffer (R8) ----------------------------------------------------------------

#[test]
fn render_3d_fills_zbuf() {
    // Room 5 x 3, player at (1.5, 1.5) facing east: the middle ray hits the east wall
    // (x = 4.0) 2.5 away. Every column of a closed room has a wall, and the buffer starts
    // at -1.0 so that a column you forgot to write shows up.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    let mut z = [-1.0; WIDTH];
    render_3d(&mut p, &mut z, &map, &player, &walls);
    assert!((z[WIDTH / 2] - 2.5).abs() < 1e-9, "middle column: {}", z[WIDTH / 2]);
    assert!(
        z.iter().all(|&d| d > 0.0 && d.is_finite()),
        "every column has a wall distance"
    );
    // The wall straight ahead is the nearest part of that wall: columns at the sides of the
    // view hit the same wall farther away (the distance is PERPENDICULAR: not fish-eye).
    assert!(z[0] >= 2.5 - 1e-9 && z[WIDTH - 1] >= 2.5 - 1e-9);
}

#[test]
fn render_3d_zbuf_is_infinity_where_no_wall_is_hit() {
    // The east end of the corridor is open: the middle ray finds nothing.
    let map = test_map_open(&["#####", "#P...", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let walls = Resources::placeholder().walls;
    let mut p = vec![0u32; WIDTH * HEIGHT];
    let mut z = [-1.0; WIDTH];
    render_3d(&mut p, &mut z, &map, &player, &walls);
    assert_eq!(z[WIDTH / 2], f64::INFINITY);
    assert!(z.iter().all(|&d| d != -1.0), "no column left unwritten");
}
