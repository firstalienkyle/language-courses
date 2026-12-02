# A5 "One Wall Slice in Assembly: `draw_wall_column`": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A4; stride loops, branch-free clamping and a first look at cycle counts are new and are
> explained next to C and Python. Hints are graded and never give the full solution.

**Goal:** `lessons/wall_column.s` implements `asm_draw_wall_column` (one vertical wall slice, clamped to the screen)
identical to C on every edge case; under `ASM` every wall column in the game is drawn by it; a lesson measures
branchy vs. `csel` clamping.

**Architecture:** `void asm_draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color)`: reject
off-screen `x` and `h <= 0`, compute `top = (HEIGHT − h) / 2` and `bottom = top + h − 1`, clamp both with `csel`,
then walk down the column with a 1280-byte stride. `render_frame_flat` (what `ASM` runs until A9) calls
`renderer->draw_wall_column` for all 320 columns.

**Tech Stack:** ARM64 assembly (Apple syntax), Apple clang 21 (CLT), make, lldb; C17 drivers with `timespec_get`.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A5; C milestone M6 — covered by the finished course)

## Global Constraints

- As A3/A4 (C course compiled from `$(CDIR)`; Apple ARM64 rules; ok/FAIL tests; no git).
- **Movement rule:** ends with `make run`, Tab `C flat` ↔ `ASM`, identical walls at every distance, including standing against a wall.
- The buffer comes in `x0` (not the global `pixels`): the tests use their own buffers.
- At most one conditional branch inside the clamp logic (the reject test); clamping itself uses `csel`.

## Review Focus

1. **Off-screen `x`, both sides, one compare**: `x = -1`, `320`, `INT_MIN`, `INT_MAX` draw nothing; `cmp w1, #WIDTH` + `b.hs` rejects negatives too (unsigned trick) — but only if the compare is on `w1`, not on `x1` with junk above. Pinned in `test_column` (via `call_dirty`).
2. **Heights taller than the screen**: `h = 200, 201, 400, 1600` (`MAX_LINE_HEIGHT`) fill exactly rows 0…199; `top` negative must be clamped before it becomes an address. Pinned ("h=1600").
3. **Odd heights and rounding**: `h = 1` → only row 99 (`top = 199/2 = 99`); `h = 101` → rows 49…149; `h = 2` → rows 99…100. Pinned (an off-by-one in `bottom` shows here).
4. **Nothing for `h <= 0`**: `h = 0`, `-5`, `INT_MIN` leave the buffer untouched. Pinned.
5. **Only one column touched**: every test compares the whole 320×200 buffer (sentinel `0x5A5A5A`), so a stride of 1280 **bytes** vs 1280 **pixels** or a wrong `x` scale shows up. Pinned; plus `test_renderer_asm` `ASM_STEP 5`.

## Basics covered (student practice)

| Assembly basic (design A5) | Where the student types it |
|---|---|
| Loops with a stride (row step `width * 4`) | a5_1 wu 1–2; the column walk (Step 3) |
| Clamping with `csel` | a5_2 wu 1–2; `top`/`bottom` clamp (Step 2) |
| Unsigned-compare range check | a5_1 wu 3; the `x` reject (Step 2) |
| Counting cycles, fewer branches | a5_2 wu 3 (timing run), Step 5 (reading the numbers) |
| `sdiv` vs `asr` for `/ 2` of a signed value | a5_1 explanation + wu 3; `top` (Step 2) |

---

### Task 1: Makefile and stub

**Files:**
- Modify: `Makefile`
- Create: `lessons/wall_column.s` (stub)

**Interfaces:**
- Produces: `void asm_draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);` — `x0` buf, `w1` x, `w2` line_height, `w3` color. `TODO(you)`.
- [ ] **Step 1:** `ASM += wall_column`; `GAME_TESTS += test_column`; the a5_2 driver is built at `-O0` with sanitizers like every driver; its comment says the absolute numbers are slower than a release build but the branchy/`csel` ratio is what counts.
- [ ] **Step 2:** Stub: `.include "raycast.inc"`, `ret`. `make run`: game unchanged.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_column.c`
- Modify: `tests/test_renderer_asm.c` (`ASM_STEP 5`)

- [ ] **Step 1:** Two 64000-pixel buffers filled with `0x5A5A5A`; C `draw_wall_column` into one, `call_dirty(asm_draw_wall_column, 0b0110, …)` (x and h dirty, buf clean) into the other, `buffers_equal`. Cases: `x ∈ {0, 1, 160, 318, 319}` × `h ∈ {1, 2, 100, 101, 199, 200, 201, 400, 1600}`; rejects: `x ∈ {-1, 320, INT_MIN, INT_MAX}` with `h = 100`; `h ∈ {0, -5, INT_MIN}` with `x = 10`. Named checks "h=1 row 99", "h=101", "h=1600", "x=319", "x=320 nothing", "x=-1 nothing", "h=0 nothing". Colour `0xC0FFEE`.
- [ ] **Step 2: Run `make test`.** Expected: `test_column` passes only the "nothing" cases; `test_renderer_asm` FAILs `draw_wall_column`.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a5_1_strides.s` + `lessons/x_a5_1_strides_driver.c`, `lessons/a5_2_branch_free.s` + `lessons/x_a5_2_branch_free_driver.c`
- Modify: `lessons/wall_column.s` (comment block)

- [ ] **Step 1: `a5_1_strides.s` — walking a 2-D buffer.**
  - Explains: a column is every 320th pixel = every 1280th byte; pointer walk `add x9, x9, #ROW_BYTES` (1280 fits the 12-bit immediate) ↔ C `p += WIDTH` ↔ Python `i += WIDTH`; why `str w3, [x9], #1280` is not allowed (post-index is −256…255) and the two-instruction fix; loop count `bottom − top + 1` vs an end pointer; `/ 2` on a signed number: `sdiv` rounds toward zero (like C), `asr #1` rounds down (`-3 >> 1` is `-2`, C `-3 / 2` is `-1`); unsigned range check `(unsigned)x < 320` covers `x < 0` too.
  - Worked examples (driver prints an 8×6 grid of a test buffer with width 8): `draw_column8(buf, x, y0, y1, v)`; `draw_diagonal8(buf, v)` (stride 9 elements); `half_toward_zero(int v)` with `sdiv` vs `asr` printed for -3, -2, 3.
  - Mistakes: `str w3, [x9], #1280` → `error: index must be an integer in range [-256, 255].`; stride `#320` (pixels, not bytes) draws a dotted diagonal-ish pattern (driver picture); `asr` for `(HEIGHT − h) / 2` — harmless here (clamped) but wrong in A9, shown with `h = 401`: `-101` vs C `-100`.
  - Warm-ups: (1) `draw_row_span8(buf, y, x0, x1, v)` (stride 1 element): row 3 cols 2…5; (2) `draw_column8` again but with a pointer and an end pointer instead of a counter; (3) `in_range(int x, int limit)` with one `cmp` + `cset … lo`: (-1, 8) → `0`, (7, 8) → `1`, (8, 8) → `0`.
- [ ] **Step 2: `a5_2_branch_free.s` — `csel` clamping and counting cycles.**
  - Explains: a branch the CPU guesses wrong costs ~10–15 cycles on Apple M-series (pipeline refill); `csel` costs 1 and never guesses; random data makes branches unpredictable, sorted data makes them cheap; at ~3.2 GHz one cycle ≈ 0.3 ns, so 10 million clamps ≈ 3 ms at one cycle each; how the driver times with `timespec_get` (warm-up run, best of 5) — full measuring is A9.
  - Worked examples: `clamp_branchy(v, lo, hi)` and `clamp_csel(v, lo, hi)`; the driver clamps 10 million pseudo-random values (and then sorted values) with each and prints ms and ns per call (output varies; the comment gives the expected shape: branchy ≫ csel on random, about equal on sorted).
  - Mistakes: `csel` condition reversed (`gt` for `lt`: every value becomes the limit; driver shows it); comparing `w` but selecting `x` (top bits junk); `csinc` used where `csel` was meant.
  - Warm-ups: (1) `clamp_row(int y)` to 0…199 with two `csel`s: -7 → `0`, 250 → `199`, 120 → `120`; (2) `abs_csel(int v)` with `cmp` + `cneg`: -9 → `9`; (3) run the timing for both clamps and paste your numbers into the comment at the bottom.
- [ ] **Step 3: Comment block in `wall_column.s`:** "How to approach it": in C on paper with h = 100 and h = 101: top, bottom; reject first (one `cmp`/`b.hs` for x, `cmp`/`b.le` for h); clamp with `csel`; first pixel address = `buf + (top * 320 + x) * 4`; loop count; stride. HINT 1: a5_1 warm-up 2 plus a5_2 warm-up 1. HINT 2: `mov w9, #HEIGHT` / `sub w9, w9, w2` / `mov w10, #2` / `sdiv w9, w9, w10` (top); `add w10, w9, w2` / `sub w10, w10, #1` (bottom); `cmp w9, #0` / `csel w9, w9, wzr, ge`. HINT 3: clamp bottom to `HEIGHT − 1` the same way; `madd w11, w9, w12, w1` (top·320 + x) with `w12 = WIDTH`; `add x11, x0, w11, sxtw #2`; count = bottom − top + 1; loop: `str w3, [x11]` / `add x11, x11, #ROW_BYTES` / `subs` / `b.ne`.
- [ ] **Step 4: Run the lessons.** Expected: grids print; timing lines print (values vary).

### Task 4 (student): Warm-ups, then the wall column in the game

**Files:**
- Modify: lesson warm-ups, `lessons/wall_column.s`, `lessons/asm_renderer.c`

- [ ] **Step 1 (warm-up):** a5_1, a5_2 (paste your timing numbers).
- [ ] **Step 2:** Reject + `top`/`bottom` + clamp. Run `make test`: the "nothing" cases still pass, others still FAIL (no stores yet) — check in lldb that `w9`/`w10` hold 49/149 for `h = 101` (`b asm_draw_wall_column`, `register read w9 w10` after the clamps).
- [ ] **Step 3:** The column walk. `make test`: all `test_column` checks ok.
- [ ] **Step 4:** `.draw_wall_column = asm_draw_wall_column` in `asm_renderer.c`. `make test`: `all checks passed`.
- [ ] **Step 5: Movement check.** `make run`: Tab `C flat` ↔ `ASM` while walking: identical walls far away (short slices), up close (full-height slices; walk into a wall), at the left and right screen edges while turning. Count in your head: 320 calls per frame × ~100 rows — write one sentence in `wall_column.s` on why the inner loop has no branch except the loop's own.
- [ ] **Step 6:** Agent review: reject logic, `sdiv` vs `asr`, `sxtw` in the address, loop end. Check-in questions: (1) "Why does one unsigned compare reject both `x = -1` and `x = 320`?" (2) "Which test would fail if you stored at `buf + top * 320 + x` without the `* 4`?"
