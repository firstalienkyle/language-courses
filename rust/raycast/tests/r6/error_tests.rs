// Tests for GameError (R6, TODO-5). Don't edit this file.
//
// Include it at the bottom of lessons/error.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r6/error_tests.rs"]
//     mod error_tests;
//
// `use super::*;` = GameError (and what error.rs imports). Needs: MapError (map) and
// WindowError (window, with the Display impl of the starter).
//
// Before TODO-5 (Display, From<WindowError>) these panic with "not yet implemented".

use super::*;
use crate::map::MapError;
use crate::window::WindowError;
use std::io;

#[test]
fn game_error_display_map() {
    let e = GameError::Map {
        path: "a.txt".to_string(),
        source: MapError::NoStart,
    };
    assert_eq!(e.to_string(), "a.txt: no player start 'P' in the map");
}

#[test]
fn game_error_display_map_with_io() {
    // An OS error 2 is "No such file or directory": the text C's perror printed.
    let e = GameError::Map {
        path: "/no/such.txt".to_string(),
        source: MapError::Io(io::Error::from_raw_os_error(2)),
    };
    assert_eq!(
        e.to_string(),
        "/no/such.txt: No such file or directory (os error 2)"
    );
}

#[test]
fn game_error_display_usage() {
    let e = GameError::Usage("usage: raycast [map.txt]".to_string());
    assert_eq!(e.to_string(), "usage: raycast [map.txt]");
}

#[test]
fn game_error_from_window() {
    let e = GameError::from(WindowError::AlreadyOpen);
    assert!(matches!(e, GameError::Window(WindowError::AlreadyOpen)));
    assert_eq!(
        e.to_string(),
        "could not open the window: a window is already open"
    );
}
