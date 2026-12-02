# M4 "The Code Split into Modules": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile hooks, the re-homed tests, lesson programs and the comments that guide the split), then reviews.
> The student knows only the C from M1–M3: headers, linking and the preprocessor are explained and typed in lesson
> programs first. Hints are graded and never give the full solution.

**Goal:** The student splits `game.c` into modules `input`, `map`, `player`, `render` (+ a header-only `vec2.h`), writing
every header with include guards, and edits the Makefile so the game and one test program per module link. The game
plays exactly as in M3, plus an optional grid overlay switched on with `#if`.

**Architecture:** One `.c`/`.h` pair per job. Headers hold declarations (types, `#define`s, prototypes, `extern`
globals); `.c` files hold definitions. The globals `map` (in `map.c`) and `player` (in `player.c`) are declared
`extern` in their headers; M5 replaces them with pointers. Private helpers are `static`. `game.c`/`game.h` are deleted.

**Tech Stack:** C17, Apple clang, GNU make 3.81 (macOS), `nm`, `clang -E`.

**Spec:** `course-plans/1-c-course.md` (milestone M4)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`.
- Layout: code, lesson programs and assets in `raycast/lessons/`; tests in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** a refactor must not change how the game plays; the map stays walkable and walls block after every step.
- **Student knows no C syntax** beyond M1–M3: Python side-by-side, runnable worked example (similar, not the exercise), exact messages. M4 is explanation-heavy.

## Review Focus

1. **Macro parentheses**: `DEG_TO_RAD(90.0f + 90.0f)` must equal π and `1.0f / DEG_TO_RAD(180.0f)` must equal 1/π (±1e-5). Pinned in `tests/test_vec2.c`.
2. **Include guards on every header**: `tests/test_headers.c` includes each header twice and must compile. Pinned.
3. **Each global defined exactly once**: `Map map;` only in `map.c`, `Player player;` only in `player.c`, headers say `extern`. Pinned by `test_render` linking (it uses both) and by the duplicate-symbol experiment in Task 4.
4. **Private helpers stay private**: `tile_from_char` is `static`; `make check-modules` fails if `nm` shows it as exported (`T`). Pinned in Task 1.
5. **Only `map.c` touches `tiles[`**: everyone else calls `map_get` (M8 turns `tiles` into heap memory). `make check-modules` greps for it. Pinned in Task 1. Also: every M2/M3 check still passes in its new test program.

## Basics covered (student practice)

| C basic (spec M4) | Where the student types it |
|---|---|
| Header files, include guards | m4_1 warm-up 1; the five headers (Task 4 Steps 2–6) |
| Declarations vs definitions | m4_1 warm-up 2; prototypes in headers vs bodies in `.c` (Steps 2–6) |
| `static` and `extern` linkage | m4_2 warm-ups 2–3; `extern Map map;`/`Map map;`, `static int tile_from_char` (Steps 3, 4) |
| Preprocessor: `#include`, macros, `#if` | m4_3 warm-ups 1–3; `PI`, `DEG_TO_RAD` in `vec2.h` (Step 2), `#if SHOW_GRID` (Step 6) |
| Makefile dependencies | m4_4 warm-ups 1–2; `GAME` list and per-test link lines (Step 7) |
| How the linker joins `.o` files | m4_2 warm-ups 1–2; duplicate/undefined-symbol experiments (Step 8) |

---

### Task 1: Makefile hooks and checks

**Files:**
- Modify: `Makefile`

- [ ] **Step 1: Add hooks the lessons need:** `EXTRA_CFLAGS ?=` appended to `CFLAGS` (for `-DSHOW_GRID=1`, `-DVERBOSE=1`); per-lesson extra sources `LESSON_EXTRA_m4_1_headers :=` (none) and `LESSON_EXTRA_m4_2_linking := lessons/x4_counter.c`, used by the lesson rule as `$(CC) $(CFLAGS) lessons/$@.c $(LESSON_EXTRA_$@) -o $(BUILD)/$@`.
- [ ] **Step 2: Mark the two student sections** with `TODO(you)` comments: the `GAME :=` line, and a block "test programs and the object files each one links", currently holding only `test_draw`. Keep `TESTS := test_draw test_headers test_input test_map test_player test_render test_vec2` and the `make test` loop from M2.
- [ ] **Step 3: Add `make check-modules`:** (a) `nm $(BUILD)/map.o | grep -q ' t _tile_from_char'` must succeed and `nm $(BUILD)/map.o | grep -q ' T _tile_from_char'` must fail; (b) `grep -n 'tiles\[' lessons/*.c | grep -v '^lessons/map.c'` must print nothing. It prints `modules ok` on success and names the failing rule otherwise.
- [ ] **Step 4: Run `make test`.** Expected now (before the split): it fails to compile `tests/test_input.c` etc. — see Task 2.

### Task 2: Re-home the tests

**Files:**
- Create: `tests/test_input.c`, `tests/test_map.c`, `tests/test_player.c`, `tests/test_render.c`, `tests/test_vec2.c`, `tests/test_headers.c`
- Delete: `tests/test_game.c` (its checks move, unchanged)

**Interfaces (the headers the student will write; tests include them by these names):**
- `vec2.h`: `typedef struct { float x, y; } Vec2;` `#define PI 3.14159265f` `#define DEG_TO_RAD(deg) …` (student)
- `input.h`: `MAX_DT`, `seconds_between`, `delta_time`, `input_axis`, `key_pressed_edge` (signatures as M2)
- `map.h`: `MAP_W`, `MAP_H`, `Tile`, `MapError`, `Map`, `extern Map map;`, `text_length`, `map_load_text`, `map_get`, `map_is_wall` (signatures as M3)
- `player.h`: `MOVE_SPEED`, `TURN_SPEED`, `Player`, `PlayerInput`, `extern Player player;`, `player_update` (as M3)
- `render.h`: `TILE_PX`, `COLOR_WALL`, `COLOR_FLOOR`, `PALETTE_SIZE`, `#ifndef SHOW_GRID / #define SHOW_GRID 0 / #endif`, `#define COLOR_GRID 0x303030`, `palette_color`, `draw_map_topdown` (as M2/M3)

- [ ] **Step 1: Move every check from `test_game.c`** into the test program of the module that owns the function, keeping names and values. `test_render.c` keeps the `draw_map_topdown` checks (they use `map`, `player`, `clear`).
- [ ] **Step 2: New checks.** `test_vec2.c`: `DEG_TO_RAD(180.0f)` ≈ `PI`; `DEG_TO_RAD(90.0f + 90.0f)` ≈ `PI` "argument in parentheses"; `1.0f / DEG_TO_RAD(180.0f)` ≈ `1.0f / PI` "whole macro in parentheses"; `sizeof(Vec2) == 8`. `test_headers.c`: includes `vec2.h input.h map.h player.h render.h draw.h window.h`, each **twice**, and `main` prints `headers ok` and returns 0. `test_render.c` also: when built with `-DSHOW_GRID=1`, pixel (16, 40) is `COLOR_GRID` (guarded by `#if SHOW_GRID` in the test).
- [ ] **Step 3: Run `make test`.** Expected: `fatal error: 'input.h' file not found` (the split hasn't happened). This is the "fails first" state; every logic check is already known to pass with the student's M3 code.

### Task 3: Lesson programs and split guide

**Files:**
- Create: `lessons/m4_1_headers.c`, `lessons/x4_shapes.h`, `lessons/x4_noguard.h`, `lessons/m4_2_linking.c`, `lessons/x4_counter.c`, `lessons/x4_counter.h`, `lessons/m4_3_preprocessor.c`, `lessons/m4_4_makefiles.c`
- Modify: `lessons/game.c` (top comment: "the split guide"), `lessons/00_READ_ME_FIRST.c` (M4 now; the Makefile line becomes "you edit two marked parts of it from M4")

`x4_*` files are helpers for lessons; they don't match the `m<digit>_*` lesson pattern, so `make` never treats them as lesson programs.

- [ ] **Step 1: `m4_1_headers.c`** (with `x4_shapes.h`, `x4_noguard.h`).
  - Explains: `#include "file.h"` pastes the file in; Python `import` runs a module once, C has no such memory, so a header pasted twice defines things twice; include guards `#ifndef X_H / #define X_H / … / #endif`; what goes in a header (types, `#define`s, prototypes, `extern` declarations) and what doesn't (function bodies, variable definitions); `"…"` vs `<…>`; declaration (promise) vs definition (the thing itself).
  - Worked example: `x4_shapes.h` (guarded) declares `typedef struct { int w, h; } Rect;` and `int rect_area(Rect r);`; `m4_1_headers.c` includes it twice on purpose, defines `rect_area`, prints `area: 12`.
  - Mistakes: including an unguarded header twice → `error: typedef redefinition with different types ('struct Rect' vs 'struct Rect')`; a misspelt file name → `fatal error: 'x4_shape.h' file not found`; a prototype that doesn't match its definition → `error: conflicting types for 'rect_area'`.
  - Warm-ups: (1) `x4_noguard.h` is included twice at the top (commented out); uncomment it, read the error, add guards → it builds; (2) add the prototype `int rect_perimeter(Rect r);` to `x4_shapes.h`, define it in `m4_1_headers.c` → `perimeter: 14`.
- [ ] **Step 2: `m4_2_linking.c`** (with `x4_counter.c/.h`).
  - Explains: each `.c` compiles alone to a `.o` with a list of names it **defines** and names it **needs**; the linker matches them (draw it as a table); `extern int x;` = "x exists in some other file"; `static` on a function or global = "private to this file" (Python's leading `_`, but enforced); reading `nm`: `T` exported function, `t` private, `D`/`S` data, `U` needed from elsewhere.
  - Worked example: `x4_counter.c` defines `int counter_total = 0;`, `void counter_add(int n)` and a private helper `clamp_add`; `m4_2_linking.c` calls `counter_add` three times and prints `total: 7`. The comment shows the real `nm .build/m4_2_linking | grep counter` lines.
  - Mistakes: calling a function that is declared but never defined → `Undefined symbols for architecture arm64:` / `"_counter_reset", referenced from:` / `ld: symbol(s) not found for architecture arm64`; a variable defined in a header included by two `.c` files → `duplicate symbol '_counter_total' in:` / `ld: 1 duplicate symbols`; calling a `static` function from another file → the same `Undefined symbols` error.
  - Warm-ups: (1) add `void counter_reset(void)` (prototype in `x4_counter.h`, body in `x4_counter.c`) → `after reset: 0`; (2) make `clamp_add` `static`, check `nm .build/m4_2_linking | grep clamp_add` shows `t _clamp_add`, then try calling it from `m4_2_linking.c`, read the error, undo; (3) add `int counter_calls` (defined in `x4_counter.c`, `extern` in the header), increment it in `counter_add` → `calls: 3`.
- [ ] **Step 3: `m4_3_preprocessor.c`.**
  - Explains: the preprocessor runs before the compiler and only edits text; `#define` constants; function-like macros and why every use of a parameter and the whole body need parentheses; macros evaluate their argument as many times as it appears (`SQUARE(i++)`); `#if`/`#ifdef`/`#ifndef`/`#else`/`#endif`; giving a value from outside with `-D` (`make … EXTRA_CFLAGS=-DVERBOSE=1`); `clang -E` shows the result.
  - Worked examples: `SQUARE_BAD(x) x * x` vs `SQUARE(x) ((x) * (x))` on `1 + 2` (5 vs 9), `MIN(a, b)`, an `#if SHOW_STEPS` block.
  - Mistakes: `#define SQUARE (x) ((x) * (x))` (space before `(`) → `error: use of undeclared identifier 'x'`; `#define LIMIT 10;` used as `if (x < LIMIT)` → `error: unexpected ';' before ')'`, reported at the use, not at the `#define`; a missing `#endif` → `error: unterminated conditional directive`.
  - Warm-ups: (1) write `#define CUBE(x)` so `CUBE(1 + 1)` prints `8`; (2) an `#if VERBOSE` block printing `verbose: on`; `make m4_3_preprocessor` prints nothing extra, `make m4_3_preprocessor EXTRA_CFLAGS=-DVERBOSE=1` prints it; (3) run `clang -E -Ilessons lessons/m4_3_preprocessor.c | tail -n 20` and find what `CUBE(1 + 1)` became.
- [ ] **Step 4: `m4_4_makefiles.c`** (mostly comments; the program prints `see the comments`).
  - Explains, using the real `Makefile`: rule = target, prerequisites, recipe; recipes start with a **TAB**; variables `:=`; `$@ $< $^`; pattern rules `$(BUILD)/%.o: lessons/%.c`; why a test program lists exactly the `.o` files it needs; `.d` files and why editing a `.h` rebuilds the right files; `make -n`.
  - Mistakes: spaces instead of a TAB → `Makefile:NN: *** missing separator.  Stop.`; a missing `.o` in a link line → the linker's `Undefined symbols` error.
  - Warm-ups: (1) run `make -n run` and write, as a comment in the file, how many compile lines it would run; (2) `touch lessons/draw.h` then `make -n run`: which `.o` files rebuild and why; (3) replace one recipe TAB with spaces, read the message, undo.
- [ ] **Step 5: Write the split guide** as the top comment of `game.c` and `TODO(you)` comments in the Makefile:
  - **Split guide** — Approach: (1) create `vec2.h`; (2) `input.h`/`input.c`; (3) `map.h`/`map.c`; (4) `player.h`/`player.c`; (5) `render.h`/`render.c`; (6) fix `main.c`'s includes; (7) the Makefile; (8) delete `game.c`/`game.h`. Build after each module. Each header starts with a one-line comment saying what the module is for. H1: a header contains everything another file needs to *call* the module — nothing else. H2: the guard shape `#ifndef MAP_H` / `#define MAP_H` / … / `#endif`. H3: `map.h` includes `vec2.h` (for `Vec2`); `player.h` includes `vec2.h` and `map.h` only if its prototypes need `Map` (they don't yet); `.c` files include their own header first.
  - **`extern` globals** — H1: the header promises, one `.c` file owns. H2: `extern Map map;` in `map.h`. H3: `Map map;` at the top of `map.c`.
  - **`static int tile_from_char(char c)`** — returns `TILE_FLOOR`, `TILE_WALL`, or -1 for anything else (`'P'` is handled by the caller). Approach: pull the `if`/`else if` chain out of `map_load_text`. H1: m4_2 warm-up 2. H2: `static int tile_from_char(char c) { … }` above `map_load_text`. H3: no prototype in `map.h` — that's the point.
  - **`DEG_TO_RAD`/`PI` in `vec2.h`** — H1: m4_3 warm-up 1. H2: parentheses around `deg` and around everything. H3: degrees × PI / 180.
  - **`#if SHOW_GRID` in `draw_map_topdown`** — after drawing tiles, draw a 1-pixel `COLOR_GRID` line along the left and top edge of every tile. H1: m4_3's `#if` block. H2: `#if SHOW_GRID … #endif` around a loop. H3: a vertical line at x = tile × 16 for every tile column, a horizontal line at y = tile × 16 for every tile row (use `fill_rect` with width or height 1).
  - **Makefile** — H1: a test program links its own `.o`, the module's `.o`, and the `.o` of every module whose functions or globals it uses. H2: `$(BUILD)/test_map: $(BUILD)/test_map.o $(BUILD)/map.o` plus the shared recipe `$(CC) $(LDFLAGS) $^ -o $@`. H3: `test_render` needs `render.o`, `map.o`, `player.o`, `draw.o`; `test_player` needs `player.o` and `map.o`; `test_vec2` and `test_headers` need only their own `.o`.
- [ ] **Step 6: Run the lesson programs.** Expected: each builds with no warnings and prints its worked-example lines.

### Task 4 (student): Warm-ups, then the split

**Files:**
- Create: `lessons/vec2.h`, `lessons/input.h`, `lessons/input.c`, `lessons/map.h`, `lessons/map.c`, `lessons/player.h`, `lessons/player.c`, `lessons/render.h`, `lessons/render.c`
- Modify: `lessons/main.c` (includes only), `Makefile` (the two marked parts)
- Delete: `lessons/game.c`, `lessons/game.h`

- [ ] **Step 1 (warm-up):** Lessons m4_1 → m4_4 with their warm-ups.
- [ ] **Step 2:** `vec2.h` with guard, `Vec2`, `PI`, `DEG_TO_RAD`. Run `make .build/test_vec2 && ./.build/test_vec2` (the agent adds this direct target to the Makefile): all ok.
- [ ] **Step 3:** `input.h`/`input.c`. Add `input` to `GAME` and the `test_input` link line. Run `./.build/test_input` via `make .build/test_input && ./.build/test_input`: all ok.
- [ ] **Step 4:** `map.h`/`map.c` with `extern Map map;`, `Map map;`, `static int tile_from_char`. Link line for `test_map`. Run it: all ok. Run `make check-modules`: rule (a) passes.
- [ ] **Step 5:** `player.h`/`player.c`. Link line for `test_player`. Run it: all ok.
- [ ] **Step 6:** `render.h`/`render.c` including the `#if SHOW_GRID` block. Link line for `test_render`. Delete `game.c`/`game.h`, fix `main.c`'s includes. Run `make test`: every program prints `all checks passed` / `headers ok`. Run `make check-modules`: `modules ok`.
- [ ] **Step 7:** Run `make clean && make run EXTRA_CFLAGS=-DSHOW_GRID=1`: grid lines over the map. Then `make clean && make run`: no grid.
- [ ] **Step 8:** Linker experiments (undo each): (a) in `map.h` change `extern Map map;` to `Map map;` → `duplicate symbol '_map' in:` naming two `.o` files; (b) remove `map.o` from `test_player`'s link line → `Undefined symbols for architecture arm64:` / `"_map", referenced from:`; (c) run `nm .build/map.o` and point at `T _map_get`, `t _tile_from_char`, `U _floorf`.
- [ ] **Step 9: Movement check:** `make run` — the game plays exactly as in M3 (WASD, ←/→, walls block, SPACE recolours).
- [ ] **Step 10:** Agent review: what each header exposes and why, `extern` vs definition, `static` helpers, macro parentheses, Makefile link lines. Check-in questions: (1) "`test_player` doesn't call any map function directly. Why does it still need `map.o`?" (2) "What is the difference between `#include` in C and `import` in Python?"
