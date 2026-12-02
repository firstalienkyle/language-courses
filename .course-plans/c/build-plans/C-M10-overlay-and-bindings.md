# M10 "A Debug Overlay and Key-Binding Table": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 5 is written **by the student**, not the agent. The agent prepares Tasks 1–4
> (new keys in `window.c`, font data, stubs, failing tests, lesson programs and the comments above each `TODO(you)`),
> then reviews. Hints are graded and never give the full solution.

**Goal:** Every one-press action (map, overlay, mini-map, renderer, screenshot, quit) goes through a table of
key → function pointer that can be rebound from `lessons/keys.txt`; O shows an overlay (FPS, position, angle, renderer
name) drawn with a bitmap font; N shows a mini-map; Tab flips between renderer tables (C textured ↔ C flat — the same
switch the assembly course uses to flip C ↔ assembly live); F12 saves numbered screenshots; a `log_debug` helper prints
formatted debug lines.

**Architecture:** `lessons/state.h` gathers the game's state in `GameState`. `lessons/actions.c` holds the `Binding`
table (`name`, `key`, `on_press` callback or `NULL` for held movement keys), dispatch, rebinding and the keys file.
`lessons/renderer.c` holds `Renderer` tables of function pointers to the drawing primitives and `render_frame`; the
global `renderer` points at the active one, and `render.c` calls its primitives through `renderer->`, so swapping one
table entry swaps that function everywhere. `lessons/text.c` draws text with `lessons/font.c` (agent-written glyph
data); `lessons/log.c` has `log_debug`. `fps_update` joins `input.c`.

**Tech Stack:** C17, Apple clang, make, `<stdarg.h>`, `snprintf`/`vsnprintf`/`vfprintf`, `<string.h>`.

**Spec:** `course-plans/1-c-course.md` (milestone M10; also `qsort` and `void *` if M11 is skipped)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C. The `window.h` API keeps its three functions; only the `Key` list grows (appended, so old values don't change).
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`.
- Layout: code, lesson programs and assets in `raycast/lessons/`; tests and fixtures in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** movement keys come from the binding table from Task 5 Step 8 on; the game must stay walkable with default keys and with `turn_left Q` / `turn_right E` rebound.
- **Student knows C from M1–M9.** Explanation can taper; every new construct still gets a worked example and its messages.

## Review Focus

1. **`NULL` callbacks**: movement bindings have `on_press == NULL`; dispatching their key calls nothing and doesn't crash. Pinned in `tests/test_actions.c`.
2. **Text at the screen edge**: `draw_char` at x = 318 or at (−3, −3) writes only on-screen pixels (ASan watching). Pinned in `tests/test_text.c`.
3. **`snprintf` truncation**: `draw_textf` formatting a 200-character string uses a 128-byte buffer and draws at most 127 characters, never overflowing. Pinned.
4. **Variadic forwarding**: `log_debug("x=%d name=%s", 3, "abc")` writes exactly `[debug] x=3 name=abc\n`; a `float` argument prints with `%.2f` (promotion to `double`). Pinned in `tests/test_log.c`.
5. **Renderer tables are really used**: no `NULL` entries; Tab wraps after the last table; a spy table proves `render.c` calls `renderer->draw_wall_column`, so the assembly course can swap single functions. Pinned in `tests/test_renderer.c`. (Also pinned: `fps_update`'s static averaging in `tests/test_input.c`.)

## Basics covered (student practice)

| C basic (spec M10) | Where the student types it |
|---|---|
| Function pointers (a table of key → action) | m10_1 warm-ups 1, 3; `bindings[]` table, `Renderer` tables, `bindings_dispatch` (Task 5 Steps 6, 7, 9) |
| Callbacks | m10_1 warm-up 2; `action_*` functions passed in the table (Step 6) |
| `stdarg.h`: own `log_debug(fmt, ...)` | m10_2 warm-ups 1–2; `log_debug`, `draw_textf` (Steps 3, 4) |
| `snprintf` | m10_3 warm-ups 1–2; `draw_textf`, `action_screenshot`, overlay lines (Steps 4, 6, 10) |
| Small bitmap font drawing | m10_4 warm-up; `draw_char`, `draw_text` (Step 2) |
| `qsort`, `void *` (only if M11 is skipped) | m10_5 warm-ups; `bindings_sorted_names` (Task 5 Step 12) |

---

### Task 1: More keys in `window.c`

**Files:**
- Modify: `lessons/window.h`, `lessons/window.c`, `tests/window_smoke.c`

**Interfaces:**
- Produces (`window.h`): `typedef enum { KEY_W, KEY_A, KEY_S, KEY_D, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_SPACE, KEY_TAB, KEY_M, KEY_ESCAPE, KEY_F12, KEY_O, KEY_N, KEY_Q, KEY_E, KEY_COUNT } Key;`
- [ ] **Step 1:** Append `KEY_O, KEY_N, KEY_Q, KEY_E` before `KEY_COUNT`; add `[KEY_O] = 31, [KEY_N] = 45, [KEY_Q] = 12, [KEY_E] = 14` to `keycodes[]` (values from `Carbon.framework/…/HIToolbox.framework/Headers/Events.h`: `kVK_ANSI_O = 0x1F`, `kVK_ANSI_N = 0x2D`, `kVK_ANSI_Q = 0x0C`, `kVK_ANSI_E = 0x0E`); add `"O", "N", "Q", "E"` to `key_names[]` in `window_smoke.c`.
- [ ] **Step 2: Run `make smoke`**, press O, N, Q, E. Expected: `pressed O` / `released O` etc. for each; Escape exits with 0.

### Task 2: Font, state, stubs, Makefile

**Files:**
- Create: `lessons/font.h`, `lessons/font.c` (agent, complete), `lessons/state.h` (agent), `lessons/text.h`/`text.c`, `lessons/log.h`/`log.c`, `lessons/actions.h`/`actions.c`, `lessons/renderer.h`/`renderer.c` (stubs), `lessons/keys.txt`
- Modify: `lessons/input.h`/`input.c`, `lessons/render.h`/`render.c`, `Makefile`

**Interfaces:**
- `font.h` (agent): `#define FONT_W 5` `#define FONT_H 7` `const uint8_t *font_glyph(char c);` — 7 row bytes, bit 4 = leftmost column; lowercase maps to uppercase; covers space, `0-9`, `A-Z`, `. , : - + / % = ( ) ? ! _`; anything else returns the `?` glyph. The glyph data is drawn by the agent (no copied font).
- `state.h` (agent):
  ```c
  typedef struct GameState {
      Map map; Player player; TextureSet textures;
      bool running, show_map, show_overlay, show_minimap;
      int renderer_index;
      float fps;
      int screenshot_count;
      const char *screenshot_dir;   // "lessons" in the game, ".build" in tests
  } GameState;
  ```
- `text.h` (student):
  ```c
  void draw_char(uint32_t *buf, int x, int y, char c, uint32_t color);   // FONT_W x FONT_H, clipped
  int  draw_text(uint32_t *buf, int x, int y, const char *text, uint32_t color);   // returns width = (FONT_W + 1) * length
  int  draw_textf(uint32_t *buf, int x, int y, uint32_t color, const char *fmt, ...);  // vsnprintf into char[128], then draw_text
  ```
- `log.h`: `void log_set_output(FILE *f);` (agent; `NULL` = `stderr`) and `void log_debug(const char *fmt, ...);` (student: `[debug] ` + message + `\n`).
- `input.h` addition (student): `float fps_update(float dt);` — static frame count and time; once the time reaches 0.5 s, fps = frames / time and both reset; returns the latest fps (0 before the first).
- `actions.h` (student, except `key_name`):
  ```c
  typedef void (*ActionFn)(GameState *game);
  typedef struct { const char *name; Key key; ActionFn on_press; } Binding;   // on_press NULL = a held movement key
  #define BINDING_COUNT 12
  extern Binding bindings[BINDING_COUNT];
      // forward W, back S, strafe_left A, strafe_right D, turn_left LEFT, turn_right RIGHT (on_press NULL),
      // toggle_map M, overlay O, minimap N, renderer TAB, screenshot F12, quit ESCAPE
  void action_toggle_map(GameState *game);     void action_toggle_overlay(GameState *game);
  void action_toggle_minimap(GameState *game); void action_next_renderer(GameState *game);
  void action_screenshot(GameState *game);     void action_quit(GameState *game);
  int  bindings_dispatch(const Binding *table, int count, GameState *game, Key key); // calls every non-NULL on_press bound to key; returns how many
  Key  binding_key(const Binding *table, int count, const char *name);  // KEY_COUNT if no binding has that name
  bool bindings_set(Binding *table, int count, const char *name, Key key);
  const char *key_name(Key key);               // agent: "W", "LEFT", "F12", "O", ...
  Key  key_from_name(const char *name);        // exact match with key_name; KEY_COUNT if unknown
  int  bindings_load(Binding *table, int count, const char *path);  // lines "name KEY"; '#' and blank lines skipped; returns lines applied, -1 if it can't open
  ```
- `renderer.h` (student fills the tables) — **the table the assembly course extends**:
  ```c
  typedef struct Renderer {
      const char *name;
      void     (*clear)(uint32_t color);
      void     (*fill_rect)(int x, int y, int w, int h, uint32_t color);
      uint32_t (*rgb)(uint8_t r, uint8_t g, uint8_t b);
      uint32_t (*shade_color)(uint32_t color, uint32_t factor);
      void     (*draw_wall_column)(uint32_t *buf, int x, int line_height, uint32_t color);
      void     (*draw_textured_column)(uint32_t *buf, int x, int line_height, const Texture *tex, int tex_x, uint32_t factor);
      bool     (*cast_ray)(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);
      void     (*render_frame)(uint32_t *buf, const Map *map, const Player *player);
  } Renderer;
  extern const Renderer renderer_c;        // name "C": all C functions, render_frame (textured)
  extern const Renderer renderer_flat;     // name "C flat": same, but render_frame_flat
  extern const Renderer *const renderers[];
  extern const int renderer_count;         // 2 in the C course; the assembly course appends &renderer_asm
  extern const Renderer *renderer;         // the active table; starts as &renderer_c
  void renderer_select(int index);         // renderer = renderers[index % renderer_count]
  ```
- `render.h` additions (student): `void render_frame_flat(uint32_t *buf, const Map *map, const Player *player);` (render without textures) and `void render_minimap(uint32_t *buf, const Map *map, const Player *player);` (an 11×11-tile window centred on the player's tile, 4 px per tile, top-left corner at (272, 4), player as a 2×2 `0xFFFF00` dot at the centre cell, outside-map tiles drawn as wall). `render.c` calls `renderer->cast_ray`, `renderer->draw_wall_column`, `renderer->draw_textured_column`, `renderer->shade_color` instead of the functions directly.
- [ ] **Step 1: Write the agent files** (`font.c`, `state.h`, `log_set_output`, `key_name`), the stubs and `lessons/keys.txt` (comment lines explaining the format, example lines `# turn_left Q` / `# turn_right E` commented out).
- [ ] **Step 2: Makefile:** add `font text log actions renderer` to `GAME`; new tests `test_text` (`text.o font.o draw.o`), `test_log` (`log.o`), `test_actions` and `test_renderer` (link the game objects except `main.o` and `window.o`); add them to `TESTS`.
- [ ] **Step 3: Run `make run`.** Expected: builds; plays as in M9 (`main.c` unchanged yet).

### Task 3: Failing tests

**Files:**
- Create: `tests/test_text.c`, `tests/test_log.c`, `tests/test_actions.c`, `tests/test_renderer.c`, `tests/keys/good.txt`, `tests/keys/bad.txt`
- Modify: `tests/test_input.c`

- [ ] **Step 1: `test_text.c`** (into a cleared test buffer): `draw_char(0,0,'A',c)` sets exactly the pixels whose font bits are 1 (compared cell by cell with `font_glyph('A')`) and column 5 stays 0 "spacing column empty"; `'a'` draws the same as `'A'`; `' '` sets 0 pixels; `draw_char(318,0,'W',c)` and `draw_char(-3,-3,'H',c)` → no ASan, only in-range pixels "clipped"; `draw_text(0,0,"AB",c)` returns 12 and the `B` part equals `draw_char(6,0,'B',c)`; `draw_textf(…, "FPS %d", 60)` returns 36 and the pixels equal `draw_text("FPS 60")`; `draw_textf` with `"%s"` of 200 `A`s returns 762 (127 × 6) "truncated to 127 characters", no ASan.
- [ ] **Step 2: `test_log.c`:** `log_set_output(tmpfile())`; `log_debug("x=%d name=%s", 3, "abc")` → the file contains exactly `[debug] x=3 name=abc\n`; `log_debug("%.2f", 1.5f)` → `[debug] 1.50\n`; `log_set_output(NULL)` afterwards.
- [ ] **Step 3: `test_input.c` addition (`fps_update`, in order):** three calls with 0.125 → `0.0` each; the fourth → `8.0`; then seven calls with 0.0625 → `8.0` each; the eighth → `16.0`.
- [ ] **Step 4: `test_actions.c`:** `key_from_name`: `"W"`→`KEY_W`, `"LEFT"`→`KEY_LEFT`, `"F12"`→`KEY_F12`, `"Q"`→`KEY_Q`, `"w"`→`KEY_COUNT` "case matters", `""`→`KEY_COUNT`, `"SPACEBAR"`→`KEY_COUNT`. Dispatch with a test table `{{"a",KEY_M,count_call},{"b",KEY_M,count_call},{"c",KEY_W,NULL}}`: `KEY_M` → returns 2 and the callback ran twice "both callbacks run"; `KEY_W` → 0 "NULL action skipped"; `KEY_Q` → 0. Defaults: `binding_key(bindings, BINDING_COUNT, "forward")`=`KEY_W`, `"toggle_map"`=`KEY_M`, `"renderer"`=`KEY_TAB`, `"quit"`=`KEY_ESCAPE`, `"nope"`=`KEY_COUNT`. Actions on a `GameState g = {0}`: `action_toggle_map` twice → true then false; `action_quit` → `running == false`; `action_next_renderer` → index 1 and `renderer == renderers[1]`, again → index 0 and `renderer == &renderer_c` "wraps". Rebinding on a copy of `bindings`: `bindings_set(copy,…,"turn_left",KEY_Q)` → true and `binding_key` → `KEY_Q`; `"nope"` → false. `bindings_load(copy,…,"tests/keys/good.txt")` (`# comment`, blank line, `turn_left Q`, `turn_right E`) → 2, keys Q/E; `bad.txt` (`turn_left Q`, `jump SPACE`, `forward NOPE`) → 1; `tests/keys/missing.txt` → -1. `action_screenshot` with `screenshot_dir = ".build"`, count 0 → count 1 and `.build/screenshot-001.ppm` opens with `fopen(…, "rb")`; again → `.build/screenshot-002.ppm`.
- [ ] **Step 5: `test_renderer.c`:** `renderer == &renderer_c` at start; names `"C"` and `"C flat"`; `renderer_c.draw_wall_column == draw_wall_column`, `renderer_flat.render_frame == render_frame_flat`; every pointer in both tables non-NULL; `renderer_count == 2`; `renderer_select(1)` → `&renderer_flat`; `renderer_select(2)` → `&renderer_c`. Spy: `Renderer spy = renderer_c; spy.draw_wall_column = spy_column;` (counts calls, then calls the real one) `renderer = &spy;` `render_frame_flat(buf, &map, &player)` on R1 → spy called 320 times "render.c calls through the table"; restore `renderer = &renderer_c`. `render_minimap` (T1, player (2.5,3.5)): (294,26) = `0xFFFF00`; (273,5) = `COLOR_WALL` (map tile (−3,−2)); (305,33) = `COLOR_FLOOR` (map tile (5,5)); (271,26) untouched.
- [ ] **Step 6: Run `make test`.** Expected: the new checks FAIL except "NULL action skipped", `KEY_Q` → 0 (stub returns 0), the `fps_update` 0.0 checks, `' '` sets 0 pixels, and "(271,26) untouched"; `test_renderer` FAILs on the table checks; older tests still ok.

### Task 4: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m10_1_function_pointers.c`, `lessons/m10_2_variadic.c`, `lessons/m10_3_snprintf.c`, `lessons/m10_4_bitmap_font.c`; **only if M11 will be skipped:** `lessons/m10_5_qsort_and_void.c`
- Modify: the new `.c` files' comment blocks, `lessons/render.c`, `main.c`, `lessons/00_READ_ME_FIRST.c` (M10 now; list the keys O, N, Tab, F12 and `keys.txt`)

- [ ] **Step 1: `m10_1_function_pointers.c`.**
  - Explains: a function has an address; `int (*op)(int, int) = add;` and calling `op(2, 3)`; `typedef int (*BinOp)(int, int);`; a table of structs holding names and function pointers (Python: a dict of functions); callbacks: passing a function to another function; `NULL` function pointers and checking them; designated initialisers `{ .name = "add", .fn = add }`.
  - Worked examples: calculator table `{ {"+", add}, {"*", mul} }` with lookup by name; `apply_all(int *a, int n, int (*f)(int))` with `double_it` and `negate`.
  - Mistakes: assigning a function with the wrong parameters → `error: incompatible function pointer types initializing 'BinOp' (aka 'int (*)(int, int)') with an expression of type 'int (int)' [-Wincompatible-function-pointer-types]`; calling instead of naming (`op = add(1, 2);`) → `error: incompatible integer to pointer conversion assigning to 'BinOp' (aka 'int (*)(int, int)') from 'int' [-Wint-conversion]`; calling a `NULL` function pointer → `AddressSanitizer: SEGV on unknown address 0x000000000000`.
  - Warm-ups: (1) add `{"-", sub}` → `7 - 3 = 4`; (2) `void for_each_char(const char *s, void (*fn)(char))` with a callback that prints upper-case → `HELLO`; (3) `BinOp find_op(const char *name)` returning `NULL` for unknown names; `find_op("/")` → `no such op: /`.
- [ ] **Step 2: `m10_2_variadic.c`.**
  - Explains: `...` (Python `*args`, but the function can't see how many or what types — the format string or a count tells it); `va_list`, `va_start(ap, last_named)`, `va_arg(ap, type)`, `va_end`; default promotions (`float` → `double`, `char`/`short` → `int`); forwarding to `vprintf`/`vfprintf`/`vsnprintf`; a `va_list` can be used once (`va_copy` for twice).
  - Worked examples: `int sum_ints(int count, ...)`; `void tagged(const char *tag, const char *fmt, ...)` → `[tag] …`.
  - Mistakes: no `<stdarg.h>` → `error: use of undeclared identifier 'va_list'`; `va_arg(ap, float)` → `warning: second argument to 'va_arg' is of promotable type 'float'; this va_arg has undefined behavior because arguments will be promoted to 'double' [-Wvarargs]`; passing the wrong type for `%d` in your own function gives **no** warning (the compiler can't check) — the output shows garbage.
  - Warm-ups: (1) `int max_of(int count, ...)` → `max_of(4, 3, 9, 2, 7) = 9`; (2) `void shout(const char *fmt, ...)` → `shout("level %d", 2)` prints `!! level 2 !!`.
- [ ] **Step 3: `m10_3_snprintf.c`.**
  - Explains: `sprintf` can write past the end; `snprintf(buf, sizeof buf, fmt, …)` never does and returns the length it *wanted*, so `>= sizeof buf` means it was cut; building a string piece by piece with an offset; `%03d` for numbered files.
  - Worked examples: `"FPS %3d"`, a truncation demo returning 11 for an 8-byte buffer, `make_name("shot", 7)` → `shot-007.ppm`.
  - Mistakes: `sprintf(b, "hello")` into `char b[4]` → `warning: 'sprintf' will always overflow; destination buffer has size 4, but format string expands to at least 6 [-Wformat-overflow]`; `snprintf(b, sizeof b, …)` where `b` is a `char *` parameter (sizeof is 8, not the buffer size).
  - Warm-ups: (1) format `X 3.52 Y 7.10` from two floats; (2) detect truncation into `char small[8]` and print `truncated (needed 15)`.
- [ ] **Step 4: `m10_4_bitmap_font.c`.**
  - Explains: a glyph as 7 rows of 5 bits; testing a bit `(row >> (4 - col)) & 1` (M7 again); drawing = for each set bit, set a pixel; spacing; clipping.
  - Worked example: a 5×7 `'A'` drawn in the terminal with `#` and `.`.
  - Warm-up: given glyphs for `H` and `I`, print `HI` side by side with one blank column between (expected 7 lines shown).
- [ ] **Step 5 (only if M11 is skipped): `m10_5_qsort_and_void.c`** — the content of M11's `m11_1_void_pointers.c` and `m11_2_qsort.c` combined (see the M11 plan), with the same worked examples and mistakes, and warm-ups: sort `{3.5, 1.25, 2.0}` descending → `3.50 2.00 1.25`; sort an array of `const char *` names with a comparator that calls `strcmp` through `const char *const *` → `brick stone wood`.
- [ ] **Step 6: Comment blocks above each `TODO(you)`:**
  - **`draw_char`** — Approach: get the glyph; two loops (row, col); test the bit; store into `buf` only if the pixel is on screen (`put_pixel` can't be used: it writes the global `pixels`, and the tests draw into their own buffer). H1: m10_4. H2: `const uint8_t *g = font_glyph(c);`. H3: `if ((g[row] >> (FONT_W - 1 - col)) & 1)` then the same four-sided bounds test as M1's `put_pixel`, then `buf[py * WIDTH + px] = color;`.
  - **`draw_text`** — loop over characters until `'\0'`, advancing `FONT_W + 1`; return the total advance.
  - **`draw_textf`** — H1: m10_2 `tagged`. H2: `char line[128]; va_list ap; va_start(ap, fmt); vsnprintf(line, sizeof line, fmt, ap); va_end(ap);`. H3: return `draw_text(buf, x, y, line, color)`.
  - **`log_debug`** — `fputs("[debug] ", out)`, `vfprintf`, `fputc('\n', out)`, where `out` is the file set by `log_set_output` or `stderr`.
  - **`fps_update`** — two `static` locals (frames, time); like M2's `delta_time` memory.
  - **`bindings[]`** — H1: m10_1's calculator table. H2: `{ "forward", KEY_W, NULL },` … `{ "toggle_map", KEY_M, action_toggle_map },`. H3: twelve rows, in the order listed in `actions.h`.
  - **`action_*`** — each is one or two lines on `game`; `action_screenshot` uses `snprintf(path, sizeof path, "%s/screenshot-%03d.ppm", game->screenshot_dir, game->screenshot_count + 1)`, `ppm_save`, increments the count and `log_debug("saved %s", path)`.
  - **`bindings_dispatch`, `binding_key`, `bindings_set`, `key_from_name`** — loops with `strcmp` and `NULL` checks. H3 for dispatch: `if (table[i].key == key && table[i].on_press != NULL) { table[i].on_press(game); n++; }`.
  - **`bindings_load`** — `fgets` loop; skip `#` and empty lines; `sscanf(line, "%31s %15s", name, keyname) == 2`; `key_from_name`; `bindings_set`; count successes; `log_debug` the lines it skips.
  - **`renderer.c`** — the two tables with designated initialisers (`.name = "C", .clear = clear, …`), `renderers[] = { &renderer_c, &renderer_flat }`, `renderer_count = 2`, `renderer = &renderer_c`, `renderer_select`.
  - **`render.c`** — replace direct calls with `renderer->…`; split `render_frame` into a `static void render_walls(…, const TextureSet *tex)` used by `render_frame` (current textures) and `render_frame_flat` (`NULL`); `render_minimap`.
  - **`main.c`** — a `GameState game` replacing the loose locals (`running = true`, `screenshot_dir = "lessons"`); `bindings_load(bindings, BINDING_COUNT, "lessons/keys.txt")`; each frame: for every `Key k`, `if (key_pressed_edge(k, window_key_down(k))) bindings_dispatch(bindings, BINDING_COUNT, &game, k);`; movement keys via a `static PlayerInput read_player_input(void)` using `binding_key`; `game.fps = fps_update(dt)`; draw with `renderer->render_frame(pixels, &game.map, &game.player)`; then mini-map and overlay (`draw_textf` lines `FPS %.0f`, `X %.2f Y %.2f A %.0f`, `%s` with `renderer->name`); the loop condition becomes `game.running && window_frame(pixels)`.
- [ ] **Step 7: Run the lesson programs.** Expected: no warnings, worked-example output present.

### Task 5 (student): Warm-ups, then the overlay and bindings

**Files:**
- Modify: `lessons/m10_*.c`; `lessons/text.c`, `log.c`, `input.c`, `actions.c`, `renderer.c`, `render.c`, `main.c`, `lessons/keys.txt`

- [ ] **Step 1 (warm-up):** Lessons m10_1 → m10_4 (and m10_5 if M11 is skipped) with their warm-ups.
- [ ] **Step 2:** `draw_char`, `draw_text`. Run `make test`: the `draw_char`/`draw_text` checks ok, no ASan.
- [ ] **Step 3:** `log_debug`. Run `make test`: `test_log` all ok.
- [ ] **Step 4:** `draw_textf`. Run `make test`: `test_text` all ok, including truncation.
- [ ] **Step 5:** `fps_update`. Run `make test`: the fps sequence passes.
- [ ] **Step 6:** `action_*` functions, then the `bindings[]` table. **Step 7:** `bindings_dispatch`, `binding_key`, `bindings_set`, `key_from_name`, `bindings_load`. Run `make test`: everything in `test_actions` except the renderer-dependent checks ok.
- [ ] **Step 8:** `main.c` with `GameState` and the binding loop. **Movement check:** `make run` — WASD and ←/→ still move and turn, M toggles the map, Escape quits with code 0.
- [ ] **Step 9:** `renderer.c` tables and `renderer_select`; `render.c` through `renderer->`, `render_frame_flat`, `render_minimap`. Run `make test`: `all checks passed` everywhere.
- [ ] **Step 10:** Overlay and mini-map in `main.c`. **Movement check:** `make run`: O shows `FPS 60`, position and angle changing as you walk and turn, and `C`; Tab switches to `C flat` (flat walls) and back; N shows the mini-map following you; F12 (fn+F12) prints `[debug] saved lessons/screenshot-001.ppm`, then `-002`.
- [ ] **Step 11:** Rebinding: uncomment `turn_left Q` and `turn_right E` in `lessons/keys.txt`, `make run`: Q/E turn, ←/→ no longer do; a typo line (`turn_lft Q`) prints a `[debug]` line and is ignored. Restore the file.
- [ ] **Step 12 (only if M11 is skipped):** `int compare_names(const void *a, const void *b)` and `void bindings_sorted_names(const Binding *table, int count, const char *out[])` (fills `out` with the names, then `qsort`) in `actions.c`; the overlay lists the sorted bindings as `name KEY` lines. Test (agent adds to `test_actions.c` in this case): `out[0]` is `"back"`, `out[11]` is `"turn_right"`.
- [ ] **Step 13:** Agent review: function pointer types and `NULL` checks, `va_list` handling, `snprintf` sizes, why `render.c` calls through `renderer->`. Check-in questions: (1) "What would happen if `bindings_dispatch` called `on_press` without checking for `NULL`, and where in the table would that bite?" (2) "Why can the assembly course swap only `draw_wall_column` and still use your C `render_frame`?"
