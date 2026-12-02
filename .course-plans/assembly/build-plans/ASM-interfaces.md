# ARM64 Assembly Course: Interface Reference (A0–A9)

*Companion to the build plans `ASM-A0-…` … `ASM-A9-…`. Spec: `.course-plans/assembly/assembly-course.md`.
C side: `.course-plans/c/build-plans/C-interfaces.md` Section A.*

This file lists every assembly symbol the course creates (file, the C prototype it implements, what each register
holds on entry and exit), the agent-written C glue, the Makefile targets, and the design's topic checklist mapped to
plan steps. Paths are relative to `~/Desktop/code/assembly/raycast/`.

## 0. Project layout and build rules (all plans)

```
raycast/
  Makefile
  lessons/   every .s and .c the course uses: lesson programs aN_k_<topic>.s, their drivers x_aN_k_driver.c,
             the game files (sum.s, print.s, numbers.s, callconv.s, clear.s, …), raycast.inc, asm.h, asm_renderer.c, asm_hud.c
  tests/     test_*.c (+ callee_check.s, bench_render.c, asm_test.h)
  .build/    build output (hidden)
```

- **The C raycaster is not copied.** `CROOT := ../../c/raycast`, `CDIR := $(CROOT)/lessons`. The Makefile compiles the
  C game modules from `$(CDIR)` into `.build/c/` and links them with the student's `.s` files. The game is run from
  `$(CROOT)` (`cd $(CROOT) && $(CURDIR)/.build/raycast`) because `main.c` opens `lessons/level1.txt`, `lessons/keys.txt`
  and the textures by relative path.
- **Symbol renames (A3):** three C files are compiled with `-D` renames so the assembly project can supply its own
  versions without editing the C course: `renderer.c` with `-Drenderers=renderers_c_course -Drenderer_count=renderer_count_c_course
  -Drenderer_select=renderer_select_c_course`; `render.c` with `-Drender_set_textures=render_set_textures_c`; `window.c`
  with `-Dwindow_frame=window_frame_os`. `make check-c` proves the renames took (`nm`).
- **Flags.** Assembly: `ASFLAGS := -g -Ilessons` (so `.include "raycast.inc"` works). C side (drivers, tests, C game):
  `-std=c17 -Wall -Wextra -Wpedantic -g -O0 -fsanitize=address,undefined -fno-common -Ilessons -I$(CDIR)`; linking a C
  program uses `-fsanitize=address,undefined`. Pure-assembly programs (own `_main`, no driver) link without sanitizers.
  Bench builds (A9): C at `-O0` and `-O2`, no sanitizers, in `.build/c-O0/`, `.build/c-O2/`.
- **Lesson rule:** `LESSONS := $(basename $(notdir $(wildcard lessons/a[0-9]_*.s)))`; `make <lesson>` assembles
  `lessons/<lesson>.s` plus `lessons/x_<lesson>_driver.c` if it exists plus `$(LESSON_EXTRA_<lesson>)`, then runs it.
- **Tests:** each test prints `  ok    <name>` or `  FAIL  <name> expected … got …`, then `all checks passed` or
  `N check(s) failed`; exit code = number of failures (capped at 255). `make test` runs every program in `TESTS`,
  continues after a failure and exits non-zero if any failed. Helpers in `tests/asm_test.h` (A0): `check`,
  `check_long`, `check_u32`, `check_float`, `buffers_equal` (reports the first differing index), `finish`.
- **Every game step (A3–A9) ends with `make run`:** walkable raycaster, Tab cycles `C` → `C flat` → `ASM`, and the
  student compares `ASM` with `C flat` (A3–A8; the textured C path would hide `draw_wall_column`) or with `C` (A9) by eye.

| Target | Added | What it does |
|---|---|---|
| `make hello`, `make <lesson>` | existing / A0 | build and run one program |
| `make test` | A0 (grows) | build and run every test in `TESTS` |
| `make numbers` | A1 | pure-assembly program printing a table of numbers |
| `make callconv` | A2 | C driver `x_callconv_main.c` + `callconv.s` |
| `make check-c` | A3 | C project prerequisites: files, `GAME` list match, renames visible in `nm` |
| `make run` (`ARGS=`, `SHOW=clear`, `DIM=n`) | A3 (A8 `DIM`) | the game with the student's assembly linked in |
| `make listing SRC=<name or path.c>` | A7 | `.build/listing/<name>.O0.s` and `.O2.s` via `clang -S` |
| `make disasm FN=<symbol>` | A7 | `objdump -d --no-show-raw-insn --disassemble-symbols=_<FN> .build/raycast` |
| `make check-own` | A7 | fails if any student `.s` contains clang-output markers (`.cfi_`, `; %bb.`, `Ltmp`, `.build_version`, `.loh`) |
| `make bench` | A9 | `tests/bench_render.c` at C `-O0` and `-O2`: ms/frame C vs ASM |
| `make clean` | existing | delete `.build` |

## 1. Agent-written glue (A3; grows in A8, A9)

| File | Item | Purpose |
|---|---|---|
| `lessons/asm.h` | prototypes of every `asm_*` function below, `#include "renderer.h"` | Shared by glue and tests. |
| `lessons/asm_renderer.c` | `const Renderer renderer_asm = { .name = "ASM", … };` | Entries the student hasn't written point at the C function; the student flips one line per step (comment `// A3: was clear`). Until A9, `.render_frame = render_frame_flat`, so every swapped primitive (incl. `draw_wall_column`) is on screen; the visual comparison A3–A8 is **`C flat` ↔ `ASM`**, in A9 **`C` ↔ `ASM`**. |
| `lessons/asm_renderer.c` | `const Renderer *const renderers[] = { &renderer_c, &renderer_flat, &renderer_asm };` `const int renderer_count = 3;` `void renderer_select(int index);` | Replace the renamed C-course versions; `renderer = renderers[((index % 3) + 3) % 3]`. |
| `lessons/asm_renderer.c` | `const TextureSet *asm_textures;` `void render_set_textures(const TextureSet *set);` | Records the set (A9 reads `_asm_textures`), then calls `render_set_textures_c`. |
| `lessons/asm_renderer.c` | `float *const asm_depth_buffer;` | `depth_buffer` if `HAS_SPRITES` (Makefile: `-DHAS_SPRITES=$(if $(wildcard $(CDIR)/sprite.c),1,0)`), else `NULL`. |
| `lessons/asm_renderer.c` (A8) | `void shade_pixels_c(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);` | Reference loop over `shade_color`; the answer key for `asm_shade_pixels`. |
| `lessons/asm_hud.c` | `bool window_frame(const uint32_t *frame);` | Hook: draws the HUD into `pixels` through `renderer->fill_rect` (A3), colours from `renderer->rgb` (A4), `SHOW=clear` test card via `renderer->clear` (A3), `DIM=n` via the active renderer's pixel shader with its time in ms (A8), the renderer name with `draw_text`; then `return window_frame_os(frame);`. |

## 2. Assembly symbols, step by step

Apple ARM64 rules for every function: name has a leading `_` and is `.global`; `.p2align 2`; arguments in
`x0–x7`/`w0–w7` (ints, pointers) and `s0–s7`/`d0–d7` (floats); return in `w0`/`x0` or `s0` (`s0,s1` for `Vec2`);
`x9–x15` scratch; `x19–x28`, `x29`, `x30`, `sp` and the low 64 bits of `d8–d15` preserved; `x18` never touched;
`sp` 16-byte aligned at every `bl`; a function that calls another saves `x29, x30` with
`stp x29, x30, [sp, #-16]!` / `mov x29, sp`. Apple-specific: callers extend `uint8_t`/`int` args to 32 bits (so `w0` of
`rgb` is 0…255), but the upper 32 bits of `x1` for an `int` are **not** defined (use `sxtw` before addressing).

| Step | File | Symbol | C prototype implemented | Registers in → out |
|---|---|---|---|---|
| A0 | `lessons/sum.s` | `_sum_array` | `long sum_array(const long *arr, long n);` | `x0` arr, `x1` n → `x0` sum (wraps like unsigned) |
| A1 | `lessons/print.s` | `_print_str` | `void print_str(const char *s);` | `x0` NUL-terminated string; `write(1, s, len)` via `x16 = 4`, `svc #0x80` |
| A1 | `lessons/print.s` | `_format_uint` | `long format_uint(char *out, unsigned long n);` | `x0` out, `x1` n → `x0` length 1…20; digits only, no NUL |
| A1 | `lessons/print.s` | `_format_int` | `long format_int(char *out, long n);` | `x0` out, `x1` n → `x0` length 1…20 (`'-'` + digits; `LONG_MIN` via `neg` then unsigned) |
| A1 | `lessons/print.s` | `_print_uint` | `void print_uint(unsigned long n);` | `x0` n; 32-byte buffer on the stack, `bl _format_uint`, write syscall |
| A1 | `lessons/print.s` | `_print_int` | `void print_int(long n);` | `x0` n; same with `_format_int` |
| A1 | `lessons/numbers.s` | `_main` | `int main(void);` (pure assembly program) | prints the table, returns `w0 = 0` |
| A2 | `lessons/callconv.s` | `_sum10` | `long sum10(long a, long b, long c, long d, long e, long f, long g, long h, long i, long j);` | `x0–x7` a…h; i at `[sp]`, j at `[sp, #8]` on entry → `x0` |
| A2 | `lessons/callconv.s` | `_apply_sum` | `long apply_sum(const long *arr, long n, long (*fn)(long));` | `x0,x1,x2`; keeps arr/n/fn/total in `x19–x22` across `blr x21` → `x0` |
| A2 | `lessons/callconv.s` | `_report` | `void report(const char *label, long value);` | calls `printf("%-12s%8ld\n", label, value)`: `x0` = fmt, **both** variadic args stored at `[sp]`, `[sp, #8]` |
| A2 | `tests/callee_check.s` (agent) | `_call_checked` | `long call_checked(void *fn, long a, long b, long c);` | sets `x19–x28` to known values, calls `fn(a, b, c)`, sets global `_callee_check_failed` if any changed or `sp` moved; from A7 also checks the low halves of `d8–d15` |
| A3 | `lessons/clear.s` | `_asm_clear` | `void asm_clear(uint32_t color);` (= C `clear`) | `w0` color; writes `_pixels[0…63999]` (`adrp`/`@PAGEOFF`), `stp w0, w0` |
| A3 | `lessons/fill_rect.s` | `_asm_fill_rect` | `void asm_fill_rect(int x, int y, int w, int h, uint32_t color);` | `w0` x, `w1` y, `w2` w, `w3` h, `w4` color; clip, `madd` row start, `[base, x, lsl #2]` |
| A3 | `tests/callee_check.s` (agent) | `_call_dirty` | `void call_dirty(void *fn, unsigned mask, long a, long b, long c, long d, long e, long f);` | for each bit `i` of `mask`, puts `0xDEADBEEF` in the upper half of argument `i` (an `int`), then calls `fn(a…f)` — models a caller that left junk above `int` args |
| A4 | `lessons/color.s` | `_asm_rgb` | `uint32_t asm_rgb(uint8_t r, uint8_t g, uint8_t b);` | `w0,w1,w2` → `w0` = `(r<<16)\|(g<<8)\|b` (`orr … lsl #16`) |
| A4 | `lessons/color.s` | `_asm_shade_color` | `uint32_t asm_shade_color(uint32_t color, uint32_t factor);` | `w0`, `w1` → `w0`; `ubfx` each channel, `mul`, `lsr #8`, `bfi`; top byte 0 |
| A4 | `lessons/color.s` | `_asm_color_byte` | `uint8_t asm_color_byte(uint32_t color, int index);` (= C `color_byte`) | `w0`, `w1` 0…3 → `w0`; `str` to the stack, `ldrb` at `[sp, x1]` (little-endian) |
| A4 | `lessons/color.s` | `_asm_add_color_sat` | `uint32_t asm_add_color_sat(uint32_t a, uint32_t b);` (= C `add_color_sat`) | `w0`, `w1` → `w0`; per channel `add`, `cmp #255`, `csel` |
| A4 | `lessons/raycast.inc` | `.equ WIDTH, 320`, `HEIGHT, 200`, `ROW_BYTES, 1280`; `.macro CHANNEL dst, src, lsb` | shared constants and macros (`.include "raycast.inc"`; grows in A6, A9) | — |
| A5 | `lessons/wall_column.s` | `_asm_draw_wall_column` | `void asm_draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);` | `x0` buf, `w1` x, `w2` h, `w3` color; `cmp w1, #WIDTH` + `b.hs` rejects both <0 and ≥320; clamp with `csel`; `str w3, [x9]`, `add x9, x9, #ROW_BYTES` |
| A6 | `lessons/cast_ray.s` | `_asm_cast_ray` | `bool asm_cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);` | `x0` map, `s0,s1` origin, `s2,s3` dir, `x1` hit (may be NULL) → `w0` 0/1; `fcvtms` floor, `fdiv`, `fabs`, `fcmp`, `fcsel`, `scvtf`; tiles `[x_tiles, x_idx, lsl #2]` |
| A6 | `lessons/layout.s` | `_asm_layout` | `extern const int32_t asm_layout[];` | `.word` list of the `raycast.inc` struct offsets, checked against `offsetof` |
| A7 | (rewrite) `lessons/clear.s` / `fill_rect.s` | same symbols | same prototypes | one `-O2` idea applied (e.g. `dup v0.4s, w0` + `stp q0, q0` 8 pixels per store pair, or ×4 unroll) |
| A8 | `lessons/shade_neon.s` | `_asm_shade_pixels` | `void asm_shade_pixels(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);` | `x0` dst, `x1` src, `w2` count ≥ 0, `w3` factor; 4 pixels per round (`ld1 {v0.4s}`, `uxtl/uxtl2`, `umull/umull2` by `dup v.8h`, `ushr #8`, `uzp1`, `st1`), scalar tail via `bl _asm_shade_color` |
| A9 | `lessons/render_frame.s` | `_asm_draw_floor_ceiling` | `void asm_draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);` | `x0,w1,w2`; per row one `bl _asm_shade_color`, row fill with `stp` |
| A9 | `lessons/render_frame.s` | `_asm_draw_crosshair` | `void asm_draw_crosshair(uint32_t *buf);` | `x0`; `eor` with `0xFFFFFF` on 9 pixels, centre once |
| A9 | `lessons/textured_column.s` | `_asm_draw_textured_column` | `void asm_draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex, int tex_x, uint32_t factor);` | `x0` buf, `w1` x, `w2` h, `x3` tex, `w4` tex_x, `w5` factor; `sdiv` for the C-truncating `top` and texel row |
| A9 | `lessons/render_frame.s` | `_asm_render_frame` | `void asm_render_frame(uint32_t *buf, const Map *map, const Player *player);` | `x0,x1,x2` kept in `x19–x21`; angle/pos in `d8–d10`; 24-byte `RayHit` on the stack; calls `_column_angle`, `_vec2_from_angle`, `_cosf`, `_wall_line_height`, `_wall_shade`, `_texture_column`, `_textures_find` (C) and the asm drawing functions |

Struct offsets the student derives in A6/A9 (pinned by `tests/test_layout.c`): `Map` width 0, height 4, tiles 8;
`Vec2` x 0, y 4, size 8; `RayHit` distance 0, point 4, map_x 12, map_y 16, side 20, size 24; `Player` pos 0,
angle 8; `Texture` width 16, height 20, pixels 24, size 32; `TextureSet` items 0, count 8; `TILE_WALL` 1, `SIDE_NS` 1.

Tests by step: A0 `test_sum` · A1 `test_print` · A2 `test_callconv` + `check-symbols` · A3 `test_fill`, `test_renderer_asm` ·
A4 `test_color` · A5 `test_column` · A6 `test_ray`, `test_layout` · A7 `check-own` (+ sweep/preservation checks in `test_fill`) ·
A8 `test_neon` · A9 `test_textured`, `test_render_frame` (+ `make bench`, not pass/fail).

## 3. Renderer table entries by step

| Entry | C function | Switched to assembly in |
|---|---|---|
| `clear`, `fill_rect` | `clear`, `fill_rect` | A3 (HUD strip and `SHOW=clear` are the only callers: the 3D view never calls them) |
| `rgb`, `shade_color` | `rgb`, `shade_color` | A4 (walls are shaded through `renderer->shade_color`) |
| `draw_wall_column` | `draw_wall_column` | A5 (visible in `C flat` path and untextured maps) |
| `cast_ray` | `cast_ray` | A6 |
| `draw_textured_column`, `render_frame` | `draw_textured_column`, `render_frame_flat` (A3–A8) | A9 |

`tests/test_renderer_asm.c` (A3, updated by the agent each step) checks `renderer_count == 3`, `renderers[2] ==
&renderer_asm`, name `"ASM"`, no NULL entry, and that exactly the entries listed up to the current step point at
`asm_*` (the expected set is the `ASM_STEP` constant at the top of the test).

## 4. Topic checklist → plan → where the student types it

"wu" = warm-up in that lesson program; "Step" = the student task (Task 4) of that plan.

| Topic (design checklist) | Design step | Plan → where typed |
|---|---|---|
| Registers, 64- vs 32-bit (`x`/`w`) | A0 | A0 a0_1 wu 1–3, Step 2 (`sum.s`); A3 `w`/`x` + `sxtw` in `fill_rect` |
| Moves, arithmetic | A0 | A0 a0_1 wu 1–3, Step 2 |
| Loads/stores, addressing modes | A0, A3 | A0 a0_2 wu 1–3 (post-index), Step 2; A3 a3_1 wu 1–3 (`[x, x, lsl #2]`, `stp`), Steps 2–3 |
| Flags, compares, conditional branches | A0, A3 | A0 a0_3 wu 1–3, Step 2 (`subs`/`b.ne`/`cbz`); A3 a3_2 wu 1–3, Step 3 (`cmp`, `b.lt`/`b.ge`) |
| Labels, loops | A0 | A0 a0_3 wu 1–3, Step 2 |
| Sections, data, strings | A1 | A1 a1_1 wu 1–3, Steps 2, 6 (`.data`/`.bss`/`.cstring`, `ldrb`/`strb`) |
| System calls | A1 | A1 a1_1 wu 1–2, Step 2 (`print_str`) |
| Stack, alignment, frames | A1 | A1 a1_3 wu 1–3, Steps 4–6; A9 a9_1 wu 1, Step 5 |
| Function calls, `x30`, `bl`/`ret` | A1 | A1 a1_3 wu 1–2, Steps 4–6 |
| Position-independent addressing (`adrp`) | A1 | A1 a1_1 wu 1, Step 6 (`numbers.s` strings and table); A3 Step 2 (`_pixels`) |
| Calling convention (AAPCS64, Apple variant) | A2 | A2 a2_1 wu 1–3, a2_2 wu 1–2, Steps 2–4; A6 a6_3 wu 1–2, Steps 2–4 (floats, `Vec2`); A9 a9_1 wu 2, Steps 5–6 |
| Linking with C, symbols | A2 | A2 a2_3 wu 1–3, Step 5 (`nm`, `.global`, local `L` labels); every later step links `.s` with C |
| Multiply, divide, remainder | A1, A3 | A1 a1_2 wu 2–3, Step 3 (`udiv`/`msub`); A3 a3_1 wu 3, Step 3 (`madd`) |
| Bitwise ops, shifts, bitfields | A4 | A4 a4_1 wu 1–3, Steps 2–3 |
| Endianness | A4 | A4 a4_2 wu 1–2, Step 4 (`asm_color_byte`) |
| Conditional select (`csel`) | A4, A5 | A4 a4_3 wu 1, Step 5 (`add_color_sat`); A5 a5_2 wu 1–2, Step 2 |
| Directives and macros (`.macro`, `.equ`, `.p2align`) | A1, A4 | A1 a1_1 wu 3 (`.space`), Steps 2–6 (`.p2align 2` per function), Step 6 (`.p2align 3` + `.quad` table, `.asciz`); A4 a4_3 wu 2–3, Steps 1, 3 (`raycast.inc`) |
| Floating point | A6 | A6 a6_1 wu 1–3, a6_2 wu 1–3, Steps 2–4; A9 Steps 5–6 |
| SIMD / NEON basics | A8 | A8 a8_1 wu 1–3, a8_2 wu 1–2, Steps 2–3 |
| Reading compiler output, disassembly | A7 | A7 a7_1 wu 1–3, a7_2 wu 1–2, Steps 1–3 |
| Debugging in `lldb` | A7 (used from A0) | A0 Step 3; A1 Step 7; A3 Step 5; A7 a7_3 wu 1–3, Step 4 |
| Performance measuring | A9 | A5 a5_2 wu 3 (first timing); A8 a8_3 wu 1–2; A9 a9_2 wu 1–2, Step 7 (`make bench`) |

Step-table basics that are not checklist rows are in each plan's "Basics covered" table: `movz`/`movk`, `udiv`+`msub`
(A1, `movz`/`movk` typed in `numbers.s` Step 6); variadic args on the stack, `x19–x28` (A2); `stp` 2 pixels, `madd` (A3); `ubfx`/`bfi` (A4); stride loops,
counting cycles (A5); `scvtf`/`fcvtzs`/`fcvtms`, floats in calls (A6); inlining/unrolling (A7); `umull`/`ushr`/`uzp1` (A8);
local labels, frame layout (A9).

**Result: no gaps.** Every checklist topic is typed by the student in at least one warm-up and one TODO. Notes:
(1) the design names `warmup/` for warm-ups; the binding folder rule puts everything in `lessons/`, so warm-ups are
`TODO(you)` blocks inside the lesson programs. (2) "Performance measuring" is first touched in A5 and A8 lessons but
its full treatment (`make bench`, `-O0` vs `-O2`) is A9 as designed. (3) Compiler Explorer is mentioned in A7 as an
optional website; every graded exercise uses the local `make listing`/`make disasm` so nothing needs a network.
