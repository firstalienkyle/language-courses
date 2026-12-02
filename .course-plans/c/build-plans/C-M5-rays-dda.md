# M5 "Rays on the Top-Down Map (DDA)": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (new prototypes and stubs, failing tests, lesson programs and the comments above each `TODO(you)`), then reviews.
> Pointers are brand new to the student: they are explained with pictures and typed in four lesson programs before the
> game code. Hints are graded and never give the full solution.

**Goal:** The student replaces the global `map`/`player` with pointers passed into functions, writes small `Vec2` helpers
and the DDA ray caster, and sees a fan of rays sweep across the top-down map, stopping at walls, as they walk and turn.

**Architecture:** `main` owns `Map map; Player player;` as local variables and passes `&map`/`&player`. Read-only access
is `const Map *`/`const Player *`. New `lessons/vec2.c` (functions returning `Vec2`), new module `lessons/ray.c`/`ray.h`
with `cast_ray`, `draw_line` in `draw.c`, `draw_rays_topdown` in `render.c`. Tests share helpers in `tests/test_util.h`.

**Tech Stack:** C17, Apple clang, make, `<math.h>` (`sinf`, `cosf`, `sqrtf`, `floorf`, `fabsf`).

**Spec:** `course-plans/1-c-course.md` (milestone M5)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`.
- Layout: code, lesson programs and assets in `raycast/lessons/`; tests in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** after the pointer refactor (Task 4 Step 4) the map must be walkable again before anything new is written; it ends walkable with rays.
- **Student knows no C syntax** beyond M1–M4: Python side-by-side, runnable worked example (similar, not the exercise), exact messages. M5 is explanation-heavy.

## Review Focus

1. **Rays along an axis** (`dir.x == 0` or `dir.y == 0`): no division by zero surprises, correct tile, side and distance (straight up from (2.5, 3.5) hits row 0 at distance 2.5, `SIDE_NS`). Pinned in `tests/test_ray.c`.
2. **Exact corner tie**: from (4.5, 4.5) along (0.7071, 0.7071) the two side distances are equal; the rule "step x only if `side_x < side_y`" makes the hit tile (5, 5), `SIDE_EW`, distance 0.7071. Pinned.
3. **Leaving an open map**: a ray that leaves the grid returns false, stops, and never reads outside `tiles`. Pinned.
4. **`hit == NULL`** is allowed (only the true/false answer is wanted). Pinned.
5. **Pointers change exactly what they point to**: `player_update(&a, …)` moves `a` and leaves another `Player b` untouched; `map` is only read (`const Map *`). Pinned in `tests/test_player.c`.

## Basics covered (student practice)

| C basic (spec M5) | Where the student types it |
|---|---|
| `math.h`: `sin`/`cos`/`sqrt`, radians | m5_3 warm-ups 1–2; `vec2_length`, `vec2_from_angle` (Task 4 Step 5), ray angles in `draw_rays_topdown` (Step 8) |
| Float precision | m5_3 warm-up 3; tolerance thinking in `cast_ray` (Step 6) |
| Functions returning structs | m5_2 warm-up 2; `vec2`, `vec2_add`, `vec2_scale`, `vec2_from_angle` (Step 5) |
| Pointers: `&`, `*` | m5_1 warm-ups 1–2; the refactor (Steps 2–4), `*hit = …` in `cast_ray` (Step 6) |
| Passing `Player *` so functions can change it | m5_2 warm-up 1; `player_update(Player *player, …)` (Step 3) |
| `NULL` | m5_1 warm-up 3; `if (hit != NULL)` in `cast_ray` (Step 6) |

---

### Task 1: New prototypes and stubs

**Files:**
- Modify: `lessons/map.h`, `lessons/player.h`, `lessons/render.h`, `lessons/draw.h` (prototypes only)
- Modify: `lessons/vec2.h`; Create: `lessons/vec2.c`, `lessons/ray.h`, `lessons/ray.c` (stubs)
- Modify: `lessons/draw.c`, `lessons/render.c` (append stubs), `Makefile`

**Interfaces:**
- Changed (student converts the bodies):
  ```c
  // map.h: the global `extern Map map;` is removed
  MapError map_load_text(Map *map, const char rows[MAP_H][MAP_W + 1]);
  Tile     map_get(const Map *map, int x, int y);
  bool     map_is_wall(const Map *map, float x, float y);
  // player.h (now includes map.h): the global `extern Player player;` is removed
  bool     player_update(Player *player, const Map *map, PlayerInput input, float dt);
  // render.h
  void     draw_map_topdown(const Map *map, const Player *player, uint32_t marker_color);
  ```
- Produced (new stubs, `TODO(you)`):
  ```c
  // vec2.h
  Vec2  vec2(float x, float y);
  Vec2  vec2_add(Vec2 a, Vec2 b);
  Vec2  vec2_scale(Vec2 v, float s);
  float vec2_length(Vec2 v);
  Vec2  vec2_from_angle(float angle);          // (cosf(angle), sinf(angle)), length 1
  // ray.h
  #define FOV DEG_TO_RAD(66.0f)                // field of view, radians
  typedef enum { SIDE_EW, SIDE_NS } Side;      // EW: the wall face points east/west (ray crossed a vertical grid line)
  typedef struct {
      float distance;    // t where point = origin + dir * t (the real distance when dir has length 1)
      Vec2  point;       // where the ray met the wall (or left the map)
      int   map_x, map_y;// the wall tile (or the first tile outside the map)
      Side  side;
  } RayHit;
  bool cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit); // true = hit a wall; false = left the map. hit may be NULL
  // draw.h
  void draw_line(int x0, int y0, int x1, int y1, uint32_t color);    // both ends included, clipped by put_pixel
  // render.h
  void draw_rays_topdown(const Map *map, const Player *player, int ray_count, uint32_t color);
  ```
- [ ] **Step 1: Edit the headers and add the stubs** (stubs return `(Vec2){0, 0}`, `0`, `false`, or do nothing). Add `vec2`, `ray` to `GAME`; link lines `test_vec2: test_vec2.o vec2.o`, `test_ray: test_ray.o ray.o map.o vec2.o`; `test_render` adds `ray.o vec2.o`; `test_player` adds `vec2.o`. Add `test_ray` to `TESTS`.
- [ ] **Step 2: Run `make run`.** Expected: compile errors `conflicting types for 'map_get'` (and the other converted functions): the student's refactor is the first job.

### Task 2: Shared test helpers and failing tests

**Files:**
- Create: `tests/test_util.h`, `tests/test_ray.c`
- Modify: `tests/test_map.c`, `tests/test_player.c`, `tests/test_render.c`, `tests/test_vec2.c`, `tests/test_draw.c`

- [ ] **Step 1: `tests/test_util.h`** (all `static`): `failures`, `check(name, cond)`, `near(a, b, eps)`, `at(buf, x, y)`, `count_color(buf, c)`, `finish()` (prints the summary, returns `failures`), and `MapError load_test_map(Map *map, const char *const rows[], int row_count)` which copies `MAP_H` rows into a `char grid[MAP_H][MAP_W + 1]` and calls `map_load_text(map, grid)` (rewritten in M8). Test maps become `static const char *const T1[] = { … };`. Move the existing tests onto it.
- [ ] **Step 2: Convert existing checks to pointers** (same values as M3): `load_test_map(&map, T1, MAP_H)`, `map_get(&map, …)`, `player_update(&p, &map, …)` on a local `Player p`, `draw_map_topdown(&map, &p, …)`. New check "only the pointed-to player moves": `Player a = {{2.5f,3.5f},0}, b = a;` update `&a` forward 0.1 s → `a.pos.x` ≈ 2.8, `b.pos.x` == 2.5.
- [ ] **Step 3: `test_vec2.c` additions:** `vec2(1,2)` → (1,2); `vec2_add((1,2),(3,4))` → (4,6); `vec2_scale((1,-2),3)` → (3,-6); `vec2_length((3,4))` → 5; `vec2_from_angle(0)` → (1,0); `vec2_from_angle(PI/2)` → (0,1) ±1e-6; `vec2_from_angle(DEG_TO_RAD(30))` → (0.8660, 0.5) ±1e-4.
- [ ] **Step 4: `test_ray.c`.** Maps: **R1** = border + a full wall in column 10 (rows 1–10); **R2** = border + one wall tile at (5,5); **OPEN** = border with row 3, column 0 open. From (2.5,3.5) in R1: dir (1,0) → true, tile (10,3), `SIDE_EW`, distance 7.5, point (10.0, 3.5); dir (−1,0) → tile (0,3), `SIDE_EW`, 1.5, point (1.0, 3.5); dir (0,−1) → tile (2,0), `SIDE_NS`, 2.5, point (2.5, 1.0); dir (0,1) → tile (2,11), `SIDE_NS`, 7.5. In R2 from (4.5,4.5) dir (0.70710678f, 0.70710678f) → tile (5,5), `SIDE_EW`, distance 0.7071 ±1e-4 "corner tie". OPEN from (2.5,3.5) dir (−1,0) → returns false "leaves the map". R1 with `hit == NULL` → returns true "NULL hit is allowed". Distances compared with `near(…, 1e-4f)`.
- [ ] **Step 5: `test_draw.c` additions (`draw_line`):** after `clear(0)`: (0,0)–(10,0) → 11 pixels; (3,3)–(3,3) → 1 pixel; (0,0)–(5,5) → 6 pixels and (3,3) set; (10,10)–(0,0) → 11 pixels and (5,5) set "reversed"; (−10,100)–(330,100) → exactly 320 pixels "clipped", no sanitizer report.
- [ ] **Step 6: `test_render.c` addition:** `clear(0)`, R1, player (2.5,3.5) angle 0, `draw_rays_topdown(&map, &p, 1, c)`: (100,56) is `c`; (170,56) is 0 "ray stops at the wall"; `count_color(pixels, c)` is 121.
- [ ] **Step 7:** Record the expected first run in the plan's terms: until the student finishes the refactor, `make test` stops at `conflicting types`; after it, the M3/M4 checks pass and the new `vec2`/`draw_line`/`cast_ray`/`draw_rays_topdown` checks FAIL, except `draw_line`-free ones that a stub satisfies by accident (none expected) and "leaves the map" (stub returns false).

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m5_1_pointers.c`, `lessons/m5_2_struct_pointers.c`, `lessons/m5_3_trig_and_floats.c`, `lessons/m5_4_dda_on_paper.c`
- Modify: `lessons/map.c`, `player.c`, `render.c`, `vec2.c`, `ray.c`, `draw.c`, `main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M5 now)

- [ ] **Step 1: `m5_1_pointers.c`.**
  - Explains: memory as numbered boxes (an ASCII picture with addresses); `&x` = the box number of x; `int *p` = a variable that holds a box number; `*p` = the box p points at (read and write); `%p` to print an address; Python names all refer to objects, while C copies values into parameters — so `void add_one(int n)` can't change the caller, `void add_one(int *n)` can; `NULL` = "points nowhere", check before use; out-parameters (a function filling in answers).
  - Worked examples: `add_one_copy` vs `add_one_pointer`, `swap(int *a, int *b)`, `divmod(int a, int b, int *q, int *r)`.
  - Mistakes: `int *p; *p = 5;` → `warning: variable 'p' is uninitialized when used here [-Wuninitialized]`; `add_one_pointer(x)` → `error: incompatible integer to pointer conversion passing 'int' to parameter of type 'int *'; take the address with & [-Wint-conversion]`; returning `&local` → `warning: address of stack memory associated with local variable 'v' returned [-Wreturn-stack-address]`; using a `NULL` pointer at run time → `AddressSanitizer: SEGV on unknown address 0x000000000000` … `Hint: address points to the zero page.`
  - Warm-ups: (1) `void triple(int *n)`: 7 → `21`; (2) `void min_max(int a, int b, int *lo, int *hi)` for (9, 3) → `lo 3 hi 9`; (3) `void maybe_set(int *p, int v)` that does nothing for `NULL`; calls with `NULL` and `&x` print `x = 5` and no crash.
- [ ] **Step 2: `m5_2_struct_pointers.c`.**
  - Explains: a pointer to a struct; `p->x` means `(*p).x`; `const Point *p` = "may look, may not change"; why big structs go by pointer (`sizeof(Map)` printed: ~1 KB copied per call otherwise) while small ones like `Vec2` are fine by value; returning a struct (`Point point_add(Point a, Point b)`) vs filling one through a pointer.
  - Worked examples: `Point` with `point_add` (returns a struct), `point_move(Point *p, float dx, float dy)`, `point_print(const Point *p)`.
  - Mistakes: `p.x` on a pointer → `error: member reference type 'Point *' is a pointer; did you mean to use '->'?`; `p->x` on a value → `error: member reference type 'Point' is not a pointer; did you mean to use '.'?`; `point_move(pt, …)` → `error: passing 'Point' to parameter of incompatible type 'Point *'; take the address with &`; writing through `const Point *` → `error: read-only variable is not assignable`.
  - Warm-ups: (1) `void size_grow(Size *s, int k)` doubles {3,4} with k=2 → `6x8`; (2) `Size size_max(Size a, Size b)` (larger w and larger h) for {3,9},{5,2} → `5x9`; (3) `void size_print(const Size *s)` used by both.
- [ ] **Step 3: `m5_3_trig_and_floats.c`.**
  - Explains: radians, unit vectors (`(cos a, sin a)` has length 1), `sqrtf`, `atan2f`; `float` has about 7 significant digits (`(float)16777217` prints `16777216`, `(float)1700000001` prints `1700000000.0`); `1.0f / 0.0f` is `inf`, `0.0f / 0.0f` is `nan`; never compare floats with `==`, use `fabsf(a - b) < eps`; Python floats are C `double`.
  - Worked examples: `unit_vector_demo()` (30° → `(0.866, 0.500)`, length `1.000`), `precision_demo()`, `bool near(float a, float b, float eps)`.
  - Mistakes: `abs(x)` on a float → `warning: using integer absolute value function 'abs' when argument is of floating point type [-Wabsolute-value]`; `f == 0.3` with `float f` → `warning: floating-point comparison is always false; constant cannot be represented exactly in type 'float' [-Wliteral-range]`; `0.1 + 0.2 == 0.3` (doubles) prints `0` with no message; `sqrt` without `<math.h>` → `error: call to undeclared library function 'sqrt' with type 'double (double)'; ISO C99 and later do not support implicit function declarations`.
  - Warm-ups: (1) distance between (1, 2) and (4, 6) → `5.000`; (2) 0°, 90°, 180°, 360° in radians with `%.4f` → `0.0000 1.5708 3.1416 6.2832`; (3) `near(0.1 + 0.2, 0.3, 1e-9)` → `near: yes` while `==` → `equal: no`.
- [ ] **Step 4: `m5_4_dda_on_paper.c`.**
  - Explains, with an ASCII grid: why marching in small steps (0.01) is slow and can skip a corner; the DDA idea: only look at the points where the ray crosses a grid line; `delta_x` = how far along the ray between two vertical lines (`|1 / dir.x|`), same for y; `side_x`/`side_y` = how far to the *next* vertical/horizontal line; always take the nearer crossing, step into that tile, check it. A full hand trace from (2.5, 3.5) along (0.6, −0.8) is written out as a table.
  - Worked example: `march_ray()` on a 6×6 char grid with step 0.01, printing the hit tile and the number of steps (hundreds), so the student sees why DDA (a handful of checks) is better. It is deliberately **not** DDA.
  - Warm-ups: (1) print `delta x 1.667  delta y 1.250` for dir (0.6, −0.8); (2) print the first side distances from (2.5, 3.5): `side x 0.833  side y 0.625  first crossing: y`; (3) continue for three crossings: `cross y -> tile (2, 2)`, `cross x -> tile (3, 2)`, `cross y -> tile (3, 1)`.
- [ ] **Step 5: Comment blocks above each `TODO(you)`:**
  - **Refactor (map.c, player.c, render.c, main.c)** — Approach: change one function at a time to match its new prototype; inside, `map.` becomes `map->`, `player.` becomes `player->`; then in `main.c` make `Map map; Player player;` locals and pass `&map`, `&player`. H1: m5_2's `point_move`. H2: `Tile map_get(const Map *map, int x, int y) { … map->tiles[y][x] … }`. H3: compile errors now point at every place still using a global; fix them top to bottom.
  - **`vec2_*`** — Approach: each is one `return` of a `Vec2`. H1: m5_2 `point_add`. H2: `return (Vec2){ a.x + b.x, … };`. H3: length is `sqrtf(x·x + y·y)`; from_angle is `(cosf, sinf)`.
  - **`cast_ray`** — Approach: on paper, redo m5_4's trace; then write it in this order: start tile; `delta_x`/`delta_y`; step direction and first `side_x`/`side_y`; the loop; fill `*hit`. The algorithm, as the comment states it:
    ```
    map_x = floor(origin.x); map_y = floor(origin.y)
    delta_x = (dir.x == 0) ? 1e30 : |1 / dir.x|          (same for y)
    if dir.x < 0: step_x = -1; side_x = (origin.x - map_x) * delta_x
    else:         step_x = +1; side_x = (map_x + 1 - origin.x) * delta_x   (same for y)
    repeat:
        if side_x < side_y: t = side_x; side_x += delta_x; map_x += step_x; side = SIDE_EW
        else:               t = side_y; side_y += delta_y; map_y += step_y; side = SIDE_NS
        if (map_x, map_y) is outside the map: result = false, stop
        if map_get(map, map_x, map_y) == TILE_WALL: result = true, stop
    if hit != NULL: *hit = { t, origin + dir * t, map_x, map_y, side }
    return result
    ```
    H1: m5_4 warm-ups are the first three loop rounds. H2: `for (;;) { if (…) { … } else { … } if (…) break; }` and `if (hit != NULL) { hit->distance = t; … }`. H3: the pseudo-code above, plus: use `<`, not `<=`, so a tie steps y (the "corner tie" test).
  - **`draw_line`** — Approach: count the steps = the larger of |dx| and |dy|; one point per step; the zero-length line is one pixel. H1: walk from start to end in equal steps. H2: `int steps = abs(dx) > abs(dy) ? abs(dx) : abs(dy);` (`abs` from `<stdlib.h>`, ints only). H3: x = x0 + dx·i/steps as a float, rounded with `floorf(x + 0.5f)`, for i = 0 … steps.
  - **`draw_rays_topdown`** — Approach: spread `ray_count` angles evenly from `angle − FOV/2` to `angle + FOV/2`; cast each from `player->pos`; draw a line from the player's pixel to `hit.point`'s pixel (× `TILE_PX`), even when `cast_ray` returns false. H1: with 1 ray, use the player's angle. H2: `float a = player->angle - FOV / 2 + FOV * i / (ray_count - 1);`. H3: `RayHit hit; cast_ray(map, player->pos, vec2_from_angle(a), &hit); draw_line(...)`.
  - **`main.c`** — draw `draw_map_topdown` then `draw_rays_topdown(&map, &player, 32, 0xFFD000)`.
- [ ] **Step 6: Run the lesson programs.** Expected: no warnings; worked-example output present.

### Task 4 (student): Warm-ups, pointer refactor, then rays

**Files:**
- Modify: `lessons/m5_*.c` (warm-ups); `lessons/map.c`, `player.c`, `render.c`, `main.c` (refactor); `lessons/vec2.c`, `ray.c`, `draw.c`, `render.c` (new bodies)

- [ ] **Step 1 (warm-up):** Lessons m5_1 → m5_4 with their warm-ups.
- [ ] **Step 2:** Convert `map.c` to the pointer prototypes. Run `make .build/test_map && ./.build/test_map`: all ok.
- [ ] **Step 3:** Convert `player_update` and `draw_map_topdown`. Run `make test`: all M3/M4 checks ok, including "only the pointed-to player moves"; the new checks FAIL.
- [ ] **Step 4:** Make `map`/`player` locals in `main.c`. **Movement check:** `make run` — walking, turning and walls work exactly as in M4.
- [ ] **Step 5:** `vec2`, `vec2_add`, `vec2_scale`, `vec2_length`, `vec2_from_angle`. Run `make test`: `test_vec2` all ok.
- [ ] **Step 6:** `cast_ray`. Run `make test`: all seven `test_ray` checks ok, no sanitizer report.
- [ ] **Step 7:** `draw_line`. Run `make test`: five line checks ok.
- [ ] **Step 8:** `draw_rays_topdown` and the `main.c` call. Run `make test`: `all checks passed` everywhere.
- [ ] **Step 9:** `make run`. **Movement check:** a yellow fan of 32 rays spreads in front of the marker, each ending exactly at a wall; it sweeps as you turn and follows you as you walk; walls still block.
- [ ] **Step 10:** Agent review: `&`/`*`/`->`, `const` pointers, `NULL` handling, struct returns vs out-parameters, the DDA loop and the tie rule. Check-in questions: (1) "Why does `player_update` take `Player *` but `draw_map_topdown` take `const Player *`?" (2) "In `cast_ray`, what is stored in `side_x` before the loop, in words?"
