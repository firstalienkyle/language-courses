// =====================================================================================
//  R6 STARTER CODE: new files and new pieces for your project (the R6 guide says when)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It holds the text of
//  five pieces. You copy each block into the file named in its title.
//
//      BLOCK A  ->  lessons/map.rs       goes INTO your existing file (TODO-1, 2, 3)
//      BLOCK B  ->  lessons/error.rs     a NEW file                   (TODO-5)
//      BLOCK C  ->  lessons/cli.rs       a NEW file                   (TODO-4)
//      BLOCK D  ->  lessons/main.rs      the new `main` and `run`     (TODO-5)
//      BLOCK E  ->  lessons/window.rs    one `impl`, ready-made
//
//  Everything else of R6 is YOUR existing code. Every stub body is todo!(): the code
//  builds, and the tests fail with "not yet implemented" until you write the bodies.
//
//  What is finished and what is yours:
//    finished:  the MapError type (variants and docs), `tile_from_char`, the empty
//               `impl Error`s, GameError and its `source`, USAGE and DEFAULT_MAP, `main`,
//               the Display of WindowError, the two test helpers, the test includes
//    yours:     TODO-1 Display + From for MapError      TODO-2 parse_text
//               TODO-3 load_map                         TODO-4 map_path_from_args
//               TODO-5 Display + From for GameError, and `run`
//               TODO-6 panic or Result: decide and document (in your own code)
//
//  The pieces use `#![deny(missing_docs)]` from R5: every public item has a `///`.
//
// =====================================================================================
//  BLOCK A: lessons/map.rs     (start of the block)
// =====================================================================================
//
//  FIRST, in map.rs DELETE: `Map::from_rows`, `LEVEL1`, `MAP_W`, `MAP_H` and
//  `tile_from_byte` (and any `use` that only they needed). Keep everything else: TILE,
//  WallKind, Tile, FLOOR_COLOR, the Map struct, its methods, count_walls.
//  Then: REPLACE your old test_map helper by the two below, and your test include by the
//  one at the bottom of the block. Add the `use` lines at the top of the file.

use std::fmt;
use std::io;
use std::path::Path;
// (You will add `use std::fs;` yourself, in TODO-3.)

/// Everything that can be wrong with a map file.
#[derive(Debug)]
pub enum MapError {
    /// The file could not be read: it is missing, not readable, ...
    Io(io::Error),
    /// The file has no rows (it is empty, or only blank lines).
    Empty,
    /// A character that is not a tile. Line and column count from 1.
    UnknownTile {
        /// The line in the file, counting from 1.
        line: usize,
        /// The column in CHARACTERS, counting from 1.
        column: usize,
        /// The character that is not a tile.
        found: char,
    },
    /// A row with a different number of tiles than the first row.
    RaggedRow {
        /// The line in the file, counting from 1.
        line: usize,
        /// The number of tiles in the first row.
        expected: usize,
        /// The number of tiles in this row.
        found: usize,
    },
    /// The map has no `P`.
    NoStart,
    /// A second `P`: it points at the second one.
    TwoStarts {
        /// The line in the file, counting from 1.
        line: usize,
        /// The column in characters, counting from 1.
        column: usize,
    },
    /// A floor tile on the border of the map (the map must be closed by walls).
    OpenEdge {
        /// The line in the file, counting from 1.
        line: usize,
        /// The column in characters, counting from 1.
        column: usize,
    },
}

// Provided: the empty impl. `Error` only needs Debug (derived) and Display (TODO-1).
// r6_2 explained why it is empty.
impl std::error::Error for MapError {}

// TODO(you) TODO-1 (part 1): Display for MapError (~12 lines).
//
//   The text for people, exactly (a test compares every word):
//     Io(e)         ->  {e}                                  (the io::Error's own text)
//     Empty         ->  the map is empty
//     UnknownTile   ->  line 3, column 3: unknown tile 'x'
//     RaggedRow     ->  line 2: row has 4 tiles, expected 5
//     NoStart       ->  no player start 'P' in the map
//     TwoStarts     ->  line 2, column 4: second player start 'P' (only one allowed)
//     OpenEdge      ->  line 1, column 3: floor on the edge of the map (the map must be
//                       closed by walls)         (ONE line of text, no line break)
//
// HOW TO APPROACH IT: one `match self` with one arm per variant, and one `write!(f, "...")`
//   per arm. r6_2 has the same shape for ConfigError, with one variant of each kind
//   (data-less, struct-like, wrapping an error). Do the easy arms first.
// HINT 1 (only read if stuck): the arm of a struct-like variant names its fields:
//        MapError::TwoStarts { line, column } => ...   and then the format string can say
//        {line} and {column} directly.
// HINT 2: MapError::UnknownTile { line, column, found } =>
//            write!(f, "line {line}, column {column}: unknown tile '{found}'"),
// HINT 3: the Io arm is write!(f, "{e}") with `MapError::Io(e)`. For long texts, end a
//        line inside the string with a `\` to continue on the next: it eats the line
//        break and the spaces after it.
impl fmt::Display for MapError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("TODO-1 Display")
    }
}

// TODO(you) TODO-1 (part 2): From<io::Error> for MapError (3 lines).
//
//   It is what lets `?` turn the io::Error of a file read into a MapError (TODO-3).
//
// HOW TO APPROACH IT: copy the shape of `impl From<io::Error> for ConfigError` in r6_2.
// HINT 1 (only read if stuck): the body wraps the error in the variant that holds it.
// HINT 2: `MapError::Io(e)` is a value of type MapError.
// HINT 3: fn from(e: io::Error) -> MapError { ... }  (name the parameter `e`, not `_e`).
impl From<io::Error> for MapError {
    fn from(_e: io::Error) -> MapError {
        todo!("TODO-1 From")
    }
}

// Provided: one character -> a tile (replaces tile_from_byte). Unknown -> None: the
// CALLER knows the line and column, so the caller builds the error. `P` is floor (the
// parser remembers where it was).
fn tile_from_char(c: char) -> Option<Tile> {
    match c {
        '#' => Some(Tile::Wall(WallKind::Stone)),
        '%' => Some(Tile::Wall(WallKind::Brick)),
        '=' => Some(Tile::Wall(WallKind::Wood)),
        '.' | 'P' => Some(Tile::Floor),
        _ => None,
    }
}

/// Parses a map from text: one row per line, one character per tile.
pub fn parse_map(text: &str) -> Result<Map, MapError> {
    parse_text(text, true)
}

// TODO(you) TODO-2: parse_text (~45 lines). The real parser behind parse_map.
//
//   `require_closed` is true for the game (parse_map passes true). It is false ONLY for
//   `test_map_open` below, which two old tests need (a map with a hole in the border).
//   The game never passes false.
//
//   THE RULES. The file format is the R3 characters: # % = . P. Rows are LINES.
//   Line endings are "\n" or "\r\n". Then, in this order:
//     1. Blank lines (length 0) before the first row and after the last row are ignored.
//        If nothing is left: Err(Empty).
//        Line numbers ALWAYS count real file lines: a blank first line makes the
//        first row line 2. A blank line BETWEEN rows is not ignored: it is a row with 0
//        tiles, so it is a RaggedRow (found: 0).
//     2. The first row sets the width: its number of CHARACTERS (not bytes).
//     3. For each row, characters left to right: an unknown character is
//        Err(UnknownTile { line, column, found }), the column counted in characters from 1;
//        a 'P' when you already saw one is Err(TwoStarts { line, column }) for THIS
//        (second) 'P'. Only after the whole row: if its length differs from the width,
//        Err(RaggedRow { line, expected: width, found: its length }).
//     4. After all rows: no 'P' at all is Err(NoStart).
//     5. Then, only if require_closed: the border. Go through the tiles row by row, left to
//        right; the first border tile (first or last row, first or last column) that is not
//        a wall is Err(OpenEdge { line, column }). (The 'P' tile counts as floor.)
//     6. Otherwise Ok(Map { ... }) with the start at the middle of the P tile:
//        (column_index + 0.5, row_index + 0.5), where row_index counts the KEPT rows from 0.
//   The first error found, in this order, is the one returned.
//
// HOW TO APPROACH IT: on paper first. Run the text "\n#####\n#Px.#\n#####" through the six
//   rules by hand. Which line number does the 'x' get? (3.) Then write it in stages, and run
//   `cargo test --lib map` after each stage (most tests fail until the end, that is fine,
//   but you will see which messages change):
//     stage A: collect the lines with their numbers, trim the blank ends, Empty.
//     stage B: the loop over rows and chars: tiles, UnknownTile, P, TwoStarts, RaggedRow.
//     stage C: NoStart.
//     stage D: the border.     stage E: build the Map.
//
// HINT 1 (only read if stuck): stage A, with plain loops (no iterator tricks needed):
//        let mut lines: Vec<(usize, &str)> = Vec::new();
//        for (i, line) in text.lines().enumerate() { lines.push((i + 1, line)); }
//        Then `while` loops: pop() the last pair while its text is empty; then find the
//        first index whose text is not empty (a counter that goes up). Work on the slice
//        `&lines[first..]`. Rows are then `(line_number, text)` pairs.
// HINT 2: stage B, the central line:
//        let tile = tile_from_char(c).ok_or(MapError::UnknownTile { line, column: col + 1, found: c })?;
//        where (col, c) comes from `for (col, c) in text.chars().enumerate()`. The same
//        loop sees the 'P': keep `start: Option<Vec2>`; if it is already Some, return
//        Err(TwoStarts { .. }), else set it. Count the row's tiles with the loop (or after
//        it with chars().count()), then compare with the width.
// HINT 3: stage D. Keep a Vec<usize> `row_lines` with the file line number of each kept
//        row, and the tiles in one Vec<Tile> (row-major, like your Map). Then
//        for y in 0..height { for x in 0..width {
//            let edge = x == 0 || y == 0 || x == width - 1 || y == height - 1;
//            if edge && !matches!(tiles[y * width + x], Tile::Wall(_)) {
//                return Err(MapError::OpenEdge { line: row_lines[y], column: x + 1 });
//            } } }
//        Stage E is the struct literal your `from_rows` ended with, `Map { width, height, tiles, start }`
//        (your field names): Map's fields are private, but you are INSIDE map.rs.
fn parse_text(_text: &str, _require_closed: bool) -> Result<Map, MapError> {
    todo!("TODO-2")
}

// TODO(you) TODO-3: load_map (2 lines). Read the file, then parse.
//
// HOW TO APPROACH IT: r6_2's load_config is the same function. Add `use std::fs;` at the top.
// HINT 1 (only read if stuck): one `?` does the whole error handling of the read.
// HINT 2: let text = fs::read_to_string(path)?;  then call parse_map on it.
// HINT 3: `parse_map(&text)`: the `&` turns your String into the &str it takes.
/// Reads a map file and parses it.
pub fn load_map(_path: &Path) -> Result<Map, MapError> {
    todo!("TODO-3")
}

// Provided: the test helpers. `test_map` builds a map from rows and panics if it is bad:
// right for a test. `test_map_open` skips the border rule, for the two tests that need a
// map with a hole in it (a ray that leaves the map).
#[cfg(test)]
pub(crate) fn test_map(rows: &[&str]) -> Map {
    parse_map(&rows.join("\n")).unwrap()
}

#[cfg(test)]
pub(crate) fn test_map_open(rows: &[&str]) -> Map {
    parse_text(&rows.join("\n"), false).unwrap()
}

// REPLACES the old include (r5 -> r6):
#[cfg(test)]
#[path = "../tests/r6/map_tests.rs"]
mod map_tests;

// =====================================================================================
//  BLOCK A: end of the block.
// =====================================================================================
//
//  Elsewhere, because the old `from_rows` and `LEVEL1` are gone (the guide says where):
//    - lib.rs:  add the two lines   pub mod cli;   pub mod error;
//    - render.rs and raycast.rs: change the include path of their tests from tests/r5/
//      to tests/r6/ (render_tests.rs and raycast_tests.rs: each has one test that now
//      uses test_map_open). The other test files stay in tests/r5/.
//
// =====================================================================================
//  BLOCK B: lessons/error.rs     (start of the block)
// =====================================================================================

//! The one error type that `main` deals with.

use std::fmt;

use crate::map::MapError;
use crate::window::WindowError;

/// Everything that can stop the game before the first frame.
#[derive(Debug)]
pub enum GameError {
    /// The command line was wrong. The text is the usage message.
    Usage(String),
    /// A map file could not be loaded: the path as typed, and why.
    Map {
        /// The path of the map file, as the user typed it.
        path: String,
        /// What was wrong with it.
        source: MapError,
    },
    /// The window could not be opened.
    Window(WindowError),
}

// TODO(you) TODO-5 (part 1): Display for GameError (~8 lines).
//
//   Usage(m)      ->  {m}
//   Map {..}      ->  {path}: {source}          e.g.  a.txt: no player start 'P' in the map
//   Window(e)     ->  could not open the window: {e}
//
// HOW TO APPROACH IT: the same `match self` as TODO-1. The `{source}` inside the format
//   string uses MapError's Display: you do NOT repeat its texts here. That is the point
//   of having one Display per type.
// HINT 1 (only read if stuck): the arm binds the fields: `GameError::Map { path, source } =>`.
// HINT 2: write!(f, "{path}: {source}")
// HINT 3: WindowError got its Display from BLOCK E: write!(f, "could not open the window: {e}").
impl fmt::Display for GameError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("TODO-5 Display")
    }
}

// Provided. `source()` is the optional method of the Error trait that says "the error
// underneath this one". Here: the MapError inside Map { .. }.
impl std::error::Error for GameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            GameError::Map { source, .. } => Some(source),
            _ => None,
        }
    }
}

// TODO(you) TODO-5 (part 2): From<WindowError> for GameError (3 lines). It lets
//   `Window::open(...)?` inside `run` turn a WindowError into a GameError.
//   (There is deliberately NO From<MapError>: a MapError does not know its path.
//   `run` builds GameError::Map itself, see TODO-5 part 3.)
//
// HOW TO APPROACH IT: the same shape as TODO-1's From.
// HINT 1 (only read if stuck): wrap the error in the variant that holds a WindowError.
// HINT 2: GameError::Window(e)
// HINT 3: fn from(e: WindowError) -> GameError { ... }
impl From<WindowError> for GameError {
    fn from(_e: WindowError) -> GameError {
        todo!("TODO-5 From")
    }
}

#[cfg(test)]
#[path = "../tests/r6/error_tests.rs"]
mod error_tests;

// =====================================================================================
//  BLOCK B: end of the block.
// =====================================================================================
//
// =====================================================================================
//  BLOCK C: lessons/cli.rs     (start of the block)
// =====================================================================================

//! Reading the command line.

use crate::error::GameError;

/// The map that loads when no path is given: `lessons/assets/level1.txt`.
pub const DEFAULT_MAP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/lessons/assets/level1.txt");

/// What the user sees when the arguments are wrong.
pub const USAGE: &str = "usage: raycast [map.txt]";

// TODO(you) TODO-4: map_path_from_args (~6 lines). `args` is the whole argument list, with
//   the program's own path first (what `std::env::args().collect()` gives):
//     ["raycast"]               ->  Ok(DEFAULT_MAP)
//     ["raycast", "x.txt"]      ->  Ok("x.txt")      a BORROW of args[1]: no copy
//     anything else             ->  Err(GameError::Usage(USAGE.to_string()))
//
//   FIRST, on purpose (guide, step 5): write the two broken helpers described there and
//   read E0106 and E0515. Delete them. Then the real function.
//
// HOW TO APPROACH IT: `match args.len()`, three arms. The test
//   `one_arg_is_the_path` checks, with a pointer comparison, that you returned a
//   borrow and not a copy.
// HINT 1 (only read if stuck): why may `&args[1]` be returned but `&s` of a local String
//        may not? Who owns each? When is each one freed?
// HINT 2: `&args[1]` is a `&String`; the compiler converts it to `&str` where the function
//        says `&str`. `args[1].as_str()` says it out loud.
// HINT 3: 1 => Ok(DEFAULT_MAP),  2 => Ok(&args[1]),  _ => Err(...)
pub fn map_path_from_args(_args: &[String]) -> Result<&str, GameError> {
    todo!("TODO-4")
}

#[cfg(test)]
#[path = "../tests/r6/cli_tests.rs"]
mod cli_tests;

// =====================================================================================
//  BLOCK C: end of the block.
// =====================================================================================
//
// =====================================================================================
//  BLOCK D: lessons/main.rs     (start of the block)
// =====================================================================================
//
//  main.rs keeps `#![deny(unsafe_code)]` at the top, SCALE, and what its `use` lines
//  need. Its old `fn main` becomes `run` (TODO-5); the NEW `main` is below, provided.
//  Adjust the `use` lines to your names.

use std::path::Path;
use std::process::ExitCode;

use raycast::cli::map_path_from_args;
use raycast::error::GameError;
use raycast::map::load_map;

// Provided: the only place that prints an error and picks the exit code.
// Exit code 0 = success, 1 = an error was reported (stderr gets `error: <message>`).
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

// TODO(you) TODO-5 (part 3): run (~20 lines; most of them are your old main, MOVED).
//
//   In this order:
//     1. the argument list:  let args: Vec<String> = std::env::args().collect();
//     2. the path:           map_path_from_args(&args)?       (a &str into `args`)
//     3. the map:            load_map(Path::new(path)); on Err(source) return
//                            Err(GameError::Map { path: path.to_string(), source })
//     4. ONLY NOW open the window: Window::open(...)? (the `?` converts the WindowError
//        with the From of TODO-5 part 2), then your old loop: Game::new(map), the timing,
//        held_keys, game.update, game.draw, window.frame. Ends with Ok(()).
//   Opening the window AFTER the map is the whole point: a bad map must never flash a
//   window. tests/r6/cli.rs checks it by running the real program.
//
// HOW TO APPROACH IT: first write steps 1-3 and `return Ok(())` right after them. Run
//   `cargo run -- tests/r6/maps/bad-tile.txt` and the other fixtures: each must print one
//   line and `echo $?` must print 1, with no window. Then move your old main's body in.
// HINT 1 (only read if stuck): a MapError does not know its path, so `run` adds it by
//        wrapping. Why is there no `From<MapError> for GameError` doing this with `?`?
// HINT 2: let map = match load_map(Path::new(path)) {
//            Ok(m) => m,
//            Err(source) => return Err(GameError::Map { path: path.to_string(), source }),
//        };
// HINT 3: if `?` says "cannot use ? ... returns ()", you are still in a function without
//        a Result: run must be `-> Result<(), GameError>`. If it says it cannot convert
//        a WindowError, TODO-5 part 2 is missing.
fn run() -> Result<(), GameError> {
    todo!("TODO-5 run")
}

// =====================================================================================
//  BLOCK D: end of the block.
// =====================================================================================
//
// =====================================================================================
//  BLOCK E: lessons/window.rs     (start of the block): add to your existing file
// =====================================================================================
//
//  Add `use std::fmt;` at the top of window.rs, and this impl below WindowError.
//  (Your variants are AlreadyOpen, BadTitle, BadSize, OpenFailed; rename in the match
//  if yours differ.) The texts are what the tests expect.

impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            WindowError::AlreadyOpen => "a window is already open",
            WindowError::BadTitle => "the window title contains a NUL byte",
            WindowError::BadSize => "the window size must be positive and fit in an i32",
            WindowError::OpenFailed => "macOS could not create the window",
        };
        f.write_str(text)
    }
}

// Optional but tidy (the same empty impl as MapError's):
impl std::error::Error for WindowError {}

// =====================================================================================
//  BLOCK E: end of the block.
// =====================================================================================
