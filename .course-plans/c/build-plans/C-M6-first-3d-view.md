# M6 "The First 3D View, Walkable Straight Away": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (stubs, failing tests, lesson programs and the comments above each `TODO(you)`), then reviews.
> Pointer arithmetic, undefined behaviour and `lldb` are explained and practised in lesson programs first. Hints are
> graded and never give the full solution.

**Goal:** One wall slice per screen column turns the map into a first-person 3D view. It is walkable the moment it
appears, the fisheye distortion is fixed, and M toggles back to the top-down view with rays.

**Architecture:** `render_frame(buf, map, player)` fills the top half of `buf` with ceiling and the bottom half with
ground (pointer loops), then for each column `x` casts a ray at `column_angle(player->angle, x)`, converts the distance
to the perpendicular distance (`distance · cos(ray angle − player angle)`), turns it into a height with
`wall_line_height`, and draws it with `draw_wall_column(buf, x, height, color)`, which walks the buffer with a pointer
`WIDTH` elements at a time. The 3D functions take the buffer as a pointer (`uint32_t *buf`) — this is also the shape the
assembly course re-implements (`draw_wall_column` in A5, `render_frame` in A9).

**Tech Stack:** C17, Apple clang, make, `lldb` (CLT), AddressSanitizer + UBSan.

**Spec:** `course-plans/1-c-course.md` (milestone M6)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common` (`-fno-common` is what lets AddressSanitizer guard the global `pixels`).
- Layout: code, lesson programs and assets in `raycast/lessons/`; tests in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** the 3D view is walkable the moment it first draws (Task 4 Step 6), with the same controls; M toggles the top-down view.
- **Student knows C from M1–M5 only:** Python side-by-side, runnable worked example (similar, not the exercise), exact messages.

## Review Focus

1. **Walls taller than the screen** (`line_height` 1000 when you stand close): only rows 0–199 are written, nothing outside `buf`. Pinned in `tests/test_draw.c` ("taller than screen"), with ASan watching.
2. **Distance 0 or negative**: `wall_line_height(0.0f)` returns `MAX_LINE_HEIGHT` instead of converting `inf` to `int` (undefined behaviour; UBSan says `inf is outside the range of representable values of type 'int'`). Pinned in `tests/test_render.c`.
3. **Fisheye fixed**: facing a flat wall 7.5 tiles away, columns 60, 160 and 260 all draw 32 (±1) wall pixels; without the cosine fix the side columns draw 29. Pinned.
4. **Edge columns**: `x = 0` and `x = 319` draw; `x = -1` and `x = 320` draw nothing. Pinned.
5. **Draw into `buf`, not the global**: drawing into a separate test buffer leaves `pixels` untouched; a column with no wall (open map) leaves only ceiling/ground. Pinned.

## Basics covered (student practice)

| C basic (spec M6) | Where the student types it |
|---|---|
| Pointer arithmetic (walking the buffer column by column) | m6_1 warm-ups 1–3; `draw_wall_column` (Task 4 Step 2), ceiling/ground loops in `render_frame` (Step 5) |
| Arrays decaying to pointers | m6_2 warm-ups 1–2; passing `pixels` to `render_frame(uint32_t *buf, …)` in `main.c` (Step 6) |
| Bounds checking | m6_3 warm-up 1; clamping in `draw_wall_column` (Step 2), the cap in `wall_line_height` (Step 3) |
| `lldb`: breakpoints, stepping, watching | m6_4 warm-up; the game session in Step 8 |
| Undefined behaviour and the sanitizer | m6_3 warm-ups 2–3; the deliberate-break experiment in Step 7 |

---

### Task 1: Stubs

**Files:**
- Modify: `lessons/draw.h`/`draw.c`, `lessons/ray.h`/`ray.c`, `lessons/render.h`/`render.c` (stubs), `Makefile` (`test_render` and `test_draw` link lines)

**Interfaces:**
- Consumes: `cast_ray`, `RayHit`, `FOV`, `vec2_from_angle` (M5); `Map`, `Player`; `draw_map_topdown`, `draw_rays_topdown`, `key_pressed_edge`.
- Produces:
  ```c
  // draw.h  (assembly course A5 re-implements this one; keep the signature)
  void draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);
       // rows (HEIGHT - line_height) / 2 ... that + line_height - 1 of column x get `color`, clipped to 0..HEIGHT-1;
       // nothing if x is off-screen or line_height <= 0; other pixels untouched
  // ray.h
  float column_angle(float player_angle, int x);
       // player_angle + atanf((2.0f * x / WIDTH - 1.0f) * tanf(FOV / 2)); x = WIDTH/2 gives player_angle exactly
  // render.h
  #define WALL_SCALE      240.0f          // on-screen height in pixels of a wall 1 tile away
  #define MAX_LINE_HEIGHT (HEIGHT * 8)    // cap for very close walls
  #define COLOR_CEILING   0x383848
  #define COLOR_GROUND    0x585040
  #define COLOR_WALL_3D   0xB0B0C0
  int  wall_line_height(float perp_distance);  // (int)(WALL_SCALE / d); MAX_LINE_HEIGHT when d <= WALL_SCALE / MAX_LINE_HEIGHT
  void render_frame(uint32_t *buf, const Map *map, const Player *player);   // assembly course A9 target
       // rows 0..HEIGHT/2-1 COLOR_CEILING, rows HEIGHT/2..HEIGHT-1 COLOR_GROUND, then one wall slice per column
  ```
- [ ] **Step 1: Add the stubs** (empty bodies / `return 0`). `test_draw` now also links nothing new; `test_render` links `render.o map.o player.o draw.o ray.o vec2.o`.
- [ ] **Step 2: Run `make run`.** Expected: builds, no warnings; the game plays as in M5 (`main.c` isn't changed yet).

### Task 2: Failing tests

**Files:**
- Modify: `tests/test_draw.c`, `tests/test_ray.c`, `tests/test_render.c`

- [ ] **Step 1: `draw_wall_column`** (into `static uint32_t other[WIDTH * HEIGHT]`, cleared to 0; global `pixels` cleared to 0 first): x=10, h=100 → column 10 rows 50–149 are `c`, `count_color(other, c) == 100`, (10,49), (10,150), (11,100) are 0; h=101 → rows 49–149, 101 pixels "odd height"; h=1000 → 200 pixels "taller than screen"; h=0 and h=-5 → 0 pixels; x=-1 and x=320 → 0 pixels; x=0, h=200 → 200 pixels; x=319, h=200 → (319,199) set "last column"; `count_color(pixels, c) == 0` "draws into buf, not pixels".
- [ ] **Step 2: `column_angle`:** `(1.0f, 160)` == 1.0f exactly "centre column looks straight ahead"; `(0, 0)` ≈ `-FOV/2` (±1e-5); `(0, 319)` is > 0 and < `FOV/2`; `(0, 80)` ≈ `-column_angle(0, 240)` "symmetric".
- [ ] **Step 3: `wall_line_height`:** 1.0→240; 2.0→120; 0.5→480; 7.5→32; 1000.0→0; 0.1→1600; 0.0→1600 "distance 0 is capped"; -1.0→1600 — with no UBSan report.
- [ ] **Step 4: `render_frame`** (map R1 from M5: border + wall column 10; player (2.5, 5.5), angle 0; draw into `other`): (160,100) is `COLOR_WALL_3D`; (160,84) and (160,115) wall, (160,83) `COLOR_CEILING`, (160,116) `COLOR_GROUND`; (160,0) ceiling, (160,199) ground; wall pixels in column 160 = 32; columns 60 and 260 each have 32 ±1 wall pixels "fisheye fixed"; `pixels` unchanged. OPEN map from M5, player (2.5,3.5) angle `PI` (facing the gap): column 160 has 0 wall pixels and (160,100) is `COLOR_GROUND` "no wall: nothing drawn".
- [ ] **Step 5: Run `make test`.** Expected: no warnings; the new checks FAIL except the ones a do-nothing stub passes: the `draw_wall_column` "0 pixels" cases, "draws into buf, not pixels", `wall_line_height(1000)→0`, and "no wall: nothing drawn" fails (no ground drawn). Older checks still ok.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m6_1_pointer_arithmetic.c`, `lessons/m6_2_arrays_and_pointers.c`, `lessons/m6_3_undefined_behaviour.c`, `lessons/m6_4_lldb.c`
- Modify: `lessons/draw.c`, `ray.c`, `render.c`, `main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M6 now)

- [ ] **Step 1: `m6_1_pointer_arithmetic.c`.**
  - Explains: `p + 1` moves one *element* (4 bytes for `uint32_t`), not one byte; `*(p + i)` is `p[i]`; a pointer to "one past the end" as a stop sign (`p < end`); `p += W` jumps one row in a 1D grid, so a column is walked with a stride; pictures of a 4×3 grid with arrows.
  - Worked examples: `sum_with_pointer(const int *a, int n)`, `print_column(const char *grid, int w, int h, int col)` on a 1D char grid.
  - Mistakes: walking one past the end of a global array → `AddressSanitizer: global-buffer-overflow` … `WRITE of size 4` … `is located 0 bytes after global variable 'grid'`; mixing up `*p++` and `(*p)++` (the comment shows both outputs).
  - Warm-ups: (1) fill `int a[10]` with 0…9 using only a pointer (no `[]`) → `0 1 2 3 4 5 6 7 8 9`; (2) print every 3rd element with `p += 3` while `p < end` → `0 3 6 9`; (3) set column 2 of a 4×3 char grid (stored 1D, all `.`) to `X` with a stride, then print the grid → `..X.` three times.
- [ ] **Step 2: `m6_2_arrays_and_pointers.c`.**
  - Explains: an array's name turns into a pointer to its first element when passed or used in arithmetic (`a == &a[0]`); in a parameter list `int a[]` means `int *a`; so a function can't know the length — pass it; `sizeof` in the caller vs in the function.
  - Worked example: `fill(int *dst, int n, int v)` called with an array; `sizes()` printing `sizeof` inside and outside.
  - Mistakes: `sizeof(buf)` on an array parameter → `warning: sizeof on array function parameter will return size of 'uint32_t *' (aka 'unsigned int *') instead of 'uint32_t[64000]' (aka 'unsigned int[64000]') [-Wsizeof-array-argument]`.
  - Warm-ups: (1) print `sizeof` of `int a[10]` in `main` and inside a function taking `int a[]` → `in main: 40` and `in function: 8`; (2) `int count_above(const int *a, int n, int limit)` on `{4, 9, 1, 7}` with 5 → `2`.
- [ ] **Step 3: `m6_3_undefined_behaviour.c`.**
  - Explains: undefined behaviour = the C standard makes no promise (the program may seem fine, crash, or misbehave later; Python always raises an exception instead); the common kinds; what each sanitizer catches and what it can't (reading an uninitialised local is not caught); clamping as the cure: `clamp_int(v, lo, hi)`. A `#define DEMO 0` at the top selects demo 1–4; each demo is triggered by the student changing it.
  - Worked demos and their exact reports: (1) `INT_MAX + 1` → `runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'`; (2) `(int)(240.0f / 0.0f)` → `runtime error: inf is outside the range of representable values of type 'int'`; (3) `a[10]` in `int a[10]` → `runtime error: index 10 out of bounds for type 'int[10]'`; (4) writing through a pointer one past a global array → `AddressSanitizer: global-buffer-overflow`.
  - Warm-ups: (1) write `int clamp_int(int v, int lo, int hi)`: `clamp_int(-5,0,199)` → `0`, `(250,0,199)` → `199`, `(42,0,199)` → `42`; (2) set `DEMO 2`, read the message, then fix demo 2 by checking the divisor first so it prints `capped: 1600`; (3) set `DEMO 4`, read which line and which variable ASan names.
- [ ] **Step 4: `m6_4_lldb.c`.**
  - Explains: `lldb .build/m6_4_lldb`; `b m6_4_lldb.c:NN` (breakpoint at a line), `b column_sum` (at a function), `run`, `v` (`frame variable`: all locals), `p expr` (print anything, e.g. `p *p`, `p p - grid`), `n` (next line), `s` (step into), `finish`, `bt` (who called whom), `watchpoint set variable total` + `c` (stop whenever it changes), `breakpoint modify -c 'x == 160' 1` (conditional), `q`. The comment shows what each command prints in this program (e.g. `(int) $0 = 42`).
  - Worked example: `column_sum(const int *grid, int w, int h, int col)` with a planted bug (the stride is `w + 1`), whose output is wrong.
  - Warm-up: find the bug with a breakpoint in `column_sum` and `p p - grid` on each round (the offsets go 2, 7, 12 instead of 2, 6, 10), fix it → `column 2 sum: 15`.
- [ ] **Step 5: Comment blocks above each `TODO(you)`:**
  - **`draw_wall_column`** — Approach: on paper with h=100 and h=101: first row, last row; then clamp first to ≥ 0 and last to ≤ `HEIGHT − 1`; then point at the first pixel and step down `WIDTH` at a time. H1: m6_1 warm-up 3 is the same walk. H2: `uint32_t *p = buf + top * WIDTH + x;` then `for (int y = top; y <= bottom; y++) { *p = color; p += WIDTH; }`. H3: reject off-screen `x` and `line_height <= 0` first; top = (HEIGHT − h)/2, bottom = top + h − 1, clamp both.
  - **`column_angle`** — Approach: turn x into a number from −1 (left edge) to +1 (right edge); scale by `tanf(FOV / 2)`; `atanf` gives the angle offset. H1: centre column → offset 0. H2: `float camera = 2.0f * x / WIDTH - 1.0f;`. H3: return player_angle + atanf(camera · tanf(FOV / 2)).
  - **`wall_line_height`** — Approach: what does `240 / d` do as d shrinks to 0? decide the limit *before* dividing. H1: m6_3 warm-up 2. H2: `if (perp_distance <= WALL_SCALE / MAX_LINE_HEIGHT) { return MAX_LINE_HEIGHT; }`. H3: otherwise return (int)(WALL_SCALE / perp_distance).
  - **`render_frame`** — Approach: (1) ceiling: a pointer from `buf` to `buf + WIDTH * HEIGHT / 2`; ground: from there to the end; (2) for every column: angle, ray direction, `cast_ray`; if it hit, perpendicular distance, height, `draw_wall_column`. First try it **without** the cosine and look at a flat wall (it bulges — fisheye), then add it. H1: the perpendicular distance is the distance measured straight ahead, not along the slanted ray. H2: `for (uint32_t *p = buf; p < buf + WIDTH * HEIGHT / 2; p++) { *p = COLOR_CEILING; }`. H3: `float a = column_angle(player->angle, x); RayHit hit; if (cast_ray(map, player->pos, vec2_from_angle(a), &hit)) { float perp = hit.distance * cosf(a - player->angle); … }`.
  - **`main.c`** — `bool show_map = false;` toggled with `key_pressed_edge(KEY_M, …)`; if `show_map`: `clear(0)`, top-down map and rays; else `render_frame(pixels, &map, &player)`. H1: `show_map = !show_map;`. H2/H3: the two drawing branches in an `if`/`else`.
- [ ] **Step 6: Run the lesson programs.** Expected: no warnings, worked-example output present (demos off by default).

### Task 4 (student): Warm-ups, then the 3D view

**Files:**
- Modify: `lessons/m6_*.c` (warm-ups); `lessons/draw.c`, `ray.c`, `render.c`, `main.c`

- [ ] **Step 1 (warm-up):** Lessons m6_1 → m6_4 with their warm-ups.
- [ ] **Step 2:** `draw_wall_column`. Run `make test`: every `draw_wall_column` check ok, no ASan report.
- [ ] **Step 3:** `wall_line_height`. Run `make test`: eight checks ok, no UBSan report.
- [ ] **Step 4:** `column_angle`. Run `make test`: four checks ok.
- [ ] **Step 5:** `render_frame`, first without the cosine fix: `make test` shows "fisheye fixed" FAIL (29 pixels at the sides). Add the fix: `all checks passed`.
- [ ] **Step 6:** `main.c` toggle. Run `make run`. **Movement check:** the game opens in 3D; W walks towards what's in the middle of the screen, ←/→ turn the view, A/D sidestep, walls stop you (walking up to a wall fills the screen with wall without any sanitizer report); M switches to the top-down map with rays and back; your position and direction match in both views.
- [ ] **Step 7:** UB experiment (undo after): remove the clamp of `bottom` in `draw_wall_column`, run `make test` → `AddressSanitizer: global-buffer-overflow` (or `heap`/`stack` depending on the buffer) naming `draw.c` and the line; remove the cap in `wall_line_height` → `runtime error: inf is outside the range of representable values of type 'int'`.
- [ ] **Step 8:** lldb in the game: `lldb .build/raycaster`, `b render_frame`, `run`, `p *player` (shows `pos` and `angle`), `p map->width` (`20`); then `breakpoint delete`, set a breakpoint on the `cast_ray` line in `render_frame`, `breakpoint modify -c 'x == 160' 2`, `c`, `n`, `p hit` (distance, point, tile, side match what you see), `q`.
- [ ] **Step 9:** Agent review: pointer walk and clamping, decay of `pixels`, the cosine fix, why `buf` is a parameter. Check-in questions: (1) "In `draw_wall_column`, why is the step `p += WIDTH` and not `p += 1`?" (2) "Name one kind of undefined behaviour the sanitizer caught for you, and one it can't catch."
