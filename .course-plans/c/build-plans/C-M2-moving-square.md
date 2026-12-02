# M2 "A Square You Move with WASD": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffolding, failing tests, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows Python but **no C syntax yet**: every new piece of syntax is explained and typed once in a lesson
> program before it is needed in the game. Hints are graded and never give the full solution.

**Goal:** A white square the student steers with WASD, moving at 120 pixels per second on any computer (delta time),
with SPACE cycling its colour and a debug line printed once per second.

**Architecture:** New module `lessons/game.c` + `lessons/game.h` holds all game logic as small, pure functions that
`tests/test_game.c` can call without a window. `lessons/main.c` holds the game loop: read the clock with
`timespec_get`, read keys, update, draw with M1's `clear`/`fill_rect`, show with `window_frame`. `game.c` is split
into modules by the student in M4.

**Tech Stack:** C17, Apple clang (CLT 26.6, SDK 26.5), make, `<time.h>` `timespec_get`, Cocoa (in `window.c` only).

**Spec:** `course-plans/1-c-course.md` (milestone M2)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build is a debug build: `-g -O0 -fsanitize=address,undefined` (from this milestone also `-fno-common`, see Task 1).
- Folder layout: `raycast/lessons/` holds all code, lesson programs and assets; `raycast/tests/` holds test programs;
  `raycast/Makefile`; build output in hidden `raycast/.build/`. Paths below are relative to `raycast/`.
- Lessons are comments in code: numbered lesson programs `lessons/mN_k_<topic>.c` (`make mN_k_<topic>` builds and runs
  one) plus comments above each `TODO(you)`. No markdown lesson files.
- No git: no commit steps.
- **Movement rule:** from M2 on, the milestone ends with something steered by the keyboard. A step that breaks movement is not finished.
- **Student knows no C syntax:** each lesson explains syntax with a Python side-by-side, a runnable worked example that is
  similar to but not the exercise, and the common mistakes with their exact clang/sanitizer messages. M2 is explanation-heavy.

## Review Focus

1. **Nanosecond borrow and precision in `seconds_between`**: `{1, 500000000}` → `{2, 0}` is 0.5 s (negative nanosecond difference); with `tv_sec` near 1.7 billion, converting to `float` before subtracting loses whole seconds. Pinned in Task 2 (`borrow`, `large tv_sec`).
2. **Integer division by 1000000000** (`tv_nsec / 1000000000` is 0): pinned by `0.25 s` check.
3. **First frame and huge gaps**: the first `delta_time` call returns 0; a 2-second gap (paused in lldb) is clamped to `MAX_DT` 0.1; a clock that steps backwards gives 0, never negative. Pinned in Task 2.
4. **Frame-rate independence and edges**: 60 steps of 1/60 s and 30 steps of 1/30 s both move 120 px (±0.01); the square stops exactly at `x = 300` / `y = 180` and never goes below 0. Pinned in Task 2; frame independence also checked by eye with `FAKE_LAG=1`.
5. **Key edges**: holding SPACE changes the colour once, not 60 times a second, and each key has its own memory. Pinned in Task 2 (`key_pressed_edge` sequence).

## Basics covered (student practice)

| C basic (spec M2) | Where the student types it |
|---|---|
| The game loop | Task 4 Step 8: `main.c` loop |
| `if`/`else` | `delta_time`, `square_update` (Task 4 Steps 3, 6) |
| `switch` | m2_2 warm-up 1; `palette_color` (Step 7) |
| `do`/`while` | m2_3 warm-up 2; the game loop in `main.c` (Step 8) |
| ternary `?:` | m2_2 warm-up 2; clamping in `square_update` (Step 6) |
| `bool` | m2_2 warm-up 3; `input_axis`, `key_pressed_edge` (Steps 4, 5) |
| `float` vs `int`, integer division, casts | m2_1 warm-ups 1–3; `seconds_between` (Step 2), `(int)square_x` in Step 8 |
| `time.h` and delta time | m2_4 warm-up 1; `seconds_between`, `delta_time`, `timespec_get` in Step 8 |
| `printf` formats for debugging | m2_4 warm-ups 2–3; debug line in Step 8 |
| `static` local variables | m2_3 warm-ups 1, 3; `delta_time`, `key_pressed_edge` (Steps 3, 5) |

---

### Task 1: Makefile and module scaffold

**Files:**
- Modify: `Makefile`
- Create: `lessons/game.h`, `lessons/game.c` (stubs with `TODO(you)` blocks, written in Task 3)
- Modify: `lessons/main.c` (skeleton around the student's loop)

**Interfaces:**
- Consumes (M1): `WIDTH`, `HEIGHT`, `pixels`, `rgb`, `clear`, `fill_rect` (`draw.h`); `window_open`, `window_frame`, `window_key_down`, `Key`, `KEY_COUNT` (`window.h`).
- Produces (`game.h`):
  ```c
  #define SQUARE_SIZE  20        // pixels
  #define SQUARE_SPEED 120.0f    // pixels per second
  #define MAX_DT       0.1f      // longest frame step, in seconds
  #define PALETTE_SIZE 4
  extern float square_x, square_y;   // top-left corner in pixels; start at (150, 90)
  double   seconds_between(struct timespec start, struct timespec end);  // TODO(you)
  float    delta_time(struct timespec now);          // TODO(you): seconds since the previous call, 0..MAX_DT
  int      input_axis(bool minus, bool plus);        // TODO(you): -1, 0 or +1
  bool     key_pressed_edge(Key key, bool down_now); // TODO(you): true only on the frame `key` goes down
  void     square_update(float dt, int dx, int dy);  // TODO(you): move and clamp to the screen
  uint32_t palette_color(int index);                 // TODO(you): switch over 0..3, default magenta
  ```

- [ ] **Step 1: Add `-fno-common` to `CFLAGS`.** Reason (write it as a Makefile comment): Apple clang puts a global like `uint32_t pixels[...]` without an initialiser in a "common" block that AddressSanitizer does not guard, so a pointer running off the end of `pixels` (M6) would go unreported; `-fno-common` also turns "a variable defined in a header" into a clear `duplicate symbol` link error (M4).
- [ ] **Step 2: Add `game` to `GAME := main draw game window`, a `TESTS := test_draw test_game` list, and make `make test` build and run every test**, continuing after a failure and exiting non-zero if any failed: `@failed=0; for t in $^; do ./$$t || failed=1; done; exit $$failed`. Add the link rule `$(BUILD)/test_game: $(BUILD)/test_game.o $(BUILD)/game.o`.
- [ ] **Step 3: Write `game.h`** exactly as above, with `#include <stdbool.h> <stdint.h> <time.h>` and `"window.h"` (for `Key`), an include guard, and a plain-English comment on each line. `game.c` defines `float square_x = 150.0f, square_y = 90.0f;` and stub bodies returning `0`/`0.0`/`false`/nothing.
- [ ] **Step 4: Write the `main.c` skeleton:** open the window; a provided `static void fake_lag(void)` that, when `getenv("FAKE_LAG")` is set, busy-waits 30 ms using `timespec_get` (so the student can watch frame-rate independence); local variables `int color_index = 0; long frame = 0;`; then a `TODO(you)` block where the loop goes; `return 0;`.
- [ ] **Step 5: Run `make run`.** Expected: builds with no warnings; a black window (the loop isn't written) — the skeleton calls `window_frame(pixels)` once in a placeholder `while` loop the student replaces, so Escape/close still quit with code 0.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_game.c`

**Interfaces:**
- Consumes: everything in `game.h`.

- [ ] **Step 1: Write `tests/test_game.c`** with the same `check(name, condition)` helper as `test_draw.c` plus `near(a, b, eps)`. Exit code = number of failures. Checks, in this order (order matters: `delta_time` and `key_pressed_edge` remember earlier calls):
  - `seconds_between`: `{100,0}→{100,250000000}` is `0.25` (±1e-9) "0.25 s"; `{1,500000000}→{2,0}` is `0.5` "borrow"; `{1700000000,999999999}→{1700000001,16666666}` is `0.016666667` (±1e-6) "large tv_sec".
  - `delta_time`: first call `{10,0}` → `0` "first call is 0"; `{10,16000000}` → `0.016` (±1e-6); `{12,16000000}` → `0.1` "clamped to MAX_DT"; `{11,0}` → `0` "clock went backwards".
  - `input_axis`: `(false,false)`→0, `(true,false)`→-1, `(false,true)`→1, `(true,true)`→0.
  - `key_pressed_edge`: `(KEY_SPACE,true)`→true "press"; `(KEY_SPACE,true)`→false "held"; `(KEY_M,true)`→true "other key independent"; `(KEY_SPACE,false)`→false "release"; `(KEY_SPACE,true)`→true "press again".
  - `square_update`: from (100,100), `(0.5, 1, 0)` → x 160, y 100; `(0.25, 0, -1)` → y 70; frame independence: x=0, 60× `(1/60.0f,1,0)` and separately x=0, 30× `(1/30.0f,1,0)` both give 120 (±0.01); clamp: x=290 then `(0.1,1,0)` → exactly 300; x=5 then `(0.1,-1,0)` → exactly 0; y=175 then `(0.1,0,1)` → exactly 180.
  - `palette_color`: 0→`0xFFFFFF`, 1→`0xFFFF00`, 2→`0x00FFFF`, 3→`0x00FF00`, 4→`0xFF00FF`, -1→`0xFF00FF`.
- [ ] **Step 2: Run `make test`.** Expected: no warnings; `test_draw` all ok (M1 done). In `test_game` everything FAILs except the checks the stubs satisfy by accident: "first call is 0", "clock went backwards", `input_axis` (false,false) and (true,true), "held", "release". The last line says `N check(s) failed` and `make` reports an error.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m2_1_numbers.c`, `lessons/m2_2_choices.c`, `lessons/m2_3_loops_and_memory.c`, `lessons/m2_4_time_and_printf.c`
- Modify: `lessons/game.c`, `lessons/main.c` (comment blocks above each `TODO(you)`), `lessons/00_READ_ME_FIRST.c` ("WHERE YOU ARE": M2 now, list the four lessons)

Each lesson program follows M1's layout: a header comment (title, `Run it: make m2_k_...`), numbered explanation sections with Python side-by-side, a "THE CODE" part with runnable worked examples, a "Your turn" part with `TODO(you)` warm-ups, and the full expected output at the bottom. Every program must build with zero warnings before the warm-ups are done.

- [ ] **Step 1: `m2_1_numbers.c` — `float` vs `int`, integer division, casts.**
  - Explains: `float`/`double` vs Python's one float type; the `f` suffix (`0.1f`); mixed `int`/`float` arithmetic (the int is converted); `(int)` cuts towards zero (`(int)-2.7f` is -2, not -3); `(float)a / b` vs `(float)(a / b)`; `printf` `%f`, `%.2f`; why positions are `float` but pixels are `int`.
  - Worked examples: `average_int_vs_float` (`(1+2+2)/3` → 1 vs 1.67), `small_steps_vs_one_big` (60 × 2.0f vs 120.0f), `truncate_demo` (2.7 → 2, -2.7 → -2).
  - Mistakes + exact messages: `int x = 2.7;` → `warning: implicit conversion from 'double' to 'int' changes value from 2.7 to 2 [-Wliteral-conversion]`; `printf("%d\n", v)` with a float → `warning: format specifies type 'int' but the argument has type 'float' [-Wformat]`; `printf("%f\n", 3)` → `warning: format specifies type 'double' but the argument has type 'int' [-Wformat]`; `1 / 60` is silently 0.
  - Warm-ups (expected output): (1) Celsius 0, 37, 100 → Fahrenheit with `%.1f`: `32.0`, `98.6`, `212.0`; (2) average of `{3, 4, 4}`: `int average: 3` and `float average: 3.67`; (3) add `0.1f` ten times and print with `%.7f`: `1.0000001` (and one sentence on why).
- [ ] **Step 2: `m2_2_choices.c` — `bool`, `else if` chains, `switch`, ternary.**
  - Explains: `#include <stdbool.h>`, `true`/`false`, printing a bool with `%d` or a ternary; `switch`/`case`/`break`/`default` vs Python `match` and `if/elif`; fall-through when `break` is missing (silent!); `cond ? a : b` vs Python `a if cond else b`; `return` inside a case needs no `break`.
  - Worked examples: `day_name(int d)` (switch returning text), `sign_word(int n)` (ternary chain), `is_weekend(int d)` (bool).
  - Mistakes: missing `break` (no message; the example prints two lines); `case k:` with a variable → `error: expression is not an integer constant expression`; two `case 1:` → `error: duplicate case value '1'`; `int y = 2;` right after `case 1:` → `warning: label followed by a declaration is a C23 extension [-Wc23-extensions]` (fix: wrap the case in `{ }`); `bool` without the include → `error: unknown type name 'bool'`.
  - Warm-ups: (1) `switch` printing `one`, `two`, `three` for 1..3 and `many` otherwise, called with 1, 3, 7; (2) `int clamp_to_10(int v)` with a ternary: 5 → `5`, 15 → `10`; (3) `bool in_range(int v, int lo, int hi)` printed as `yes`/`no` for (5,0,9) and (12,0,9).
- [ ] **Step 3: `m2_3_loops_and_memory.c` — `do`/`while`, scope, `static` locals.**
  - Explains: `do { } while (cond);` runs the body at least once (Python: `while True: ... if not cond: break`); block scope `{ }`; a `static` local keeps its value between calls (Python: a module-level variable or a function attribute), starts at 0 unless given a value, is set up once.
  - Worked examples: `next_ticket()` (static counter returning 1, 2, 3), `digits_backwards(int n)` with `do`/`while` (works for 0, a `while` loop prints nothing), `calls_without_static()` (a normal local resets: prints 1, 1, 1).
  - Mistakes: `} while (x > 0)` without `;` → `error: expected ';' after do/while statement`; using an uninitialised local → `warning: variable 'k' is uninitialized when used here [-Wuninitialized]`; using a variable outside its `{ }` → `error: use of undeclared identifier 'inner'`.
  - Warm-ups: (1) `int next_id(void)` with a static counter; three calls print `1 2 3`; (2) `do`/`while` printing the digits of 4096 from the right: `6 9 0 4`, and of 0: `0`; (3) `bool changed(int value)` with a static `last` (starts 0): values 1,1,2,2,3 print `yes no yes no yes` (this is the key-edge idea used in `key_pressed_edge`).
- [ ] **Step 4: `m2_4_time_and_printf.c` — `time.h`, `struct timespec`, delta time, `printf` formats.**
  - Explains: `struct timespec` as a record with two fields read with `.` (structs are written in M3); `timespec_get(&now, TIME_UTC)` fills it (`&` = "here is where to write the answer", explained in M5); why not `clock()` (CPU time, stops while the program waits); delta time: `position += speed * dt`; a `printf` format table: `%d %ld %u %x %X %08X %f %.3f %6.1f %5d %-6s %zu %%`, and casting `tv_sec` with `(long)` for `%ld`.
  - Worked examples: `elapsed_fixed()` (two hand-made timespecs → `1.750`), `measure_loop()` (times 50 million additions; output varies, the comment says so), `format_table()`.
  - Mistakes: missing `#include <time.h>` → `error: variable has incomplete type 'struct timespec'`; `printf("%d", ts.tv_sec)` → `warning: format specifies type 'int' but the argument has type '__darwin_time_t' (aka 'long') [-Wformat]`; `printf("%d %d\n", 3)` → `warning: more '%' conversions than data arguments [-Wformat-insufficient-args]`; `tv_nsec / 1000000000` → 0 with no message.
  - Warm-ups: (1) seconds between `{5, 250000000}` and `{7, 0}` printed with `%.3f`: `1.750`; (2) a 3-row table with `printf("%-6s|%5d|%8.2f\n", ...)`, expected text given; (3) 255 as `%d %x %X %08X`: `255 ff FF 000000FF`.
- [ ] **Step 5: Write the comment block above each `TODO(you)`** in `game.c`/`main.c`, M1 style: what it must do, "How to approach it" steps, the `make test` check, then `HINT 1/2/3 (only read if stuck)`:
  - `seconds_between` — Approach: on paper do `{1,500000000}→{2,0}`; subtract seconds and nanoseconds separately; convert to `double` only after subtracting. H1: two subtractions, then combine; a negative nanosecond part is fine. H2: `double secs = (double)(end.tv_sec - start.tv_sec);` and the same shape for nanoseconds. H3: `return secs + nanos / 1000000000.0;` (note the `.0`).
  - `delta_time` — Approach: what must survive between calls (the previous time, whether this is the first call)? First call returns 0; then compute, remember `now`, clamp. H1: lesson m2_3's `static`. H2: `static struct timespec last; static bool started = false;` then `if (!started) { ... return 0.0f; }`. H3: dt = seconds_between(last, now); last = now; if dt < 0 → 0; if dt > MAX_DT → MAX_DT; return (float)dt.
  - `input_axis` — Approach: write the 4-row table on paper. H1: plus counts +1, minus counts -1. H2: `int value = 0; if (plus) { ... }`. H3: start at 0, add 1 if plus, subtract 1 if minus.
  - `key_pressed_edge` — Approach: table of (was down, is down) → result; you need one memory slot per key. H1: lesson m2_3 warm-up 3, one per key. H2: `static bool was_down[KEY_COUNT];` and `bool result = ...;`. H3: result = down_now and not was_down[key]; store down_now; return result.
  - `square_update` — Approach: pixels/second × seconds = pixels; move x, then y; then clamp each to 0 … WIDTH − SQUARE_SIZE. H1: `dx` is -1, 0 or +1. H2: `square_x = square_x < 0 ? 0 : square_x;`. H3: x += dx·speed·dt; y likewise; clamp low; clamp high.
  - `palette_color` — Approach: list the 4 colours and the default. H1: like `day_name` in m2_2. H2: `switch (index) { case 0: return ...; default: return ...; }`. H3: the five hex values from the test file's names.
  - `main.c` loop — Approach: order of one frame: read time → dt → read keys → update → draw → show; it is a `do`/`while` ending in `while (window_frame(pixels))`; Escape uses `break`. Debug line every 60 frames, format given exactly: `printf("frame %5ld  dt %.4f  x %6.1f  y %6.1f  color %06X\n", frame, dt, square_x, square_y, (unsigned)color);`. H1: the body of M1's loop moves inside `do { }`. H2: `struct timespec now; timespec_get(&now, TIME_UTC); float dt = delta_time(now);`. H3: dx = input_axis(A down, D down); dy = input_axis(W down, S down); if key_pressed_edge(SPACE…) color_index = (color_index + 1) % PALETTE_SIZE; square_update; clear(0); fill_rect((int)square_x, (int)square_y, SQUARE_SIZE, SQUARE_SIZE, palette_color(color_index)); fake_lag(); if frame % 60 == 0 printf(...); frame++.
- [ ] **Step 6: Run every lesson program** (`make m2_1_numbers` … `make m2_4_time_and_printf`). Expected: each builds with no warnings and prints the worked-example lines; warm-up lines are missing until the student writes them.

### Task 4 (student): Warm-ups, then the moving square

**Files:**
- Modify: `lessons/m2_1_numbers.c` … `lessons/m2_4_time_and_printf.c` (warm-up TODOs only)
- Modify: `lessons/game.c` (six `TODO(you)` bodies), `lessons/main.c` (the loop)

- [ ] **Step 1 (warm-up):** Read and run m2_1 → m2_4 in order; do each file's warm-ups until its output matches the expected output at the bottom. Break one mistake per file on purpose and read the message.
- [ ] **Step 2:** Write `seconds_between`. Run `make test`: the three `seconds_between` checks pass.
- [ ] **Step 3:** Write `delta_time`. Run `make test`: all four `delta_time` checks pass.
- [ ] **Step 4:** Write `input_axis`. Run `make test`: four `input_axis` checks pass.
- [ ] **Step 5:** Write `key_pressed_edge`. Run `make test`: all five edge checks pass.
- [ ] **Step 6:** Write `square_update`. Run `make test`: movement, frame-independence and clamp checks pass.
- [ ] **Step 7:** Write `palette_color`. Run `make test`: `all checks passed` for both test programs, no sanitizer report.
- [ ] **Step 8:** Write the game loop in `main.c`. Run `make run`. **Movement check:** WASD moves the white square; holding D for about one second moves it about 120 px (a bit over a third of the window) and it stops flush at the right edge; SPACE changes colour once per press; the terminal prints a `frame … dt 0.0167 …` line once per second; Escape quits and `echo $?` prints 0.
- [ ] **Step 9:** Run `FAKE_LAG=1 make run`. Expected: the debug line shows `dt` around `0.03`–`0.05`, the motion looks choppier, but holding D for one second still moves the square about 120 px.
- [ ] **Step 10:** Agent review: integer vs float division, where casts happen, `static` state and why tests must call in order, `do`/`while` vs `while`, printf formats matching types. Check-in questions: (1) "Why does `delta_time` need `static` variables, and what would happen to the square if `last` were a normal local?" (2) "What does `(int)-0.5f` give, and why is that a problem for a square at x = -0.5?"
