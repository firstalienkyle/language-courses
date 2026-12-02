# M7 "Walls That Look Solid": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (stubs, failing tests, lesson programs and the comments above each `TODO(you)`), then reviews.
> Bit operations, wrap-around and unions are explained and typed in lesson programs first. Hints are graded and never
> give the full solution.

**Goal:** Walls get darker with distance, north/south faces are darker than east/west, floor and ceiling fade towards
the horizon, a crosshair is drawn in inverted colours, and the player slides along walls (keeping a small radius)
instead of stopping dead, with a short red flash when pushing into one.

**Architecture:** New module `lessons/color.c`/`color.h` holds bit-level colour helpers (unpack with `>>`/`&`, repack with
`<<`/`|`, invert with `^`, saturating add on `uint8_t` channels, a `union` to look at the bytes). `render.c` gains
`wall_shade`, `draw_floor_ceiling`, `draw_crosshair`, `tint_screen`, and `render_frame` uses them. `player_update` moves
x and y separately with `PLAYER_RADIUS`. Shade factors are integers 0…256 (256 = unchanged): `channel * factor >> 8`,
which is also what the assembly course (A4 scalar, A8 NEON) re-implements.

**Tech Stack:** C17, Apple clang, make. No new library headers.

**Spec:** `course-plans/1-c-course.md` (milestone M7)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `lessons/window.c`, written in plain C.
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`.
- Layout: code, lesson programs and assets in `raycast/lessons/`; tests in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** 3D view walkable throughout; after Step 7 movement slides along walls; M still toggles the map.
- **Student knows C from M1–M6:** Python side-by-side, runnable worked example (similar, not the exercise), exact messages.

## Review Focus

1. **Shade boundaries**: factor 256 returns the colour unchanged, 0 returns black, 255 on white gives `0xFEFEFE`, and a junk top byte is cleared (`0xAB123456` → `0x123456`). Pinned in `tests/test_color.c`.
2. **No wrap-around**: `add_color_sat(0xC80000, 0x640000)` is `0xFF0000` (200 + 100 red is 255, not 44). Pinned.
3. **Crosshair centre inverted once**: XOR twice gives the original colour back; the centre pixel must change. Pinned in `tests/test_render.c`.
4. **Sliding and radius**: moving north-east into a north wall keeps y and still moves x; walking west into a wall stops at least `PLAYER_RADIUS` (0.2) away, so the wall distance never approaches 0. Pinned in `tests/test_player.c`.
5. **Byte order**: `color_byte(0x00112233, 0)` is `0x33` (blue first on this little-endian Mac) and `sizeof(ColorBytes) == 4`. Pinned.

## Basics covered (student practice)

| C basic (spec M7) | Where the student types it |
|---|---|
| Bitwise `& \| ^ ~ << >>` | m7_1 warm-ups 1–3; `color_r/g/b`, `shade_color`, `invert_color` (Task 4 Steps 2–4) |
| `uint8_t` and wrap-around | m7_2 warm-ups 1–2; `add_color_sat` (Step 5) |
| `union` of `uint32_t` and 4 bytes, endianness | m7_3 warm-ups 1–2; `color_byte` (Step 6) |

---

### Task 1: Stubs

**Files:**
- Create: `lessons/color.h`, `lessons/color.c` (stubs)
- Modify: `lessons/render.h`/`render.c`, `lessons/player.h` (`PLAYER_RADIUS`), `Makefile` (`color` in `GAME`; `test_color: test_color.o color.o`; `test_render` adds `color.o`; `TESTS` adds `test_color`)

**Interfaces:**
- Produces (`color.h`):
  ```c
  uint8_t  color_r(uint32_t c);                       // bits 16..23
  uint8_t  color_g(uint32_t c);                       // bits 8..15
  uint8_t  color_b(uint32_t c);                       // bits 0..7
  uint32_t shade_color(uint32_t color, uint32_t factor); // each channel * factor >> 8; factor 0..256; result top byte 0  (assembly A4/A8)
  uint32_t invert_color(uint32_t color);              // each channel 255 - c; top byte 0
  uint32_t add_color_sat(uint32_t a, uint32_t b);     // per-channel add, clamped at 255
  typedef union { uint32_t value; uint8_t bytes[4]; } ColorBytes;
  uint8_t  color_byte(uint32_t color, int index);     // the byte at memory position index (0..3) via ColorBytes
  ```
- Produces (`render.h`, additions):
  ```c
  #define SHADE_MIN 32
  uint32_t wall_shade(float distance, Side side);     // clamp((int)(256 / d), SHADE_MIN, 256); then *3/4 if SIDE_NS
  void draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);
       // y < HEIGHT/2: shade(ceiling, (HEIGHT/2 - y) * 256 / (HEIGHT/2)); else shade(ground, (y - HEIGHT/2 + 1) * 256 / (HEIGHT/2))
  void draw_crosshair(uint32_t *buf);                 // invert 9 pixels: (158..162, 100) and (160, 98..102), centre once
  void tint_screen(uint32_t *buf, uint32_t add);      // every pixel = add_color_sat(pixel, add)
  ```
- Changed behaviour: `render_frame` uses `draw_floor_ceiling(buf, COLOR_CEILING, COLOR_GROUND)` and wall colour `shade_color(COLOR_WALL_3D, wall_shade(perp, hit.side))`; `player_update` (same signature) moves x then y separately, probing `PLAYER_RADIUS` (`#define PLAYER_RADIUS 0.2f`) ahead on the moving axis, and returns true if either axis was blocked.
- [ ] **Step 1: Add the stubs** (return 0 / do nothing). Run `make run`: builds, plays as in M6.

### Task 2: Failing tests

**Files:**
- Create: `tests/test_color.c`
- Modify: `tests/test_render.c`, `tests/test_player.c`

- [ ] **Step 1: `test_color.c`:** `color_r/g/b(0x123456)` → `0x12`, `0x34`, `0x56`; `color_r(0xFF000000)` → 0 "ignores the top byte". `shade_color`: `(0xFF8040,256)`→`0xFF8040`; `(0xFF8040,128)`→`0x7F4020`; `(0xFF8040,0)`→0; `(0xFFFFFF,255)`→`0xFEFEFE`; `(0xAB123456,256)`→`0x123456` "top byte cleared". `invert_color`: 0→`0xFFFFFF`; `0x123456`→`0xEDCBA9`; twice on `0xABCDEF` → `0xABCDEF`; `0xFF000000`→`0x00FFFFFF`. `add_color_sat`: `(0x10FF80,0x10FF80)`→`0x20FFFF`; `(0xC80000,0x640000)`→`0xFF0000` "200+100 red is 255, not 44"; `(0,0x123456)`→`0x123456`. `color_byte(0x00112233, i)` for i = 0,1,2,3 → `0x33, 0x22, 0x11, 0x00`; `sizeof(ColorBytes) == 4`.
- [ ] **Step 2: `test_render.c` additions:** `wall_shade`: (0.5,EW)→256; (1,EW)→256; (2,EW)→128; (4,EW)→64; (100,EW)→32; (2,NS)→96; (100,NS)→24. `draw_floor_ceiling(other, 0x406080, 0x806040)`: (5,0) = `0x406080`; (5,199) = `0x806040`; (5,99) = `shade_color(0x406080, 2)`; (5,100) = `shade_color(0x806040, 2)`; every pixel of row 50 equals `shade_color(0x406080, 128)`. `draw_crosshair` on `other` filled with `0x102030`: (160,100), (158,100), (162,100), (160,98), (160,102) are `0xEFDFCF`; (163,100) and (161,101) unchanged; exactly 9 inverted pixels "centre inverted once". `tint_screen(other, 0x300000)` on `0x808080` → every pixel `0xB08080`. Update the M6 `render_frame` checks: the wall colour is now `shade_color(COLOR_WALL_3D, wall_shade(7.5f, SIDE_EW))` (column counts unchanged: 32 at 60/160/260), (160,83) is `shade_color(COLOR_CEILING, 43)`.
- [ ] **Step 3: `test_player.c` additions** (map T1): pos (2.5,1.3), angle `-PI/4`, forward dt 0.1 → x ≈ 2.7121 (±1e-3), y == 1.3f, returns true "slides along the north wall"; pos (3.5,5.5), angle `PI`, 20 × forward dt 0.1 → final x ≥ 1.2 and < 1.5 "keeps its radius"; pos (2.5,3.5) angle 0 forward 0.1 → (2.8, 3.5), returns false "free move unchanged".
- [ ] **Step 4: Run `make test`.** Expected: the new colour checks FAIL except the ones 0 satisfies (`shade(…,0)`, `color_r(0xFF000000)`, `color_byte(…,3)`, `sizeof`); the updated render checks FAIL; "slides along the north wall" FAILs (the M3 point rule lets y reach 1.088), "keeps its radius" FAILs (the M3 rule stops at x = 1.1, closer than 1.2), "free move unchanged" passes.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m7_1_bits.c`, `lessons/m7_2_wraparound.c`, `lessons/m7_3_unions.c`
- Modify: `lessons/color.c`, `render.c`, `player.c`, `main.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M7 now)

- [ ] **Step 1: `m7_1_bits.c`.**
  - Explains: binary and hex side by side (each hex digit = 4 bits); the six operators with a truth-table picture, same symbols as Python but on fixed-width numbers; masks: read a field `(c >> 8) & 0xFF`, set `|`, clear `& ~mask`, toggle `^`; shifting builds numbers `(r << 16) | (g << 8) | b` (now `rgb` from M1 makes sense); shift only unsigned values; operator precedence of `&` and `<<`.
  - Worked examples: `print_binary(uint8_t v)`, `permissions_demo()` (READ=1, WRITE=2, EXEC=4 flags set/cleared/tested), `nibbles(0xAB)` → `A B`.
  - Mistakes: `1u << 32` → `warning: shift count >= width of type [-Wshift-count-overflow]`; `-1 << 3` at run time → `runtime error: left shift of negative value -1`; `x & 0xFF == 0` → `warning: & has lower precedence than ==; == will be evaluated first [-Wparentheses]`; `a << 8 + b` → `warning: operator '<<' has lower precedence than '+'; '+' will be evaluated first [-Wshift-op-parentheses]`.
  - Warm-ups: (1) print the 4 bytes of `0x12345678` from the top: `12 34 56 78`; (2) starting from `0b00000001`: set bit 3, clear bit 0, toggle bit 7, printing in binary after each: `00001001`, `00001000`, `10001000`; (3) pack `0x12` and `0x34` into `0x1234`.
- [ ] **Step 2: `m7_2_wraparound.c`.**
  - Explains: unsigned types wrap around (well defined: 255 + 1 = 0 in a `uint8_t`) while signed overflow is undefined (M6); integer promotion — `uint8_t` values are turned into `int` before arithmetic, so `a + b` can be 300 until it is stored back; therefore `~a` on a `uint8_t` is a negative `int`; saturating maths: compute in a wider type, clamp, then store.
  - Worked examples: `wrap_demo()` (`uint8_t v = 200; v += 100;` → 44, while `int` `200 + 100` is 300), `promotion_demo()` (`(uint8_t)~a` vs `~a`), `saturating_add_u8(200, 100)` → 255.
  - Mistakes: `uint8_t v = 300;` → `warning: implicit conversion from 'int' to 'uint8_t' (aka 'unsigned char') changes value from 300 to 44 [-Wconstant-conversion]`; a run-time wrap gives no message at all (show the wrong colour value it produces).
  - Warm-ups: (1) brighten `{100, 180, 250}` by 100 twice: wrapping (`200 24 94`) and clamped (`200 255 255`); (2) average of two `uint8_t` 250 and 250: `(a + b) / 2` → `250`, but storing the sum in a `uint8_t` first → `122`.
- [ ] **Step 3: `m7_3_unions.c`.**
  - Explains: a `union` stores all its members in the *same* bytes (size = the largest member); writing one member and reading another lets you look at a value's raw bytes; little-endian: the lowest byte is stored first, so `0x11223344` sits in memory as `44 33 22 11`; this is why `window.c` says "32Little + skip first"; a `float` is bits too (1.0f is `0x3F800000`).
  - Worked examples: `show_bytes(0x11223344)` → `44 33 22 11`; `union { float f; uint32_t bits; }` for 1.0f → `0x3F800000`; `sizeof` of a union vs a struct with the same members.
  - Mistakes: expecting a union to convert between members (reading `bits` after writing `f` is not `(uint32_t)f`; the output shows both); confusing "index 0" with "most significant byte".
  - Warm-ups: (1) print the bytes of `0x00FF8000` in memory order → `00 80 FF 00`; (2) write `bytes[0..3] = 0x78, 0x56, 0x34, 0x12` and print `value` → `0x12345678`.
- [ ] **Step 4: Comment blocks above each `TODO(you)`:**
  - **`color_r/g/b`** — Approach: draw the 32 bits; which shift brings red to the bottom? then mask. H1: m7_1 warm-up 1. H2: `return (uint8_t)((c >> SHIFT) & 0xFF);`. H3: shifts 16, 8, 0.
  - **`shade_color`** — Approach: unpack, multiply each channel by `factor`, divide by 256 using `>> 8`, repack. Check on paper: 0xFF × 128 >> 8 = 0x7F. H1: work in `uint32_t`, not `uint8_t` (255 × 256 doesn't fit in a byte). H2: `uint32_t r = color_r(color) * factor >> 8;`. H3: `return (r << 16) | (g << 8) | b;` — factor 256 must give back exactly the input.
  - **`invert_color`** — H1: 255 − c for every channel is the same as flipping every bit of the lower 24. H2: one `^` with a mask. H3: `color ^ 0xFFFFFF`, then clear the top byte with `& 0xFFFFFF`.
  - **`add_color_sat`** — Approach: per channel: add as `int`, clamp to 255, repack. H1: m7_2 `saturating_add_u8`. H2: `int r = color_r(a) + color_r(b); if (r > 255) { r = 255; }`. H3: repack exactly like `shade_color`.
  - **`color_byte`** — H1: m7_3 warm-up 1. H2: `ColorBytes cb; cb.value = color;`. H3: return `cb.bytes[index]` (the test calls only 0..3).
  - **`wall_shade`** — Approach: 256/d as an int, clamp to [`SHADE_MIN`, 256], then the N/S rule. H1: d < 1 would give more than 256. H2: `int f = (int)(256.0f / distance);` (`distance` is ≥ `PLAYER_RADIUS` now). H3: `if (side == SIDE_NS) { f = f * 3 / 4; }`.
  - **`draw_floor_ceiling`** — Approach: one colour per row; compute it once, then fill the row with a pointer. H1: m6_1 pointer fill. H2: `uint32_t *row = buf + y * WIDTH;`. H3: the two factor formulas from `render.h`, checked at y = 0, 99, 100, 199 on paper.
  - **`draw_crosshair`** — Approach: list the 9 coordinates; inverting a pixel twice undoes it, so draw the horizontal arm and then the vertical arm *without* the centre. H1: `buf[y * WIDTH + x] = invert_color(...)`. H2: two short loops. H3: vertical loop skips y = 100.
  - **`tint_screen`** — one pointer loop over all pixels calling `add_color_sat`.
  - **`render_frame`** — replace the flat fills with `draw_floor_ceiling`, shade the wall colour, call `draw_crosshair` last.
  - **`player_update` sliding** — Approach: compute dx, dy as before; then x alone: probe = nx ± radius in the direction of travel; then y alone with the new x. H1: think of two separate one-axis moves. H2: `float probe_x = nx + (dx > 0 ? PLAYER_RADIUS : -PLAYER_RADIUS);`. H3: `if (!map_is_wall(map, probe_x, player->pos.y)) { player->pos.x = nx; } else { bumped = true; }`, same for y.
  - **`main.c` flash** — `float flash = 0;` before the loop; when `player_update` returns true set it to 0.15, otherwise subtract `dt`; while it is > 0 call `tint_screen(pixels, rgb(60, 0, 0))` after drawing. Print once at start-up: `printf("byte 0 of 0x00112233 is 0x%02X: this Mac is little-endian\n", color_byte(0x00112233, 0));`.
- [ ] **Step 5: Run the lesson programs.** Expected: no warnings, worked-example output present.

### Task 4 (student): Warm-ups, then solid walls and sliding

**Files:**
- Modify: `lessons/m7_*.c`; `lessons/color.c`, `render.c`, `player.c`, `main.c`

- [ ] **Step 1 (warm-up):** Lessons m7_1 → m7_3 with their warm-ups.
- [ ] **Step 2:** `color_r`, `color_g`, `color_b`. Run `make test`: four unpack checks ok.
- [ ] **Step 3:** `shade_color`. Run `make test`: five shade checks ok.
- [ ] **Step 4:** `invert_color`. Run `make test`: four invert checks ok.
- [ ] **Step 5:** `add_color_sat`. Run `make test`: three checks ok, including "200+100 red is 255, not 44".
- [ ] **Step 6:** `color_byte`. Run `make test`: `test_color` all ok.
- [ ] **Step 7:** `player_update` sliding. Run `make test`: three player checks ok, older ones still ok. **Movement check:** `make run`, walk diagonally into a wall: you glide along it; walk straight into a wall: you stop a little before it and the view never turns into one giant column.
- [ ] **Step 8:** `wall_shade`, `draw_floor_ceiling`, `draw_crosshair`, `tint_screen`, then the `render_frame` changes. Run `make test`: `all checks passed`.
- [ ] **Step 9:** `main.c` flash and start-up line. `make run`. **Movement check:** walls fade with distance, N/S faces are darker so corners read clearly, floor and ceiling fade towards the horizon, the crosshair is visible on every surface, pushing into a wall flashes red, sliding works, M still toggles the map, Escape quits.
- [ ] **Step 10:** Agent review: masks and shifts, integer promotion, saturating vs wrapping, the union, the two-axis collision. Check-in questions: (1) "Why must `shade_color` compute `channel * factor` in a `uint32_t` and not a `uint8_t`?" (2) "What would `color_byte(c, 0)` return on a big-endian computer?"
