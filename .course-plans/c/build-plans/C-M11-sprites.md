# M11 "Sprites" (optional): Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (stubs, barrel texture, failing tests, lesson programs and the comments above each `TODO(you)`), then reviews.
> **This milestone is optional.** If the student skips it, `qsort` and `void *` are covered in M10 (lesson
> `m10_5_qsort_and_void.c` and M10 Task 5 Step 12) and nothing in M12 depends on M11. Hints are graded and never give the full solution.

**Goal:** Barrels (`o` in a map file) stand in the world, are drawn as camera-facing textured sprites with transparent
backgrounds, sorted far-to-near, and are hidden correctly behind nearer walls.

**Architecture:** `render_frame` (and `render_frame_flat`) record each column's perpendicular wall distance in a global
`float depth_buffer[WIDTH]`. The map loader stores object positions in a heap array grown with a generic
`void *array_grow(void *items, int *capacity, size_t item_size)` (new `lessons/array.c`). New `lessons/sprite.c`: an
array of `Sprite`, an array of `Sprite *` pointers sorted with `qsort` and a comparator taking `const void *`, and
`draw_sprite`, which projects a sprite to the screen and draws only the columns where it is nearer than `depth_buffer`.
Sprites do not block movement.

**Tech Stack:** C17, Apple clang, make, `qsort` (`<stdlib.h>`).

**Spec:** `course-plans/1-c-course.md` (milestone M11, optional)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`; leak checks with `make leaks-…`.
- Layout: code, lesson programs, maps and textures in `raycast/lessons/`; tests and fixtures in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** walkable in 3D throughout; you can walk through and around barrels; all M10 keys keep working.
- **Student knows C from M1–M10.**

## Review Focus

1. **Comparator with floats**: `return (int)(a->distance - b->distance)` makes 1.7 and 1.2 "equal"; the comparator must return −1/0/+1 by comparing. Pinned in `tests/test_sprite.c` ("0.5 apart is not equal").
2. **Sorting pointers, not sprites**: after `sprites_sort(order, 4)` the `Sprite` array is in its original order; only `order[]` changed. Pinned.
3. **Per-column depth test**: a sprite half behind a near wall shows only its other half. Pinned ("partly hidden").
4. **Behind or too close**: a sprite behind the player (depth ≤ 0.2) draws nothing and never divides by a tiny depth. Pinned.
5. **Growing arrays safely**: `array_grow` keeps the old contents and leaves `*capacity` unchanged on failure; maps with `o` free their objects (`make leaks-test_map` → 0 leaks). Pinned.

## Basics covered (student practice)

| C basic (spec M11) | Where the student types it |
|---|---|
| `qsort` with a comparator function | m11_2 warm-ups 1–2; `compare_sprites_far_first`, `sprites_sort` (Task 4 Steps 4, 5) |
| `void *` generic pointers | m11_1 warm-ups 1–2; `array_grow` (Step 2), the comparator's `const void *` parameters (Step 4) |
| A depth buffer | m11_3 warm-up; filling `depth_buffer` (Step 6), the depth test in `draw_sprite` (Step 7) |
| Arrays of pointers | m11_2 warm-up 2; `Sprite *order[MAX_SPRITES]` in `main.c` (Step 8) |

---

### Task 1: Stubs, map objects, barrel texture

**Files:**
- Create: `lessons/array.h`/`array.c`, `lessons/sprite.h`/`sprite.c` (stubs)
- Modify: `lessons/map.h`/`map.c` (`Map` fields, `map_init`, the `'o'` rule is the student's), `lessons/render.h`/`render.c` (`depth_buffer`), `lessons/make_textures.c` (adds `barrel.ppm`), `Makefile`

**Interfaces:**
- `array.h`: `void *array_grow(void *items, int *capacity, size_t item_size);` — new capacity = `*capacity * 2` (8 if 0); `realloc`s; returns the new block and updates `*capacity`, or returns `NULL` and leaves both the old block and `*capacity` untouched.
- `map.h` (additions): `Map` gains `Vec2 *objects; int object_count; int object_capacity;` (heap, `NULL`/0 after `map_init`); `'o'` in a row is floor with an object at the tile centre; `map_free` frees `objects`; the `MAP_ERR_BAD_CHAR` text becomes "unknown character (use # . P o)".
- `render.h` (addition): `extern float depth_buffer[WIDTH];` — after `render_frame`/`render_frame_flat`, the perpendicular distance of the wall in each column, or `1e30f` where the ray left the map. (An assembly `render_frame` must fill it too if M11 is done.)
- `sprite.h`:
  ```c
  #define MAX_SPRITES 64
  #define TRANSPARENT_COLOR 0xFF00FF          // texels of this colour are not drawn
  typedef struct { Vec2 pos; float distance; const Texture *texture; } Sprite;
  void sprites_update_distances(Sprite *sprites, int count, Vec2 viewer);   // straight-line distance to viewer
  int  compare_sprites_far_first(const void *a, const void *b);             // a, b point to elements of a Sprite * array
  void sprites_sort(Sprite *order[], int count);                            // qsort: farthest first
  void draw_sprite(uint32_t *buf, const float depth[WIDTH], const Sprite *sprite, const Player *player);
  ```
- [ ] **Step 1:** Add the stubs, `Map` fields and `map_init` zeroing (agent); `make_textures.c` writes a 64×64 `lessons/barrel.ppm` (a brown barrel with dark hoops on a `0xFF00FF` background). Makefile: `array sprite` in `GAME`; `test_sprite: test_sprite.o sprite.o array.o vec2.o color.o render.o …` (the objects render needs); `test_map` and `leaks-test_map` add `array.o`/`array.c`; `TESTS` adds `test_sprite`.
- [ ] **Step 2: Run `make textures && make run`.** Expected: `wrote lessons/barrel.ppm` among the lines; the game plays as in M10.

### Task 2: Failing tests

**Files:**
- Create: `tests/test_sprite.c`; Modify: `tests/test_map.c`, `tests/test_render.c`

- [ ] **Step 1: `array_grow`:** `int *a = NULL; int cap = 0;` grow → cap 8, non-NULL; write 0…7; grow → cap 16 and `a[0..7]` still 0…7 "contents kept"; with `item_size = sizeof(Sprite)` from cap 0 → cap 8; free both.
- [ ] **Step 2: comparator and sort:** with `Sprite s1 = {.distance = 1.7f}, s2 = {.distance = 1.2f}` and pointers `p1 = &s1, p2 = &s2`: `compare_sprites_far_first(&p1, &p2) < 0` "farther first", `(&p2, &p1) > 0` "0.5 apart is not equal", `(&p1, &p1) == 0`. Four sprites with distances `{2.0, 5.0, 1.0, 3.5}`, `order[i] = &sprites[i]`, `sprites_sort(order, 4)` → `order[k]->distance` is 5.0, 3.5, 2.0, 1.0, and `sprites[0].distance` is still 2.0 "sorts pointers, not sprites". `sprites_update_distances` with viewer (0,0) and a sprite at (3,4) → 5.0.
- [ ] **Step 3: `draw_sprite`** (test-built 4×4 solid `0xFF0000` texture; player (2.5,5.5) angle 0; sprite at (4.5,5.5), so depth 2, size 120, centred on column 160): all-10.0 depth → (160,100) = `shade_color(0xFF0000, wall_shade(2.0f, SIDE_EW))` "in front of a far wall"; all-1.0 depth → (160,100) unchanged "hidden behind a nearer wall"; depth 1.0 for x < 160 and 10.0 for x ≥ 160 → (150,100) unchanged, (170,100) drawn "partly hidden"; sprite at (0.5,5.5) → nothing drawn "behind the player"; an all-`0xFF00FF` texture → nothing drawn "transparent"; sprite at (2.6,5.5) (depth 0.1) → nothing, no UBSan "too close".
- [ ] **Step 4: map and depth buffer:** a test map with `o` at (3,2) → `object_count` 1, `objects[0]` = (3.5,2.5), `map_get(3,2)` floor; `make leaks-test_map` still 0 leaks. `test_render.c`: after `render_frame` on R1 with the player at (2.5,5.5) angle 0, `depth_buffer[160]` ≈ 7.5; OPEN map facing the gap → `depth_buffer[160] >= 1e29f`.
- [ ] **Step 5: Run `make test`.** Expected: the new checks FAIL except "hidden behind a nearer wall", "behind the player", "transparent", "too close" (a stub draws nothing) and `(&p1,&p1) == 0`; older tests ok.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m11_1_void_pointers.c`, `lessons/m11_2_qsort.c`, `lessons/m11_3_depth_buffer.c`
- Modify: `lessons/array.c`, `sprite.c`, `map.c`, `render.c`, `main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M11 now; `o` in maps)

- [ ] **Step 1: `m11_1_void_pointers.c`.**
  - Explains: `void *` = "an address of something, type unknown"; `malloc` returns one; you can't read through it or do arithmetic on it until you convert it (to `char *` for bytes, or to the real type); generic code passes `size_t item_size` alongside; `memcpy` works on `void *`.
  - Worked examples: `generic_swap(void *a, void *b, size_t size)` swapping two `int`s and two `Point`s; `print_bytes(const void *p, size_t n)`.
  - Mistakes: `*p` on a `void *` → `warning: ISO C does not allow indirection on operand of type 'void *' [-Wvoid-ptr-dereference]`; `p + 4` → `warning: arithmetic on a pointer to void is a GNU extension [-Wgnu-pointer-arith]`; swapping with the wrong size (the output shows half-swapped values).
  - Warm-ups: (1) swap two `double`s with `generic_swap` → `2.50 1.25`; (2) write `void *grow_demo(void *items, int *cap, size_t size)` (the same idea as the game's `array_grow`, but tripling) and grow a `char` array from 2 → `capacity 6`.
- [ ] **Step 2: `m11_2_qsort.c`.**
  - Explains: `qsort(base, count, size, compare)`; the comparator receives *pointers to elements* as `const void *` and returns negative/zero/positive (Python's `sorted(key=…, reverse=…)` hides all this); converting back inside the comparator; why `return a - b` is wrong for floats (truncation) and for large ints (overflow); sorting an array of pointers: the comparator then receives pointers *to pointers*.
  - Worked examples: sort `int`s ascending; sort `Score { const char *name; int points; }` structs by points descending; sort `const char *` names with `strcmp` through `const char *const *`.
  - Mistakes: a comparator with typed parameters → `error: incompatible function pointer types passing 'int (const Score *, const Score *)' to parameter of type 'int (* _Nonnull)(const void *, const void *)' [-Wincompatible-function-pointer-types]`; `(int)(fa - fb)` (the demo prints the wrong order for 1.2/1.7); forgetting the extra `*` when sorting pointers (the demo shows garbage names, and ASan may report a bad read).
  - Warm-ups: (1) sort `{3.5f, 1.25f, 2.0f}` descending → `3.50 2.00 1.25`; (2) build `Score *ptrs[3]` pointing into a `Score` array and sort the pointers by points, leaving the array alone → `sorted: cat 9, ann 7, bob 2` and `array still: ann bob cat`.
- [ ] **Step 3: `m11_3_depth_buffer.c`.**
  - Explains: painter's order (far to near) vs a depth buffer (remember the nearest distance per column, skip anything farther); why the raycaster needs both: walls fill the buffer, sprites are sorted among themselves and tested against it; projecting a point to a screen column (the formula below).
  - Worked example: a 40-character terminal "screen" with a `depth[40]` array: a wall at depth 5 across columns 10–29, then an object `B` at depth 3 over columns 25–34 and an object `F` at depth 8 over 0–14 — prints the composed line.
  - Warm-up: add an object `N` at depth 1 over columns 5–8 and an object `X` at depth 9 over 18–22; expected line given (N visible, X hidden behind the wall).
- [ ] **Step 4: Comment blocks above each `TODO(you)`:**
  - **`array_grow`** — Approach: new capacity; `realloc` with `new_cap * item_size`; the safe pattern from M8. H1: m11_1 warm-up 2. H2: `void *grown = realloc(items, (size_t)new_cap * item_size);`. H3: update `*capacity` only after success.
  - **`map_add_row` `'o'`** — a new `else if` branch: floor tile, then grow `objects` when `object_count == object_capacity`, store the centre. `map_free` frees `objects`.
  - **`depth_buffer`** — in `render_walls`: `depth_buffer[x] = perp;` when the ray hits, else `1e30f`.
  - **`sprites_update_distances`** — `vec2_length` of the difference.
  - **`compare_sprites_far_first`** — H1: m11_2 warm-up 2. H2: `const Sprite *sa = *(const Sprite *const *)a;`. H3: `if (sa->distance > sb->distance) return -1;` … `return 0;`.
  - **`sprites_sort`** — one `qsort` call with `sizeof order[0]`.
  - **`draw_sprite`** — Approach (the projection, stated in the comment):
    ```
    rel = sprite.pos - player.pos;   f = (cos a, sin a);   r = (-sin a, cos a)
    depth = rel . f;   if depth <= 0.2: return            (behind or too close)
    lateral = rel . r
    screen_x = (int)(WIDTH / 2 * (1 + lateral / (depth * tanf(FOV / 2))))
    size = wall_line_height(depth);   left = screen_x - size / 2;   top = (HEIGHT - size) / 2
    for each column sx in left .. left+size-1 that is on screen and where depth < depth_buf[sx]:
        tex_x = (sx - left) * tex.width / size
        for each on-screen row y in top .. top+size-1:
            c = texel(tex_x, (y - top) * tex.height / size)
            if c != TRANSPARENT_COLOR: buf[y*WIDTH+sx] = shade_color(c, wall_shade(depth, SIDE_EW))
    ```
    H1: m11_3's projection. H2: dot product `rel.x * f.x + rel.y * f.y`. H3: the pseudo-code above.
  - **`main.c`** — after loading, build `Sprite sprites[MAX_SPRITES]` from `game.map.objects` (texture `textures_find(&game.textures, "barrel")`; skip sprites if it is `NULL`); each 3D frame: update distances, fill `Sprite *order[MAX_SPRITES]`, sort, draw each with `depth_buffer`, then the crosshair/overlay. Add `"barrel"` to the texture names.
- [ ] **Step 5: Run the lesson programs.** Expected: no warnings, worked-example output present.

### Task 4 (student): Warm-ups, then sprites

**Files:**
- Modify: `lessons/m11_*.c`; `lessons/array.c`, `map.c`, `render.c`, `sprite.c`, `main.c`; a map with barrels

- [ ] **Step 1 (warm-up):** Lessons m11_1 → m11_3 with their warm-ups.
- [ ] **Step 2:** `array_grow`. Run `make test`: three grow checks ok.
- [ ] **Step 3:** `'o'` in `map_add_row`, objects freed in `map_free`. Run `make test`: the map check ok; `make leaks-test_map`: 0 leaks.
- [ ] **Step 4:** `compare_sprites_far_first`. **Step 5:** `sprites_sort`, `sprites_update_distances`. Run `make test`: comparator, sort and distance checks ok.
- [ ] **Step 6:** `depth_buffer` filling in `render.c`. Run `make test`: both depth-buffer checks ok.
- [ ] **Step 7:** `draw_sprite`. Run `make test`: `all checks passed`.
- [ ] **Step 8:** `main.c` sprites; add several `o` to `lessons/level2.txt`. **Movement check:** `make run ARGS=lessons/level2.txt`: barrels stand on the floor, keep their size and place as you walk around them, disappear behind walls column by column at corners, overlap correctly with each other, and you can walk through them; Tab, M, N, O, F12 still work.
- [ ] **Step 9:** Agent review: `void *` conversions, comparator correctness, pointer-array sorting, the depth test, cleanup of `objects`. Check-in questions: (1) "Why does the comparator for `Sprite *order[]` cast to `const Sprite *const *` rather than `const Sprite *`?" (2) "Why do sprites need both sorting and the depth buffer?"
