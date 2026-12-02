// Tests for the mini-map (R5, TODO-4). Don't edit this file.
//
// Include it at the bottom of lessons/render/minimap.rs:
//
//     #[cfg(test)]
//     #[path = "../../tests/r5/minimap_tests.rs"]
//     mod minimap_tests;
//
// (Two `..` here: render/minimap.rs sits one folder deeper than lib.rs. The path is
// relative to the folder that contains the file with the `mod` line.)
//
// `use super::*;` = everything in minimap.rs (draw_minimap and the MINIMAP_ constants).
// Which tests pass when: both need TODO-4 (draw_minimap). Before that they fail with
// "not yet implemented".

use super::*;
use crate::draw::{HEIGHT, WIDTH};
use crate::map::{Map, WallKind, test_map};
use crate::player::Player;

fn pixel(p: &[u32], x: usize, y: usize) -> u32 {
    p[y * WIDTH + x]
}

// A big map, 40 x 30: a stone border, floor inside, the player start at tile (1, 1).
fn big_map() -> Map {
    let border = "#".repeat(40);
    let middle = format!("#{}#", ".".repeat(38));
    let start = format!("#P{}#", ".".repeat(37));
    let mut rows: Vec<&str> = vec![border.as_str(), start.as_str()];
    for _ in 2..29 {
        rows.push(middle.as_str());
    }
    rows.push(border.as_str());
    test_map(&rows)
}

#[test]
fn minimap_stays_in_box() {
    // The box is 96 x 64 pixels at (4, 4): x in 4..100 and y in 4..68. A 40 x 30 map is
    // 160 x 120 pixels at 4 pixels per tile, so it must be CROPPED to the box.
    let map = big_map();
    let player = Player::new(map.start(), 0.0);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    draw_minimap(&mut p, &map, &player);
    let mut inside = 0;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let in_box = (4..100).contains(&x) && (4..68).contains(&y);
            if in_box {
                if p[y * WIDTH + x] != 0 {
                    inside += 1;
                }
            } else {
                assert_eq!(p[y * WIDTH + x], 0, "pixel ({x}, {y}) is outside the box");
            }
        }
    }
    assert!(inside > 0, "nothing was drawn inside the box");
}

#[test]
fn minimap_marks_player() {
    // 5 x 3 room, player at (1.5, 1.5): the dot is at (4 + 6, 4 + 6) = (10, 10). Tile
    // (0, 0) is stone: its top-left pixel is (4, 4) and the pixel (5, 5) is inside it.
    let map = test_map(&["#####", "#P..#", "#####"]);
    let player = Player::new(map.start(), 0.0);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    draw_minimap(&mut p, &map, &player);
    assert_eq!(pixel(&p, 4 + 6, 4 + 6), MINIMAP_PLAYER, "the player dot");
    assert_eq!(pixel(&p, 4 + 1, 4 + 1), WallKind::Stone.color(), "a wall tile");
    // The map is only 5 x 3 tiles = 20 x 12 pixels: right of it, inside the box, is untouched.
    assert_eq!(pixel(&p, 4 + 30, 4 + 2), 0, "nothing beyond the map");
}
