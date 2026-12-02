// Tests for GameError (R6 TODO-5, R7: the Texture variant). Don't edit this file.
//
// Include it at the bottom of lessons/error.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r7/error_tests.rs"]
//     mod error_tests;
//
// `use super::*;` = GameError (and what error.rs imports). Needs: MapError (map) and
// WindowError (window, with the Display impl of the starter).
//
// Before TODO-5 (Display, From<WindowError>) the R6 tests panic with "not yet implemented".
// The Texture test needs the new arm of Display (guide, step 1 of R7) and PpmError (ppm.rs).
// In lessons/error.rs change the include path from tests/r6/ to tests/r7/.

use super::*;
use crate::map::MapError;
use crate::ppm::PpmError;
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

#[test]
fn game_error_display_texture() {
    let e = GameError::Texture {
        path: "lessons/assets/walls.ppm".to_string(),
        source: PpmError::NotP6,
    };
    assert_eq!(
        e.to_string(),
        "lessons/assets/walls.ppm: not a binary PPM (expected 'P6')"
    );
    let e = GameError::Texture {
        path: "w.ppm".to_string(),
        source: PpmError::TooShort {
            expected: 12,
            found: 9,
        },
    };
    assert_eq!(
        e.to_string(),
        "w.ppm: pixel data too short: expected 12 bytes, found 9"
    );
}

#[test]
fn game_error_texture_has_a_source() {
    use std::error::Error;
    let e = GameError::Texture {
        path: "w.ppm".to_string(),
        source: PpmError::BadHeader,
    };
    let inner = e.source().expect("the PpmError is the source");
    assert_eq!(inner.to_string(), "bad PPM header");
}
