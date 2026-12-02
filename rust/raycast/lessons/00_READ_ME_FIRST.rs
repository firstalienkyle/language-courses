// =====================================================================================
//  READ ME FIRST: how the Rust course works
// =====================================================================================
//
//  You've finished the C course (the raycaster in ~/Desktop/code/c/raycast) and the
//  ARM64 assembly course. Now you build the SAME game a third time, in Rust, and this
//  time you write every line yourself: the build script, the bridge to your C window,
//  the game, and at the very end a macOS window written in Rust alone.
//
//  This file is only comments. It is never compiled.
//
//  ---------------------------------------------------------------------------------
//  WHY RUST, AFTER C?
//  ---------------------------------------------------------------------------------
//
//  In C you met the bugs that compile fine and break at run time: writing past the end
//  of an array, using memory after free(), two pointers changing one buffer, forgetting
//  fclose() on an early return, integer overflow. You needed AddressSanitizer to find
//  them. Rust's compiler refuses most of them BEFORE the program runs. The price is
//  that you'll argue with the compiler a lot. This course makes you trigger many of its
//  errors ON PURPOSE, so that each message becomes familiar before you meet it by accident.
//
//  ---------------------------------------------------------------------------------
//  THE PROJECT FOLDER
//  ---------------------------------------------------------------------------------
//
//    ~/Desktop/code/rust/raycast/
//    ├── Cargo.toml   the project file (like the C course's Makefile). Ready-made; you
//    │                add a few lines to it as the guides tell you.
//    ├── lessons/     everything you read and write
//    │   ├── 00_READ_ME_FIRST.rs     this file
//    │   ├── r0/ … r10/              one folder per step: a guide + lesson programs
//    │   ├── assets/                 maps and textures (some ready-made, some yours)
//    │   └── main.rs, window.rs, …   YOUR GAME. You create these files yourself.
//    ├── tests/       the checks that tell you if your code is right
//    │   └── r0/ … r10/              one folder per step
//    └── .cargo/, .build/            hidden: settings, and the build output
//
//  Inside each step folder lessons/rN/ there are two kinds of file:
//
//    00_rN_guide.rs        THE GUIDE for step N (comments only, never compiled).
//                          What you'll build, the new ideas, and STEP-BY-STEP what
//                          to write in which file, each with HOW TO APPROACH IT and
//                          HINT 1 / 2 / 3. Read it first, then again while you code.
//
//    rN_1_<topic>.rs, …    LESSON PROGRAMS. Each explains new Rust in its comments
//                          (Python | C | Rust side by side), runs worked examples,
//                          lists common mistakes with the exact compiler message, and
//                          ends with small warm-up TODO(you)s and their expected output.
//
//  The game files (lessons/main.rs, lessons/window.rs, …) don't exist yet: the guides
//  tell you when to create each one, with the exact function signatures to write.
//
//  ---------------------------------------------------------------------------------
//  COMMANDS (in a terminal, inside ~/Desktop/code/rust/raycast)
//  ---------------------------------------------------------------------------------
//
//    cd ~/Desktop/code/rust/raycast
//    cargo run --example r0_1_hello_cargo   build and run a lesson program
//    cargo run                              build and run the game (Escape quits)
//    cargo run --release                    the same, optimised (much faster)
//    cargo test                             run all the tests
//    cargo test clip_span                   run only tests whose name contains clip_span
//    cargo build                            only compile (no run)
//    cargo check                            only look for errors (fastest)
//    cargo fmt                              reformat every file the standard way
//    cargo fmt --check                      only report what fmt would change
//    cargo clippy --all-targets -- -D warnings
//                                           the "linter": extra checks for bugs and
//                                           unidiomatic code; every warning is an error
//
//  Before you call a step finished, this line must be quiet and green:
//
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//
//  ---------------------------------------------------------------------------------
//  HOW EACH STEP WORKS
//  ---------------------------------------------------------------------------------
//
//    1. Open lessons/rN/00_rN_guide.rs and read sections 1–2 (what you'll build, ideas).
//    2. Do the lesson programs rN_1, rN_2, … in order:
//         - read the explanation, run the program, compare with the expected output
//         - try each BROKEN line: uncomment it, run, READ THE ERROR, undo it
//         - do the warm-up TODO(you)s until your output matches the expected output
//    3. Back to the guide: do its steps in order. Each step names the file, the exact
//       signature, what the code must do, and the test command that checks it.
//       The guide also tells you which compiler errors to cause ON PURPOSE. Do them:
//       you'll meet every one of them again by accident later.
//    4. Run the movement check (the game itself) and the full check line above.
//    5. Tell Claude in the chat. You'll get a review of your code and a couple of
//       questions (they are at the end of each guide).
//
//  HINTS. Each task has HINT 1, HINT 2, HINT 3, each more concrete than the last. Read
//  one, close it, try again. If you're still stuck after HINT 3, paste your code and
//  the error into the chat and ask for a hint: you'll get a hint, not the answer.
//
//  READING A RUST ERROR. Rust's errors are long but very regular:
//
//      error[E0382]: borrow of moved value: `v`        <- code + one-line summary
//       --> lessons/main.rs:12:20                      <- file:line:column
//        |
//     10 |     let v = vec![1, 2, 3];
//        |         - move occurs because `v` has type `Vec<i32>`, …
//     11 |     consume(v);
//        |             - value moved here                <- the story, step by step
//     12 |     println!("{}", v.len());
//        |                    ^ value borrowed here after move   <- ^^^ = the spot
//        |
//     help: consider cloning the value …              <- a suggestion (not always right)
//
//  `rustc --explain E0382` prints a long explanation with examples of any error code.
//
//  ---------------------------------------------------------------------------------
//  TESTS: WHY THEY LIVE IN tests/ BUT RUN INSIDE YOUR FILES
//  ---------------------------------------------------------------------------------
//
//  The tests are written for you, in tests/rN/. Until R5 your game is a single program
//  (a "binary crate"), and only code INSIDE that program can test its private
//  functions. So from R0 to R4 you add a three-line "include" at the bottom of your
//  file, and the test file becomes part of it, but only when testing:
//
//      #[cfg(test)]                               // only compiled by `cargo test`
//      #[path = "../tests/r1/draw_tests.rs"]      // which file holds the module
//      mod draw_tests;                            // a module named draw_tests
//
//  From R5 your game becomes a library, and some tests become separate programs
//  ("integration tests") that you register in Cargo.toml. The guides give every line.
//  Never edit the test files; if a test seems wrong, ask in the chat.
//
//  ---------------------------------------------------------------------------------
//  WHERE YOU ARE
//  ---------------------------------------------------------------------------------
//
//    done  C course:        the raycaster in C, M1 … M12 (your own window.c)
//    done  ARM64 assembly:  the same machine, one instruction at a time
//
//    R0   Your C window in a Rust program          <- START HERE: lessons/r0/
//           cargo, a build script that compiles your window.c, unsafe FFI, Drop
//    R1   A square you move with WASD               variables, integers, Vec, slices
//    R2   Walk and turn                             structs, ownership, borrowing, loops
//    R3   A top-down map                            enums, match, const arrays, derive
//    R4   The 3D view (DDA)                         floats, traits, operators, Option, tests
//    R5   Modules                                   mod, pub, docs, clippy, fmt (+ mini-map)
//    R6   Map files and errors                      String/&str, Result, ?, your own errors
//    R7   Textures                                  closures, iterators, generics, lifetimes
//    R8   Entities                                  trait objects, HashMap, sorting, Rc/RefCell
//    R9   Parallel rendering                        threads, Send/Sync, Arc, Mutex, atomics
//    R10  A Rust window                             FFI to Cocoa, repr(C), transmute, macros, asm!
//
//  Every step ends with the game running in its window and doing something new.
//
//  Rust here: rustc and cargo 1.100, edition 2024, Apple Silicon, macOS 26.
//  Rule for the whole course: no crates from crates.io. Only Rust's standard library.
// =====================================================================================
