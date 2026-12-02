# R6 "Map Files with Precise Errors": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (assets, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** Load maps from text files given on the command line (`cargo run -- lessons/assets/level2.txt`). Every
mistake in a map file produces a one-line message naming the line and column (`error: …/bad-tile.txt: line 4, column 7: unknown tile 'x'`)
and exit code 1, before any window opens. The built-in `LEVEL1` array and its panics are gone.

**Architecture:** `map::parse_map(&str) -> Result<Map, MapError>` is pure (testable with string literals);
`map::load_map(&Path)` adds the file read and converts `io::Error` with `?` via `From`. `MapError` is a data-carrying enum with
`Display`. A new `error.rs` holds `GameError`, the one error type `main` deals with (usage, map, window), with
`From<WindowError>` so `Window::open(...)?` works. A new `cli.rs` turns `std::env::args()` into a `&str` path,
**borrowed** from the argument list rather than copied. `main` becomes `fn main() -> ExitCode { match run() { … } }`:
`run` loads the map first, then opens the window. Rule of thumb, written into the code: *bad input → `Result`;
a bug in our own code → `panic!`* (`check_frame_len` stays a panic).

**Map file format (fixed here):** the characters from R3 (`#` `%` `=` `.` `P`); rows are lines (`\n` or `\r\n`);
blank lines before the first row and after the last are ignored, but **line numbers always count real file lines**;
a blank line between rows is a ragged row; columns are counted in **characters** (1-based), not bytes. Errors are
checked in this order: per row, characters left to right (unknown tile, second `P`), then the row's length; then
"no `P`"; then the border (row-major, first non-wall border tile). The map must be closed: every border tile is a wall.

**Tech Stack:** Rust 1.100 (edition 2024), cargo, `std::fs`, `std::io`, `std::fmt`, `std::env`, `std::process::ExitCode`.

**Spec:** `course-plans/3-rust-course.md` (step R6)

## Global Constraints

- Rust standard library only. **No crates from crates.io**: `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]` stay empty; the build script uses only `std` (`std::process::Command`, `std::env`, `std::path`).
- Project: `~/Desktop/code/rust/raycast/`, containing only `Cargo.toml`, `lessons/` and `tests/` (plus `Cargo.lock`, and the hidden `.cargo/config.toml` that sets `target-dir = ".build"` so the build output is hidden, as in the C course). Package `raycast`, edition 2024, rustc/cargo 1.100 via rustup at `~/.cargo`.
- `Cargo.toml` paths: `package.build = "lessons/build.rs"`; `autobins = false`, `autoexamples = false`; `[[bin]] name = "raycast", path = "lessons/main.rs"`; from R5, `[lib] path = "lessons/lib.rs"`; each lesson program is an `[[example]]` with `path = "lessons/rN_k_<topic>.rs"`, run with `cargo run --example rN_k_<topic>`. Game modules sit next to `main.rs` in `lessons/`, and assets (maps, textures) in `lessons/assets/`.
- **Lessons are comments in code**, never markdown. Each lesson program starts with the explanation as `//` comments (Python, C and Rust side by side; worked examples as real code that runs; common mistakes with the exact rustc error code and message), followed by warm-up `TODO(you)`s and their expected output. Every game `TODO(you)` has a comment block above it: how to approach it, then `HINT 1`, `HINT 2` and `HINT 3` (each marked "only read if stuck"). Hints never contain the finished code.
- The window (R0–R9): the build script compiles `~/Desktop/code/c/raycast/lessons/window.c` (reached as `$CARGO_MANIFEST_DIR/../../c/raycast/lessons/window.c`; `~` never appears in a path) with `clang -std=c17 -O2 -c` into `OUT_DIR`, archives it with `ar rcs` as `libwindow.a`, and prints `cargo:rustc-link-search=native=<OUT_DIR>`, `cargo:rustc-link-lib=static=window`, `cargo:rustc-link-lib=framework=Cocoa`, `…=framework=CoreGraphics`, `…=framework=QuartzCore`, and `cargo:rerun-if-changed=` for `window.c`, `window.h` and `lessons/build.rs`. R10 replaces it.
- All `unsafe` lives in `lessons/window.rs` (R0–R9) / `lessons/platform/` (R10) behind a safe API, every block with a `// SAFETY:` comment. Enforced by `#![deny(unsafe_code)]` at the crate root, `#[allow(unsafe_code)]` only on that module, and `#![deny(clippy::undocumented_unsafe_blocks)]`. (Lesson programs that teach `unsafe` carry their own `#![allow(unsafe_code)]`; they are not part of the game.)
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test` green before a step is done.
- 320×200 at scale 3 (960×600 window). Pixels are `u32` `0x00RRGGBB`, row-major: pixel (x, y) is `pixels[y * WIDTH + x]`.
- Tests: R0–R4 tests are unit tests in `#[cfg(test)] mod tests` at the bottom of the `lessons/` file they test (a binary crate can't be reached from `tests/`). From R5, when the library crate exists, integration tests go in `tests/`. Tests never open a window: Cocoa must run on the main thread, and `cargo test` runs tests on worker threads.
- No git: no commit steps.

## Review Focus

1. **Columns count characters, not bytes**: `#Pé.#` with `é` (2 bytes) must report column 3 for `é`, and the column after it as 4. Pinned by `column_counts_chars_not_bytes` (Task 2).
2. **Line endings and blank lines**: CRLF files and trailing newlines load; leading blank lines don't shift the reported line numbers; a blank line between rows is reported. Pinned by `crlf_and_trailing_newlines_ok`, `leading_blank_lines_keep_numbers`, `blank_line_in_middle`.
3. **A missing file is an error message, not a panic**: exit code 1 and a message containing the path and `No such file or directory`. Pinned by `load_missing_file_is_io_error` and `tests/cli.rs::missing_file_exits_1`.
4. **The map is validated before the window opens**, so a bad map never flashes a window. Pinned by `tests/cli.rs::bad_map_exits_1_with_message`, which runs the real binary and would hang or fail if a window opened.
5. **Exactly one `P`, and a closed border**: `TwoStarts` points at the *second* `P`; `OpenEdge` at the first gap. Pinned by `two_starts` and `open_edge`.

**Movement check:** `cargo run` loads `lessons/assets/level1.txt` (your R3 map, now a file) and is walkable exactly as in R5 (3D, M, Tab, collision).
`cargo run -- lessons/assets/level2.txt` loads the bigger 32×24 map: walk to its far corner; the mini-map crops at its box.
Each fixture in `tests/maps/` prints its one-line error and `echo $?` gives `1`, with no window.

## Basics covered

| Rust basic (design, R6) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| `String` vs `&str` | `r6_1` W1–W3 | TODO-4 (`map_path_from_args` returns a borrowed `&str`) + E0515 on purpose; TODO-1 (`Display` builds text) |
| `std::fs`, `lines()`, `chars()` | `r6_1` W2, `r6_2` W3 | TODO-2 (`parse_map`), TODO-3 (`load_map`) |
| `Result` and `?` | `r6_2` W1–W3 | TODO-2, TODO-3, TODO-5 (`run`) |
| Own error enum with `impl Display` and `From` | `r6_2` W1–W2 | TODO-1 (`MapError`), TODO-5 (`GameError`) |
| `panic!` vs `Result` | `r6_2` (explanation + W1) | TODO-6 (decide and document three cases) |
| `std::env::args` | `r6_2` W4 | TODO-4, TODO-5 |

---

### Task 1: Assets, fixtures and scaffold

**Files:**
- Create: `raycast/lessons/assets/level1.txt` (the student's `LEVEL1`, converted), `raycast/lessons/assets/level2.txt` (32×24, agent-designed, all wall kinds)
- Create: `raycast/tests/maps/bad-tile.txt` (`x` at line 4, column 7), `ragged.txt` (line 3 has 18 of 20), `no-start.txt`, `two-starts.txt` (second `P` at line 6, column 12), `open-edge.txt` (gap at line 1, column 5), `empty.txt` (zero bytes), `unicode.txt` (`é` at line 2, column 4), `crlf.txt` (a valid map with `\r\n`)
- Create: `raycast/lessons/error.rs`, `raycast/lessons/cli.rs`
- Modify: `raycast/lessons/map.rs` (remove `from_rows`, `LEVEL1`, `tile_from_byte`, `MAP_W`, `MAP_H`; add stubs), `raycast/lessons/lib.rs`, `raycast/lessons/main.rs`, `raycast/lessons/window.rs` (add `impl Display for WindowError`)

**Interfaces:**
- Consumes: R5 `Map` (private fields), `Tile`, `WallKind`, `Game::new`, `Window`, `WindowError`.
- Produces:
  ```rust
  // map.rs
  #[derive(Debug)]
  pub enum MapError {
      Io(std::io::Error),
      Empty,
      UnknownTile { line: usize, column: usize, found: char },
      RaggedRow { line: usize, expected: usize, found: usize },
      NoStart,
      TwoStarts { line: usize, column: usize },
      OpenEdge { line: usize, column: usize },
  }
  impl fmt::Display for MapError;             // TODO-1 (exact texts below)
  impl std::error::Error for MapError;        // TODO-1 (empty body)
  impl From<std::io::Error> for MapError;     // TODO-1
  fn tile_from_char(c: char) -> Option<Tile>; // provided: '#','%','=' walls, '.' and 'P' floor, else None
  pub fn parse_map(text: &str) -> Result<Map, MapError>;   // TODO-2
  pub fn load_map(path: &Path) -> Result<Map, MapError>;   // TODO-3
  // error.rs
  #[derive(Debug)]
  pub enum GameError { Usage(String), Map { path: String, source: MapError }, Window(WindowError) }
  impl fmt::Display for GameError;            // TODO-5
  impl std::error::Error for GameError;       // provided: source() returns the MapError
  impl From<WindowError> for GameError;       // TODO-5
  // cli.rs
  pub const DEFAULT_MAP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/lessons/assets/level1.txt");
  pub const USAGE: &str = "usage: raycast [map.txt]";
  pub fn map_path_from_args(args: &[String]) -> Result<&str, GameError>; // TODO-4
  // main.rs
  fn main() -> ExitCode;                      // provided: prints "error: {e}" to stderr, exit 1
  fn run() -> Result<(), GameError>;          // TODO-5
  ```
  Display texts: `Io(e)` → `{e}`; `Empty` → `the map is empty`; `UnknownTile` → `line 3, column 3: unknown tile 'x'`; `RaggedRow` → `line 2: row has 4 tiles, expected 5`; `NoStart` → `no player start 'P' in the map`; `TwoStarts` → `line 2, column 4: second player start 'P' (only one allowed)`; `OpenEdge` → `line 1, column 3: floor on the edge of the map (the map must be closed by walls)`. `GameError`: `Usage(m)` → `{m}`; `Map` → `{path}: {source}`; `Window(e)` → `could not open the window: {e}`. `WindowError` (provided): `a window is already open` / `the window title contains a NUL byte` / `the window size must be positive and fit in an i32` / `macOS could not create the window`.

- [ ] **Step 1: Write the assets and fixtures** above. Each fixture starts with no comment line (comments aren't part of the format); the expected message for each is listed in `tests/map_files.rs`.
- [ ] **Step 2: Write the stubs** with `todo!("TODO-n")` and the Task 5 comment blocks. Change the R3/R4 test helper `test_map(rows: &[&str]) -> Map` to `parse_map(&rows.join("\n")).unwrap()`, so every older test keeps working unchanged. Migrate `tests/public_api.rs` and `tests/game.rs` to `parse_map("#####\n#P..#\n#####").unwrap()`.
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles; `cargo test` runs, with the R6 tests failing on `todo!`.

### Task 2: Failing tests

**Files:**
- Modify: `raycast/lessons/map.rs`, `raycast/lessons/error.rs`, `raycast/lessons/cli.rs` (unit tests)
- Create: `raycast/tests/map_files.rs`, `raycast/tests/cli.rs`

- [ ] **Step 1: Unit tests in `map.rs`** (`matches!` is used because `MapError` holds an `io::Error` and can't derive `PartialEq`):
  - `parse_small_ok`: `"#####\n#P..#\n#####"` → width 5, height 3, `start() == Vec2::new(1.5, 1.5)`.
  - `parse_wall_kinds`: `"#####\n#P%=#\n#####"` → `tile(2, 1) == Wall(Brick)`, `tile(3, 1) == Wall(Wood)`.
  - `unknown_tile_has_line_and_column`: `"#####\n#P..#\n#.x.#\n#####"` → `UnknownTile { line: 3, column: 3, found: 'x' }`; `.to_string() == "line 3, column 3: unknown tile 'x'"`.
  - `column_counts_chars_not_bytes`: `"#####\n#Pé.#\n#####"` → `UnknownTile { line: 2, column: 3, found: 'é' }`.
  - `ragged_row`: `"#####\n#P.#\n#####"` → `RaggedRow { line: 2, expected: 5, found: 4 }`; text `line 2: row has 4 tiles, expected 5`.
  - `blank_line_in_middle`: `"#####\n\n#P..#\n#####"` → `RaggedRow { line: 2, expected: 5, found: 0 }`.
  - `crlf_and_trailing_newlines_ok`: `"#####\r\n#P..#\r\n#####\r\n\r\n"` → `Ok`, height 3.
  - `leading_blank_lines_keep_numbers`: `"\n#####\n#Px.#\n#####"` → `UnknownTile { line: 3, column: 3, .. }`.
  - `no_start`: `"#####\n#...#\n#####"` → `NoStart`.
  - `two_starts`: `"#####\n#P.P#\n#####"` → `TwoStarts { line: 2, column: 4 }`.
  - `open_edge`: `"##.##\n#P..#\n#####"` → `OpenEdge { line: 1, column: 3 }`; `"#####\n.P..#\n#####"` → `OpenEdge { line: 2, column: 1 }`.
  - `empty`: `""` and `"\n\n"` → `Empty`.
  - `load_missing_file_is_io_error`: `load_map(Path::new("no/such/map.txt"))` → `Err(MapError::Io(e))` with `e.kind() == ErrorKind::NotFound`, and `.to_string()` contains `"No such file or directory"`.
  - `io_error_converts`: `MapError::from(io::Error::other("disk"))` matches `MapError::Io(_)`.
  - `level1_file_loads`: `load_map(Path::new(cli::DEFAULT_MAP))` is `Ok` with width 20 and height 12.
- [ ] **Step 2: Unit tests in `error.rs` and `cli.rs`:**
  - `game_error_display_map`: `GameError::Map { path: "a.txt".into(), source: MapError::NoStart }.to_string() == "a.txt: no player start 'P' in the map"`.
  - `game_error_from_window`: `GameError::from(WindowError::AlreadyOpen).to_string() == "could not open the window: a window is already open"`.
  - `no_args_gives_default`: `map_path_from_args(&["raycast".to_string()])` → `Ok(DEFAULT_MAP)`.
  - `one_arg_is_the_path`: `["raycast", "x.txt"]` → `Ok("x.txt")`, and the returned `&str` points into the argument's `String` (`std::ptr::eq(path.as_ptr(), args[1].as_ptr())`: proof it borrows rather than copies).
  - `too_many_args_is_usage`: `["raycast", "a", "b"]` → `Err(GameError::Usage(m))` with `m == USAGE`.
- [ ] **Step 3: `tests/map_files.rs`**: one test per fixture, `load_map(&fixture("bad-tile.txt"))` (helper joining `CARGO_MANIFEST_DIR/tests/maps/`), and the exact `to_string()`: `line 4, column 7: unknown tile 'x'`; `line 3: row has 18 tiles, expected 20`; `no player start 'P' in the map`; `line 6, column 12: second player start 'P' (only one allowed)`; `line 1, column 5: floor on the edge of the map (the map must be closed by walls)`; `the map is empty`; `line 2, column 4: unknown tile 'é'`; `crlf.txt` is `Ok`; `level2.txt` is `Ok` with size 32×24.
- [ ] **Step 4: `tests/cli.rs`** runs the real binary with `std::process::Command::new(env!("CARGO_BIN_EXE_raycast"))`:
  - `bad_map_exits_1_with_message`: arg `tests/maps/bad-tile.txt` (absolute path) → `status.code() == Some(1)`, stderr equals `error: <path>: line 4, column 7: unknown tile 'x'\n`, and stdout is empty. A 5-second timeout guard (`spawn` + `try_wait` loop) fails the test if a window opened and the program didn't exit.
  - `missing_file_exits_1`: arg `/no/such/map.txt` → code 1, stderr starts with `error: /no/such/map.txt: No such file or directory`.
  - `too_many_args_exits_1`: args `a b` → code 1, stderr `error: usage: raycast [map.txt]\n`.
- [ ] **Step 5: Run `cargo test`.** Expected: older tests pass (through the new `test_map`), and the R6 tests fail on `todo!`.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r6_1_strings.rs`, `r6_2_result_and_errors.rs`

- [ ] **Step 1: `r6_1_strings.rs`**: `String` (owned, growable, heap) vs `&str` (a borrowed view: pointer + length) vs Python's `str` vs C's `char *` + NUL. String literals are `&'static str`. Converting: `String::from`, `.to_string()`, `format!`, `.as_str()`, `&s` coercing to `&str`. Functions take `&str` and return `String` when they build something new, or `&str` when they return a piece of their input (the lifetime is elided; R7 names it). Strings are UTF-8: `len()` is bytes, `chars().count()` is characters, slicing `&s[a..b]` is by bytes and panics off a character boundary, and `s[0]` doesn't exist. Covers `chars()`, `char_indices()`, `lines()` (handles `\r\n`), `trim()`, `split_whitespace()`, `parse::<T>()`. **C contrast:** `strlen` counts bytes until a NUL; Rust strings know their length and can contain no invalid UTF-8.
  - Worked examples: `fn initials(name: &str) -> String`; `fn longest_line(text: &str) -> &str`; `example_utf8_len()` (`"héllo"`: 6 bytes, 5 chars); `example_lines_with_numbers()` (`for (i, line) in text.lines().enumerate()` printing `line 1: …`).
  - Mistakes: passing `&str` where `String` is expected → `error[E0308]: mismatched types … expected \`String\`, found \`&str\`` (`help: try using a conversion method: .to_string()`); `fn make() -> &str` → `error[E0106]: missing lifetime specifier`; returning `&` of a local `String` → `error[E0515]: cannot return value referencing local variable \`text\``; `s[0]` → `error[E0277]: the type \`str\` cannot be indexed by \`{integer}\``; `&"héllo"[0..2]` → panic `byte index 2 is not a char boundary`.
  - Warm-ups: **W1** `fn shout(s: &str) -> String` (uppercase + `!`); expected `HELLO!`. **W2** `fn count_char(line: &str, c: char) -> usize` using `chars()`; expected `2` for `("ñandú ñ", 'ñ')`. **W3** `fn first_word(s: &str) -> &str`; expected `ray` for `"ray cast"`, and the empty string for `""`.
- [ ] **Step 2: `r6_2_result_and_errors.rs`**: `Result<T, E>`; `match` on `Ok`/`Err`; `?` as "return the error early, converting it with `From`"; `.ok_or(...)` from `Option`; your own error `enum` with data; `impl fmt::Display` (`write!(f, …)`); `impl std::error::Error`; `impl From<io::Error>`; `std::fs::read_to_string`; `#[must_use]` on `Result`; `main() -> ExitCode`; `eprintln!`; `std::env::args().collect::<Vec<String>>()` and `args[0]`. **`panic!` vs `Result`:** panic for bugs (a broken invariant in our own code), `Result` for anything the user or the file system can get wrong. **C contrast:** `fopen` returning `NULL` (or `fread` returning short) is easy to ignore, and the C course needed `errno`/`perror`; an unused `Result` is a warning here, and `?` makes checking cheap. Python contrast: exceptions are invisible in signatures, while `Result` is in the type.
  - Worked examples: `enum ConfigError { Io(io::Error), BadLine { line: usize, text: String }, BadNumber { line: usize, key: String } }` with `Display` and `From<io::Error>`; `fn parse_config(text: &str) -> Result<Config, ConfigError>` for `key=value` lines; `fn load_config(path: &Path) -> Result<Config, ConfigError>` (one `?`); `example_args()`.
  - Mistakes: `?` in a function returning `()` → `error[E0277]: the \`?\` operator can only be used in a function that returns \`Result\` or \`Option\``; `?` on an `io::Error` without `From` → `error[E0277]: \`?\` couldn't convert the error to \`ConfigError\``; ignoring a `Result` → `warning: unused \`Result\` that must be used`; `{}` on an error without `Display` → `error[E0277]: \`ConfigError\` doesn't implement \`std::fmt::Display\``.
  - Warm-ups: **W1** `fn parse_size(s: &str) -> Result<(u32, u32), SizeError>` for `"320x200"`, with `enum SizeError { NoX, BadNumber(String) }` and `Display`; expected `320x200 -> (320, 200)` and `320-200 -> error: missing 'x'`. **W2** add `impl From<ParseIntError> for SizeError` and replace the `match` on `parse()` with `?`; same output. **W3** `fn read_first_line(path: &Path) -> Result<String, io::Error>` with `?`; called with a missing file, it prints `error: No such file or directory (os error 2)`. **W4** `cargo run --example r6_2_result_and_errors -- a b` prints `2 extra args: ["a", "b"]`.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r6_1`, `r6_2`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches.

### Task 5 (student): Map files and errors

**Files:**
- Modify: `raycast/lessons/map.rs`, `error.rs`, `cli.rs`, `main.rs` (only `TODO(you)` parts)

- [ ] **Step 1: TODO-1 `MapError`'s `Display`, `Error`, `From`** (~20 lines). Approach: one `match` arm per variant with `write!(f, "…", …)` using the exact texts; `Error` has an empty body; `From` wraps the `io::Error` in `Io`. HINT 1: `r6_2`'s `ConfigError` has all three. HINT 2: `MapError::UnknownTile { line, column, found } => write!(f, "line {line}, column {column}: unknown tile '{found}'"),`. HINT 3: `impl From<io::Error> for MapError { fn from(e: io::Error) -> Self { MapError::Io(e) } }`. Check: the `to_string()` assertions compile, and `io_error_converts` passes.
- [ ] **Step 2: TODO-2 `parse_map`** (~40 lines). Approach: on paper, run the fixture `"\n#####\n#Px.#\n#####"` through the rules in the Architecture section. Then: collect `text.lines().enumerate()` into a `Vec<(usize, &str)>`; drop blank lines at both ends (keep the indices: line = index + 1); empty → `Err(MapError::Empty)`; width = `chars().count()` of the first row; for each row and each `(col, c)` in `chars().enumerate()`: `tile_from_char(c).ok_or(MapError::UnknownTile { … })?`; handle `P`; push the tile; count the row; check the length; after all rows: `NoStart`; then the border loop; finally build `Map`. HINT 1: trimming the ends is `while let Some((_, l)) = rows.last() { if l.is_empty() { rows.pop(); } else { break } }`-shaped, and the same for the front (with `remove(0)`, or by finding the first non-empty index). HINT 2: `let tile = tile_from_char(c).ok_or(MapError::UnknownTile { line, column: col + 1, found: c })?;`. HINT 3: border: `for y in 0..height { for x in 0..width { let edge = x == 0 || y == 0 || x == width - 1 || y == height - 1; if edge && !matches!(tiles[y * width + x], Tile::Wall(_)) { return Err(MapError::OpenEdge { line: row_lines[y], column: x + 1 }) } } }`, where `row_lines` remembers each row's real line number. Check: `cargo test --lib map` (all R6 map unit tests pass) and `cargo test --test map_files`.
- [ ] **Step 3: TODO-3 `load_map`** (2 lines). HINT 1: one `?` reads the file and converts the error. HINT 2: `let text = fs::read_to_string(path)?;` then `parse_map(&text)`. Check: `cargo test load_missing level1_file`.
- [ ] **Step 4: TODO-4 `map_path_from_args`** (~6 lines). **First, on purpose**, write the helper `fn first_arg_owned() -> &str { let args: Vec<String> = std::env::args().collect(); &args[1] }`. Expected: **E0106** "missing lifetime specifier". Add a `&[String]` parameter and return a `&str` built from a *local* `String` (`let s = format!(…); &s`). Expected: **E0515** "cannot return value referencing local variable". Delete the helper and explain both errors in a comment. Then write the real function: `match args.len()` → 1: `Ok(DEFAULT_MAP)`, 2: `Ok(&args[1])` (a borrow into the caller's `Vec`), otherwise `Err(GameError::Usage(USAGE.to_string()))`. HINT 1: why may `&args[1]` be returned but `&s` may not? Who owns each? HINT 2: `&args[1]` is a `&String`, which converts to `&str` automatically; `args[1].as_str()` says it explicitly. Check: `cargo test --lib cli`.
- [ ] **Step 5: TODO-5 `GameError` and `run`** (~20 lines). Approach: `Display` like TODO-1; `From<WindowError>`; `run`: collect the args, get the path with `?`, load the map, wrapping a `MapError` into `GameError::Map { path: path.to_string(), source }` with a `match`; **only then** open the window with `?` (via `From`); then the R5 game loop. HINT 1: a `MapError` doesn't know its path, so `GameError::Map` adds it. Why not `From<MapError>`? HINT 2: `let map = match load_map(Path::new(path)) { Ok(m) => m, Err(source) => return Err(GameError::Map { path: path.to_string(), source }) };`. HINT 3: `let mut window = Window::open("Raycast", WIDTH, HEIGHT, SCALE)?;`. Check: `cargo test` (including `tests/cli.rs`), then the **movement check**.
- [ ] **Step 6: TODO-6 `panic!` vs `Result`, decided and documented.** For each, write a one-line comment with the decision and why, plus a `# Panics` or `# Errors` doc section: (a) `check_frame_len` (keep the panic: a wrong buffer size is our bug); (b) `parse_map` (`Result`: the file comes from the user); (c) `Map::tile` (neither: outside counts as a wall, by design). Check: `cargo doc --no-deps` shows the sections.
- [ ] **Step 7: Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.** Expected: clean.
- [ ] **Step 8: Agent review.** Look for `.unwrap()` outside tests, `String` parameters where `&str` would do, `.clone()` of the args, error texts built twice (once in `Display`, once in `main`), and byte-based column arithmetic (`find` returns byte offsets). Check-in questions: (1) "In C M8 you used `errno` and `perror`. Name one error that C version could silently ignore, and say what stops that here." (2) "`map_path_from_args` returns `&str`. Whose memory does it point into, and why does the compiler accept that?"
