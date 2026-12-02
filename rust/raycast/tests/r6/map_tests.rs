// Tests for the map code (R6: the R5 file, with the old `from_rows` tests replaced by
// tests of `parse_map` / `load_map`). Don't edit this file.
//
// In lessons/map.rs, REPLACE the include of tests/r5/map_tests.rs by:
//
//     #[cfg(test)]
//     #[path = "../tests/r6/map_tests.rs"]
//     mod map_tests;
//
// `use super::*;` = everything in map.rs, private items too. Needs there: WallKind, Tile,
// Map, MapError, parse_map, load_map, tile_from_char, FLOOR_COLOR, TILE, count_walls and
// the two helpers test_map and test_map_open. From other modules: DEFAULT_MAP (cli),
// draw_map (render), blocked (player; pub(crate)), WIDTH / HEIGHT (draw), Vec2 (vec2).
//
// Which tests pass when:
//   wall_colors, tile_from_char_cases       pass from the start (R5 code, provided helper)
//   everything else                         needs TODO-2 (parse_text) because test_map
//   *_display / unknown_tile_has_line...    also need TODO-1 (Display)
//   load_missing_file..., level1_file_...   need TODO-3 (load_map); level1 also needs
//                                           lessons/assets/level1.txt (guide, step 1)
//
// MapError holds an io::Error, which has no PartialEq. So these tests use `matches!` to
// check WHICH error and WHERE, and `.to_string()` for the exact text.

use super::*;
use crate::cli::DEFAULT_MAP;
use crate::draw::{HEIGHT, WIDTH};
use crate::player::blocked;
use crate::render::draw_map;
use crate::vec2::Vec2;
use std::io::{self, ErrorKind};
use std::path::Path;

// 5 x 3: a floor strip inside a stone border; the player starts at (1.5, 1.5).
fn small() -> Map {
    test_map(&["#####", "#P..#", "#####"])
}

// The error of parsing `text`; panics if it parsed fine.
fn error_of(text: &str) -> MapError {
    match parse_map(text) {
        Ok(_) => panic!("expected an error for {text:?}, but it parsed"),
        Err(e) => e,
    }
}

#[test]
fn wall_colors() {
    assert_eq!(WallKind::Stone.color(), 0x808080);
    assert_eq!(WallKind::Brick.color(), 0xA0402A);
    assert_eq!(WallKind::Wood.color(), 0x8B5A2B);
}

#[test]
fn tile_from_char_cases() {
    assert_eq!(tile_from_char('#'), Some(Tile::Wall(WallKind::Stone)));
    assert_eq!(tile_from_char('%'), Some(Tile::Wall(WallKind::Brick)));
    assert_eq!(tile_from_char('='), Some(Tile::Wall(WallKind::Wood)));
    assert_eq!(tile_from_char('.'), Some(Tile::Floor));
    assert_eq!(tile_from_char('P'), Some(Tile::Floor));
    assert_eq!(tile_from_char('x'), None);
    assert_eq!(tile_from_char('é'), None);
}

// ---- parse_map: good maps -----------------------------------------------------------------

#[test]
fn parse_small_ok() {
    let map = small();
    assert_eq!(map.width(), 5);
    assert_eq!(map.height(), 3);
    assert_eq!(map.start(), Vec2::new(1.5, 1.5));
    assert_eq!(map.tile(0, 0), Tile::Wall(WallKind::Stone));
    assert_eq!(map.tile(2, 1), Tile::Floor);
    assert_eq!(map.tile(1, 1), Tile::Floor, "the P tile is floor");
    assert_eq!(map.tile(4, 2), Tile::Wall(WallKind::Stone));

    // The start is in tile (2, 2): column 3, row 3.
    let map = test_map(&["#####", "#...#", "#.P.#", "#####"]);
    assert_eq!(map.start(), Vec2::new(2.5, 2.5));
}

#[test]
fn parse_wall_kinds() {
    let map = parse_map("#####\n#P%=#\n#####").unwrap();
    assert_eq!(map.tile(2, 1), Tile::Wall(WallKind::Brick));
    assert_eq!(map.tile(3, 1), Tile::Wall(WallKind::Wood));
    // Row-major order: row 0 first, left to right.
    let map = test_map(&["#%=#", "#.P#", "####"]);
    assert_eq!(map.width(), 4);
    assert_eq!(map.height(), 3);
    assert_eq!(map.start(), Vec2::new(2.5, 1.5));
    assert_eq!(map.tile(0, 0), Tile::Wall(WallKind::Stone));
    assert_eq!(map.tile(1, 0), Tile::Wall(WallKind::Brick));
    assert_eq!(map.tile(2, 0), Tile::Wall(WallKind::Wood));
    assert_eq!(map.tile(1, 1), Tile::Floor);
    assert_eq!(map.tile(0, 1), Tile::Wall(WallKind::Stone));
}

#[test]
fn crlf_and_trailing_newlines_ok() {
    let map = parse_map("#####\r\n#P..#\r\n#####\r\n\r\n").unwrap();
    assert_eq!(map.height(), 3);
    assert_eq!(map.width(), 5);
    // The \r must not have become a tile (a width of 6 would be the symptom).
    assert_eq!(map.tile(4, 1), Tile::Wall(WallKind::Stone));
}

#[test]
fn leading_blank_lines_are_ignored() {
    let map = parse_map("\n\n#####\n#P..#\n#####").unwrap();
    assert_eq!(map.height(), 3);
    assert_eq!(map.start(), Vec2::new(1.5, 1.5));
}

// ---- parse_map: errors (which error, where, what text) --------------------------------------

#[test]
fn unknown_tile_has_line_and_column() {
    let e = error_of("#####\n#P..#\n#.x.#\n#####");
    assert!(
        matches!(
            e,
            MapError::UnknownTile {
                line: 3,
                column: 3,
                found: 'x'
            }
        ),
        "got {e:?}"
    );
    assert_eq!(e.to_string(), "line 3, column 3: unknown tile 'x'");
}

#[test]
fn column_counts_chars_not_bytes() {
    // 'é' is 2 bytes: a byte-based column would say 4.
    let e = error_of("#####\n#Pé.#\n#####");
    assert!(
        matches!(
            e,
            MapError::UnknownTile {
                line: 2,
                column: 3,
                found: 'é'
            }
        ),
        "got {e:?}"
    );
}

#[test]
fn ragged_row() {
    let e = error_of("#####\n#P.#\n#####");
    assert!(
        matches!(
            e,
            MapError::RaggedRow {
                line: 2,
                expected: 5,
                found: 4
            }
        ),
        "got {e:?}"
    );
    assert_eq!(e.to_string(), "line 2: row has 4 tiles, expected 5");
    // Too long counts too.
    let e = error_of("#####\n#P...#\n#####");
    assert!(
        matches!(
            e,
            MapError::RaggedRow {
                line: 2,
                expected: 5,
                found: 6
            }
        ),
        "got {e:?}"
    );
}

#[test]
fn blank_line_in_middle() {
    let e = error_of("#####\n\n#P..#\n#####");
    assert!(
        matches!(
            e,
            MapError::RaggedRow {
                line: 2,
                expected: 5,
                found: 0
            }
        ),
        "got {e:?}"
    );
}

#[test]
fn leading_blank_lines_keep_numbers() {
    // Line numbers are the REAL file lines: the blank first line counts.
    let e = error_of("\n#####\n#Px.#\n#####");
    assert!(
        matches!(
            e,
            MapError::UnknownTile {
                line: 3,
                column: 3,
                ..
            }
        ),
        "got {e:?}"
    );
}

#[test]
fn no_start() {
    let e = error_of("#####\n#...#\n#####");
    assert!(matches!(e, MapError::NoStart), "got {e:?}");
    assert_eq!(e.to_string(), "no player start 'P' in the map");
}

#[test]
fn two_starts() {
    let e = error_of("#####\n#P.P#\n#####");
    assert!(
        matches!(e, MapError::TwoStarts { line: 2, column: 4 }),
        "got {e:?}"
    );
    assert_eq!(
        e.to_string(),
        "line 2, column 4: second player start 'P' (only one allowed)"
    );
}

#[test]
fn open_edge() {
    let e = error_of("##.##\n#P..#\n#####");
    assert!(
        matches!(e, MapError::OpenEdge { line: 1, column: 3 }),
        "got {e:?}"
    );
    assert_eq!(
        e.to_string(),
        "line 1, column 3: floor on the edge of the map (the map must be closed by walls)"
    );
    // Left border, second row: the FIRST gap in reading order is reported.
    let e = error_of("#####\n.P..#\n#####");
    assert!(
        matches!(e, MapError::OpenEdge { line: 2, column: 1 }),
        "got {e:?}"
    );
    // The player's own tile counts as floor: a P on the border is an open edge.
    let e = error_of("#####\n#...P\n#####");
    assert!(
        matches!(e, MapError::OpenEdge { line: 2, column: 5 }),
        "got {e:?}"
    );
}

#[test]
fn empty() {
    assert!(matches!(error_of(""), MapError::Empty));
    assert!(matches!(error_of("\n\n"), MapError::Empty));
    assert_eq!(error_of("").to_string(), "the map is empty");
}

#[test]
fn check_order() {
    // Inside a row: an unknown tile is reported before the row's length.
    let e = error_of("#####\n#x.#\n#####");
    assert!(
        matches!(
            e,
            MapError::UnknownTile {
                line: 2,
                column: 2,
                found: 'x'
            }
        ),
        "got {e:?}"
    );
    // Rows first, then "no P", then the border: this map has both problems.
    let e = error_of("##.##\n#...#\n#####");
    assert!(matches!(e, MapError::NoStart), "got {e:?}");
}

// ---- load_map and From<io::Error> ------------------------------------------------------------

#[test]
fn load_missing_file_is_io_error() {
    match load_map(Path::new("no/such/map.txt")) {
        Err(MapError::Io(e)) => {
            assert_eq!(e.kind(), ErrorKind::NotFound);
            assert!(
                MapError::Io(e)
                    .to_string()
                    .contains("No such file or directory"),
                "the message is the operating system's text"
            );
        }
        Err(other) => panic!("expected MapError::Io, got {other:?}"),
        Ok(_) => panic!("a missing file loaded"),
    }
}

#[test]
fn io_error_converts() {
    let e = MapError::from(io::Error::other("disk"));
    assert!(matches!(e, MapError::Io(_)), "got {e:?}");
    assert_eq!(e.to_string(), "disk");
}

// ---- the R5 tests that still make sense, now on closed maps ----------------------------------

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
    assert!(
        map.is_wall_at(-0.5, 1.5),
        "-0.5 is in tile -1, outside the map"
    );
    assert!(map.is_wall_at(4.99, 1.5));
    assert!(!map.is_wall_at(1.99, 1.01));
    assert!(
        !map.is_wall_at(1.0, 1.0),
        "the top-left corner of tile (1, 1) belongs to it"
    );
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
    assert_eq!(
        p[8 * WIDTH + (5 * TILE + 3)],
        0,
        "right of the map: untouched"
    );
    assert_eq!(p[(3 * TILE + 3) * WIDTH + 8], 0, "below the map: untouched");

    // The three wall kinds get their own colours.
    let map = test_map(&["%=#", "#P#", "###"]);
    let mut p = vec![0u32; WIDTH * HEIGHT];
    draw_map(&mut p, &map);
    assert_eq!(p[8 * WIDTH + 8], 0xA0402A, "brick");
    assert_eq!(p[8 * WIDTH + (TILE + 8)], 0x8B5A2B, "wood");
    assert_eq!(p[8 * WIDTH + (2 * TILE + 8)], 0x808080, "stone");
}

// Your lessons/assets/level1.txt: the R3 level, now a file (guide, step 1).
#[test]
fn level1_file_loads() {
    let map = load_map(Path::new(DEFAULT_MAP)).expect("level1.txt must load");
    assert_eq!(map.width(), 20);
    assert_eq!(map.height(), 12);
    let (mut stone, mut brick, mut wood, mut floor) = (0, 0, 0, 0);
    for y in 0..12 {
        for x in 0..20 {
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
    let s = map.start();
    assert_eq!(
        map.tile(s.x.floor() as i32, s.y.floor() as i32),
        Tile::Floor
    );
}

#[test]
fn count_walls_counts() {
    assert_eq!(count_walls(&small()), 12); // 15 tiles - 3 floor
    assert_eq!(count_walls(&test_map(&["#%=#", "#.P#", "####"])), 10);
}

#[test]
fn test_map_open_allows_holes() {
    // The helper for the two older tests that need a map with a hole in its border.
    let map = test_map_open(&["#####", "#P..."]);
    assert_eq!(map.width(), 5);
    assert_eq!(map.height(), 2);
    assert_eq!(map.tile(4, 1), Tile::Floor);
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
    assert!(
        blocked(&diag, 1.9, 1.9),
        "the top-right corner alone is in the wall"
    );
}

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
    let map = test_map(&["#%=#", "#.P#", "####"]);
    assert_eq!(map.get(1, 0), Some(Tile::Wall(WallKind::Brick)));
    assert_eq!(map.get(2, 0), Some(Tile::Wall(WallKind::Wood)));
    assert_eq!(map.get(2, 1), Some(Tile::Floor));
    assert_eq!(map.get(4, 0), None);
}

#[test]
fn map_tile_is_get_or_stone() {
    let map = test_map(&["#%=#", "#.P#", "####"]);
    for y in -2..5 {
        for x in -2..6 {
            let expected = map.get(x, y).unwrap_or(Tile::Wall(WallKind::Stone));
            assert_eq!(map.tile(x, y), expected, "at ({x}, {y})");
        }
    }
}
