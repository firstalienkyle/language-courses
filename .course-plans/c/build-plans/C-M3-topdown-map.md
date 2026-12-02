# M3 "A Top-Down Map You Walk Around In": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (scaffolding, failing tests, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows Python but no C syntax beyond M1–M2: every new construct is explained and typed once in a lesson
> program first. Hints are graded and never give the full solution.

**Goal:** Replace the square with a 20×12 tile map drawn from above. The student designs the level as text, then walks
it: W/S forward/back, A/D sideways, ←/→ turn, walls block. SPACE still cycles the marker colour.

**Architecture:** Still one logic module, `lessons/game.c`/`game.h`, now holding the types `Tile`, `Vec2`, `Player`
(written by the student), `Map`, `MapError`, `PlayerInput`, the globals `map` and `player`, and the map/player/drawing
functions. The level is a `const char` 2D array in `main.c`. The square code from M2 is deleted; the timing and key helpers stay.
Angles are radians; angle 0 faces +x (right), and because screen y grows downwards, a positive turn is clockwise.

**Tech Stack:** C17, Apple clang (CLT 26.6, SDK 26.5), make, `<math.h>` (`cosf`, `sinf`, `floorf`), Cocoa (in `window.c` only).

**Spec:** `course-plans/1-c-course.md` (milestone M3)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`.
- Layout: all code, lesson programs and assets in `raycast/lessons/`; tests in `raycast/tests/`; build output in `raycast/.build/`. Paths below are relative to `raycast/`.
- Lessons are comments in code: lesson programs `lessons/mN_k_<topic>.c` + comments above each `TODO(you)`. No markdown lessons.
- No git: no commit steps.
- **Movement rule:** the milestone ends with the map walkable and walls blocking. A step that breaks movement is not finished.
- **Student knows no C syntax:** Python side-by-side, runnable worked example similar to (not the same as) the exercise, exact compiler/sanitizer messages for the common mistakes. M3 is explanation-heavy.

## Review Focus

1. **A row with no `'\0'`**: a 21-character row in a `[MAP_W + 1]` array has no terminator; `text_length(row, MAP_W + 1)` must stop at 21 and the map is rejected with `MAP_ERR_ROW_LENGTH`, with no AddressSanitizer report. Pinned in Task 2 ("unterminated row").
2. **Negative coordinates**: `(int)-0.5f` is 0, not -1. `map_is_wall(-0.5f, 3.5f)` must be true on a map whose column 0 is floor in that row. Pinned ("left of the map is wall").
3. **Out-of-bounds reads**: `map_get(-1, 5)`, `map_get(20, 0)`, `map_get(5, 12)` return `TILE_WALL` without reading the array. Pinned.
4. **Angle wrap** in both directions keeps `angle` in `[0, 2π)`: 6.2 + 0.25 → 0.1668; 0.1 − 0.25 → 6.1332. Pinned.
5. **Wall blocking and direction**: a move into a wall leaves the position unchanged and returns true; at angle π/2 forward goes to +y (down the screen). Pinned. Also pinned: a stray character `'X'` gives `MAP_ERR_BAD_CHAR` (catches `c == '.' || 'P'`).

## Basics covered (student practice)

| C basic (spec M3) | Where the student types it |
|---|---|
| 2D arrays | m3_2 warm-ups 1–2; `map_load_text`, `map_get`, `draw_map_topdown`, the level in `main.c` (Task 4 Steps 4, 5, 8, 9) |
| `char`, C strings, `'\0'` | m3_1 warm-ups 1–3; `text_length` (Step 3), char decisions in `map_load_text` (Step 4) |
| `const` | m3_2 warm-up 3; `const char level1[...]` in `main.c`, `const float step` in `player_update` (Steps 7, 9) |
| `#define` | m3_2 warm-up 3; `PLAYER_DOT`, `FACING_LENGTH` in `game.c` (Step 8) |
| `struct`, `typedef`, `enum` | m3_3 warm-ups 1–3; the `Tile`/`Vec2`/`Player` typedefs (Step 2); `MapError` returns (Step 4); `PlayerInput` (Step 9) |
| Operators and precedence | m3_4 warm-up 3; bounds test in `map_get` (Step 5); char tests in `map_load_text` |
| `math.h` (`cos`/`sin` to walk the way you face) | m3_4 warm-ups 1–2; `player_update` (Step 7), `map_is_wall` `floorf` (Step 6), facing line (Step 8) |
| Collision: check the tile before stepping | `player_update` (Step 7) |

---

### Task 1: Scaffold the map module

**Files:**
- Modify: `lessons/game.h`, `lessons/game.c` (remove the square: `square_x/y`, `SQUARE_*`, `square_update`; add the M3 stubs)
- Modify: `lessons/main.c` (skeleton: level placeholder, load, loop TODO)

**Interfaces:**
- Consumes (M2, unchanged): `seconds_between`, `delta_time`, `input_axis`, `key_pressed_edge`, `palette_color`, `PALETTE_SIZE`, `MAX_DT`; M1 drawing.
- Produces (`game.h`, additions):
  ```c
  #define MAP_W 20
  #define MAP_H 12
  #define TILE_PX 16              // top-down view: pixels per tile (20 x 16 = 320)
  #define MOVE_SPEED 3.0f         // tiles per second
  #define TURN_SPEED 2.5f         // radians per second
  #define PI 3.14159265f
  #define COLOR_WALL  0x5A5A8C
  #define COLOR_FLOOR 0x202020
  // TODO(you): typedef Tile (enum: TILE_FLOOR, TILE_WALL), Vec2 (float x, y), Player (Vec2 pos; float angle)
  typedef enum { MAP_OK, MAP_ERR_ROW_LENGTH, MAP_ERR_BAD_CHAR, MAP_ERR_NO_START, MAP_ERR_MANY_STARTS } MapError;
  typedef struct { int width, height; Tile tiles[MAP_H][MAP_W]; Vec2 start; } Map;  // tiles[y][x]
  typedef struct { int forward, strafe, turn; } PlayerInput;                       // each -1, 0 or +1
  extern Map map;
  extern Player player;
  int      text_length(const char text[], int max);              // TODO(you): chars before '\0', at most max
  MapError map_load_text(const char rows[MAP_H][MAP_W + 1]);     // TODO(you): fills `map`; '#' wall, '.' floor, 'P' start
  Tile     map_get(int x, int y);                                // TODO(you): TILE_WALL outside the map
  bool     map_is_wall(float x, float y);                        // TODO(you): is the tile under (x, y) a wall?
  bool     player_update(PlayerInput input, float dt);           // TODO(you): turn, move, true if a wall blocked
  void     draw_map_topdown(uint32_t marker_color);              // TODO(you): tiles + player marker + facing line
  ```
  `map_load_text` sets `map.width = MAP_W`, `map.height = MAP_H` and `map.start` to the centre of the `P` tile (`x + 0.5`, `y + 0.5`); `P` itself is floor. It does not touch `player`; `main` does `player.pos = map.start; player.angle = 0`.

- [ ] **Step 1: Edit `game.h`/`game.c`** as above. `game.c` defines `Map map; Player player;` and stubs that return `0`, `MAP_OK`, `TILE_FLOOR`, `false`, or do nothing. While building the agent keeps its own copy of the three typedefs in the TODO block (removed in Task 2 Step 3).
- [ ] **Step 2: Edit `main.c`:** a placeholder `const char level1[MAP_H][MAP_W + 1]` (border walls, `P` at (2,3)) marked `TODO(you): design your own level`; the load call; and the loop body from M2 replaced by a `TODO(you)` block (the loop shell, Escape and `window_frame` stay).
- [ ] **Step 3: Run `make run`.** Expected: no warnings; a black window that quits on Escape.

### Task 2: Tests that fail first

**Files:**
- Modify: `tests/test_game.c` (remove the square checks; add the M3 checks)

- [ ] **Step 1: Add test maps** as `static const char T1[MAP_H][MAP_W + 1]` etc. **T1**: border of `#`, everything else `.`, `P` at (2,3). **T2**: like T1 but row 3 starts with `.` instead of `#` (column 0 open). **SHORT**: T1 with row 5 one character shorter. **BADCHAR**: T1 with `X` at (5,5). **NOSTART**: T1 without `P`. **TWOSTARTS**: T1 with a second `P` at (10,6). **UNTERMINATED** is built at runtime: copy T1 into a non-const `char grid[MAP_H][MAP_W + 1]` and set `grid[5][MAP_W] = '#'` (a literal of exactly 21 characters would trigger `-Wunterminated-string-initialization`).
- [ ] **Step 2: Write the checks:**
  - `text_length`: `("",21)`→0; `("#",21)`→1; 20 `#`→20; `{'a','b','\0','c'}`→2; a `char five[5]` of `'x'` with max 5 → 5 "stops at max".
  - `map_load_text(T1)` → `MAP_OK`; `map.start` is (2.5, 3.5); `map_get(0,0)`=WALL; `map_get(2,3)`=FLOOR "P is floor"; `map_get(5,5)`=FLOOR; `map_get(-1,5)`, `(20,0)`, `(5,12)` = WALL "outside is wall"; `map.width == 20 && map.height == 12`.
  - Errors: SHORT → `MAP_ERR_ROW_LENGTH`; UNTERMINATED → `MAP_ERR_ROW_LENGTH` "unterminated row"; BADCHAR → `MAP_ERR_BAD_CHAR`; NOSTART → `MAP_ERR_NO_START`; TWOSTARTS → `MAP_ERR_MANY_STARTS`.
  - `map_is_wall` (after loading T2): `(2.5,3.5)` false; `(0.5,0.5)` true; `(0.5,3.5)` false; `(-0.5,3.5)` true "left of the map is wall".
  - `player_update` (after loading T1; set `player` before each): pos (2.5,3.5) angle 0, `{1,0,0}`, dt 0.1 → (2.8, 3.5) and returns false; `{0,1,0}` dt 0.1 → (2.5, 3.8) "strafe right is +y at angle 0"; angle `PI/2`, pos (5.5,5.5), `{1,0,0}` dt 0.1 → (5.5, 5.8) "forward at 90° goes down"; angle 0 `{0,0,1}` dt 0.2 → angle 0.5; angle 6.2 `{0,0,1}` dt 0.1 → 0.1668 (±1e-3) "wraps past 2π"; angle 0.1 `{0,0,-1}` dt 0.1 → 6.1332 (±1e-3) "wraps below 0"; pos (1.5,1.5) angle `PI` `{1,0,0}` dt 0.2 → stays (1.5,1.5) and returns true "wall blocks"; dt 0 → no change. Positions compared with `near(…, 1e-4f)`.
  - `draw_map_topdown(0xFFFF00)` after `clear(0)`, T1, player (2.5,3.5) angle 0: pixel (8,8) = `COLOR_WALL`; (88,88) = `COLOR_FLOOR`; (40,56) = `0xFFFF00` "marker at player"; (46,56) = `0xFFFF00` "facing line points right"; (40,62) = `COLOR_FLOOR` "no line downwards"; (0,199) = 0 "map ends at row 191".
- [ ] **Step 3: Run `make test` with the agent's temporary typedefs.** Expected: everything in the M3 section FAILs except `map_get(2,3)`/`(5,5)` (stub returns FLOOR), `map_is_wall` "false" cases, "dt 0", "MAP_OK" for T1, and "(0,199) = 0". Then **replace the typedefs with the TODO block** and run `make test` again. Expected: the build stops with `error: unknown type name 'Tile'` in `game.h` — the student's first job.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m3_1_chars_and_strings.c`, `lessons/m3_2_grids_const_define.c`, `lessons/m3_3_structs_and_enums.c`, `lessons/m3_4_operators_and_math.c`
- Modify: `lessons/game.h`, `lessons/game.c`, `lessons/main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M3 now)

- [ ] **Step 1: `m3_1_chars_and_strings.c`.**
  - Explains: a `char` is a small number (`'A'` is 65, `'#'` 35, `'.'` 46); `'a'` vs `"a"`; a C string is a `char` array ending in `'\0'` (Python strings know their length, C strings don't); `char name[6] = "hello"` needs 6; walking a string until `'\0'`; `%c` and `%s`; text parameters written `const char text[]`.
  - Worked examples: `char_codes()` (prints `'A' = 65` etc.), `count_letter("banana", 'a')` → 3, `print_spaced("raycast")` → `r a y c a s t`.
  - Mistakes: `char c = "a";` → `error: incompatible pointer to integer conversion initializing 'char' with an expression of type 'char[2]' [-Wint-conversion]`; `s == "abc"` → `warning: result of comparison against a string literal is unspecified (use an explicit string comparison function instead) [-Wstring-compare]`; `char s[4] = "abcd";` → `warning: initializer-string for character array is too long, array size is 4 but initializer has size 5 (including the null terminating character); did you mean to use the 'nonstring' attribute? [-Wunterminated-string-initialization]`; `char s[3] = "abcd";` → `warning: initializer-string for char array is too long [-Wexcess-initializers]`; `s = "abc";` → `error: array type 'char[4]' is not assignable`.
  - Warm-ups: (1) `int count_char(const char text[], char c)` on `"#..#.#"` with `'#'` → `walls: 3`; (2) lengths of `""`, `"P"`, `"#.P.#"` by counting to `'\0'` → `0 1 5`; (3) uppercase `char word[] = "wall"` in place (`c - 32` for `'a'..'z'`) → `WALL`.
- [ ] **Step 2: `m3_2_grids_const_define.c`.**
  - Explains: `int grid[3][4]`, `grid[y][x]` (row first), nested-brace initialisers, how it sits in memory (same row-major layout as M1's `y * W + x`); an array of strings `const char rows[3][6] = {"#####", ...}` (5 + `'\0'`); passing a 2D array to a function `void show(const char rows[3][6])`; `const` (read-only; Python only has the CAPS convention); `#define` (text replacement before compiling: no `=`, no `;`); when to use which.
  - Worked examples: `print_grid()`, `count_walls(rows)` → `walls: 12`, `find_P(rows)` → `P at (1, 1)` on the demo map `{"#####", "#P..#", "#####"}`.
  - Mistakes: `#define MAP_W 20;` then `int a[MAP_W];` → `error: unexpected ';' before ']'`; `const int x = 1; x = 2;` → `error: cannot assign to variable 'x' with const-qualified type 'const int'`; `grid[1,2]` (Python habit) → `warning: left operand of comma operator has no effect [-Wunused-value]`; `grid[0][4]` in a `[3][4]` array → `runtime error: index 4 out of bounds for type 'int[4]'`.
  - Warm-ups: (1) fill a 3×3 `int` grid with `(y+1)*(x+1)` and print `1 2 3 / 2 4 6 / 3 6 9`; (2) count `'.'` in `const char level[4][7] = {"######","#..P.#","#.##.#","######"}` → `floor tiles: 5`; (3) with `#define SIZE 5`, `const char WALL = '#';` and `const char FLOOR = '.';` print a 5×5 box: `#####`, then three `#...#`, then `#####` (then try `WALL = 'X';` once and read the `const` error).
- [ ] **Step 3: `m3_3_structs_and_enums.c`.**
  - Explains: `struct` vs a Python dataclass (fixed fields, fixed types); `typedef` to give it a short name; `.` access; `{1, 2}` and `{.x = 1, .y = 2}` initialisers; a struct inside a struct (`p.pos.x`); assignment **copies** the whole struct (unlike Python, where two names share one object); passing a struct to a function passes a copy; `enum` = named whole numbers starting at 0; `switch` over an enum and the `-Wswitch` warning.
  - Worked examples: `Color3` (struct + print), `Dir` enum (`NORTH, EAST, SOUTH, WEST`) with `dir_name()` via `switch`, `copy_demo()` (change the copy, the original stays the same).
  - Mistakes: missing `;` after `}` of a typedef → `error: expected ';' after struct`; `struct Vec2 v;` when only the typedef name exists → `error: variable has incomplete type 'struct Vec2'`; `v.z` → `error: no member named 'z' in 'Vec2'`; `{1, 2, 3}` for two fields → `warning: excess elements in struct initializer [-Wexcess-initializers]`; a missing enum value in a switch → `warning: enumeration value 'C' not handled in switch [-Wswitch]`; a misspelt enum name → `error: use of undeclared identifier 'TILE_DOOR'; did you mean 'TILE_FLOOR'?`.
  - Warm-ups: (1) `typedef struct { int w, h; } Size;` and `int area(Size s)` → `area: 12` for {3, 4}; (2) `typedef enum { RED_LIGHT, AMBER_LIGHT, GREEN_LIGHT } Light;` and `Light next_light(Light l)` (RED→GREEN→AMBER→RED) printing `RED -> GREEN -> AMBER -> RED`; (3) `typedef struct { Size size; int x, y; } Box;` printing `box at (2, 3) size 4x5`.
- [ ] **Step 4: `m3_4_operators_and_math.c`.**
  - Explains: a short precedence table (unary → `* / %` → `+ -` → comparisons → `==` → `&&` → `||` → `?:` → `=`), "when in doubt, add parentheses"; `#include <math.h>`, `sinf`/`cosf`/`floorf`/`fabsf` (float versions) vs `sin` (double); radians (`deg * PI / 180`); walking the way you face: `x += cosf(a) * step; y += sinf(a) * step`, with screen y pointing down so angles turn clockwise; the sideways (right-hand) direction is (−sin a, cos a); `floorf` vs `(int)` for negatives; why `-0.00` can be printed.
  - Worked examples: `precedence_demo()` (`2 + 3 * 4`, `(2 + 3) * 4`, `10 - 4 - 3`, `7 / 2 * 2`), `walk_demo()` (three steps at 0°, 45°, 90° from (0, 0)), `floor_vs_cast()` (2.7 → 2 / 2; −0.5 → 0 / −1).
  - Mistakes: `sin` without `<math.h>` → `error: call to undeclared library function 'sin' with type 'double (double)'; ISO C99 and later do not support implicit function declarations`; `x & 1 == 0` → `warning: & has lower precedence than ==; == will be evaluated first [-Wparentheses]`; `c == '.' || 'P'` → `warning: use of logical '||' with constant operand [-Wconstant-logical-operand]`; `!x == y` → `warning: logical not is only applied to the left hand side of this comparison [-Wlogical-not-parentheses]`; `cosf(90)` (degrees) gives a wrong answer with no message.
  - Warm-ups: (1) from (0, 0) walk 1 unit at 0°, 90°, 180°, 270° printing `%.2f`: `(1.00, 0.00)`, `(-0.00, 1.00)`, `(-1.00, -0.00)`, `(0.00, -1.00)` (the comment explains `-0.00`); (2) tile under (2.7, 3.2) → `tile (2, 3)`, under (−0.5, 1.0) → `tile (-1, 1)`; (3) fix three given lines by adding parentheses so they print `20`, `bit 2 is set` (for `flags = 6`), `count is not zero` (for `count = 3`).
- [ ] **Step 5: Write the comment blocks above each `TODO(you)`** (what / how to approach / check / HINT 1–3):
  - **Typedefs (game.h)** — Approach: `Tile` first (`Map` uses it), `TILE_FLOOR` before `TILE_WALL` so floor is 0; then `Vec2`; then `Player`. H1: copy the shapes from m3_3. H2: `typedef enum { …, … } Tile;` / `typedef struct { …; } Vec2;`. H3: field names exactly `x`, `y`, `pos`, `angle` (the tests use them).
  - **`text_length`** — Approach: count up from 0; two reasons to stop. H1: like m3_1 warm-up 2, plus a limit. H2: `int i = 0; while (<still inside> && <not the end>) { i++; }`. H3: check `i < max` before reading `text[i]` — the other order reads one past the end.
  - **`map_load_text`** — Approach: on paper, what each character becomes; a counter for `P`; outer loop over rows checks the length first; inner loop decides each tile; after the loops check the `P` count; set width/height. H1: `count_walls` in m3_2 is the same double loop. H2: `char c = rows[y][x]; if (c == '#') { … } else if (c == '.') { … } else if (c == 'P') { … } else { return MAP_ERR_BAD_CHAR; }`. H3: start = (x + 0.5f, y + 0.5f) as a `Vec2` initialiser; `return starts == 0 ? MAP_ERR_NO_START : …`.
  - **`map_get`** — Approach: list the four ways to be outside. H1: answer "outside" first, then read. H2: `if (x < 0 || … ) { return TILE_WALL; }`. H3: `map.tiles[y][x]` — y first.
  - **`map_is_wall`** — Approach: point → tile with `floorf`, then `(int)`, then `map_get`. H1: `floor_vs_cast` in m3_4. H2: `int tx = (int)floorf(x);`. H3: compare the tile with `TILE_WALL`.
  - **`player_update`** — Approach: turn first and wrap into 0..2π with two `while` loops; then build the move from forward (cos, sin) and right (−sin, cos); compute the new position in local variables; only copy it into `player.pos` if the new tile is not a wall. H1: `walk_demo` in m3_4. H2: `const float step = MOVE_SPEED * dt;` `float nx = player.pos.x + (… * input.forward + … * input.strafe) * step;`. H3: if `map_is_wall(nx, ny)` return true (no move); else store and return false.
  - **`draw_map_topdown`** — Approach: first `#define PLAYER_DOT 4` and `#define FACING_LENGTH 10` at the top of `game.c`; tiles: double loop, one 16×16 `fill_rect` per tile; marker: a `PLAYER_DOT` square centred on (pos × `TILE_PX`); facing line: `put_pixel` at (cx + cos·i, cy + sin·i) for i = 0 … `FACING_LENGTH`. H1: the tile's pixel corner is (x × 16, y × 16). H2: `uint32_t c = map.tiles[y][x] == TILE_WALL ? COLOR_WALL : COLOR_FLOOR;`. H3: cx = (int)(player.pos.x × TILE_PX), and the dot's corner is cx − PLAYER_DOT/2.
  - **`main.c`** — Approach: design the level on squared paper (12 rows × 20 chars, a border of `#`, one `P`); load it and on error `printf("map error %d\n", err)` and return 1; set the player; in the loop build a `PlayerInput` from the keys, update, `clear(0)`, draw. H1: forward = `input_axis(S down, W down)`. H2: `PlayerInput in = { forward, strafe, turn };`. H3: `draw_map_topdown(palette_color(color_index))` after `clear(0)`.
- [ ] **Step 6: Run each lesson program.** Expected: no warnings, worked-example output present.

### Task 4 (student): Warm-ups, then the walkable map

**Files:**
- Modify: `lessons/m3_1_…` … `lessons/m3_4_…` (warm-ups), `lessons/game.h` (typedefs), `lessons/game.c` (six bodies), `lessons/main.c` (level + loop)

- [ ] **Step 1 (warm-up):** Lessons m3_1 → m3_4, warm-ups until each output matches; break one mistake per file on purpose.
- [ ] **Step 2:** Write the three typedefs. Run `make test`: it compiles; the M3 checks FAIL (the stubs), M2 checks still ok.
- [ ] **Step 3:** `text_length`. Run `make test`: five `text_length` checks pass.
- [ ] **Step 4:** `map_load_text`. Run `make test`: T1 loads, start is (2.5, 3.5), all five error maps give their codes, no sanitizer report on "unterminated row".
- [ ] **Step 5:** `map_get`. Run `make test`: "outside is wall" checks pass.
- [ ] **Step 6:** `map_is_wall`. Run `make test`: four checks pass, including "left of the map is wall".
- [ ] **Step 7:** `player_update`. Run `make test`: all movement, wrap and "wall blocks" checks pass.
- [ ] **Step 8:** `draw_map_topdown`. Run `make test`: `all checks passed`.
- [ ] **Step 9:** Design `level1` and write the loop in `main.c`. Run `make run`. **Movement check:** W walks the way the line points, S backs up, A/D step sideways, ←/→ turn smoothly (about 2.5 radians, a bit under half a turn, per second); walking into any wall stops you; you can reach every open area; SPACE changes the marker colour; Escape quits with code 0.
- [ ] **Step 10:** Agent review: `tiles[y][x]` order, `'\0'` handling, struct copies, precedence, float→int conversions, angle conventions. Check-in questions: (1) "Why does `text_length` take a `max`, when Python's `len` doesn't need one?" (2) "If `player` is copied into a local `Player p = player;` and you change `p.pos.x`, what happens to `player`, and why?"
