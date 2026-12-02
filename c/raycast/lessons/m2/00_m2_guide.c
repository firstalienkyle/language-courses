// =====================================================================================
//  M2 GUIDE: A SQUARE YOU MOVE WITH WASD
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    A white 20 x 20 square on a black screen. W A S D move it at 120 pixels per second,
//    on any computer (delta time), and it stops at the edges. SPACE changes its colour,
//    once per press. Once a second the terminal prints a debug line:
//        frame    60  dt 0.0167  x  150.0  y   90.0  color FFFFFF
//
//  IN THIS ORDER
//    1. The lessons in this folder, with their warm-ups:
//         make m2_1_numbers   make m2_2_choices   make m2_3_loops_and_memory
//         make m2_4_time_and_printf
//    2. The build steps below (STEP 1 ... STEP 10). New files go in lessons/ (next to
//       draw.c), NOT in this m2 folder. The Makefile finds them by itself.
//    3. make test after each step; make run at the end.
//
// =====================================================================================
//  PART 1: THE NEW IDEAS (short; the lessons have the details)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. A SECOND .c FILE AND ITS HEADER
//  ---------------------------------------------------------------------------------
//
//  So far all your code is in draw.c, and main.c uses it because it says
//  #include "draw.h". You'll do the same for the game logic:
//
//      game.h   the LIST of what game.c offers: #defines, and each function's first line
//               ending in ; (a "prototype": name, parameters, return type, no body)
//      game.c   the BODIES
//
//      Python                                 C
//      ------------------------------------   ------------------------------------
//      # game.py                              // game.h (the promise):
//      def input_axis(minus, plus): ...       int input_axis(bool minus, bool plus);
//                                             // game.c (the body):
//                                             int input_axis(bool minus, bool plus) { ... }
//      # main.py                              // main.c
//      from game import input_axis            #include "game.h"
//
//  Every header is wrapped in an INCLUDE GUARD, three lines that stop it from being
//  pasted in twice (M4 explains exactly why; for now copy the shape, as in draw.h):
//
//      #ifndef GAME_H
//      #define GAME_H
//      ... everything else ...
//      #endif
//
//  ---------------------------------------------------------------------------------
//  B. A GLOBAL SHARED BY TWO FILES: extern
//  ---------------------------------------------------------------------------------
//
//  The square's position must be readable by main.c (to draw it) and the tests, but it
//  lives in game.c. Same trick as pixels in draw.h / draw.c:
//
//      game.h:   extern float square_x, square_y;            a promise: "these exist"
//      game.c:   float square_x = 150.0f, square_y = 90.0f;  the real variables, once
//
//  ---------------------------------------------------------------------------------
//  C. THE GAME LOOP, FRAME BY FRAME
//  ---------------------------------------------------------------------------------
//
//      +--> read the clock ----> dt = seconds since last frame (0 on the first frame)
//      |    read the keys  ----> dx, dy in { -1, 0, +1 }; SPACE pressed THIS frame?
//      |    update         ----> square_x += dx * 120 * dt ...  then keep it on screen
//      |    draw           ----> clear(0); fill_rect(square)
//      +--- show           <---- window_frame(pixels): false once the window is closed
//
//  Python:                                   C:
//      while True:                               do {
//          ...one frame...                           ...one frame...
//          if not window_frame(pixels):          } while (window_frame(pixels));
//              break
//
//  ---------------------------------------------------------------------------------
//  D. "PRESSED" vs "HELD"
//  ---------------------------------------------------------------------------------
//
//  window_key_down(KEY_SPACE) is true in EVERY frame while you hold SPACE: about 60 times
//  a second. To change colour once per press you want the frame where it went from up to
//  down. That needs a memory of last frame's answer, per key (lesson m2_3, `static`):
//
//      frame:          1     2     3     4     5     6
//      key down?       no    yes   yes   yes   no    yes
//      was down?       no    no    yes   yes   yes   no
//      pressed edge?   no    YES   no    no    no    YES
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: create lessons/game.h
//  ---------------------------------------------------------------------------------
//
//  A new file lessons/game.h. Start it with a one-line comment saying what it is for, then
//  the include guard (section A), then these includes:
//
//      #include <stdbool.h>    // bool
//      #include <stdint.h>     // uint32_t
//      #include <time.h>       // struct timespec
//      #include "window.h"     // Key, KEY_COUNT
//
//  then EXACTLY these lines (the tests use these names), each with a short comment in
//  your own words:
//
//      #define SQUARE_SIZE  20        // pixels
//      #define SQUARE_SPEED 120.0f    // pixels per second
//      #define MAX_DT       0.1f      // longest frame step, in seconds
//      #define PALETTE_SIZE 4         // how many colours SPACE cycles through
//
//      extern float square_x, square_y;   // top-left corner of the square, in pixels
//
//      double   seconds_between(struct timespec start, struct timespec end);
//      float    delta_time(struct timespec now);
//      int      input_axis(bool minus, bool plus);
//      bool     key_pressed_edge(Key key, bool down_now);
//      void     square_update(float dt, int dx, int dy);
//      uint32_t palette_color(int index);
//
//  ---------------------------------------------------------------------------------
//  STEP 2: create lessons/game.c with STUBS, and watch the tests fail
//  ---------------------------------------------------------------------------------
//
//  A STUB is a function body that does nothing useful yet but compiles: it returns 0,
//  0.0, false, or nothing. Writing stubs first lets you build and test one function at a
//  time.
//
//  game.c starts with  #include "game.h"  and  #include "draw.h"  (for WIDTH and HEIGHT),
//  then defines the two globals (section B: they start at 150 and 90, so the square
//  begins near the middle), then one stub per prototype. Example of a stub:
//
//      int input_axis(bool minus, bool plus) {
//          (void)minus; (void)plus;     // "unused on purpose": stops -Wunused-parameter
//          return 0;
//      }
//
//  Check:  make test
//    The first line now says "You're at M2" (make noticed delta_time in your header) and
//    it runs tests/m1/test_draw.c (M1) and tests/m2/test_game.c. Most M2 checks FAIL. A few
//    say ok by accident ("first call is 0", "held", "release", ...): a stub that always
//    says 0 or false is right in those cases.
//    If you get a compile error instead, compare the line it names with Step 1.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: seconds_between
//  ---------------------------------------------------------------------------------
//
//    What it must do: the time from `start` to `end`, in seconds, as a double.
//      { 100, 0 } -> { 100, 250000000 }  is 0.25
//      { 1, 500000000 } -> { 2, 0 }       is 0.5   (the nanoseconds go negative: fine)
//
//    How to approach it:
//      1. On paper, do the second example: seconds part? nanoseconds part? total?
//      2. Subtract the seconds, and separately the nanoseconds, while they are still
//         whole numbers. Convert to double only AFTER subtracting (lesson m2_4, section 2:
//         tv_sec is about 1.7 billion, too big for a float to hold exactly).
//      3. Combine: seconds + nanoseconds / one billion. Mind the int-division trap.
//
//    Check: make test -> the three seconds_between checks are ok.
//           If only "large tv_sec" fails, you converted before subtracting.
//           If "0.25 s" fails with 0, you divided two ints.
//
//    HINT 1 (only read if stuck): two subtractions, then combine. A negative nanosecond
//           part is fine: 1 + (-0.5) = 0.5.
//    HINT 2: double secs = (double)(end.tv_sec - start.tv_sec);
//            and the same shape for the nanoseconds.
//    HINT 3: return secs + nanos / 1000000000.0;   (the .0 makes it a double division)
//
//  ---------------------------------------------------------------------------------
//  STEP 4: delta_time
//  ---------------------------------------------------------------------------------
//
//    What it must do: return the seconds since the PREVIOUS call, as a float.
//      - The very first call returns 0 (there is no previous frame).
//      - More than MAX_DT (e.g. you paused the program in a debugger for 2 s) -> MAX_DT,
//        so the square doesn't jump across the screen.
//      - Less than 0 (the clock was set back) -> 0, never negative.
//
//    How to approach it:
//      1. What must survive from one call to the next? (two things: the previous time,
//         and whether there has been a call before)
//      2. First call: remember `now`, return 0.
//      3. Later calls: compute with seconds_between, remember `now`, clamp, return.
//
//    Check: make test -> the four delta_time checks are ok. The test calls delta_time in
//           a fixed order ({10,0}, {10,0.016}, {12,0.016}, {11,0}): write that sequence on
//           paper and say what each call returns.
//
//    HINT 1: lesson m2_3, section 3: static locals.
//    HINT 2: static struct timespec last;
//            static bool started = false;
//            if (!started) { ... return 0.0f; }
//    HINT 3: dt = seconds_between(last, now); last = now;
//            if dt < 0 -> 0;  if dt > MAX_DT -> MAX_DT;  return (float)dt;
//
//  ---------------------------------------------------------------------------------
//  STEP 5: input_axis
//  ---------------------------------------------------------------------------------
//
//    What it must do: turn two keys into one direction. `minus` held -> -1, `plus` held
//    -> +1, both or neither -> 0. (A and D give the x direction: input_axis(A, D).)
//
//    How to approach it: write the 4-row table (minus, plus -> result) on paper first.
//
//    Check: the four input_axis checks are ok.
//
//    HINT 1: plus counts +1, minus counts -1, and they can cancel out.
//    HINT 2: int value = 0;  if (plus) { ... }
//    HINT 3: start at 0, add 1 if plus, subtract 1 if minus, return it.
//
//  ---------------------------------------------------------------------------------
//  STEP 6: key_pressed_edge
//  ---------------------------------------------------------------------------------
//
//    What it must do: true ONLY on the frame where `key` goes from up to down (Part 1 D).
//    Each key has its own memory: pressing M must not disturb SPACE's memory.
//
//    How to approach it:
//      1. Table on paper: (was down, is down now) -> result, for all 4 combinations.
//      2. One memory slot per key: KEY_COUNT of them. Key values are 0, 1, 2, ... so a
//         key can be used as an array index.
//      3. Work out the result BEFORE you overwrite the memory.
//
//    Check: the five key_pressed_edge checks are ok.
//
//    HINT 1: lesson m2_3, warm-up 3 (`changed`), but one memory per key.
//    HINT 2: static bool was_down[KEY_COUNT];    (static: starts all false, survives calls)
//    HINT 3: result = down_now and not was_down[key]; store down_now in was_down[key];
//            return result.
//
//  ---------------------------------------------------------------------------------
//  STEP 7: square_update
//  ---------------------------------------------------------------------------------
//
//    What it must do: move the square by dx and dy (each -1, 0 or +1) at SQUARE_SPEED
//    pixels per second for dt seconds, then keep it fully on screen: x from 0 to
//    WIDTH - SQUARE_SIZE (300), y from 0 to HEIGHT - SQUARE_SIZE (180).
//
//    How to approach it:
//      1. pixels per second * seconds = pixels. Which variables give each part?
//      2. Move x, move y.
//      3. Clamp each: too small -> the lowest value, too big -> the highest value. The
//         tests want EXACTLY 300 at the right edge, not 300.3.
//
//    Check: the seven square_update checks are ok, including both "120 px" checks (the
//           same distance with 60 small steps and 30 bigger ones: frame-rate independence).
//
//    HINT 1: dx is -1, 0 or +1, so dx * speed is -120, 0 or +120 pixels per second.
//    HINT 2: one clamp with a ternary (lesson m2_2):
//                square_x = square_x < 0 ? 0 : square_x;
//    HINT 3: x += dx * SQUARE_SPEED * dt;  the same for y;
//            then clamp x and y at the low end; then at the high end.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: palette_color
//  ---------------------------------------------------------------------------------
//
//    What it must do: 0 white, 1 yellow, 2 cyan, 3 green, anything else magenta.
//
//    How to approach it: list the five colours as 0x00RRGGBB numbers on paper (the M1
//    hex section in draw.c shows how to read them).
//
//    Check: make test -> "all checks passed" for both test programs, no sanitizer report.
//
//    HINT 1: like day_name in lesson m2_2.
//    HINT 2: switch (index) { case 0: return ...; ... default: return ...; }
//    HINT 3: the five hex values are in the names of the checks in tests/m2/test_game.c.
//
//  ---------------------------------------------------------------------------------
//  STEP 9: the game loop in main.c
//  ---------------------------------------------------------------------------------
//
//    What it must do: replace M1's loop in main() (keep window_open and return 0) with
//    the loop from Part 1 C:
//      - before the loop: #include "game.h" and <stdio.h> at the top of the file, and
//        two locals:  int color_index = 0;  long frame = 0;
//      - the loop is a do { ... } while (window_frame(pixels));
//      - inside, in this order: Escape -> break; read the clock and get dt; dx from A/D,
//        dy from W/S; SPACE pressed this frame -> next colour (wrap around after the
//        last); square_update; clear(0); draw the square in its colour; every 60th frame
//        print the debug line; frame++.
//      - the debug line, exactly:
//        printf("frame %5ld  dt %.4f  x %6.1f  y %6.1f  color %06X\n",
//               frame, dt, square_x, square_y, (unsigned)palette_color(color_index));
//
//    How to approach it:
//      1. Write the loop shell first (do/while + Escape), make run: a black window that
//         quits on Escape.
//      2. Add the clock and the debug line: make run shows "dt 0.0167" once a second.
//      3. Add the keys and the update, then the drawing.
//
//    Check (the MOVEMENT CHECK for this milestone): make run
//      - WASD moves the white square. W is up (y gets smaller: y grows DOWN the screen).
//      - Holding D for about one second moves it about 120 px, a bit over a third of the
//        window, and it stops flush against the right edge.
//      - SPACE changes the colour ONCE per press, however long you hold it.
//      - One debug line per second; dt is about 0.0167.
//      - Escape quits; then  echo $?  prints 0.
//
//    HINT 1: the body of M1's loop moves inside do { }; the drawing changes.
//    HINT 2: struct timespec now;
//            timespec_get(&now, TIME_UTC);
//            float dt = delta_time(now);
//    HINT 3: dx = input_axis(A down, D down);  dy = input_axis(W down, S down);
//            if key_pressed_edge(KEY_SPACE, SPACE down): color_index = (color_index + 1) % PALETTE_SIZE
//            square_update(dt, dx, dy); clear(0);
//            fill_rect((int)square_x, (int)square_y, SQUARE_SIZE, SQUARE_SIZE, palette_color(color_index));
//            if frame % 60 == 0: printf(...);   frame++;
//
//  ---------------------------------------------------------------------------------
//  STEP 10: prove frame-rate independence with fake lag
//  ---------------------------------------------------------------------------------
//
//    What it must do: a function in main.c,  static void fake_lag(void),  that does
//    nothing normally, but when the program is started as  FAKE_LAG=1 make run  it wastes
//    30 milliseconds every frame (a pretend slow computer). Call it once per frame, after
//    drawing.
//
//    How to approach it:
//      1. getenv("FAKE_LAG") (from <stdlib.h>) returns NULL when the variable isn't set:
//         then return at once. (NULL is "no address"; M5 explains it. For now: compare
//         with == NULL.)
//      2. Otherwise read the clock, then keep reading it in a loop until 0.030 s have
//         passed. You already wrote the function that tells you how much time passed.
//
//    Check: FAKE_LAG=1 make run
//      - the debug line shows dt around 0.03 to 0.05 and the motion looks choppier,
//      - but holding D for one second STILL moves the square about 120 px.
//
//    HINT 1: "keep doing X until a condition" is a do/while (lesson m2_3).
//    HINT 2: struct timespec start, now;  timespec_get(&start, TIME_UTC);  do { ... } while (...);
//    HINT 3: the loop body reads the clock into `now`; the condition is
//            seconds_between(start, now) < 0.030.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test     -> both programs say "all checks passed"
//    make run      -> the movement check of Step 9
//    FAKE_LAG=1 make run  -> Step 10
//    Then tell Claude in the chat: you'll get a review and these questions.
//
//  CHECK YOURSELF
//    1. Why does delta_time need static variables, and what would happen to the square if
//       `last` were a normal local variable?
//    2. What does (int)-0.5f give, and why is that a problem for a square at x = -0.5?
// =====================================================================================
