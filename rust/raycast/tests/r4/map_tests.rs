// Tests for the map code in R4. Don't edit this file.
//
// This file REPLACES tests/r3/map_tests.rs: the same tests, moved to the Vec2 start
// position, plus the new `get` tests. In lessons/main.rs delete the R3 include and add
// (guide, step 1):
//
//     #[cfg(test)]
//     #[path = "../tests/r4/map_tests.rs"]
//     mod map_tests;
//
// `use super::*;` = everything in main.rs. Needs WallKind, Tile (Debug + PartialEq),
// tile_from_byte, Map (with start() -> Vec2), LEVEL1, FLOOR_COLOR, count_walls,
// draw_map, blocked, TILE, WIDTH, HEIGHT, Vec2.
//
// Which tests pass when:
//   after step 2 (the mechanical move to Vec2): everything except the two `get` tests
//   TODO-3 (Map::get):  map_get_option, map_get_kinds
//                       (map_tile_is_get_or_stone also needs `tile` rewritten on `get`)

use super::*;

// A small map from text rows (the tests write maps as &str; the game uses bytes).
fn test_map(rows: &[&str]) -> Map {
    let rows: Vec<&[u8]> = rows.iter().map(|r| r.as_bytes()).collect();
    Map::from_rows(&rows)
}

// 5 x 3: a floor strip inside a stone border; the player starts at (1.5, 1.5).
fn small() -> Map {
    test_map(&["#####", "#P..#", "#####"])
}

#[test]
fn wall_colors() {
    assert_eq!(WallKind::Stone.color(), 0x808080);
    assert_eq!(WallKind::Brick.color(), 0xA0402A);
    assert_eq!(WallKind::Wood.color(), 0x8B5A2B);
}

#[test]
fn tile_from_byte_cases() {
    assert_eq!(tile_from_byte(b'#'), Tile::Wall(WallKind::Stone));
    assert_eq!(tile_from_byte(b'%'), Tile::Wall(WallKind::Brick));
    assert_eq!(tile_from_byte(b'='), Tile::Wall(WallKind::Wood));
    assert_eq!(tile_from_byte(b'.'), Tile::Floor);
    assert_eq!(tile_from_byte(b'P'), Tile::Floor);
}

#[test]
#[should_panic(expected = "unknown tile 'x'")]
fn tile_from_byte_unknown_panics() {
    tile_from_byte(b'x');
}

#[test]
fn from_rows_reads_size_and_start() {
    let map = small();
    assert_eq!(map.width(), 5);
    assert_eq!(map.height(), 3);
    assert_eq!(map.start(), Vec2::new(1.5, 1.5));
    assert_eq!(map.tile(0, 0), Tile::Wall(WallKind::Stone));
    assert_eq!(map.tile(2, 1), Tile::Floor);
    assert_eq!(map.tile(1, 1), Tile::Floor, "the P tile is floor");
    assert_eq!(map.tile(4, 2), Tile::Wall(WallKind::Stone));

    // Row-major order, and the three wall kinds.
    let map = test_map(&["#%=", "..P"]);
    assert_eq!(map.width(), 3);
    assert_eq!(map.height(), 2);
    assert_eq!(map.start(), Vec2::new(2.5, 1.5));
    assert_eq!(map.tile(0, 0), Tile::Wall(WallKind::Stone));
    assert_eq!(map.tile(1, 0), Tile::Wall(WallKind::Brick));
    assert_eq!(map.tile(2, 0), Tile::Wall(WallKind::Wood));
    assert_eq!(map.tile(0, 1), Tile::Floor);
}

#[test]
#[should_panic(expected = "row 2 has 4 tiles, expected 5")]
fn from_rows_ragged_panics() {
    test_map(&["#####", "#P.#", "#####"]);
}

#[test]
#[should_panic(expected = "no player start")]
fn from_rows_no_start_panics() {
    test_map(&["###", "#.#", "###"]);
}

#[test]
#[should_panic(expected = "more than one player start")]
fn from_rows_two_starts_panics() {
    test_map(&["####", "#PP#", "####"]);
}

#[test]
fn outside_is_wall() {
    let map = small();
    let stone = Tile::Wall(WallKind::Stone);
    assert_eq!(map.tile(-1, 0), stone);
    assert_eq!(map.tile(0, -1), stone);
    assert_eq!(map.tile(5, 1), stone);
    assert_eq!(map.tile(0, 3), stone);
    assert_eq!(map.tile(i32::MIN, 0), stone);
    assert_eq!(map.tile(0, i32::MAX), stone);
    assert_eq!(map.tile(i32::MAX, i32::MIN), stone);
    // Inside still works right next to the edge.
    assert_eq!(map.tile(3, 1), Tile::Floor);
}

#[test]
fn is_wall_at_uses_floor() {
    let map = small();
    assert!(!map.is_wall_at(1.5, 1.5));
    assert!(map.is_wall_at(0.5, 1.5));
    assert!(map.is_wall_at(-0.5, 1.5), "-0.5 is in tile -1, outside the map");
    assert!(map.is_wall_at(4.99, 1.5));
    assert!(!map.is_wall_at(1.99, 1.01));
    assert!(!map.is_wall_at(1.0, 1.0), "the top-left corner of tile (1, 1) belongs to it");
    assert!(map.is_wall_at(0.99, 1.5));
    assert!(map.is_wall_at(1.5, 3.0), "y = 3.0 is row 3: outside");
    assert!(map.is_wall_at(-100.0, -100.0));
}

#[test]
fn draw_map_colors() {
    let map = small();
    let mut p = vec![0u32; WIDTH * HEIGHT];
    draw_map(&mut p, &map);
    assert_eq!(p[8 * WIDTH + 8], 0x808080, "tile (0, 0) is stone");
    assert_eq!(p[24 * WIDTH + 24], FLOOR_COLOR, "tile (1, 1) is floor");
    assert_eq!(
        p[(2 * TILE + 15) * WIDTH + (4 * TILE + 15)],
        0x808080,
        "last pixel of the last tile"
    );
    assert_eq!(p[8 * WIDTH + (5 * TILE + 3)], 0, "right of the map: untouched");
    assert_eq!(p[(3 * TILE + 3) * WIDTH + 8], 0, "below the map: untouched");

    // The three wall kinds get their own colours.
    let map = test_map(&["%=#", ".P."]);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    draw_map(&mut p, &map);
    assert_eq!(p[8 * WIDTH + 8], 0xA0402A, "brick");
    assert_eq!(p[8 * WIDTH + (TILE + 8)], 0x8B5A2B, "wood");
    assert_eq!(p[8 * WIDTH + (2 * TILE + 8)], 0x808080, "stone");
}

#[test]
fn level1_is_valid() {
    let map = Map::from_rows(&LEVEL1);
    assert_eq!(map.width(), MAP_W);
    assert_eq!(map.height(), MAP_H);
    let (mut stone, mut brick, mut wood, mut floor) = (0, 0, 0, 0);
    for y in 0..MAP_H as i32 {
        for x in 0..MAP_W as i32 {
            match map.tile(x, y) {
                Tile::Floor => floor += 1,
                Tile::Wall(WallKind::Stone) => stone += 1,
                Tile::Wall(WallKind::Brick) => brick += 1,
                Tile::Wall(WallKind::Wood) => wood += 1,
            }
        }
    }
    assert!(
        stone > 0 && brick > 0 && wood > 0,
        "use all three wall kinds: stone {stone}, brick {brick}, wood {wood}"
    );
    assert!(floor >= 20, "only {floor} floor tiles: not much of a level");
    // The outer border is closed: no floor on the edge.
    for x in 0..MAP_W as i32 {
        assert_ne!(map.tile(x, 0), Tile::Floor, "hole in the top border at x = {x}");
        assert_ne!(
            map.tile(x, MAP_H as i32 - 1),
            Tile::Floor,
            "hole in the bottom border at x = {x}"
        );
    }
    for y in 0..MAP_H as i32 {
        assert_ne!(map.tile(0, y), Tile::Floor, "hole in the left border at y = {y}");
        assert_ne!(
            map.tile(MAP_W as i32 - 1, y),
            Tile::Floor,
            "hole in the right border at y = {y}"
        );
    }
    let s = map.start();
    assert_eq!(map.tile(s.x.floor() as i32, s.y.floor() as i32), Tile::Floor);
}

#[test]
fn count_walls_counts() {
    assert_eq!(count_walls(&small()), 12); // 15 tiles - 3 floor
    assert_eq!(count_walls(&test_map(&["#%=", "..P"])), 3);
}

#[test]
fn blocked_tests_four_corners() {
    let map = test_map(&["#####", "#P..#", "#####"]);
    // Middle of the free row: the whole box is inside tile row 1.
    assert!(!blocked(&map, 2.5, 1.5));
    // Each side of the box poking into a wall.
    assert!(blocked(&map, 1.1, 1.5), "left side in the wall at x < 1");
    assert!(blocked(&map, 3.9, 1.5), "right side in the wall at x >= 4");
    assert!(blocked(&map, 2.5, 1.1), "top side in the wall at y < 1");
    assert!(blocked(&map, 2.5, 1.9), "bottom side in the wall at y >= 2");
    // A box just clear of the wall is free.
    assert!(!blocked(&map, 1.2 + 1e-6, 1.5));
    // Outside the map is a wall.
    assert!(blocked(&map, -5.0, 1.5));
    // One corner alone: (2, 1) is a wall, and a box centred at (1.9, 1.9) has its
    // top-right corner at (2.1, 1.7) inside it. The other three corners are on floor.
    let diag = test_map(&["####", "#.##", "#P.#", "####"]);
    assert!(blocked(&diag, 1.9, 1.9), "the top-right corner alone is in the wall");
}

// ---- New in R4: Option ------------------------------------------------------------------

#[test]
fn map_get_option() {
    let map = small();
    // Outside: None, for every direction and for extreme numbers (never a panic).
    assert_eq!(map.get(-1, 0), None);
    assert_eq!(map.get(0, -1), None);
    assert_eq!(map.get(5, 1), None);
    assert_eq!(map.get(1, 3), None);
    assert_eq!(map.get(i32::MIN, 0), None);
    assert_eq!(map.get(0, i32::MAX), None);
    assert_eq!(map.get(i32::MAX, i32::MIN), None);
    // Inside: Some, right up to the last row and column.
    assert_eq!(map.get(1, 1), Some(Tile::Floor));
    assert_eq!(map.get(0, 0), Some(Tile::Wall(WallKind::Stone)));
    assert_eq!(map.get(4, 2), Some(Tile::Wall(WallKind::Stone)));
    assert_eq!(map.get(3, 1), Some(Tile::Floor));
}

#[test]
fn map_get_kinds() {
    let map = test_map(&["#%=", "..P"]);
    assert_eq!(map.get(1, 0), Some(Tile::Wall(WallKind::Brick)));
    assert_eq!(map.get(2, 0), Some(Tile::Wall(WallKind::Wood)));
    assert_eq!(map.get(2, 1), Some(Tile::Floor));
    assert_eq!(map.get(3, 0), None);
}

#[test]
fn map_tile_is_get_or_stone() {
    let map = test_map(&["#%=", "..P"]);
    for y in -2..4 {
        for x in -2..5 {
            let expected = map.get(x, y).unwrap_or(Tile::Wall(WallKind::Stone));
            assert_eq!(map.tile(x, y), expected, "at ({x}, {y})");
        }
    }
}
