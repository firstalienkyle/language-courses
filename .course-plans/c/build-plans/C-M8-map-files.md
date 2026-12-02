# M8 "Maps Loaded from Text Files": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, new map interface and stubs, fixture files, failing tests, lesson programs and the comments above each
> `TODO(you)`), then reviews. Hints are graded and never give the full solution.

**Goal:** `./.build/raycaster lessons/level2.txt` (or `make run ARGS=lessons/level2.txt`) loads any rectangular map up to
64×64 from a text file into heap memory, checks it (one `P`, closed walls) and explains any problem in one clear line;
with no argument it loads `lessons/level1.txt`. The game is walkable on every valid map.

**Architecture:** `Map` keeps its tiles in one heap block (`Tile *tiles`, `tiles[y * width + x]`) grown row by row with
`realloc` by `map_add_row`. `map_load_file` reads lines with `fgets`, strips `\n`/`\r\n`, feeds `map_add_row`, then
`map_finish` checks the start count and calls `map_is_closed`, a recursive flood fill from the start over a `calloc`ed
visited array. Every error path frees what it allocated. `MAP_W`/`MAP_H`/`TILE_PX`/`map_load_text` are retired; the
top-down view picks its tile size with `topdown_tile_px`. `main` takes `argc`/`argv` and reports errors with `perror`
or `map_error_text`.

**Tech Stack:** C17, Apple clang, make, `<stdio.h>`, `<stdlib.h>`, `<errno.h>`, `<assert.h>`, macOS `leaks` tool.

**Spec:** `course-plans/1-c-course.md` (milestone M8)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`. Leak checks use a separate non-sanitized build (AddressSanitizer's leak detector is not supported on macOS: `AddressSanitizer: detect_leaks is not supported on this platform`; the `leaks` tool cannot read sanitized programs).
- Layout: code, lesson programs, maps and textures in `raycast/lessons/`; tests and their fixtures in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** the game must be walkable on `level1.txt` again as soon as file loading works (Task 4 Step 7), and on every valid map after that.
- **Student knows C from M1–M7.** Explanation can be a little shorter than M2–M5 but every new library function gets a worked example and its failure messages.

## Review Focus

1. **Line endings and the last line**: Windows `\r\n` endings, a last line without `\n`, and blank lines at the end all load as the same 8×5 map. Pinned in `tests/test_map.c` with fixtures.
2. **No leaks on any path**: success and every error (bad char half-way, ragged row, not closed) free all memory; `make leaks-test_map` prints `0 leaks for 0 total leaked bytes.` Pinned in Task 4 Step 9.
3. **`map_free` twice is safe** (it sets `tiles` to `NULL`; `free(NULL)` does nothing); no `attempting double-free`. Pinned.
4. **Flood fill**: a gap in the border the player can reach → `MAP_ERR_NOT_CLOSED`; a gap only reachable from a sealed-off room → `MAP_OK`; 64×64 is the size limit, so recursion depth stays ≤ 4096. Pinned.
5. **`errno` survives for `perror`**: loading a missing file returns `MAP_ERR_OPEN` with `errno == ENOENT`, and `main` prints `lessons/nope.txt: No such file or directory`, exit code 1; two arguments print a usage line, exit code 2. Pinned in Task 2 and Task 4 Step 8.

## Basics covered (student practice)

| C basic (spec M8) | Where the student types it |
|---|---|
| `argc`/`argv` | m8_1 warm-ups 1–2; `main(int argc, char *argv[])` (Task 4 Step 8) |
| `fopen`, `fgets`, `fclose` | m8_2 warm-up 1; `map_load_file` (Step 6) |
| Return codes, `errno`, `perror` | m8_2 warm-up 2; `MapError` returns in `map_add_row`/`map_load_file`, `perror` in `main` (Steps 3, 6, 8) |
| Heap memory: `malloc`/`calloc`/`realloc`/`free` | m8_3 warm-ups 1–2; `realloc` in `map_add_row`, `calloc` in `map_is_closed`, `map_free` (Steps 3–5) |
| Leaks, double free, AddressSanitizer | m8_3 warm-up 3; `make leaks-test_map` (Step 9), "double map_free is safe" (Step 5) |
| Recursion (flood fill) | m8_4 warm-ups 1–2; `flood_escapes` (Step 4) |
| `assert` | m8_4 warm-up 3; asserts in `map_get` and `flood_escapes` (Steps 2, 4) |
| Undefined behaviour / sanitizers (second visit) | m8_3 demos (heap overflow, use after free, double free) |

---

### Task 1: Makefile, map interface, fixtures

**Files:**
- Modify: `Makefile`, `lessons/map.h`, `lessons/map.c` (stubs), `lessons/render.h`
- Create: `tests/maps/*.txt` (fixtures), `lessons/m8_2_sample.txt`

**Interfaces:**
- Produces (`map.h`, replacing the M3–M7 fixed-size map):
  ```c
  #define MAP_MAX_SIZE 64        // widest and tallest map
  #define MAP_LINE_MAX 256       // fgets buffer size
  typedef enum {
      MAP_OK, MAP_ERR_ROW_LENGTH, MAP_ERR_BAD_CHAR, MAP_ERR_NO_START, MAP_ERR_MANY_STARTS,   // since M3
      MAP_ERR_OPEN, MAP_ERR_EMPTY, MAP_ERR_TOO_BIG, MAP_ERR_NOT_CLOSED, MAP_ERR_NO_MEMORY     // new in M8
  } MapError;
  typedef struct {
      int   width, height;   // in tiles; 0 x 0 when empty
      Tile *tiles;           // width * height tiles, row by row, on the heap; NULL when empty
      Vec2  start;           // centre of the P tile
      int   start_count;     // how many P were seen
  } Map;
  void        map_init(Map *map);                         // provided: all fields 0, tiles NULL
  MapError    map_add_row(Map *map, const char *line);    // TODO(you): append one row (no '\n'); grows tiles with realloc
  MapError    map_finish(Map *map);                       // TODO(you): EMPTY / NO_START / MANY_STARTS / NOT_CLOSED / OK
  bool        map_is_closed(const Map *map);              // TODO(you): flood fill from start can't reach a border floor tile
  MapError    map_load_file(Map *map, const char *path);  // TODO(you): map_init, read, finish; frees on any error
  void        map_free(Map *map);                         // TODO(you): free, then back to the map_init state
  const char *map_error_text(MapError err);               // TODO(you): one line of plain English per code
  Tile        map_get(const Map *map, int x, int y);      // TODO(you) rewrite: tiles[y * width + x]; assert(map != NULL)
  bool        map_is_wall(const Map *map, float x, float y);   // unchanged
  int         text_length(const char text[], int max);    // unchanged
  ```
  Removed: `MAP_W`, `MAP_H`, `map_load_text`. Rules: `map_add_row` rejects an empty line or one whose length differs from the first row (`MAP_ERR_ROW_LENGTH`), more than `MAP_MAX_SIZE` columns or rows (`MAP_ERR_TOO_BIG`), and a bad character (`MAP_ERR_BAD_CHAR`); a rejected row leaves the map as it was. `map_load_file` skips lines that are empty after stripping `\n` and `\r`; a line with no `\n` that isn't the last one is too long (`MAP_ERR_TOO_BIG`); on `fopen` failure it returns `MAP_ERR_OPEN` without touching `errno`.
- Changed (`render.h`): `TILE_PX` removed; `int topdown_tile_px(const Map *map);` (TODO(you)) = the smaller of `WIDTH / width` and `HEIGHT / height`, at least 1; `draw_map_topdown` and `draw_rays_topdown` use it.
- [ ] **Step 1: Makefile.** Lesson and `run` rules pass `$(ARGS)` to the program (`make run ARGS=lessons/level2.txt`, `make m8_1_command_line ARGS="3 4 5"`). Add `PLAIN_CFLAGS := $(filter-out -fsanitize=%,$(CFLAGS))` and leak targets that build a non-sanitized copy in `.build/plain/` and run `leaks --atExit -- <program>`: a pattern `leaks-m%` for single-file lesson programs, and `leaks-test_map` linking `tests/test_map.c lessons/map.c lessons/vec2.c`.
- [ ] **Step 2: Stubs** in `map.c` (return `MAP_OK`/`false`/`NULL`-safe values; `map_error_text` returns `"?"`), `topdown_tile_px` returns 16. `map_init` is written by the agent.
- [ ] **Step 3: Fixtures in `tests/maps/`:** `good.txt` =
  ```
  ########
  #P.....#
  #..##..#
  #......#
  ########
  ```
  `crlf.txt` (good with `\r\n`), `no_newline.txt` (good, no final `\n`), `blank_end.txt` (good + two empty lines), `ragged.txt` (row 3 one shorter), `bad_char.txt` (`X` at (5,3)), `no_start.txt`, `two_starts.txt`, `open.txt` (row 3 starts with `.`), `sealed_gap.txt` = `##########` / `#P..#....#` / `#...#.....` / `#...######` / `##########` (border gap at (9,2), unreachable), `empty.txt` (0 bytes), `only_blank.txt` (`\n\n`), `wide.txt` (5 rows × 65), `tall.txt` (65 rows × 5), `long_line.txt` (one line of 300 `#`).
- [ ] **Step 4: Move the student's level.** Agent tells the student (Task 4 Step 7) to copy their `level1` rows into `lessons/level1.txt`; the agent does not do it for them.

### Task 2: Failing tests

**Files:**
- Modify: `tests/test_util.h`, `tests/test_map.c`, and every test that loads a map (add `map_free`)

- [ ] **Step 1: Rewrite `load_test_map(Map *map, const char *const rows[], int count)`** in `test_util.h`: `map_init`, then `map_add_row` for each row, returning the first error. It does **not** call `map_finish` (the M5 `OPEN` map must still load for ray tests). Each test frees its maps.
- [ ] **Step 2: `test_map.c` checks:**
  - `map_add_row`: on an empty map add `"#####"`, `"#P..#"`, `"#####"` → `MAP_OK` each; width 5, height 3, `tiles != NULL`, start (1.5,1.5), `start_count` 1; then `"####"` → `MAP_ERR_ROW_LENGTH` and height still 3; `"#X..#"` → `MAP_ERR_BAD_CHAR` and height still 3; `""` → `MAP_ERR_ROW_LENGTH`.
  - `map_get` on that map: (0,0) wall, (1,1) floor, (5,0) and (-1,1) wall.
  - `map_load_file` on `good.txt` → `MAP_OK`, 8×5, start (1.5,1.5), (3,2) wall, (2,2) floor; `crlf.txt`, `no_newline.txt`, `blank_end.txt` → `MAP_OK` and 8×5 each "line endings".
  - Errors: `ragged.txt` → ROW_LENGTH; `bad_char.txt` → BAD_CHAR; `no_start.txt` → NO_START; `two_starts.txt` → MANY_STARTS; `open.txt` → NOT_CLOSED; `sealed_gap.txt` → `MAP_OK` "unreachable gap is fine"; `empty.txt` and `only_blank.txt` → EMPTY; `wide.txt`, `tall.txt`, `long_line.txt` → TOO_BIG; `tests/maps/does_not_exist.txt` → OPEN with `errno == ENOENT`. After every error the map has `tiles == NULL` and width 0 "error frees the map".
  - `map_free` twice on a loaded map → no crash, `tiles == NULL`, width 0 "double map_free is safe".
  - `map_error_text`: every value from `MAP_OK` to `MAP_ERR_NO_MEMORY` returns a non-empty string different from `"?"`; `MAP_ERR_NOT_CLOSED`'s text contains `"closed"`.
  - `test_render.c`: `topdown_tile_px` for 20×12 → 16; `good.txt` 8×5 → 40; a 64×64 closed map (built in the test) → 3.
- [ ] **Step 3: Run `make test`.** Expected: no warnings; most new checks FAIL against the stubs; the old ray/render/player checks FAIL too because the stub `map_add_row` adds nothing (so the student sees why `map_add_row` comes first).

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m8_1_command_line.c`, `lessons/m8_2_text_files.c`, `lessons/m8_3_heap.c`, `lessons/m8_4_recursion_and_assert.c`
- Modify: `lessons/map.c`, `render.c`, `main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M8 now; mention `ARGS=`)

- [ ] **Step 1: `m8_1_command_line.c`.**
  - Explains: `int main(int argc, char *argv[])` vs Python's `sys.argv`; `argv[0]` is the program's path, `argv[argc]` is `NULL`; `char *argv[]` is an array of strings (pointers to the first characters); exit codes 0/1/2 and `EXIT_SUCCESS`/`EXIT_FAILURE`; `stderr` vs `stdout` (`fprintf(stderr, …)`) and why errors go to `stderr`; `strtol` to turn text into a number and how to spot bad input with its end pointer.
  - Worked example: prints every argument numbered: `make m8_1_command_line ARGS="hello 42"` → `argv[0] = .build/m8_1_command_line`, `argv[1] = hello`, `argv[2] = 42`.
  - Mistakes: reading `argv[1]` when `argc == 1` (it is `NULL`; passing it to `printf("%s")` prints `(null)` on macOS but crashes elsewhere; `fopen(NULL, "r")` crashes with `SEGV on unknown address 0x000000000000`); `int main(int argc, char argv)` → `error: second parameter of 'main' (argument array) must be of type 'char **'`.
  - Warm-ups: (1) sum the numeric arguments: `ARGS="3 4 5"` → `sum = 12`; (2) with no arguments print `usage: m8_1_command_line <numbers...>` to `stderr` and return 2 (make then reports `Error 2`); (3) with a non-number (`ARGS="3 x"`) print `not a number: x` and return 1.
- [ ] **Step 2: `m8_2_text_files.c`** (reads `lessons/m8_2_sample.txt`, 4 short lines, one with `\r\n`).
  - Explains: `FILE *`, `fopen(path, "r")` and checking for `NULL` (Python raises; C returns NULL and sets `errno`); `fgets(buf, sizeof buf, f)` reads one line *including* `'\n'` and returns `NULL` at the end; stripping `'\n'` and `'\r'`; a line longer than the buffer arrives in pieces; `fclose`; `errno`, `perror("text")` prints `text: <reason>`, `strerror(errno)`; Python's `with open(...)` vs remembering `fclose` on every path.
  - Worked example: `count_lines("lessons/m8_2_sample.txt")` → `4 lines, longest 23 characters`.
  - Mistakes: not checking `fopen` → `AddressSanitizer: SEGV on unknown address 0x000000000000` inside `fgets`; a buffer of 8 splits a long line (the comment shows the pieces); forgetting `fclose` (no message; shown by `make leaks-m8_2_text_files`).
  - Warm-ups: (1) print each line of the sample as `1: <text> (n chars)` with `'\n'` and `'\r'` removed (expected 4 lines given); (2) open `lessons/missing.txt`, print the `perror` message `lessons/missing.txt: No such file or directory` and return 1.
- [ ] **Step 3: `m8_3_heap.c`.**
  - Explains: stack (locals, freed automatically) vs heap (lives until `free`); Python's garbage collector vs C's "whoever mallocs, frees"; `malloc(n * sizeof *p)`, `calloc` (zeroed), `realloc` and the safe pattern `tmp = realloc(p, …); if (!tmp) { keep p; error } p = tmp;`; set pointers to `NULL` after `free`; `free(NULL)` is allowed; a growable array (pointer + count + capacity, doubling).
  - Worked example: `IntList` with `list_push` doubling capacity from 2, printing `capacity 2 -> 4 -> 8`; `build_and_forget()` builds a 10-item list, returns its last item and frees the list; `main` calls it three times. A `#define DEMO 0` selects the broken versions below.
  - Mistakes (exact ASan reports): writing one past a heap block → `AddressSanitizer: heap-buffer-overflow`; using after `free` → `AddressSanitizer: heap-use-after-free`; freeing twice → `AddressSanitizer: attempting double-free on 0x… in thread T0`; freeing a local array → compile `warning: attempt to call free on non-heap object 'a' [-Wfree-nonheap-object]` and at run time `attempting free on address which was not malloc()-ed`; a leak → no ASan message on macOS; `make leaks-m8_3_heap` prints a line like `Process NNNN: 2 leaks for 160 total leaked bytes.` (the demo leaks the 10-item list three times; `leaks` is conservative and can miss a block whose address is still in a register, which is why the demo repeats the leak); `malloc` without `<stdlib.h>` → `error: call to undeclared library function 'malloc' with type 'void *(unsigned long)'; ISO C99 and later do not support implicit function declarations`.
  - Warm-ups: (1) `malloc` an array of 10 squares, print `0 1 4 … 81`, free it; (2) grow a list to 10 numbers from capacity 2 with the safe `realloc` pattern, printing every capacity change `2 4 8 16`; (3) leak on purpose (comment out the `free` in the worked example's `build_and_forget`, which runs three times), run `make leaks-m8_3_heap`, read the report, restore → `0 leaks for 0 total leaked bytes.`
- [ ] **Step 4: `m8_4_recursion_and_assert.c`.**
  - Explains: a function calling itself (same as Python), base case first, the call stack (each call gets its own locals) and its size limit; flood fill on a grid as recursion; `assert(condition)` from `<assert.h>`: stops the program with a message when a *programmer* assumption is false (bad input is not a programmer mistake: use error codes for that); asserts disappear when `NDEBUG` is defined.
  - Worked example: `fill_room(grid, x, y)` paints the connected `.` cells of a 7×5 char grid with `~` and returns how many it painted (`painted 9`), then prints the grid. (The student's map check asks a different question: can the fill reach the border?)
  - Mistakes: a missing base case → `warning: all paths through this function will call itself [-Winfinite-recursion]` and at run time `AddressSanitizer: stack-overflow`; forgetting to mark a cell before recursing (also stack-overflow); `assert` without the include → `error: call to undeclared function 'assert'; ISO C99 and later do not support implicit function declarations`; a failed assert prints `Assertion failed: (n >= 0), function sum_to, file lessons/m8_4_recursion_and_assert.c, line NN.` and the shell says `Abort trap: 6`.
  - Warm-ups: (1) recursive `int sum_to(int n)` → `sum_to(100) = 5050`; (2) using the worked example's grid, count the room containing (5, 1) → `room size: 4` (the agent picks the grid so these numbers hold); (3) add `assert(n >= 0)` to `sum_to`, call `sum_to(-1)` once, read the message, remove the call.
- [ ] **Step 5: Comment blocks above each `TODO(you)`:**
  - **`map_get`** — Approach: same bounds test, new index `y * width + x`, plus `assert(map != NULL);` at the top. H1: M1's `y * WIDTH + x`. H2: `return map->tiles[y * map->width + x];`. H3: bounds first, so an empty map (width 0) never reads `tiles`.
  - **`map_add_row`** — Approach: measure; decide the error cases in order (empty, too wide, too many rows, length differs); check every character *before* growing (so a bad row changes nothing); grow with the safe `realloc` pattern; write the new row at offset `height * width`; set the start; `height++`. H1: m8_3 warm-up 2. H2: `Tile *grown = realloc(map->tiles, (size_t)(map->height + 1) * (size_t)width * sizeof *grown); if (grown == NULL) { return MAP_ERR_NO_MEMORY; }`. H3: on the first row, `width` comes from the line; after the loop `map->tiles = grown; map->height++;`.
  - **`map_is_closed` + `static bool flood_escapes(const Map *map, int x, int y, uint8_t *visited)`** — Approach: `calloc` one byte per tile; recurse from the start tile; a wall or a visited tile → false; mark it; a floor tile on the border → true ("escaped"); otherwise ask the four neighbours; free `visited`; closed = not escaped. H1: m8_4's `fill_room`. H2: `if (map_get(map, x, y) == TILE_WALL || visited[y * map->width + x]) { return false; }`. H3: `return flood_escapes(…, x + 1, y, …) || flood_escapes(…, x - 1, y, …) || …;` and `assert(visited != NULL)` after checking `calloc` failed → treat as not closed.
  - **`map_finish`** — the four checks in order: height 0, start count 0, start count > 1, not closed.
  - **`map_load_file`** — Approach: `map_init`; `fopen` (on `NULL` return `MAP_ERR_OPEN` immediately — calling anything else first can change `errno`); `fgets` loop; strip; skip empty; `map_add_row`; on any error `fclose`, `map_free`, return it; at the end `fclose`, then `map_finish` (free on error). H1: m8_2 warm-up 1. H2: `char line[MAP_LINE_MAX]; while (fgets(line, sizeof line, f) != NULL) { … }`. H3: no `'\n'` at the end of a line **and** `!feof(f)` means the line was too long.
  - **`map_free`** — `free(map->tiles);` then `map_init(map);`.
  - **`map_error_text`** — a `switch` returning one line per code (the plan's texts: "rows have different lengths", "unknown character (use # . P)", "no player start (P)", "more than one player start (P)", "could not open the file", "the file has no rows", "the map is bigger than 64 x 64", "the map is not closed: the player could walk off the edge", "out of memory", "ok"), `default: "unknown map error"`.
  - **`topdown_tile_px`** and the two top-down draws — H1: integer division picks the whole number of pixels that fits. H2/H3: smaller of the two quotients, then `if (px < 1) px = 1;`; replace every `TILE_PX` with a local `int px = topdown_tile_px(map);`.
  - **`main`** — Approach: `argc > 2` → usage on `stderr`, return 2; choose the path; load; `MAP_ERR_OPEN` → `perror(path)`, others → `fprintf(stderr, "raycaster: %s: %s\n", path, map_error_text(err))`, return 1; `map_free(&map)` before `return 0`. H1: m8_1 warm-ups. H2: `const char *path = argc == 2 ? argv[1] : "lessons/level1.txt";`. H3: the two error branches.
- [ ] **Step 6: Run the lesson programs.** Expected: no warnings, worked-example output present.

### Task 4 (student): Warm-ups, then maps from files

**Files:**
- Modify: `lessons/m8_*.c`; `lessons/map.c`, `render.c`, `main.c`
- Create: `lessons/level1.txt`, `lessons/level2.txt`

- [ ] **Step 1 (warm-up):** Lessons m8_1 → m8_4 with their warm-ups.
- [ ] **Step 2:** `map_get` (with `assert`). Then `map_add_row`. Run `make test`: the `map_add_row` and `map_get` checks pass; ray/render/player checks pass again (their maps load).
- [ ] **Step 3:** `map_free`. Run `make test`: "double map_free is safe" ok.
- [ ] **Step 4:** `flood_escapes` + `map_is_closed`, then `map_finish`. Run `make test`: no failures from those two (file tests still FAIL).
- [ ] **Step 5:** `map_error_text`. Run `make test`: the text checks pass.
- [ ] **Step 6:** `map_load_file`. Run `make test`: every file check passes, including line endings and `errno == ENOENT`; no ASan report.
- [ ] **Step 7:** `topdown_tile_px` + the two draws; copy your M3 level into `lessons/level1.txt`; `argc`/`argv` in `main`. **Movement check:** `make run` plays `level1.txt` exactly as before, in 3D and with M.
- [ ] **Step 8:** Error messages, each checked with `echo $?` after `./.build/raycaster …`: `lessons/nope.txt` → `lessons/nope.txt: No such file or directory`, 1; `tests/maps/open.txt` → `raycaster: tests/maps/open.txt: the map is not closed: the player could walk off the edge`, 1; `a b` → `usage: raycaster [map.txt]`, 2.
- [ ] **Step 9:** `make leaks-test_map`. Expected last line: `Process NNNN: 0 leaks for 0 total leaked bytes.` If not, the report names the `malloc`/`realloc` line that leaked.
- [ ] **Step 10:** Design `lessons/level2.txt` (at least 30×20, rooms and corridors). **Movement check:** `make run ARGS=lessons/level2.txt` — walk all of it in 3D; the M map fits the window; walls block and slide.
- [ ] **Step 11:** Agent review: ownership of `tiles`, the `realloc` pattern, every error path's cleanup, recursion depth, `assert` vs error codes, `errno` timing. Check-in questions: (1) "Why must `map_load_file` return straight after `fopen` fails, before calling anything else?" (2) "What limits how big a map the recursive flood fill can handle, and how did we keep it safe?"
