# A6 "The DDA Ray Step in Assembly: Floating Point": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, layout table, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A5; floating-point registers and instructions, conversions, floats and small structs in the
> calling convention, and struct offsets are new and explained next to C and Python. Hints are graded and never give the full solution.

**Goal:** `lessons/cast_ray.s` implements `asm_cast_ray` — the C course's DDA, same tie rule, same results — and under
`ASM` every ray in the 3D view is cast by it. `lessons/layout.s` exports the struct offsets the student worked out, and
a test proves they match `offsetof`.

**Architecture:** `bool asm_cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit)`: `x0` map, `s0,s1` origin
(a `Vec2` of two floats travels in two float registers), `s2,s3` dir, `x1` hit. Offsets live as `.equ` in
`raycast.inc`; `layout.s` turns them into `const int32_t asm_layout[]` for the test. No calls inside (`map->tiles` is
read directly), so no frame is needed and `s`/`d` scratch registers are free.

**Tech Stack:** ARM64 assembly incl. FP (Apple syntax), Apple clang 21 (CLT), make, lldb; C17 + the C course's `ray.c`, `map.c`.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A6; C milestones M5–M6, map storage from M8 — covered by the finished course)

## Global Constraints

- As A3–A5 (C course compiled from `$(CDIR)`; Apple ARM64 rules; ok/FAIL tests; no git).
- **Movement rule:** ends with `make run`, Tab `C flat` ↔ `ASM`, identical walls while walking and turning.
- The algorithm is the C course's, step for step (M5 comment): `floor` start tile, `delta = dir == 0 ? 1e30 : |1/dir|`, first `side`, loop "x if `side_x < side_y` else y", outside → false, `TILE_WALL` → true, `*hit` only if `hit != NULL`.
- Floats compared with ±1e-4 (as the C tests); tiles, side and the return value exactly.

## Review Focus

1. **Axis rays and division by zero**: `dir = (0, -1)` from (2.5, 3.5) in R1 → tile (2,0), `SIDE_NS`, distance 2.5, point (2.5, 1.0); `(1, 0)` → tile (10,3), `SIDE_EW`, 7.5; `fcmp s2, #0.0` + `fcsel` with `1e30` (bit pattern `0x7149F2CA`, built with `movz`/`movk` + `fmov s, w`). Pinned in `test_ray`.
2. **Tie rule**: R2 from (4.5, 4.5) dir (0.70710678, 0.70710678) → tile (5,5), `SIDE_EW`, 0.7071 — `b.mi`/`b.lt` (strictly less), not `b.le`. Pinned ("corner tie").
3. **Start tile and first side on a grid line**: from (3.0, 3.5) with dir (0.6, 0.8) `side_x` starts at `delta_x`, with dir (−0.6, 0.8) it starts at 0 (the first step is immediate); from (2.999, 3.5) the start tile is 2. Use `fcvtms` (floor); `fcvtzs` agrees for positive coordinates but is wrong for negatives (a6_2). Pinned ("integer origin").
4. **`hit == NULL` and leaving the map**: OPEN map dir (−1, 0) → false; R1 with `hit = NULL` → true and no store (a store to address 0 crashes `EXC_BAD_ACCESS`). Pinned.
5. **Struct offsets**: `asm_layout[]` equals `offsetof`/`sizeof` for `Map`, `Vec2`, `RayHit`, `Player` (`MAP_TILES` is 8, `RAYHIT_SIZE` 24); 3 × 720 random rays agree with C. Pinned in `test_layout` and `test_ray` ("random rays"); `test_renderer_asm` `ASM_STEP 6`.

## Basics covered (student practice)

| Assembly basic (design A6) | Where the student types it |
|---|---|
| `s`/`d` registers, `fmov`, loading float constants | a6_1 wu 1; `1e30` and `1.0` in `cast_ray` (Step 3) |
| `fadd`/`fsub`/`fmul`/`fdiv`/`fabs`/`fsqrt` | a6_1 wu 2–3; deltas, sides, distance (Step 3) |
| `fcmp` + flags, `fcsel` | a6_2 wu 1–2; `dir == 0`, `side_x < side_y` (Steps 3–4) |
| Converting `scvtf`/`fcvtzs`/`fcvtms` | a6_2 wu 3; start tile, `map_x + 1 − origin.x` (Step 3) |
| Floats and `Vec2` in the calling convention | a6_3 wu 1–2; the `asm_cast_ray` signature (Steps 3–4) |
| Struct offsets with `.equ` | a6_3 wu 3; `raycast.inc` + `layout.s` (Step 1) |

---

### Task 1: Makefile, layout table, stubs

**Files:**
- Modify: `Makefile`
- Create: `lessons/layout.s`, `lessons/cast_ray.s` (stub)

**Interfaces:**
- Produces: `bool asm_cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);` (`TODO(you)`); `extern const int32_t asm_layout[];` — `layout.s` (agent skeleton): `.include "raycast.inc"`, `.section __TEXT,__const`, `.p2align 2`, `_asm_layout: .word MAP_WIDTH, MAP_HEIGHT, MAP_TILES, VEC2_X, VEC2_Y, VEC2_SIZE, RAYHIT_DISTANCE, RAYHIT_POINT, RAYHIT_MAP_X, RAYHIT_MAP_Y, RAYHIT_SIDE, RAYHIT_SIZE, PLAYER_POS, PLAYER_ANGLE, TILE_WALL, SIDE_NS`; the student writes the `.equ`s in `raycast.inc` (Task 4 Step 1).
- [ ] **Step 1:** `ASM += cast_ray layout`; `GAME_TESTS += test_ray test_layout`.
- [ ] **Step 2:** Stub `asm_cast_ray`: `mov w0, #0` / `ret`. Until the `.equ`s exist, `layout.s` won't assemble: the `raycast.inc` block gives every name with `TODO` values `0` so the build works.
- [ ] **Step 3:** `make run`: unchanged (table still C for `cast_ray`).

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_ray.c`, `tests/test_layout.c`
- Modify: `tests/test_renderer_asm.c` (`ASM_STEP 6`)

- [ ] **Step 1: `test_layout.c`:** the 16 expected values from `offsetof`/`sizeof`/the enums, in `layout.s` order, each named (`"Map.tiles offset"` …).
- [ ] **Step 2: `test_ray.c`:** maps built with `map_init` + `map_add_row` (C M8; `map_finish` not called so OPEN may be open): **R1** 20×12 border + wall column 10 rows 1–10, **R2** border + one wall at (5,5), **OPEN** border with (0,3) open — the same maps as the C course's `test_ray`. Every case runs C `cast_ray` and `asm_cast_ray` and compares return, `map_x`, `map_y`, `side` exactly and `distance`, `point` ±1e-4, then the literal values: the four R1 axis rays from (2.5,3.5) (Review Focus 1, plus `(−1,0)` → (0,3) 1.5 and `(0,1)` → (2,11) 7.5); "corner tie"; "leaves the map"; "NULL hit is allowed"; "integer origin" from (3.0, 3.5) dir (0.6, 0.8) and (−0.6, 0.8), and from (2.999, 3.5) dir (0.6, 0.8); "random rays": origins (2.5,5.5), (8.25,2.75), (15.5,9.5) in R1 × 720 directions `(cosf, sinf)` of `i·0.5°`, first mismatch reported with inputs.
- [ ] **Step 3: Run `make test`.** Expected: `test_layout` FAILs every non-zero offset; `test_ray` passes only "leaves the map" (stub returns false); `test_renderer_asm` FAILs `cast_ray`.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a6_1_float_registers.s` + `lessons/x_a6_1_float_registers_driver.c`, `lessons/a6_2_compare_and_convert.s` + `lessons/x_a6_2_compare_and_convert_driver.c`, `lessons/a6_3_floats_in_calls.s` + `lessons/x_a6_3_floats_in_calls_driver.c`
- Modify: `lessons/cast_ray.s`, `lessons/raycast.inc` (comment blocks)

- [ ] **Step 1: `a6_1_float_registers.s` — the FP registers and arithmetic.**
  - Explains: 32 registers `v0–v31` seen as `s0–s31` (32-bit `float`) or `d0–d31` (`double`) — separate from `x`; `fadd s0, s1, s2` ↔ C `float` ↔ Python `float` (which is a `double`); `fmul fdiv fsub fabs fneg fsqrt fmadd` (fused: one rounding — and clang uses it for `a * b + c` even at `-O0`, verified with `clang -S`); `fmov s0, #1.0` only for simple constants; anything else from `.data` (`.float 0.1`, `ldr s0, [x9]`) or as bits (`movz`/`movk` → `fmov s0, w9`); float args arrive in `s0…s7`, the result leaves in `s0`.
  - Worked examples: `float hypot2(float a, float b)` (`fmul`, `fmadd`, `fsqrt`); `float lerp(float a, float b, float t)`; `float tenth(void)` from `.data` and `float big(void)` returning `1e30f` from its bits.
  - Mistakes: `fmov s0, #0.1` → `error: expected compatible register or floating-point constant`; `fadd s0, w1, s2` → `error: invalid operand for instruction`; returning the result in `w0` (the driver prints the previous `s0`, e.g. the first argument); `ldr s0, [x9]` after loading a `.double` (prints a tiny garbage number).
  - Warm-ups: (1) `float half(float v)` with `fmov s1, #0.5` + `fmul`: 3.0 → `1.500`; (2) `float dist2(float x0, float y0, float x1, float y1)`: (0,0,3,4) → `5.000`; (3) `float inv_abs(float v)` = `|1/v|`: -0.25 → `4.000`.
- [ ] **Step 2: `a6_2_compare_and_convert.s` — `fcmp`, `fcsel`, conversions.**
  - Explains: `fcmp s0, s1` sets the same N Z C V flags; use `b.mi` / `b.lt` for "less than", `b.eq` for equal; NaN makes every compare "unordered" (`b.vs`), one line on why `b.lt` vs `b.mi` differ only for NaN; `fcmp s0, #0.0` is the only immediate; `fcsel s0, s1, s2, eq`; `scvtf s0, w0` (int → float, C cast), `fcvtzs w0, s0` (truncate, C `(int)`), `fcvtms w0, s0` (round toward −∞, C `(int)floorf`), table for −2.5 / −0.5 / 2.5 / 3.0.
  - Worked examples: `int floor_int(float v)`; `float sign_or_zero(float v)` with two `fcsel`; `float min_f(float a, float b)`.
  - Mistakes: `fcmp s0, #1.0` → `error: expected floating-point constant #0.0`; `fcvtzs` where floor was meant (driver: `floor(-0.5) = 0` instead of `-1`); `cmp` (integer) on float bits (works for positives, wrong for negatives — driver shows `-1.0 < -2.0: 1`).
  - Warm-ups: (1) `float maxf(float a, float b)` with `fcmp` + `fcsel`: (−1, −2) → `-1.000`; (2) `float safe_inv(float v)` → `1e30` when v == 0 else `1/v`: 0 → `1e+30`, 4 → `0.250`; (3) `int floor_and_frac(float v, float *frac)` returns floor, stores `v − floor`: −1.25 → `-2 0.750`.
- [ ] **Step 3: `a6_3_floats_in_calls.s` — floats, small structs and offsets.**
  - Explains: integer and float args are counted separately (`f(int a, float b, int c)` → `w0`, `s0`, `w1`); a struct of ≤ 4 floats (like `Vec2`) is spread over consecutive float registers, also when returned (`s0`, `s1`); other structs are passed by address; callee-saved FP: only the **low 64 bits** of `d8–d15`; struct field offsets: alignment rules (`int` at multiples of 4, pointers at 8), `offsetof` in C ↔ `.equ` in assembly ↔ Python `ctypes`; enums are 4-byte ints.
  - Worked examples: `float vec_len(Vec2 v)` (`s0,s1`); `Vec2 vec_scale(Vec2 v, float k)` (returns in `s0,s1`); `void player_step(Player *p, float dt)` reading `pos`/`angle` at offsets 0/8 and calling C `cosf`/`sinf` with `d8–d10` saved (`stp d8, d9, [sp, #-16]!`).
  - Mistakes: expecting a `Vec2` in `x0` (driver prints garbage); keeping a float in `s16` across `bl _cosf` (scratch: driver shows a changed value); wrong `.equ` offset for a field after a pointer (reads padding).
  - Warm-ups: (1) `float dot(Vec2 a, Vec2 b)`: ((1,2),(3,4)) → `11.000`; (2) `Vec2 vec_add(Vec2 a, Vec2 b)`: → `(4.000, 6.000)`; (3) write `.equ` offsets for the lesson's own `struct Box { int id; float *data; float w, h; }` and read `h`: offsets 0, 8, 16, 20 (the driver checks against `offsetof`).
- [ ] **Step 4: Comment blocks:**
  - `raycast.inc` — the 16 names of `layout.s` with a sketch of each struct from `map.h`/`ray.h`/`player.h` (C course) and "work out each offset on paper, then `make test` (`test_layout`)". H1: pointers are 8-aligned. H2: `RayHit` has no padding. H3: `Map`: 0, 4, 8.
  - `asm_cast_ray` — Approach: copy the M5 pseudo-code into the comment, then assign registers: `w9,w10` map_x/y, `w11,w12` step_x/y, `s4,s5` delta_x/y, `s6,s7` side_x/y, `s16` t, `w13` side, `x14` tiles, `w15` width; write it in this order: start tile → deltas → steps and first sides → loop → `*hit`. H1: a6_2 warm-ups 2–3 are the deltas and the start. H2: `fcvtms w9, s0` / `fdiv s4, s_one, s2` / `fabs` / `fcmp s2, #0.0` / `fcsel s4, s_big, s4, eq`; outside test with `cmp w9, w15` + `b.hs` (unsigned: covers −1). H3: loop: `fcmp s6, s7` / `b.mi Lstep_x`; y branch: `fmov s16, s7`, `fadd s7, s7, s5`, `add w10, w10, w12`, `mov w13, #SIDE_NS`; join: outside? → `mov w0, #0`; tile = `ldr w8, [x14, idx, lsl #2]` with `madd` idx; `cmp w8, #TILE_WALL`; at the end `cbz x1` skips the stores; point = origin + dir·t with `fmadd`.
- [ ] **Step 5: Run the lessons.** Expected: worked examples print; warm-ups show stubs.

### Task 4 (student): Warm-ups, then the ray caster in the game

**Files:**
- Modify: lesson warm-ups, `lessons/raycast.inc`, `lessons/cast_ray.s`, `lessons/asm_renderer.c`

- [ ] **Step 1:** Warm-ups a6_1 → a6_3; then the `.equ` offsets. `make test`: `test_layout` all ok.
- [ ] **Step 2:** Start tile, deltas, steps, first sides; check in lldb on the first R1 case: `b asm_cast_ray`, `run`, `register read s0 s1 s2 s3`, step past the setup, `register read -f float32 s4 s5 s6 s7` (expect delta_x 1, delta_y 1e30, side_x 0.5).
- [ ] **Step 3:** The loop and `*hit`. `make test`: the axis rays, "corner tie", "integer origin", "NULL hit" ok.
- [ ] **Step 4:** `make test`: "random rays" ok, `test_ray` all ok. Switch `.cast_ray = asm_cast_ray`; `make test`: `all checks passed`.
- [ ] **Step 5: Movement check.** `make run`: Tab `C flat` ↔ `ASM` while turning slowly in a corner (the tie case on screen), looking straight along a corridor (axis rays), and with the top-down map (M) if it draws rays through `renderer->cast_ray`; no flicker or seams when switching.
- [ ] **Step 6:** Agent review: register plan comment, `fcvtms`, strict `<`, NULL check, offsets from `raycast.inc` not magic numbers. Check-in questions: (1) "Why can `asm_cast_ray` use `s16` freely but `asm_render_frame` (A9) must not keep a float there across `bl _cosf`?" (2) "What would `b.le` instead of `b.mi` change, and which test shows it?"
