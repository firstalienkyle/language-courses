// Tests for render/sprites.rs (R8, TODO-6 and TODO-7). Don't edit this file.
//
// Include it at the bottom of lessons/render/sprites.rs:
//
//     #[cfg(test)]
//     #[path = "../../tests/r8/sprites_tests.rs"]
//     mod sprites_tests;
//
// (Two `..`: render/sprites.rs is one folder deeper than lib.rs, as in minimap.rs.)
//
// `use super::*;` = TRANSPARENT, MISSING, SpriteDraw, Projected, project, sprite_draws,
// sort_far_to_near, draw_sprite, draw_sprites, and what sprites.rs imports.
// The two `project` tests test PROVIDED code and pass from the start (they need your
// Player::dir and plane of R4). The others panic with "not yet implemented" until their TODO.
//
// Camera for most tests: the player at (5, 5) looking east (angle 0): dir (1, 0), plane (0, 0.66).
// A sprite at (7, 5) is 2 in front, in the middle: screen column 160, size 200 / 2 = 100.

use super::*;
use crate::entity::{Barrel, Coin, Guard};
use crate::resources::Resources;

const BACKGROUND: u32 = 0x123456;

fn player() -> Player {
    Player::new(Vec2::new(5.0, 5.0), 0.0)
}

fn screen() -> Vec<u32> {
    vec![BACKGROUND; WIDTH * HEIGHT]
}

fn open_zbuf() -> Vec<f64> {
    vec![f64::INFINITY; WIDTH]
}

fn pixel(p: &[u32], x: usize, y: usize) -> u32 {
    p[y * WIDTH + x]
}

fn solid(colour: u32) -> Image {
    Image::new(4, 4, vec![colour; 16])
}

fn at(screen_x: i32, size: i32, depth: f64) -> Projected {
    Projected {
        screen_x,
        size,
        depth,
    }
}

fn draw(name: &'static str, x: f64, y: f64) -> SpriteDraw<'static> {
    SpriteDraw {
        pos: Vec2::new(x, y),
        dist_sq: 0.0,
        texture: name,
    }
}

// ---- project (provided) -----------------------------------------------------------------

#[test]
fn project_cases() {
    let p = project(Vec2::new(7.0, 5.0), &player()).expect("in front");
    assert_eq!((p.screen_x, p.size), (160, 100));
    assert!((p.depth - 2.0).abs() < 1e-9, "depth {}", p.depth);

    // Behind the camera: nothing to draw.
    assert_eq!(project(Vec2::new(3.0, 5.0), &player()), None);

    // 1.32 to the right of the middle line and 2 in front: tx / ty = 1, the right edge.
    let p = project(Vec2::new(7.0, 5.0 + 0.66 * 2.0), &player()).expect("right edge");
    assert_eq!(p.screen_x, 320);
}

#[test]
fn project_rejects_points_too_close_or_nan() {
    // 0.05 in front: nearer than the 0.1 limit.
    assert_eq!(project(Vec2::new(5.05, 5.0), &player()), None);
    assert_eq!(project(Vec2::new(f64::NAN, 5.0), &player()), None);
}

// ---- sort_far_to_near and sprite_draws (TODO-6) -----------------------------------------

#[test]
fn sort_far_to_near_orders_descending() {
    let mut draws = [
        draw("a", 0.0, 0.0),
        draw("b", 0.0, 0.0),
        draw("c", 0.0, 0.0),
    ];
    draws[0].dist_sq = 4.0;
    draws[1].dist_sq = 9.0;
    draws[2].dist_sq = 1.0;
    sort_far_to_near(&mut draws);
    let names: Vec<&str> = draws.iter().map(|d| d.texture).collect();
    assert_eq!(names, ["b", "a", "c"]);
}

#[test]
fn sort_handles_nan() {
    // A NaN distance must not panic the sort. total_cmp puts NaN above every number,
    // so in a descending sort it comes first.
    let mut draws = [
        draw("a", 0.0, 0.0),
        draw("b", 0.0, 0.0),
        draw("c", 0.0, 0.0),
        draw("d", 0.0, 0.0),
    ];
    draws[0].dist_sq = 1.0;
    draws[1].dist_sq = 9.0;
    draws[2].dist_sq = f64::NAN;
    draws[3].dist_sq = 4.0;
    sort_far_to_near(&mut draws);
    assert!(draws[0].dist_sq.is_nan());
    assert_eq!(
        [draws[1].dist_sq, draws[2].dist_sq, draws[3].dist_sq],
        [9.0, 4.0, 1.0]
    );
}

#[test]
fn sprite_draws_sorted() {
    // Distances (squared) from the camera (5, 5): barrel 1, coin 9, guard 4.
    let entities: Vec<Box<dyn Entity>> = vec![
        Box::new(Barrel::new(Vec2::new(6.0, 5.0))),
        Box::new(Coin::new(Vec2::new(8.0, 5.0))),
        Box::new(Guard::new(Vec2::new(5.0, 7.0))),
    ];
    let draws = sprite_draws(&entities, Vec2::new(5.0, 5.0));
    let names: Vec<&str> = draws.iter().map(|d| d.texture).collect();
    assert_eq!(names, ["coin", "guard", "barrel"]);
    let dists: Vec<f64> = draws.iter().map(|d| d.dist_sq).collect();
    assert_eq!(dists, [9.0, 4.0, 1.0]);
    assert_eq!(draws[0].pos, Vec2::new(8.0, 5.0));
}

#[test]
fn sprite_draws_empty() {
    let entities: Vec<Box<dyn Entity>> = Vec::new();
    assert!(sprite_draws(&entities, Vec2::new(0.0, 0.0)).is_empty());
}

// ---- draw_sprite (TODO-7) ---------------------------------------------------------------

#[test]
fn sprite_drawn_in_front() {
    // Projected 160 / 100: columns 110..210, rows 50..150, solid green.
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(160, 100, 2.0), &solid(0x00FF00));
    assert_eq!(pixel(&p, 160, 100), 0x00FF00);
    assert_eq!(pixel(&p, 110, 50), 0x00FF00, "top-left corner");
    assert_eq!(pixel(&p, 209, 149), 0x00FF00, "bottom-right corner");
    assert_eq!(pixel(&p, 109, 100), BACKGROUND, "one column left of it");
    assert_eq!(pixel(&p, 210, 100), BACKGROUND, "one column right of it");
    assert_eq!(pixel(&p, 160, 49), BACKGROUND, "one row above");
    assert_eq!(pixel(&p, 160, 150), BACKGROUND, "one row below");
    assert_eq!(p.iter().filter(|&&c| c == 0x00FF00).count(), 100 * 100);
}

#[test]
fn sprite_hidden_behind_wall() {
    // Every wall is 1.0 away, the sprite 2.0: all of it is hidden.
    let mut p = screen();
    draw_sprite(&mut p, &[1.0; WIDTH], at(160, 100, 2.0), &solid(0x00FF00));
    assert!(p.iter().all(|&c| c == BACKGROUND), "nothing may be drawn");
}

#[test]
fn sprite_partly_hidden_behind_a_wall() {
    // A wall 1.0 away covers columns 150..170 only: the sprite shows on both sides.
    let mut z = open_zbuf();
    for d in &mut z[150..170] {
        *d = 1.0;
    }
    let mut p = screen();
    draw_sprite(&mut p, &z, at(160, 100, 2.0), &solid(0x00FF00));
    assert_eq!(pixel(&p, 149, 100), 0x00FF00);
    assert_eq!(pixel(&p, 150, 100), BACKGROUND);
    assert_eq!(pixel(&p, 169, 100), BACKGROUND);
    assert_eq!(pixel(&p, 170, 100), 0x00FF00);
    assert_eq!(p.iter().filter(|&&c| c == 0x00FF00).count(), 80 * 100);
}

#[test]
fn sprite_in_front_of_a_farther_wall() {
    // A wall 5.0 away is BEHIND the sprite at depth 2.0: the sprite is drawn.
    let mut p = screen();
    draw_sprite(&mut p, &[5.0; WIDTH], at(160, 100, 2.0), &solid(0x00FF00));
    assert_eq!(pixel(&p, 160, 100), 0x00FF00);
}

#[test]
fn transparent_texels_skipped() {
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(160, 100, 2.0), &solid(TRANSPARENT));
    assert!(p.iter().all(|&c| c == BACKGROUND), "all magenta: nothing drawn");

    // A 2 x 2 picture: transparent, green / green, transparent. Each quadrant of the
    // 100 x 100 square shows one texel.
    let img = Image::new(2, 2, vec![TRANSPARENT, 0x00FF00, 0x00FF00, TRANSPARENT]);
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(160, 100, 2.0), &img);
    assert_eq!(pixel(&p, 120, 60), BACKGROUND, "top-left quadrant: transparent");
    assert_eq!(pixel(&p, 200, 60), 0x00FF00, "top-right quadrant");
    assert_eq!(pixel(&p, 120, 140), 0x00FF00, "bottom-left quadrant");
    assert_eq!(pixel(&p, 200, 140), BACKGROUND, "bottom-right quadrant: transparent");
}

#[test]
fn sprite_partly_off_screen() {
    // Centre on the right edge: columns 220..420 (size 200), only 220..320 are on screen;
    // the rows 0..200 are all on screen. No panic, no index out of range.
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(320, 200, 1.0), &solid(0x00FF00));
    assert_eq!(pixel(&p, 319, 100), 0x00FF00);
    assert_eq!(pixel(&p, 220, 0), 0x00FF00);
    assert_eq!(pixel(&p, 219, 100), BACKGROUND);
    assert_eq!(p.iter().filter(|&&c| c == 0x00FF00).count(), 100 * 200);

    // Centre on the left edge: columns -50..50 (size 100): the visible part is 0..50.
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(0, 100, 2.0), &solid(0x00FF00));
    assert_eq!(pixel(&p, 0, 100), 0x00FF00);
    assert_eq!(pixel(&p, 49, 100), 0x00FF00);
    assert_eq!(pixel(&p, 50, 100), BACKGROUND);
    assert_eq!(p.iter().filter(|&&c| c == 0x00FF00).count(), 50 * 100);
}

#[test]
fn sprite_taller_than_the_screen() {
    // Very near: size 400. The visible rows are all 200, from the MIDDLE of the picture.
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(160, 400, 0.5), &solid(0x00FF00));
    assert_eq!(pixel(&p, 160, 0), 0x00FF00);
    assert_eq!(pixel(&p, 160, HEIGHT - 1), 0x00FF00);
    assert_eq!(pixel(&p, 0, 100), 0x00FF00, "columns -40..360 cover the whole width");
    assert_eq!(pixel(&p, WIDTH - 1, 100), 0x00FF00);
}

#[test]
fn zero_sized_sprite_draws_nothing() {
    let mut p = screen();
    draw_sprite(&mut p, &open_zbuf(), at(160, 0, 300.0), &solid(0x00FF00));
    assert!(p.iter().all(|&c| c == BACKGROUND));
}

// ---- draw_sprites (TODO-7) --------------------------------------------------------------

#[test]
fn draw_sprites_uses_the_named_picture() {
    let resources = Resources::placeholder();
    let mut p = screen();
    let draws = [draw("coin", 7.0, 5.0)];
    draw_sprites(&mut p, &open_zbuf(), &draws, &player(), &resources.sprites);
    assert_eq!(pixel(&p, 160, 100), 0x00FF00, "placeholder coin is 0x00FF00");

    let mut p = screen();
    let draws = [draw("guard", 7.0, 5.0)];
    draw_sprites(&mut p, &open_zbuf(), &draws, &player(), &resources.sprites);
    assert_eq!(pixel(&p, 160, 100), 0x0000FF, "placeholder guard is 0x0000FF");
}

#[test]
fn draw_sprites_skips_points_behind_the_camera() {
    let resources = Resources::placeholder();
    let mut p = screen();
    let draws = [draw("coin", 3.0, 5.0)];
    draw_sprites(&mut p, &open_zbuf(), &draws, &player(), &resources.sprites);
    assert!(p.iter().all(|&c| c == BACKGROUND));
}

#[test]
fn missing_texture_uses_checker() {
    // No sprite called "nope": the MISSING checker (yellow and black) is drawn, no panic.
    let empty: HashMap<String, Image> = HashMap::new();
    let mut p = screen();
    let draws = [draw("nope", 7.0, 5.0)];
    draw_sprites(&mut p, &open_zbuf(), &draws, &player(), &empty);
    let c = pixel(&p, 160, 100);
    assert!(c == MISSING.a || c == MISSING.b, "pixel was {c:#08x}");
    // Both colours of the checker appear in the 100 x 100 square.
    let yellow = p.iter().filter(|&&c| c == MISSING.a).count();
    let black = p.iter().filter(|&&c| c == MISSING.b).count();
    assert!(yellow > 1000 && black > 1000, "yellow {yellow}, black {black}");
    assert_eq!(yellow + black, 100 * 100);
}

#[test]
fn later_draws_paint_over_earlier_ones() {
    // The list is drawn IN ORDER (far first). Both sprites cover the middle of the screen:
    // the barrel (far, 4 away) is painted first and the coin (near, 2 away) over it.
    let resources = Resources::placeholder();
    let mut p = screen();
    let draws = [draw("barrel", 9.0, 5.0), draw("coin", 7.0, 5.0)];
    draw_sprites(&mut p, &open_zbuf(), &draws, &player(), &resources.sprites);
    assert_eq!(pixel(&p, 160, 100), 0x00FF00, "the coin is on top");
    // The barrel is only 50 x 50 (depth 4): the part of it inside the coin's square is
    // covered, so no barrel colour shows at all.
    assert_eq!(p.iter().filter(|&&c| c == 0x8B4513).count(), 0);

    // In the other order the barrel is painted over the coin (it is the later draw).
    let mut p = screen();
    let draws = [draw("coin", 7.0, 5.0), draw("barrel", 9.0, 5.0)];
    draw_sprites(&mut p, &open_zbuf(), &draws, &player(), &resources.sprites);
    assert_eq!(pixel(&p, 160, 100), 0x8B4513, "the later draw is on top");
}
