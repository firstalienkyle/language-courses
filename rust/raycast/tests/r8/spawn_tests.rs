// Tests for the spawn characters of parse_map (R8, TODO-1). Don't edit this file.
//
// Include it at the bottom of lessons/map.rs (the R6 map_tests include stays):
//
//     #[cfg(test)]
//     #[path = "../tests/r8/spawn_tests.rs"]
//     mod spawn_tests;
//
// `use super::*;` = Map, Tile, Spawn, SpawnKind, MapError, parse_map, Vec2.

use super::*;

// (Map has no Debug, so `unwrap_err` would not compile: the same helper as in R6's tests.)
fn error_of(text: &str) -> MapError {
    match parse_map(text) {
        Ok(_) => panic!("expected an error for {text:?}, but it parsed"),
        Err(e) => e,
    }
}

#[test]
fn parse_spawns() {
    let map = parse_map("#####\n#Pbc#\n#g..#\n#####").unwrap();
    assert_eq!(
        map.spawns(),
        &[
            Spawn {
                kind: SpawnKind::Barrel,
                pos: Vec2::new(2.5, 1.5)
            },
            Spawn {
                kind: SpawnKind::Coin,
                pos: Vec2::new(3.5, 1.5)
            },
            Spawn {
                kind: SpawnKind::Guard,
                pos: Vec2::new(1.5, 2.5)
            },
        ]
    );
    // The tiles under them are floor, and the player start is still found.
    assert_eq!(map.tile(2, 1), Tile::Floor);
    assert_eq!(map.tile(3, 1), Tile::Floor);
    assert_eq!(map.tile(1, 2), Tile::Floor);
    assert_eq!(map.start(), Vec2::new(1.5, 1.5));
}

#[test]
fn map_without_spawns_has_an_empty_list() {
    let map = parse_map("#####\n#P..#\n#####").unwrap();
    assert!(map.spawns().is_empty());
}

#[test]
fn unknown_characters_are_still_errors() {
    let e = error_of("#####\n#Px.#\n#####");
    assert!(
        matches!(
            e,
            MapError::UnknownTile {
                line: 2,
                column: 3,
                found: 'x'
            }
        ),
        "got {e:?}"
    );
}

#[test]
fn spawn_on_the_border_is_an_open_edge() {
    // A spawn character is a FLOOR tile, so on the border it opens the map (R6 rule).
    let e = error_of("#b###\n#P..#\n#####");
    assert!(matches!(e, MapError::OpenEdge { .. }), "got {e:?}");
}

#[test]
fn spawns_come_in_reading_order() {
    let map = parse_map("######\n#cPgb#\n#c..c#\n######").unwrap();
    let kinds: Vec<SpawnKind> = map.spawns().iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        [
            SpawnKind::Coin,
            SpawnKind::Guard,
            SpawnKind::Barrel,
            SpawnKind::Coin,
            SpawnKind::Coin
        ]
    );
}
