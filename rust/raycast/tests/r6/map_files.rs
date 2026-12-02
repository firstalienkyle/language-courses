// Integration test: every map FIXTURE gives its exact one-line error (R6, TODO-1..3).
// Don't edit this file. Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "map_files"
//     path = "tests/r6/map_files.rs"
//
// Run it:  cargo test --test map_files
// It uses only the public API of your library: raycast::map::{load_map, MapError}.
// The fixtures are in tests/r6/maps/. `level2.txt` is YOUR copy in lessons/assets/.

use raycast::map::{MapError, load_map};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/r6/maps")
        .join(name)
}

// The message of a fixture that must fail.
fn message(name: &str) -> String {
    match load_map(&fixture(name)) {
        Ok(_) => panic!("{name} must not load"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn bad_tile() {
    assert_eq!(
        message("bad-tile.txt"),
        "line 4, column 7: unknown tile 'x'"
    );
}

#[test]
fn ragged() {
    assert_eq!(
        message("ragged.txt"),
        "line 3: row has 18 tiles, expected 20"
    );
}

#[test]
fn no_start() {
    assert_eq!(message("no-start.txt"), "no player start 'P' in the map");
}

#[test]
fn two_starts() {
    assert_eq!(
        message("two-starts.txt"),
        "line 6, column 12: second player start 'P' (only one allowed)"
    );
}

#[test]
fn open_edge() {
    assert_eq!(
        message("open-edge.txt"),
        "line 1, column 5: floor on the edge of the map (the map must be closed by walls)"
    );
}

#[test]
fn empty_file() {
    assert_eq!(message("empty.txt"), "the map is empty");
}

#[test]
fn unicode() {
    assert_eq!(message("unicode.txt"), "line 2, column 4: unknown tile 'é'");
}

#[test]
fn crlf_loads() {
    let map = load_map(&fixture("crlf.txt")).expect("crlf.txt is a valid map");
    assert_eq!(map.width(), 20);
    assert_eq!(map.height(), 12);
}

#[test]
fn missing_file_is_io() {
    match load_map(&fixture("does-not-exist.txt")) {
        Err(MapError::Io(e)) => assert_eq!(e.kind(), std::io::ErrorKind::NotFound),
        other => panic!("expected Err(Io), got {:?}", other.map(|_| ())),
    }
}

// Your copy of level2 (guide, step 1: copy lessons/r6/provided/level2.txt to
// lessons/assets/level2.txt).
#[test]
fn level2_loads() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lessons/assets/level2.txt");
    let map = load_map(&path).expect("lessons/assets/level2.txt must load");
    assert_eq!(map.width(), 32);
    assert_eq!(map.height(), 24);
}
