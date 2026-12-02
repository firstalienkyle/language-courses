# A8 "Shading 4 Pixels at Once with NEON": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, HUD dimmer, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A7 (incl. `q` registers as "16 bytes" from A7); vector registers, lane arrangements, widening and
> narrowing are new and explained next to C and Python. Hints are graded and never give the full solution.

**Goal:** `lessons/shade_neon.s` implements `asm_shade_pixels(dst, src, count, factor)` — `shade_color` applied to
`count` pixels, 4 per NEON round plus a scalar tail — identical to the C loop for every count and factor. In the game,
`DIM=160 make run` darkens every frame through the active renderer's pixel shader and the HUD shows how long it took.

**Architecture:** 4 pixels = 16 bytes = one `v` register. Widen bytes to 16-bit lanes (`uxtl`/`uxtl2`), multiply by the
factor into 32-bit lanes (`umull`/`umull2`), `ushr #8`, narrow back with `uzp1` twice, clear the top byte with `bic`,
store. The C reference `shade_pixels_c` lives in `asm_renderer.c`; `asm_hud.c` picks `asm_shade_pixels` when
`renderer == &renderer_asm`, else `shade_pixels_c`, and times the call with `timespec_get`.

**Tech Stack:** ARM64 assembly incl. NEON (Apple syntax), Apple clang 21 (CLT), make, lldb; C17 drivers with `timespec_get`.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A8; C milestone M7 — covered by the finished course)

## Global Constraints

- As A3–A7 (C course compiled from `$(CDIR)`; Apple ARM64 rules; `make check-own`; ok/FAIL tests; no git).
- **Movement rule:** ends with `DIM=160 make run`, Tab `C flat` ↔ `ASM`: identical darkened picture, only the HUD timing differs.
- Vector registers used: `v0–v7`, `v16–v31` (no save needed); `v8–v15` only with `d8–d15` saved.
- `dst` may equal `src` (in-place); `count` may be 0 or any positive number.

## Review Focus

1. **Tail counts**: `count = 0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64000` all match C; `count = 0` touches nothing; `count = 3` must not read or write a 4th pixel (guard pixel after the buffer unchanged). Pinned in `test_neon` ("tail 3", "guard after end").
2. **Factor range 0…256 in 16-bit lanes**: factors 0, 1, 128, 255, 256 on random colours; 256 needs `dup v.8h` (not `.16b`). Pinned.
3. **Top byte cleared**: inputs with `0xFF` top bytes give `0x00` top bytes (`bic v0.4s, #0xff, lsl #24`). Pinned ("input top byte").
4. **In place**: `asm_shade_pixels(buf, buf, 64000, 200)` equals the C result. Pinned ("in place").
5. **Preserved registers**: through `call_checked`, `x19–x28` and low `d8–d15` unchanged (using `v8` without saving `d8` fails). Pinned ("callee-saved").

## Basics covered (student practice)

| Assembly basic (design A8) | Where the student types it |
|---|---|
| Vector registers `v0–v31`, arrangements `.16b .8h .4s` | a8_1 wu 1–3; `asm_shade_pixels` (Step 2) |
| `ld1`/`st1` | a8_1 wu 2; the main loop (Step 2) |
| Lane arithmetic `umull`/`umull2`, `ushr`, `uzp1`, `uxtl`, `dup`, `bic` | a8_2 wu 1–2; the main loop (Step 2) |
| When SIMD helps and when it doesn't | a8_3 wu 1–2; Step 5 (HUD timing), check-in question |
| Scalar tail calling `asm_shade_color` (`bl`, frame) | Step 3 |

---

### Task 1: Makefile, reference loop, dimmer

**Files:**
- Modify: `Makefile`, `lessons/asm_renderer.c`, `lessons/asm_hud.c`
- Create: `lessons/shade_neon.s` (stub)

**Interfaces:**
- Produces: `void asm_shade_pixels(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);` — `x0` dst, `x1` src, `w2` count, `w3` factor. `TODO(you)`.
- Produces (agent): `void shade_pixels_c(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);` in `asm_renderer.c` (`for` loop over `shade_color`).
- [ ] **Step 1:** `ASM += shade_neon`; `GAME_TESTS += test_neon`; `run` passes `DIM` through the environment.
- [ ] **Step 2:** `asm_hud.c`: if `DIM` is set (`atoi`, clamped 0…256), before the HUD: pick the shader by `renderer`, time `shader(pixels, pixels, WIDTH * HEIGHT, dim)` with `timespec_get` (average over 30 frames), and draw `dim 0.123 ms` with `draw_textf` next to the renderer name.
- [ ] **Step 3:** Stub `ret`. `DIM=160 make run`: darker under `C`/`C flat`; under `ASM` the picture is **not** darkened (stub) — a visible failing state.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_neon.c`

- [ ] **Step 1:** Buffers of `count + 1` pixels; the last is a guard `0xA5A5A5A5`. For each `count ∈ {0,1,2,3,4,5,7,8,9,63,64000}` × `factor ∈ {0,1,128,255,256}`: src random (xorshift32 seed `0xC0FFEE`, top bytes random), `shade_pixels_c` into one dst, `asm_shade_pixels` into another, `buffers_equal` over `count`, guard unchanged. Named checks "tail 3", "guard after end", "input top byte" (`src[0] = 0xFF123456`), "in place" (64000, factor 200), "callee-saved" (`call_checked`, 64000 pixels).
- [ ] **Step 2: Run `make test`.** Expected: only `count = 0` cases, factor-0 cases where `dst` was pre-zeroed, guard checks and "callee-saved" pass; the rest FAIL.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a8_1_vector_registers.s` + `lessons/x_a8_1_vector_registers_driver.c`, `lessons/a8_2_widen_and_narrow.s` + `lessons/x_a8_2_widen_and_narrow_driver.c`, `lessons/a8_3_when_simd_helps.s` + `lessons/x_a8_3_when_simd_helps_driver.c`
- Modify: `lessons/shade_neon.s` (comment block)

- [ ] **Step 1: `a8_1_vector_registers.s` — one instruction, many numbers.**
  - Explains: `v0` is 128 bits seen as 16 bytes (`v0.16b`), 8 halfwords (`.8h`), 4 words (`.4s`), 2 doublewords (`.2d`), and its low parts as `q0`/`d0`/`s0`/`b0`; a lane is one slot; `add v0.4s, v1.4s, v2.4s` ↔ four C additions ↔ Python `[a + b for a, b in zip(x, y)]` / NumPy `x + y`; `ld1 {v0.4s}, [x0], #16` / `st1` (post-index by 16); `dup v1.4s, w0` (same value in every lane); `movi`; reading one lane `mov w0, v0.s[2]`, writing `ins v0.s[1], w1`; pixel picture: 4 pixels in one register, byte 0 = blue of pixel 0.
  - Worked examples: `add4(int *dst, const int *a, const int *b)`; `fill4(uint32_t *p, uint32_t v, int n4)` with `dup` + `st1`; `lane2(const int *p)` returns lane 2.
  - Mistakes: `umull v0.4s, v1.4s, v2.4h` → `error: invalid operand for instruction` (arrangement mismatch); `ld1 {v0.4s}, [x0], #8` → `error: invalid operand for instruction` (an immediate post-index must equal the bytes loaded, 16); `add v0.4s` on bytes overflowing into the next channel (driver shows `0x00FF00FF + 0x00010001` lanes vs bytes).
  - Warm-ups: (1) `max4(int *dst, const int *a, const int *b)` with `smax v.4s`: `{1,9,-3,4}`/`{2,0,-5,8}` → `2 9 -3 8`; (2) `copy16(uint8_t *dst, const uint8_t *src, int n16)` with `ld1`/`st1 .16b`; (3) `sum_lanes(const int *p)` with `addv s0, v0.4s`: `{1,2,3,4}` → `10`.
- [ ] **Step 2: `a8_2_widen_and_narrow.s` — making room for products.**
  - Explains: a byte × 256 needs 16 bits, a 16-bit × 16-bit product needs 32 — so values are **widened** before multiplying and **narrowed** after; `uxtl v1.8h, v0.8b` (low 8 bytes → 8 halfwords), `uxtl2` (high 8); `umull v3.4s, v1.4h, v7.4h` (low 4 halfwords × → 4 words), `umull2` (high 4); `ushr v3.4s, v3.4s, #8` ↔ C `>> 8`; `uzp1 v1.8h, v3.8h, v4.8h` keeps the even halfwords = the low half of every word (little-endian, A4); `uzp1 .16b` once more → bytes; alternatives `xtn`/`shrn` mentioned; `bic v0.4s, #0xff, lsl #24`. A diagram of all 16 bytes through each stage in the comment.
  - Worked examples: `halve_bytes(uint8_t *p, int n16)` (`ushr .16b`); `scale_bytes8(uint8_t *dst, const uint8_t *src, uint16_t k)` (8 bytes → `uxtl` → `mul v.8h` → `ushr #8` → `xtn`); `low_halves(…)` showing `uzp1` on known values.
  - Mistakes: `umull v3.4s, v1.8h, v7.8h` (needs `umull2` for the high half: `error: invalid operand for instruction`); multiplying bytes without widening (`mul v.16b`: products wrap, driver shows `200 * 2 = 144`); `uzp2` instead of `uzp1` (keeps the high halves: all zeros).
  - Warm-ups: (1) `widen_sum8(const uint8_t *p)` = sum of 8 bytes via `uxtl` + `addv h`: `{255 ×8}` → `2040`; (2) `scale_one_pixel(uint32_t c, uint16_t f)` using the full widen/multiply/narrow chain on one 4-byte lane group (compare with `shade_color`): `(0x808080, 128)` → `0x404040`.
- [ ] **Step 3: `a8_3_when_simd_helps.s` — measuring the gain.**
  - Explains: SIMD helps for long contiguous runs of the same operation (rows of pixels, `clear`); not for a wall column (stride 1280, one pixel per row), gathers (texture lookups), or short arrays where the tail dominates; memory speed can become the limit (64000 pixels = 256 KB fits in cache); how the driver times (best of 20 runs).
  - Worked examples: driver times `shade_pixels_c` (sanitized `-O0` C), the lesson's scalar asm loop, and `asm_shade_pixels` (once written) on 64000 pixels; prints ms each (output varies; expected shape in the comment: NEON several times faster than scalar asm).
  - Warm-ups: (1) run it and paste your numbers; (2) time a 1-pixel and a 3-pixel call 1 million times and write one sentence on why NEON doesn't help there.
- [ ] **Step 4: Comment block in `shade_neon.s`:** Approach: count4 = count & ~3 (`and w9, w2, #~3`), tail = count & 3; frame first (the tail calls `asm_shade_color`), `dup v7.8h, w3` once; main loop on paper with the a8_2 diagram; tail loop: `ldr w0, [x20], #4` / `mov w1, w22` / `bl _asm_shade_color` / `str w0, [x19], #4` with dst, src, remaining count, factor in `x19–x22` (saved with two `stp`). HINT 1: a8_2 warm-up 2 does one round. HINT 2: per round `ld1`, `uxtl`, `uxtl2`, 4 × `umull`/`umull2`, 4 × `ushr`, 2 × `uzp1 .8h`, 1 × `uzp1 .16b`, `bic`, `st1`. HINT 3: `cbz` on count4 to skip the loop; `subs w9, w9, #4` / `b.ne`; then the tail with `cbz` on the remainder.
- [ ] **Step 5: Run the lessons.** Expected: worked examples print; the a8_3 NEON line says `not written yet` until Task 4.

### Task 4 (student): Warm-ups, then NEON shading in the game

**Files:**
- Modify: lesson warm-ups, `lessons/shade_neon.s`

- [ ] **Step 1 (warm-up):** a8_1 → a8_3 (paste numbers).
- [ ] **Step 2:** The 4-pixel main loop. `make test`: every count that is a multiple of 4 ok.
- [ ] **Step 3:** The scalar tail. `make test`: `test_neon` all ok, `all checks passed`, `ok    check-own`.
- [ ] **Step 4 (lldb):** `b asm_shade_pixels`, `run` the test, `stepi` past the first `ld1`, `register read v0` (16 bytes) next to `memory read -f x -s 4 -c 4 '$x1-16'` (the same 4 pixels); after the first `umull`, `register read -f "uint32_t[]" v3` — write the four values in a comment and check one by hand.
- [ ] **Step 5: Movement check.** `DIM=160 make run`: walk; Tab `C flat` ↔ `ASM`: same darkness everywhere (look at the shaded walls and the HUD strip); the HUD `dim … ms` is several times smaller under `ASM` (sanitized `-O0` C vs NEON). `DIM=256 make run`: no change from undimmed; `DIM=0`: black except HUD.
- [ ] **Step 6:** Agent review: arrangements, tail logic, register saves, whether `v8+` was used. Check-in questions: (1) "Why can't `asm_draw_wall_column` use the same trick to draw 4 rows at once?" (2) "What would go wrong with factor 256 if you used `dup v7.16b`?"
