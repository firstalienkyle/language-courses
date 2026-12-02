// =====================================================================================
//  READ ME FIRST: how this course works
// =====================================================================================
//
//  You're learning C by building a raycaster: a 3D maze you walk through, drawn in a
//  real macOS window. This file is only comments. It is never compiled.
//
//  ---------------------------------------------------------------------------------
//  THE TWO FOLDERS
//  ---------------------------------------------------------------------------------
//
//    raycast/
//    ├── lessons/   everything you read and write: the lessons are comments in the code
//    ├── tests/     the checks that tell you if your code is right
//    └── Makefile   the build commands (you don't need to edit it)
//
//  Inside lessons/ there are three kinds of file:
//
//    m1/, m2/, ... m12/                LESSON PROGRAMS, one folder per milestone
//                                      (m1/m1_1_hello.c, m1/m1_2_loops.c, ...). Each one explains new C syntax
//                                      in its comments, shows worked examples, and ends
//                                      with small TODO(you) exercises. Do them in order.
//
//    draw.c, main.c, ...               THE GAME. Each TODO(you) here has its own
//                                      explanation and hints right above it.
//
//    window.c, window.h                The macOS window. DON'T EDIT these yet; you
//                                      rewrite window.c yourself at the very end (M12).
//
//  ---------------------------------------------------------------------------------
//  COMMANDS (type them in a terminal inside the raycast folder)
//  ---------------------------------------------------------------------------------
//
//    cd ~/Desktop/code/c/raycast       go to the raycast folder
//    make m1_1_hello                   build and run a lesson program
//    make test                         run the checks on your game code
//    make run                          start the game (Escape quits)
//    make smoke                        show the window test pattern
//    make clean                        delete the build output
//
//  The build output goes into a hidden folder, raycast/.build/. You never need to open it.
//
//  ---------------------------------------------------------------------------------
//  HOW EACH MILESTONE WORKS
//  ---------------------------------------------------------------------------------
//
//    1. Read and do the lesson programs for that milestone, in order (m1_1, m1_2, ...).
//       Each starts with explanation and worked examples, then a few small TODO(you)s.
//       The expected output is written at the bottom of each file.
//    2. Then do the TODO(you)s in the game files. Each has:
//         - what it must do
//         - HOW TO APPROACH IT: what to work out on paper first, in what order
//         - HINT 1 / HINT 2 / HINT 3: only read these if you're stuck
//    3. Run `make test` after each function. Every check prints "ok" or "FAIL".
//    4. Run `make run` and look at the result.
//    5. Tell Claude in the chat. You'll get a review of your code and a couple of questions.
//
//  If you're stuck, paste your code or the error into the chat and ask for a hint.
//  You'll get a hint, not the answer.
//
//  ---------------------------------------------------------------------------------
//  WHERE YOU ARE
//  ---------------------------------------------------------------------------------
//
//    M1  A window full of your own colours        <- NOW
//          lessons: m1/m1_1_hello.c  m1_2_loops.c  m1_3_arrays.c  m1_4_grid.c  m1_5_mistakes.c
//          then:    the four TODO(you)s in draw.c
//    M2  A square you move with WASD               next
//    ... up to M12, where you rewrite window.c yourself.
//
//  After C: the assembly course (~/Desktop/code/assembly/raycast)
//           and the Rust course    (~/Desktop/code/rust/raycast).
