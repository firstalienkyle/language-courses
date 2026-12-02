# M9 "Screenshots and Textured Walls": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (texture generator, stubs, fixtures, failing tests, lesson programs and the comments above each `TODO(you)`), then
> reviews. Hints are graded and never give the full solution.

**Goal:** F12 saves the current frame as a binary PPM (`lessons/screenshot.ppm`), and walls are drawn with 64×64 PPM
textures ("brick" on east/west faces, "stone" on north/south faces), still shaded by distance.

**Architecture:** New module `lessons/image.c`/`image.h`: `ppm_save` (write header text, then 3 bytes per pixel),
`texture_load_ppm` (parse and validate the header, `fread` the bytes into a heap `uint32_t` array), and a `TextureSet`
(a heap array of `Texture` structs, each with a fixed-size name) loaded from a list of names. `draw.c` gains
`draw_textured_column`; `render.c` gains `texture_column` and `render_set_textures` (a `static` pointer inside
`render.c`, so `render_frame` keeps its M6 signature for the assembly course). The textures are made by an
agent-written generator, `lessons/make_textures.c` (pure C), run with `make textures`.

**Tech Stack:** C17, Apple clang, make, `<stdio.h>` binary I/O, `<string.h>`, `sips`/Preview to view PPMs.

**Spec:** `course-plans/1-c-course.md` (milestone M9)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`; leak checks with `make leaks-…` (non-sanitized build + `leaks`).
- Layout: code, lesson programs, maps and textures in `raycast/lessons/`; tests and fixtures in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** walkable in 3D throughout; if textures are missing the game still runs with flat walls.
- **Student knows C from M1–M8.**

## Review Focus

1. **Exact PPM bytes**: a 2×1 image `{0xFF0000, 0x0000FF}` is the 17 bytes `P6\n2 1\n255\n` + `FF 00 00 00 00 FF` (3 bytes per pixel, red first; the top byte is never written). Pinned in `tests/test_image.c`.
2. **Bad files are refused safely**: `P3`, a truncated file, width 0, maxval 65535, a `#` comment, and 5000×5000 (over `TEXTURE_MAX_SIZE` 1024, refused before allocating) all return false with `pixels == NULL`, no crash, no leak. Pinned; leaks checked with `make leaks-test_image`.
3. **`strncpy` termination**: a 24-character name is stored as its first 15 characters plus `'\0'`. Pinned.
4. **Texture rows when the wall is taller than the screen**: with `line_height` 400 the visible rows sample texture rows 1 and 2 only (the top is at −100, not 0); `tex_x` outside the texture is clamped. Pinned.
5. **Partial failure and mirroring**: if the second of two textures is missing, `textures_load` frees the first and leaves the set empty; `texture_column` mirrors faces seen from the "wrong" side so textures never appear reversed. Pinned.

## Basics covered (student practice)

| C basic (spec M9) | Where the student types it |
|---|---|
| Binary file I/O (`fwrite`/`fread`) | m9_1 warm-ups 1–2; `ppm_save`, `texture_load_ppm` (Task 4 Steps 2, 3) |
| Parsing a file header | m9_1 warm-up 3; header checks in `texture_load_ppm` (Step 3) |
| Heap arrays of structs | m9_4 warm-up; `textures_load`, `textures_free` (Step 6) |
| `string.h`: `memcpy`, `strcmp`, `strncpy` pitfalls | m9_2 warm-ups 1–3; `texture_set_name` (Step 4), `textures_find` (Step 5), path building in `textures_load` (Step 6) |
| `const` pointers vs pointers to `const` | m9_3 warm-ups 1–3; `const char *const names[]`, `const Texture *` (Steps 5, 6, 8) |
| Strings and `'\0'` (second visit) | `texture_set_name` (Step 4) |

---

### Task 1: Texture generator, module stubs, Makefile

**Files:**
- Create: `lessons/make_textures.c` (agent-written, complete), `lessons/image.h`, `lessons/image.c` (stubs)
- Modify: `lessons/draw.h`/`draw.c`, `lessons/render.h`/`render.c` (stubs), `Makefile`

**Interfaces:**
- Produces (`image.h`):
  ```c
  #define TEXTURE_NAME_MAX 16
  #define TEXTURE_MAX_SIZE 1024
  typedef struct {
      char      name[TEXTURE_NAME_MAX];   // always '\0'-terminated
      int       width, height;
      uint32_t *pixels;                   // width * height, row by row, 0x00RRGGBB, heap; NULL when empty
  } Texture;
  typedef struct { Texture *items; int count; } TextureSet;   // items: heap array of count textures
  bool ppm_save(const char *path, const uint32_t *pixels, int width, int height);  // binary P6, maxval 255
  bool texture_load_ppm(Texture *tex, const char *path);   // P6 only, maxval 255, 1..TEXTURE_MAX_SIZE; on failure pixels NULL
  void texture_free(Texture *tex);
  void texture_set_name(Texture *tex, const char *name);   // copies at most TEXTURE_NAME_MAX - 1 chars + '\0'
  bool textures_load(TextureSet *set, const char *dir, const char *const names[], int count); // loads dir/<name>.ppm; all or nothing
  const Texture *textures_find(const TextureSet *set, const char *name);   // NULL if no texture has that name
  void textures_free(TextureSet *set);
  ```
- Produces (`draw.h`, includes `image.h`):
  ```c
  void draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex, int tex_x, uint32_t factor);
       // like draw_wall_column, but row y takes texel ((y - top) * tex->height / line_height, tex_x), shaded by factor;
       // top = (HEIGHT - line_height) / 2 before clipping; tex_x clamped to 0..width-1
  ```
- Produces (`render.h`):
  ```c
  int  texture_column(const RayHit *hit, Vec2 dir, int tex_width);  // wall_u = fractional part of point.y (EW) or point.x (NS);
       // tex_x = (int)(wall_u * tex_width), mirrored (tex_width - 1 - tex_x) when (EW and dir.x > 0) or (NS and dir.y < 0)
  void render_set_textures(const TextureSet *set);   // NULL = flat shaded walls (M7 look)
  ```
  `render_frame` keeps its signature; with textures it uses `textures_find(set, "brick")` for `SIDE_EW`, `"stone"` for `SIDE_NS` (falling back to `items[0]`) and `draw_textured_column(…, wall_shade(perp, side))`.
- [ ] **Step 1: Write `make_textures.c`** (agent): writes 64×64 `lessons/brick.ppm` (red-brown bricks with mortar lines) and `lessons/stone.ppm` (grey blocks with noise from a fixed integer hash, so output is identical every run) using `fprintf` + `fputc`; prints `wrote lessons/brick.ppm` etc. It is listed in the Makefile as a tool, not a lesson: `make textures` builds and runs it. Its top comment says the student may read it after M9 as a second example of binary output.
- [ ] **Step 2: Stubs** (`false`, `NULL`, do nothing). Makefile: `image` in `GAME`; `test_image: test_image.o image.o color.o`; `test_draw` adds `color.o image.o`; `test_render` adds `image.o`; `TESTS` adds `test_image`; `leaks-test_image` (plain build of `tests/test_image.c lessons/image.c lessons/color.c`).
- [ ] **Step 3: Run `make textures && make run`.** Expected: two `wrote …` lines; the game plays as in M8.

### Task 2: Fixtures and failing tests

**Files:**
- Create: `tests/images/` fixtures, `tests/test_image.c`
- Modify: `tests/test_draw.c`, `tests/test_render.c`

- [ ] **Step 1: Fixtures** (written byte-exactly with `printf` in the shell): `red2x2.ppm` (P6 2×2 all `FF 00 00`), `blue1x1.ppm`, `p3.ppm` (`P3\n1 1\n255\n255 0 0\n`), `truncated.ppm` (header 2×2, only 6 data bytes), `zero_width.ppm` (`P6\n0 1\n255\n`), `maxval16.ppm` (`P6\n1 1\n65535\n` + 6 bytes), `comment.ppm` (`P6\n# made by hand\n1 1\n255\n` + 3 bytes), `huge.ppm` (`P6\n5000 5000\n255\n` + nothing).
- [ ] **Step 2: `test_image.c`:**
  - `ppm_save(".build/test_out.ppm", {0xFF0000, 0x0000FF}, 2, 1)` → true; reading the file back with `fread` gives exactly 17 bytes equal to `"P6\n2 1\n255\n\xFF\x00\x00\x00\x00\xFF"` (`memcmp`) "exact bytes"; `ppm_save` of `{0xAB123456}` 1×1 → data bytes `12 34 56` "top byte not written"; `ppm_save("/no_such_dir/x.ppm", …)` → false.
  - Round trip: save a 3×2 image of six different colours, `texture_load_ppm` it → true, 3×2, all six pixels equal.
  - Rejections (each → false and `tex.pixels == NULL`): `p3.ppm`, `truncated.ppm`, `zero_width.ppm`, `maxval16.ppm`, `comment.ppm`, `huge.ppm`, `tests/images/missing.ppm`.
  - `texture_set_name`: `"brick"` → `"brick"`; `"a_very_long_texture_name"` → `"a_very_long_tex"` (length 15) "long names are cut, still terminated"; `""` → `""`.
  - `textures_load(&set, "tests/images", {"red2x2","blue1x1"}, 2)` → true, count 2, `items[0].name` is `"red2x2"`, `items[0].width` 2; `textures_find(&set,"blue1x1") == &set.items[1]`; `textures_find(&set,"nope") == NULL`; `textures_free` → `items == NULL`, count 0. `{"red2x2","missing"}` → false, `items == NULL`, count 0 "all or nothing". A 250-character `dir` → false "path too long".
- [ ] **Step 3: `draw_textured_column`** (`test_draw.c`; a hand-built 1×4 texture `{A,B,C,D}` = `0x110000, 0x220000, 0x330000, 0x440000`): h=200, x=0, factor 256 → rows 0–49 A, 50–99 B, 100–149 C, 150–199 D; h=400 → rows 0–99 B and 100–199 C "taller than screen"; h=100 → (0,49) untouched, (0,50) A, (0,149) D; factor 128 → row 0 = `shade_color(A,128)` at h=200; `tex_x` 5 on a 1-wide texture → same as 0, no ASan "tex_x clamped"; x=-1 → nothing.
- [ ] **Step 4: `texture_column` and textured `render_frame`** (`test_render.c`): hit `{point (10.0,3.25), SIDE_EW}`, dir (1,0), width 64 → 47; dir (−1,0) → 16; hit `{point (2.75,1.0), SIDE_NS}` dir (0,−1) → 15; dir (0,1) → 48. Textured render: a test-built `TextureSet` with solid 8×8 "brick" `0x804020` and "stone" `0x606060`; `render_set_textures(&set)`; R1, player (2.5,5.5) angle 0 → (160,100) = `shade_color(0x804020, wall_shade(7.5f, SIDE_EW))`; `render_set_textures(NULL)` → (160,100) = the M7 flat colour again.
- [ ] **Step 5: Run `make test`.** Expected: new checks FAIL except the rejection checks (the stub returns false and leaves `pixels` NULL), "/no_such_dir" and `textures_find(...,"nope") == NULL`; M1–M8 checks still ok.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m9_1_binary_files.c`, `lessons/m9_2_string_functions.c`, `lessons/m9_3_const_pointers.c`, `lessons/m9_4_heap_structs.c`
- Modify: `lessons/image.c`, `draw.c`, `render.c`, `main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M9 now; `make textures`)

- [ ] **Step 1: `m9_1_binary_files.c`.**
  - Explains: text vs binary files (`"wb"`/`"rb"`; macOS treats them the same, Windows doesn't — always write the `b`); `fwrite(ptr, size, count, f)` / `fread` return how many items they moved — check it; a file format = a header (magic text, sizes) + data; reading a text header with `fscanf(f, "%d %d %d", …)` then exactly one whitespace byte with `fgetc`; why you never `fwrite` a whole `uint32_t` array as pixel data (byte order and the unused top byte); `hexdump -C file` to look at bytes. Python's `open(..., "wb").write(bytes([...]))` side by side.
  - Worked example: a made-up `.gray` format (`GRAY 3 2\n` + 6 bytes): `gray_save` and `gray_load` round trip, then `hexdump -C .build/demo.gray` output shown in the comment.
  - Mistakes: ignoring `fread`'s return value (a short file leaves the rest of the buffer unchanged — the demo prints leftover values); `fscanf` header with a missing `&` → `warning: format specifies type 'int *' but the argument has type 'int' [-Wformat]`; printing binary data with `%s` (stops at the first zero byte).
  - Warm-ups: (1) `fwrite` the 4 bytes `0x52 0x41 0x59 0x0A` to `.build/ray.bin`; `hexdump -C .build/ray.bin` shows `52 41 59 0a  |RAY.|`; (2) read it back with `fread`, printing `read 4 bytes: 52 41 59 0A`; (3) parse `"GRAY 7 5\n"` from a file with `fscanf` → `width 7 height 5`, and reject `"GREY 7 5\n"` → `bad magic`.
- [ ] **Step 2: `m9_2_string_functions.c`.**
  - Explains: `strlen` (counts to `'\0'`, like `text_length` from M3), `strcmp` (0 means equal; Python `==`), `strncpy` (does **not** add `'\0'` when the source is too long, and pads with zeros when it is short), `memcpy(dst, src, n)` copies bytes (you track the lengths), `memset`, `strchr`; building `"dir/name.ppm"` by hand with length checks; why M10's `snprintf` will be easier.
  - Worked examples: `safe_copy(char *dst, size_t size, const char *src)`, `has_suffix("brick.ppm", ".ppm")` → `yes`.
  - Mistakes: `strncpy(s, "brick", 4)` then `printf("%s", s)` → `AddressSanitizer: stack-buffer-overflow`; `if (strcmp(a, b))` read as "if equal" (it means "if different"); `char name[8]; name = "brick";` → `error: array type 'char[8]' is not assignable`; `memcpy` with overlapping ranges → `AddressSanitizer: memcpy-param-overlap`.
  - Warm-ups: (1) join `"textures"`, `"/"`, `"brick"`, `".ppm"` into `char path[32]` with `memcpy` and `strlen` → `textures/brick.ppm`; (2) print the sign of `strcmp` for (`"brick"`,`"stone"`), (`"stone"`,`"stone"`), (`"stone"`,`"brick"`) → `- 0 +`; (3) `strncpy("brick")` into `char s[4]`, then fix by setting `s[3] = '\0'` → `bri`.
- [ ] **Step 3: `m9_3_const_pointers.c`.**
  - Explains: read declarations right to left: `const int *p` ("pointer to a const int": can't change the int through p), `int *const p` ("const pointer": can't make p point elsewhere), `const int *const p` (both); `const char *const names[]` (an array of fixed pointers to read-only text); why functions take `const T *` (a promise to the caller).
  - Worked examples: each of the four forms with one legal and one illegal line (illegal lines commented out, with their messages).
  - Mistakes: writing through a pointer to const → `error: read-only variable is not assignable`; reassigning a const pointer → `error: cannot assign to variable 'p' with const-qualified type 'int *const'`; passing a `const Texture *` to a function that takes `Texture *` → `warning: passing 'const Texture *' to parameter of type 'Texture *' discards qualifiers [-Wincompatible-pointer-types-discards-qualifiers]`.
  - Warm-ups: write declarations from English and uncomment the one illegal line under each to confirm the message: (1) a pointer through which the score can't be changed; (2) a pointer that always points at `best`; (3) an array of three texture names that can't be changed in any way → `brick stone wood`.
- [ ] **Step 4: `m9_4_heap_structs.c`.**
  - Explains: `Item *items = calloc(n, sizeof *items)` makes n zeroed structs in one block; `items[i].name`; structs that own heap memory themselves → free the inside first, then the array; all-or-nothing loading: on failure free what was already loaded, in reverse; a picture of the memory layout.
  - Worked example: `Inventory` of `Item { char name[12]; int *history; int count; }`, loaded and freed; `make leaks-m9_4_heap_structs` → `0 leaks`.
  - Mistakes: freeing the array before the items' own memory (the inner blocks leak; `make leaks-…` shows them); `free(items[i])` (not a pointer) → `error: passing 'Item' to parameter of incompatible type 'void *'`.
  - Warm-up: add a third item and a function `inventory_free` that frees everything; output `3 items` and `make leaks-m9_4_heap_structs` → `0 leaks for 0 total leaked bytes.`
- [ ] **Step 5: Comment blocks above each `TODO(you)`:**
  - **`ppm_save`** — Approach: open `"wb"`; header with `fprintf`; then for each row fill a small byte buffer (3 per pixel, using `color_r/g/b` from M7) and `fwrite` it; check every return; close. H1: m9_1 warm-up 1. H2: `uint8_t row[3 * TEXTURE_MAX_SIZE];` … `fwrite(row, 1, (size_t)(3 * width), f)`. H3: return false (after `fclose`) if `fwrite` moved fewer bytes than asked.
  - **`texture_load_ppm`** — Approach: set `tex->pixels = NULL` first; check the magic (`"P6"`), read width, height, maxval with `fscanf` (must return 3), validate (1 … `TEXTURE_MAX_SIZE`, maxval 255), eat one whitespace byte, `malloc` the pixels, read row by row with `fread` and pack with `rgb`; on any failure free and return false. H1: m9_1 warm-up 3. H2: `if (fscanf(f, "%d %d %d", &w, &h, &maxval) != 3) { … }`. H3: validate **before** `malloc` — the 5000×5000 test checks that.
  - **`texture_free`** — free, `NULL`, sizes 0.
  - **`texture_set_name`** — H1: m9_2 warm-up 3. H2: `strncpy(tex->name, name, TEXTURE_NAME_MAX - 1);`. H3: then set the last element to `'\0'` yourself.
  - **`textures_find`** — a loop with `strcmp(...) == 0`; return `&set->items[i]`.
  - **`textures_load`** — Approach: `calloc(count, sizeof *set->items)`; for each name: build the path with `strlen`+`memcpy` (refuse if it doesn't fit in `char path[256]`), `texture_load_ppm`, `texture_set_name`; on failure free the ones already loaded, free the array, set the set empty, return false. H1: m9_4. H2: `size_t need = strlen(dir) + 1 + strlen(names[i]) + 4 + 1;`. H3: free in a loop `for (int j = 0; j < i; j++)`.
  - **`textures_free`** — free each texture, then the array, then empty the set.
  - **`draw_textured_column`** — Approach: same clipping as `draw_wall_column`, but keep the *unclipped* top for the texture maths. H1: rows above the screen still count in `y - top`. H2: `int tex_y = (y - top) * tex->height / line_height;`. H3: `*p = shade_color(tex->pixels[tex_y * tex->width + tex_x], factor);` with `tex_x` clamped first.
  - **`texture_column`** — H1: `floorf` gives the whole part; subtract it. H2: `float u = hit->side == SIDE_EW ? … : …;`. H3: mirror condition from `render.h`, then clamp to 0 … width − 1.
  - **`render_set_textures` / `render_frame`** — `static const TextureSet *textures = NULL;` at the top of `render.c`; in the column loop pick the texture by side and call `draw_textured_column`, else the M7 flat path.
  - **`main.c`** — `static const char *const texture_names[] = { "brick", "stone" };` load from `"lessons"`; on failure print `raycaster: textures missing, run "make textures"` and keep going flat; F12 edge → `ppm_save("lessons/screenshot.ppm", pixels, WIDTH, HEIGHT)` and print `saved lessons/screenshot.ppm`; `textures_free` at exit.
- [ ] **Step 6: Run the lesson programs.** Expected: no warnings, worked-example output present.

### Task 4 (student): Warm-ups, then screenshots and textures

**Files:**
- Modify: `lessons/m9_*.c`; `lessons/image.c`, `draw.c`, `render.c`, `main.c`

- [ ] **Step 1 (warm-up):** Lessons m9_1 → m9_4 with their warm-ups.
- [ ] **Step 2:** `ppm_save`. Run `make test`: three save checks ok. `hexdump -C .build/test_out.ppm` shows `50 36 0a 32 20 31 0a 32 35 35 0a ff 00 00 00 00 ff`.
- [ ] **Step 3:** `texture_load_ppm` and `texture_free`. Run `make test`: round trip and all seven rejections ok, no ASan report.
- [ ] **Step 4:** `texture_set_name`. Run `make test`: three name checks ok.
- [ ] **Step 5:** `textures_find`. **Step 6:** `textures_load`, `textures_free`. Run `make test`: `test_image` all ok. Run `make leaks-test_image`: `0 leaks for 0 total leaked bytes.`
- [ ] **Step 7:** `draw_textured_column`, then `texture_column`, `render_set_textures` and the `render_frame` change. Run `make test`: `all checks passed` everywhere.
- [ ] **Step 8:** `main.c`: textures and F12. `make run`. **Movement check:** brick on east/west faces, stone on north/south, still darker with distance; the bricks don't swim or flip as you walk past or turn; walking, sliding and M work. Press F12 (fn+F12 on a MacBook): the terminal says `saved lessons/screenshot.ppm`; `sips -g pixelWidth -g pixelHeight lessons/screenshot.ppm` prints `pixelWidth: 320` and `pixelHeight: 200`; `open lessons/screenshot.ppm` shows the same view in Preview.
- [ ] **Step 9:** Move `lessons/brick.ppm` away and `make run`: the warning line appears and the walls are flat but walkable; move it back.
- [ ] **Step 10:** Agent review: `fwrite`/`fread` return checks, header validation order, `strncpy`, `const` in every signature, all-or-nothing cleanup, texture row maths. Check-in questions: (1) "Why doesn't `ppm_save` just `fwrite` the whole `pixels` array?" (2) "What is the difference between `const char *names[]` and `const char *const names[]`?"
