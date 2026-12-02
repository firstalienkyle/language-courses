# A9 "Capstone: `render_frame` Entirely in Assembly": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, bench, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A8; organising a large function (frame layout, register map, local labels), calling C helpers
> that take and return structs, and measuring performance properly are new and explained next to C and Python.
> Hints are graded and never give the full solution.

**Goal:** Everything that writes a frame's pixels is the student's assembly: `asm_render_frame` (floor/ceiling,
320 wall columns flat or textured, `depth_buffer` if the C course did M11, crosshair) produces a frame pixel-identical to
the C `render_frame` for every tested pose; Tab `C` ↔ `ASM` shows no difference while walking; `make bench` reports
ms/frame for C `-O0`, C `-O2` and the assembly.

**Architecture:** New `lessons/render_frame.s` (`asm_render_frame`, `asm_draw_floor_ceiling`, `asm_draw_crosshair`) and
`lessons/textured_column.s` (`asm_draw_textured_column`). `asm_render_frame` calls the student's asm functions directly
and calls pure-maths C helpers with `bl`: `column_angle`, `vec2_from_angle`, `cosf`, `wall_line_height`, `wall_shade`,
`texture_column`, `textures_find`. The texture set comes from `_asm_textures` (recorded by the `render_set_textures`
forwarder in `asm_renderer.c`), the depth buffer from `_asm_depth_buffer` (`NULL` without M11).

**Tech Stack:** ARM64 assembly incl. FP/NEON (Apple syntax), Apple clang 21 (CLT), make, lldb; C17 + `time.h` for tests and the bench.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A9; C milestone M9, plus M11 if done)

## Global Constraints

- As A3–A8 (C course compiled from `$(CDIR)`; Apple ARM64 rules; `make check-own`; ok/FAIL tests; no git).
- **Movement rule:** ends with `make run`, Tab **`C` ↔ `ASM`** (textured, now that `.render_frame` is the student's), identical picture while walking, turning and standing against a wall.
- Pure-maths C helpers may be called; no C function that writes pixels may be (`draw_floor_ceiling`, `draw_wall_column`, `draw_textured_column`, `draw_crosshair` are all asm here).
- The order of float operations follows C's `render.c` exactly (the agent copies it into the comment block), so results are bit-identical; where clang fuses `a * b + c` into `fmadd`, the student uses `fmadd` too (check with `make listing SRC=render`).
- Every non-leaf function: frame record, saved registers listed in a register-map comment, `.equ` names for stack offsets, `L`-prefixed or numeric local labels.

## Review Focus

1. **Texture rows with the unclipped, C-truncated top**: `line_height = 401` samples from `top = (200 − 401) / 2 = −100` (C truncation, `sdiv`), not −101 (`asr`); `tex_x` −3 and 100 clamp to 0 and width − 1. Pinned in `test_textured` ("h=401 top", "tex_x clamped").
2. **State survives calls**: player angle and position kept in `d8–d10`, buf/map/player/x/textures in `x19–x23` across `bl _cosf` etc.; through `call_checked`, `x19–x28`, low `d8–d15` and `sp` unchanged after a whole frame. Pinned in `test_render_frame` ("callee-saved").
3. **Whole frame identical**: 6 poses × {flat, textured} on R1 and the test room, incl. standing 0.1 from a wall (`MAX_LINE_HEIGHT`) and a pose looking along a grid line; 64000 pixels exact; `depth_buffer` exact if `HAS_SPRITES`. Pinned ("frame <pose> flat/textured", "depth buffer").
4. **Textures switch at runtime, fallback works**: `render_set_textures(NULL)` after a textured frame gives the flat frame; a set without `"stone"` uses `items[0]` for N/S faces. Pinned ("flat after textured", "stone fallback").
5. **Table complete**: `test_renderer_asm` at `ASM_STEP 9` — every entry of `renderer_asm` is an `asm_*` function, `.render_frame == asm_render_frame`. Pinned.

## Basics covered (student practice)

| Assembly basic (design A9) | Where the student types it |
|---|---|
| Combining everything (loads/stores, FP, `csel`, calls, NEON row fill) | Steps 2–6 |
| Frame layout and saved registers (`x19–x28`, `d8–d15`) | a9_1 wu 1–2; `asm_render_frame` (Steps 5–6) |
| Local labels (`L…`, `1:` / `1b` / `1f`) | a9_1 wu 3; every function in Steps 2–6 |
| Calling C helpers with struct args/returns (`Vec2` in `s0,s1`, `RayHit *`) | a9_1 wu 2; `vec2_from_angle`, `texture_column` (Step 6) |
| Measuring with `time.h` from C, `-O0` vs `-O2` | a9_2 wu 1–2; `make bench` (Step 7) |

---

### Task 1: Makefile, bench, stubs, the C walk-through

**Files:**
- Modify: `Makefile`, `lessons/layout.s` (6 new names), `tests/test_layout.c`
- Create: `lessons/render_frame.s`, `lessons/textured_column.s` (stubs), `tests/bench_render.c`

**Interfaces:**
- Produces (C view, in `asm.h` since A3):
  ```c
  void asm_draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);   // TODO(you)
  void asm_draw_crosshair(uint32_t *buf);                                           // TODO(you)
  void asm_draw_textured_column(uint32_t *buf, int x, int line_height,
                                const Texture *tex, int tex_x, uint32_t factor);    // TODO(you)
  void asm_render_frame(uint32_t *buf, const Map *map, const Player *player);       // TODO(you)
  ```
  Registers: `x0` buf; `w1,w2` colours | `w1` x, `w2` h, `x3` tex, `w4` tex_x, `w5` factor | `x1` map, `x2` player.
- New layout names (student fills `raycast.inc`): `TEXTURE_WIDTH 16`, `TEXTURE_HEIGHT 20`, `TEXTURE_PIXELS 24`, `TEXTURE_SIZE 32`, `TEXSET_ITEMS 0`, `TEXSET_COUNT 8`.
- [ ] **Step 1:** `ASM += render_frame textured_column`; `GAME_TESTS += test_textured test_render_frame`; `bench`: compile the C library twice (`.build/c-O0/`, `.build/c-O2/`, no sanitizers, same renames), link `tests/bench_render.c` with each plus the asm objects and `asm_renderer.o`, run both.
- [ ] **Step 2: `bench_render.c`:** loads `lessons/level1.txt` from `$(CROOT)` (run from there) with `map_load_file`, textures with `textures_load` + `render_set_textures`; a fixed 300-pose walk (straight line + a full turn); renders with `renderer = &renderer_c; render_frame` and with `asm_render_frame`; best-of-5 median, prints `C -O0   3.210 ms/frame   ASM 0.987 ms/frame` (numbers illustrative) and a one-line budget note (16.7 ms per frame at 60 fps).
- [ ] **Step 3: The C walk-through (agent):** read `$(CDIR)/render.c` (`render_frame` and its static helper), `draw.c` (`draw_textured_column`) and `render.h`, and write the exact order of operations as pseudo-code into the comment block above `asm_render_frame` (which texture for which side, when `wall_shade`/`texture_column` are called, `depth_buffer` value when the ray misses, crosshair last). Stubs `ret`. `make run`: unchanged.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_textured.c`, `tests/test_render_frame.c`
- Modify: `tests/test_renderer_asm.c` (`ASM_STEP 9`)

- [ ] **Step 1: `test_textured.c`:** textures built in the test: 8×8 gradient (`rgb(row·32, col·32, 0x40)`) and 64×64 gradient. C `draw_textured_column` vs asm (via `call_dirty`, mask `0b010110`: x, h, tex_x dirty) on `0x5A5A5A` buffers: `x ∈ {0, 160, 319}` × `h ∈ {1, 2, 50, 199, 200, 201, 400, 401, 1600}` × `tex_x ∈ {−3, 0, 5, 7, 8, 100}` × `factor ∈ {256, 128, 32}`; `x ∈ {−1, 320}` and `h ∈ {0, −4}` draw nothing. Named: "h=401 top", "tex_x clamped", "h=1600".
- [ ] **Step 2: `test_render_frame.c`:** `draw_floor_ceiling(0x406080, 0x806040)` and with the real colours vs asm; `draw_crosshair` on `0x102030` (9 pixels `0xEFDFCF`) vs asm; whole frames: maps R1 (A6) and **ROOM** (12×10, walls on all sides, a pillar at (6,5)); poses `(2.5,5.5,0)`, `(2.5,3.5,π/2)`, `(8.25,2.75,1.234)`, `(1.2,1.2,−0.7)`, `(9.9,3.5,0)` (perp < 0.15), `(5.0,2.5,π)` (along a grid line); each flat (`render_set_textures(NULL)`) and textured (set {"brick" 8×8 gradient, "stone" 8×8 other gradient}); `renderer = &renderer_c` for the C call; "flat after textured"; "stone fallback" (set with only "brick"); "depth buffer" (exact compare, skipped with a note if `HAS_SPRITES == 0`); "callee-saved" (`call_checked`).
- [ ] **Step 3: Run `make test`.** Expected: earlier tests ok; new tests pass only the "draws nothing" cases; `test_layout` FAILs the 6 new names; `test_renderer_asm` FAILs `draw_textured_column`, `render_frame`.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a9_1_big_functions.s` + `lessons/x_a9_1_big_functions_driver.c`, `lessons/a9_2_measuring.s` + `lessons/x_a9_2_measuring_driver.c` (`LESSON_EXTRA_a9_2_measuring` links `.build/c/draw.o`)
- Modify: `lessons/render_frame.s`, `lessons/textured_column.s` (comment blocks)

- [ ] **Step 1: `a9_1_big_functions.s` — keeping a large function organised.**
  - Explains: plan before typing: a **register map** comment (which callee-saved register holds which C variable for the whole function), a **frame diagram** (frame record, saved `x19–x24`, saved `d8–d11`, locals such as a 24-byte `RayHit`, total rounded up to 16) with `.equ` offsets (`.equ F_HIT, 80`); prologue/epilogue as mirror images; local labels: `Lcol_loop` names, or numeric `1:` referenced as `1b` (back) / `1f` (forward) — reusable, never in `nm`; calling a C function that returns `Vec2` (`s0,s1`) and one that takes `const RayHit *` (pass `add x0, sp, #F_HIT`); Python analogy: a function's local variables vs. a dict you manage by hand.
  - Worked examples: `float sum_cos(const float *a, int n)` (total in `d8`, pointer/count in `x19`/`x20`, `bl _cosf` in the loop); `int hit_sum(void (*make)(RayHit *))` (24-byte local struct, passes its address, reads `map_x`/`map_y` by offset); a loop rewritten with `1:`/`1b`.
  - Mistakes: total kept in `s16` across `bl _cosf` (driver prints a wrong sum; no message); saving `d8` with `str s8` (only 32 bits: works by luck, explained); frame size 40 → `zsh: bus error` at the first `bl` that touches the stack (exit 138); `b 1b` when the `1:` label is ahead → `error: directional label undefined`; epilogue not mirroring the prologue (returns to garbage: crash in lldb with `bt` showing it).
  - Warm-ups: (1) `float sum_sin_cos(const float *a, int n)` = Σ (sinf + cosf) with the total in `d8`: `{0, 0}` → `2.000`; (2) `int hit_tiles(void (*make)(RayHit *))` returns `map_x * 10 + map_y` (driver's `make` writes (3, 4)) → `34`; (3) rewrite warm-up 1's loop labels as `1:`/`1b`/`2f`.
- [ ] **Step 2: `a9_2_measuring.s` — timing honestly.**
  - Explains: `timespec_get` in C around the call (assembly has no clock of its own worth using here); warm-up run, many repetitions, median not mean; the optimiser can delete unused work (`volatile` sink); `-O0`+sanitizers vs `-O2` (why A8's HUD numbers flattered NEON); ms/frame vs the 16.7 ms budget; what not to conclude from one run.
  - Worked examples: the driver times `clear` (C, from `draw.o`) vs `asm_clear` (yours, linked from `.build/asm/clear.o`) over 1000 frames, median of 7, prints both (output varies; expected shape in the comment).
  - Warm-ups: (1) time `sum_array` (A0) vs a C loop on 1 000 000 `long`s, median of 7, paste numbers; (2) compute what fraction of a 60 fps frame one `asm_clear` takes and write it as a comment.
- [ ] **Step 3: Comment blocks (each with "How to approach it" and HINT 1/2/3):**
  - `asm_draw_floor_ceiling` — Approach: per row: factor from the C formula (agent copies it from `render.h`), `bl _asm_shade_color` once, fill 320 pixels (A7's `dup` + `stp q0, q0` = 10 rounds). H1: two loops (ceiling rows 0…99, ground 100…199) or one with `csel` on colour and formula. H2: factor = `(100 − y) * 256 / 100` → `mov w9, #100` / `sub` / `lsl #8` / `udiv`. H3: save buf, y, colours in `x19–x22`; per row compute, call, fill; `add x19, x19, #ROW_BYTES`.
  - `asm_draw_crosshair` — Approach: 9 addresses relative to the centre `(160, 100)`; invert = `eor` with `0xFFFFFF` then clear the top byte; the centre only once. H1: horizontal 5, vertical 4 more. H2: centre address = `buf + (100 * 320 + 160) * 4`; neighbours at ±4, ±8 bytes and ±1280, ±2560. H3: a macro `INVERT off` used 9 times.
  - `asm_draw_textured_column` — Approach: A5's column plus a texel lookup; keep the **unclipped** top for the row formula. H1: `sdiv` for `/ 2` (A5 lesson). H2: row = `(y − top) * tex->height / line_height` with `mul` + `sdiv`; tex_x clamp with two `csel`s. H3: per row: row index, `madd` row·width + tex_x, `ldr w0, [pixels, idx, lsl #2]`, shade (inline A4 code or `bl _asm_shade_color` with saved registers), `str`, `add` stride.
  - `asm_render_frame` — the agent's pseudo-code from Task 1 Step 3, then: Approach: register map and frame diagram first (the a9_1 template); write the flat path, `make test` the flat frames, then textures, then depth. H1: one call per line of the pseudo-code; a C helper's result is in `s0`/`w0` right after the `bl`. H2: `ldr s8, [x21, #PLAYER_ANGLE]` once; per column `fmov s0, s8` / `mov w0, w23` / `bl _column_angle` / `fmov s9, s0` / `bl _vec2_from_angle` (dir in `s0,s1` → keep in `s10,s11`); `ldp s0, s1, [x21, #PLAYER_POS]`… `bl _asm_cast_ray` with `x1 = sp + F_HIT`. H3: perp = `hit.distance * cosf(a − angle)` (`fsub`, `bl _cosf`, `fmul`); `bl _wall_line_height` → h; `bl _wall_shade` → factor; textured: `bl _textures_find`, `cbnz`, else `ldr x0, [set, #TEXSET_ITEMS]`; `bl _texture_column` with `x0 = sp + F_HIT`, `s0,s1 = dir`, `w1 = tex->width`; draw; depth store if `_asm_depth_buffer` ≠ NULL; after the loop `bl _asm_draw_crosshair`.
- [ ] **Step 4: Run the lessons.** Expected: worked examples print; timings print (vary).

### Task 4 (student): Warm-ups, then the whole frame

**Files:**
- Modify: lesson warm-ups, `lessons/raycast.inc`, `lessons/render_frame.s`, `lessons/textured_column.s`, `lessons/asm_renderer.c`

- [ ] **Step 1 (warm-up):** a9_1, a9_2; then the 6 texture offsets. `make test`: `test_layout` all ok.
- [ ] **Step 2:** `asm_draw_floor_ceiling`. `make test`: both floor/ceiling checks ok.
- [ ] **Step 3:** `asm_draw_crosshair`. `make test`: crosshair ok.
- [ ] **Step 4:** `asm_draw_textured_column`. `make test`: `test_textured` all ok.
- [ ] **Step 5:** `asm_render_frame`, flat path. `make test`: every "flat" frame ok. If one differs, `buffers_equal` names the first pixel: column = index % 320 → `lldb` with `breakpoint set -n asm_render_frame` and a condition on your column register.
- [ ] **Step 6:** Textures, fallback, depth buffer. `make test`: `test_render_frame` all ok.
- [ ] **Step 7:** Switch `.draw_textured_column` and `.render_frame` in `asm_renderer.c`. `make test`: `all checks passed`, `ok    check-own`. `make bench`: paste the four numbers at the top of `render_frame.s` with one sentence on what they say.
- [ ] **Step 8: Movement check.** `make run`: walk the whole level; Tab `C` ↔ `ASM` in a corner, against a wall, looking down a long corridor, turning fast: identical textured picture and crosshair; `C flat` still differs only by having no textures; with sprites (M11) the barrels still hide behind walls under `ASM` (depth buffer). `DIM=160` and `SHOW=clear` still work. Escape quits, `echo $?` → 0.
- [ ] **Step 9:** Agent review: register map and frame diagram match the code, every `bl` respects what is caller-saved, mirrored prologue/epilogue, no magic offsets. Check-in questions: (1) "Your `asm_render_frame` calls `cosf` 320 times a frame; where does the bench say the time actually goes?" (2) "Which single test would fail first if `asm_draw_textured_column` used `asr` for the top, and on which pose?"
