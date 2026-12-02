// =====================================================================================
//  R6 GUIDE: MAP FILES AND ERRORS (load maps from text files, report every mistake)
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the two lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  Until now the level lived inside your program (LEVEL1, and a panic when a row was
//  wrong). Now maps are TEXT FILES, and the game takes the path on the command line:
//
//      cargo run                                    plays lessons/assets/level1.txt (your R3 level)
//      cargo run -- lessons/assets/level2.txt       a bigger map, 32 x 24 (walk to the far corner;
//                                                   the mini-map crops at its box)
//      cargo run -- tests/r6/maps/bad-tile.txt      NO window. One line on screen:
//          error: tests/r6/maps/bad-tile.txt: line 4, column 7: unknown tile 'x'
//          and `echo $?` prints 1
//
//  Every mistake in a map file (a typo, a short row, no start, two starts, a hole in the
//  border, an empty file, a missing file, too many arguments) must give ONE line that says
//  where, and exit code 1. And the check happens BEFORE the window opens, so a bad map
//  never flashes a window.
//
//  In C M8 you read a map file too (fopen, fgets, perror). The job is the same. What is
//  NEW is the Rust way of saying "this can fail": the Result type, the `?` operator, your
//  own error enum, and the text types String and &str. The lessons:
//
//    a. lessons/r6/r6_1_strings.rs             String vs &str, UTF-8, lines(), chars()
//    b. lessons/r6/r6_2_result_and_errors.rs   Result, ?, Display, From, ExitCode, args
//
//  Do them in order (each says how to run it), then section 3. At the end, section 5
//  (the checks) and tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 TWO TEXT TYPES (r6_1). String owns its text and can grow; &str is a borrowed view
//      (pointer + length). Parameters take &str; a function that builds new text returns
//      String; one that returns a piece of its input returns &str. Text is UTF-8: len()
//      counts bytes, chars() walks characters. A map column is a CHARACTER count, so the
//      parser never uses byte offsets. (The test `column_counts_chars_not_bytes` checks it.)
//
//  2.2 Result AND ? (r6_2). A function that can fail returns Result<T, E>. `?` means "if
//      this is an Err, return it from my function now" and converts the error with From.
//      That replaces the C pattern `if (f == NULL) { perror(...); return -1; }` by one
//      character.
//
//  2.3 TWO ERROR TYPES, ON PURPOSE.
//
//        MapError   what can be wrong with a MAP. It knows the line and column, but NOT
//                   the file's path: parse_map gets only text, so it can be tested
//                   with string literals, and a map from a network would work too.
//        GameError  everything `main` has to report: a usage error, a MapError WITH its
//                   path, a WindowError. `run` builds GameError::Map { path, source }
//                   when load_map fails. That is also why there is no From<MapError>:
//                   `?` would convert the error but it could not add the path.
//
//      Each has ONE Display. Nobody prints an error text anywhere except `main`.
//
//  2.4 A BORROWED RESULT (TODO-4). map_path_from_args(&[String]) -> Result<&str, GameError>
//      returns a &str that points INTO the argument list: no copy. The compiler checks that
//      the list outlives the path. You first break it on purpose (E0106, then E0515).
//
//  2.5 PANIC OR RESULT (TODO-6). A user, a file or the file system can be wrong: return an
//      Err. Our own code can be wrong: panic. You decide three cases and write the decision
//      down in the docs.
//
//  2.6 THE MAP FILE FORMAT (the rules are written out above `parse_text` in the starter).
//      The characters of R3 (# % = . P); one row per line; "\n" or "\r\n"; blank lines
//      before the first row and after the last one are ignored, but line numbers ALWAYS
//      count the real lines of the file; a blank line between rows is a row with 0 tiles;
//      columns count characters from 1. The map must be CLOSED: every border tile is a
//      wall. Checks run in this order, the first problem found is the one reported:
//
//          1  no rows at all                                Empty
//          2  per row, characters left to right:
//               not a tile                                  UnknownTile { line, column, found }
//               a second P (the second one is reported)     TwoStarts { line, column }
//          3  then that row's length vs the first row's     RaggedRow { line, expected, found }
//          4  after all rows: no P                          NoStart
//          5  the border, row by row: first non-wall        OpenEdge { line, column }
//
//      The exact message texts are in the starter (TODO-1) and in the tests.
//
//  2.7 WHAT CHANGES IN YOUR PROJECT
//
//        lessons/assets/level1.txt   NEW   your LEVEL1, as a file (you make it, step 1)
//        lessons/assets/level2.txt   NEW   copied from lessons/r6/provided/level2.txt
//        lessons/map.rs              MapError, parse_map, load_map; REMOVED: from_rows,
//                                    LEVEL1, MAP_W, MAP_H, tile_from_byte
//        lessons/error.rs            NEW   GameError
//        lessons/cli.rs              NEW   map_path_from_args, DEFAULT_MAP, USAGE
//        lessons/window.rs           + impl Display for WindowError (ready-made)
//        lessons/main.rs             main -> ExitCode (provided), run (yours: your old main, moved)
//        lessons/lib.rs              + pub mod cli;  pub mod error;
//
//      The ready-made code and all the stubs are in lessons/r6/provided/r6_starter.rs
//      (BLOCKS A to E). Same way of working as in R5.
//
//  2.8 THE TESTS. They are in tests/r6/. What changes from R5:
//
//        - tests/r6/map_tests.rs REPLACES tests/r5/map_tests.rs (the old from_rows tests
//          are gone, the parse_map tests are new). 28 tests.
//        - raycast_tests.rs and render_tests.rs in tests/r6/ replace the r5 copies: the
//          same tests, except that the two that need a map WITH A HOLE in the border use
//          the helper `test_map_open` (a map that the new border rule refuses).
//        - game.rs and public_api.rs in tests/r6/ build their map with parse_map.
//        - NEW: error_tests.rs (4) and cli_tests.rs (4), included from error.rs and cli.rs;
//          map_files.rs (10) and cli.rs (3) are integration tests.
//
//      The other r5 test files (vec, player, minimap) stay where they are.
//      From TODO-2 on the OLD tests pass again too: `test_map` is now parse_map + unwrap.
//      Every map in them is closed and has exactly one P, or the parse would reject it.
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: record the baseline, then make room (no new logic yet) =====
//
//  (a) cargo test 2>&1 | grep "test result"       Write the numbers down (R5: 66 unit tests,
//      4 in `game`, 1 in `public_api`, 2 doc tests). Back up what you will cut:
//          cp lessons/main.rs ~/Desktop/code/rust/main_r5_backup.rs
//          cp lessons/map.rs  ~/Desktop/code/rust/map_r5_backup.rs
//  (b) THE LEVEL AS A FILE. Create lessons/assets/ and, in it, level1.txt: your LEVEL1,
//      12 lines of 20 characters. Copy the text between the quotes of each row of LEVEL1
//      (no `b"`, no quotes, no commas). Do this BEFORE you delete LEVEL1. It must keep the
//      P and the closed border (your R3 level already had both).
//          cp lessons/r6/provided/level2.txt lessons/assets/level2.txt
//  (c) Open lessons/r6/provided/r6_starter.rs. Do BLOCK E (window.rs) and BLOCK B and C (create
//      lessons/error.rs and lessons/cli.rs). Add to lib.rs:  pub mod cli;  pub mod error;
//  (d) BLOCK A: in map.rs delete what the block's first comment lists, replace test_map and
//      the test include, paste the block. You will see the old removed names (MAP_W, LEVEL1,
//      from_rows, tile_from_byte) mentioned by the compiler in main.rs and maybe elsewhere:
//      that is expected. In render.rs and raycast.rs change the path of the test include
//      from tests/r5/ to tests/r6/.
//  (e) BLOCK D: main.rs. Cut the BODY of your old `fn main` (everything inside) and park
//      it in a scratch file; put BLOCK D in. (Your backup from (a) has it too.) You paste it
//      back in TODO-5. Keep SCALE and the `#![deny(unsafe_code)]` line.
//  (f) Cargo.toml: change the paths of the game and public_api tables from tests/r5/ to
//      tests/r6/, and add two tables below them:
//
//          [[test]]
//          name = "map_files"
//          path = "tests/r6/map_files.rs"
//
//          [[test]]
//          name = "cli"
//          path = "tests/r6/cli.rs"
//
//  Check:  cargo build     Expected: builds. Warnings are fine: `tile_from_char` is never
//          used, and your old main's imports are unused. Fix the errors the compiler
//          gives for the removed items (`help:` lines first).
//          cargo test --lib 2>&1 | grep "test result"
//          Expected: 86 tests, many FAILED with "not yet implemented" (that is every
//          test that builds a map: test_map calls parse_map).
//
//  ===== STEP 2: TODO-1 MapError's Display and From (~15 lines) =====
//
//  The block above each stub in map.rs has HOW TO APPROACH IT and HINT 1/2/3. (Finished
//  already: the variants of MapError and the empty `impl Error`.)
//
//  Check:  cargo test --lib io_error_converts     Expected: passes.
//          The Display texts are tested by tests that need parse_map too: do TODO-2 next.
//
//  ===== STEP 3: TODO-2 parse_text (~45 lines) =====
//
//  Everything you need is in the block above `parse_text` in map.rs: the rules, the stages,
//  and three hints. Do it in the five stages, and run `cargo test --lib map` after each.
//  Stage A (collect the lines, trim the blank ends, Empty) and stage B (the main loop)
//  are the long ones. Write the stage-B loop for the unknown tile FIRST, with no P and
//  no length check.
//
//  Two decisions to make on paper before you type:
//    - how do you keep the real line number of each row? (Rows start at index `first` of
//      a Vec; its line number is not its index.)
//    - which variable says "the width"? (The CHARACTER count of the first kept row.)
//
//  Check:  cargo test --lib map     Expected: 26 of the 28 map tests pass. The other two,
//          `level1_file_loads` and `load_missing_file_is_io_error`, need TODO-3 (step 4).
//          cargo test --lib 2>&1 | grep "test result"     Expected: the old tests pass again
//          (vec, player, raycast, render, minimap): only error_tests and cli_tests are left.
//
//  ===== STEP 4: TODO-3 load_map (2 lines) =====
//
//  Check:  cargo test --lib map     Expected: 28 passed.
//          cargo test --test map_files     Expected: 10 passed (each fixture gives its exact
//          line; level2 loads).
//
//  ===== STEP 5: TODO-4 map_path_from_args (~6 lines) =====
//
//  FIRST, ON PURPOSE (in cli.rs, temporarily). Write this helper and build:
//
//      fn first_arg_owned() -> &str {
//          let args: Vec<String> = std::env::args().collect();
//          &args[1]
//      }
//
//  Expected:
//      error[E0106]: missing lifetime specifier
//        = help: this function's return type contains a borrowed value, but there is no
//                value for it to be borrowed from
//      help: instead, you are more likely to want to return an owned value
//  The function owns `args`; nothing outside it could keep the result alive.
//  Now change it to take the list and build a text from it:
//
//      fn first_arg_owned(args: &[String]) -> &str {
//          let s = format!("{}.txt", args[1]);
//          &s
//      }
//
//  Expected:
//      error[E0515]: cannot return reference to local variable `s`
//        |     &s
//        |     ^^ returns a reference to data owned by the current function
//  Now the lifetime is fine (one input reference), but `s` dies at the closing brace.
//  Delete the helper and, in a comment above `map_path_from_args`, explain both errors in
//  your own words (two sentences each: what was borrowed, who owned it).
//
//  THEN the real function (the block above the stub has the hints). The point is the
//  difference you just saw: `&args[1]` points into memory the CALLER owns, so it is fine.
//
//  Check:  cargo test --lib cli     Expected: 4 passed (`one_arg_is_the_path` compares
//          pointers: it fails if you copied the string).
//
//  ===== STEP 6: TODO-5 GameError and run (~30 lines) =====
//
//  Part 1 and 2 are in error.rs (Display, From<WindowError>), part 3 is `run` in main.rs. The
//  blocks above each have the details. `source()` is ready-made: it hands out the MapError
//  inside GameError::Map, which is how generic error-reporting code can walk the chain.
//
//  Do `run` in two goes (see its block): first steps 1-3 only, and try the fixtures:
//
//      cargo run -q -- tests/r6/maps/bad-tile.txt;  echo "exit code $?"
//      cargo run -q -- tests/r6/maps/ragged.txt;    echo "exit code $?"
//      cargo run -q -- tests/r6/maps/no-start.txt;  echo "exit code $?"
//      cargo run -q -- tests/r6/maps/two-starts.txt;    cargo run -q -- tests/r6/maps/open-edge.txt
//      cargo run -q -- tests/r6/maps/empty.txt;     cargo run -q -- tests/r6/maps/unicode.txt
//      cargo run -q -- /no/such/map.txt;            cargo run -q -- a b
//
//  Expected messages (each ends with `exit code 1`):
//      error: tests/r6/maps/bad-tile.txt: line 4, column 7: unknown tile 'x'
//      error: tests/r6/maps/ragged.txt: line 3: row has 18 tiles, expected 20
//      error: tests/r6/maps/no-start.txt: no player start 'P' in the map
//      error: tests/r6/maps/two-starts.txt: line 6, column 12: second player start 'P' (only one allowed)
//      error: tests/r6/maps/open-edge.txt: line 1, column 5: floor on the edge of the map (the map must be closed by walls)
//      error: tests/r6/maps/empty.txt: the map is empty
//      error: tests/r6/maps/unicode.txt: line 2, column 4: unknown tile 'é'
//      error: /no/such/map.txt: No such file or directory (os error 2)
//      error: usage: raycast [map.txt]
//
//  Then paste your old main's body in (step 4 of the block).
//
//  Check:  cargo test              Expected: everything passes: 86 unit tests, `game` 4,
//          `public_api` 1, `map_files` 10, `cli` 3, and the 2 doc tests.
//          Do the MOVEMENT CHECK of section 5.
//
//  ===== STEP 7: TODO-6 PANIC OR RESULT, DECIDED AND DOCUMENTED =====
//
//  Rule (r6_2): bad INPUT is a Result; a BUG in our own code is a panic. For each of the three,
//  write ONE line of comment with the decision and why, plus the doc section:
//
//    (a) `check_frame_len` (window.rs, R0): stays a panic. A wrong buffer size is our bug.
//        Doc: a `# Panics` section (R5 may have it; check it says when).
//    (b) `parse_map` and `load_map`: Result. The file comes from the user.
//        Doc: a `# Errors` section on each: which MapError variant, in which situation.
//        (The `# Panics` section R5 put on Map::from_rows left with it.)
//    (c) `Map::tile` and `Map::get`: neither. A coordinate outside the map is not an error
//        and not a bug: `get` says None, `tile` says "a stone wall", by design. Doc: one
//        sentence in each.
//
//  Also write the file format rules, in 6 lines, as `//!` comments at the top of map.rs.
//
//  HINT 1 (only read if stuck): the doc sections are Markdown headings inside `///`:
//         /// # Errors
//         /// Returns [`MapError::Io`] if ...
//  HINT 2: "Would a caller be able to do anything useful with an Err?" If the only sensible
//         reaction is "fix the program", it is a bug: panic.
//  HINT 3: `cargo doc --no-deps --open` shows your sections.
//
//  Check:  cargo doc --no-deps     Expected: builds, with no warnings.
//
//  ===== STEP 8: fmt, clippy, review =====
//
//      cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//
//  Expected: nothing from fmt, no clippy errors, every test passes. Typical clippy
//  messages here: `needless_return`, `manual_map`, `single_match` (a `match` with one
//  interesting arm: `if let`), `len_zero`. Follow each `help:` line. NO #[allow(...)].
//  Then tell Claude in the chat: Claude reviews the step (see section 6, and looks for
//  `.unwrap()` outside tests, `String` parameters where `&str` would do, `.clone()` of the
//  arguments, error texts built twice, and byte-based column arithmetic).
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 5: E0106 and E0515, as described there.
//  (2) In `run`, call `Window::open(...)?;` in a helper function that returns `()`:
//          error[E0277]: the `?` operator can only be used in a function that returns
//                        `Result` or `Option` (or another type that implements `FromResidual`)
//  (3) Comment out `impl From<WindowError> for GameError` and build:
//          error[E0277]: `?` couldn't convert the error to `GameError`
//          note: `GameError` needs to implement `From<WindowError>`
//  (4) Comment out the whole `impl fmt::Display for GameError` block and build.
//      `main`'s `eprintln!("error: {e}")` then says:
//          error[E0277]: `GameError` doesn't implement `std::fmt::Display`
//  (5) Add, in parse_text, a line `let first = text.chars()[0];`:
//          error[E0608]: cannot index into a value of type `Chars<'_>`
//      (chars() is an iterator, not a collection. Undo it.)
//  (6) Make a map with a Windows line ending by hand? Run `cargo run -- tests/r6/maps/crlf.txt`:
//      the window opens. Now temporarily change `text.lines()` in your parser into
//      `text.split('\n')` and run `cargo test --lib crlf`: it fails, because the '\r'
//      stays at the end of every row. That is what lines() does for you. Undo it.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        86 unit tests in the library, `game` 4, `public_api` 1, `map_files` 10, `cli` 3, and
//        the 2 doc tests. (If your numbers differ by your own extra tests: fine.)
//    cargo run
//        MOVEMENT CHECK: exactly as in R5. The 3D view of level1.txt, W/S walk, A/D strafe,
//        the arrows turn, Space sprints, walls stop you and let you slide, M switches to the
//        top-down map and back (once per press), Tab hides and shows the mini-map. Escape
//        quits and `echo $?` prints 0.
//    cargo run -- lessons/assets/level2.txt
//        The bigger map: walk to the far corner. The mini-map shows only the part that fits
//        its box. Nothing crashes at the edges.
//    the fixture commands of step 6
//        each prints its one line, `echo $?` prints 1, and NO window appears for any of them.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        clean. (The lesson programs may warn about warm-ups you have not done.)
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. In C M8 you used errno and perror. Name one error that the C version could silently
//       ignore, and say what stops that here.
//    2. map_path_from_args returns a &str. Whose memory does it point into, and why does
//       the compiler accept that but refuse `&s` of a local String?
//    3. Why does parse_map take `&str` and not a Path? What did you gain for the tests?
//    4. `run` wraps a MapError into GameError::Map by hand instead of using `?`. Why can
//       `?` not do it?
//    5. The map text has an 'é' in column 3. If you had used `line.find('é')` to compute
//       the column, what number would it give, and why?
//    6. Why is `check_frame_len` a panic but a missing map file an Err?
// =====================================================================================
