# A3 "`clear` and `fill_rect` in Assembly, Inside the Game": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 5 is written **by the student**, not the agent. The agent prepares Tasks 1–4
> (game build from the C project, renderer glue, tests, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A2 assembly; store loops, `[base, index, lsl #2]`, `madd` and signed compares are new and are
> explained next to C and Python. Hints are graded and never give the full solution.

**Goal:** The walkable raycaster from the C course runs with the student's `asm_clear` and `asm_fill_rect` linked in;
Tab cycles `C` → `C flat` → `ASM`, and the HUD strip (drawn through `renderer->fill_rect`) and the `SHOW=clear`
test card look identical under `C flat` and `ASM`.

**Architecture:** The Makefile compiles the C game modules straight from `../../c/raycast/lessons/` (renaming
`renderers`/`renderer_count`/`renderer_select`, `render_set_textures` and `window_frame` with `-D`), adds
`lessons/asm_renderer.c` (the `renderer_asm` table + a 3-entry `renderers[]`), `lessons/asm_hud.c` (a `window_frame`
hook that draws the HUD then calls the real one) and the student's `.s` files. See `ASM-interfaces.md` §0–§3.

**Tech Stack:** ARM64 assembly (Apple syntax), Apple clang 21 (CLT), make, lldb, `nm`; C17 + Cocoa from the C course.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A3; C milestone: the finished C course, at least M10)

## Global Constraints

- As A0–A2 (folder, lesson format, flags, Apple ARM64 rules, ok/FAIL tests, no git).
- **The C course is not copied or edited.** All C game sources are compiled from `$(CDIR)`; only `lessons/asm_*.c`/`asm.h` are new C.
- Pixels `uint32_t 0x00RRGGBB`, 320 × 200, row stride 1280 bytes, global `_pixels` (from `draw.c`).
- **Movement rule:** from A3 on, the step ends with `make run`: walk with WASD/arrows, Tab to `ASM`, compare with `C` by eye. A step that breaks the game is not finished.
- Asm game functions are named `asm_<C name>` (symbol `_asm_<C name>`) so both versions link side by side.

## Review Focus

1. **Every pixel, exactly once**: `asm_clear` writes all 64000 pixels including `pixels[63999]` (loop end = start + 256000 bytes, a constant too big for one `add` immediate); a loop that stops 2 pixels early leaves the last two `0x5A5A5A`. Pinned in `test_fill` ("clear last pixel", whole-buffer compare; ASan cannot see assembly stores, so the end test must be exact).
2. **Clipping on all four sides**: rects `(-10,-10,30,30)`, `(310,190,30,30)`, `(-5,50,330,10)` (wider than the screen), `(100,-50,10,40)` (entirely above), `(320,0,5,5)` (just right of the screen) match C exactly. Pinned.
3. **Empty rects draw nothing**: `w = 0`, `h = 0`, `w = -5`, `h = -5` leave the buffer untouched. Pinned ("w=0", "negative h").
4. **Signed `int` arguments**: the upper 32 bits of `x0`–`x3` are garbage for `int` args; negative `x`/`y` must be compared with signed conditions (`b.lt`, not `b.lo`) and extended with `sxtw` before addressing. Pinned by the negative-origin rects (the test calls through a helper that first puts junk in the upper halves: `tests/callee_check.s` gains `call_dirty`).
5. **Tab really switches**: `renderer_count == 3`, `renderers[2] == &renderer_asm`, `renderer_asm.clear == asm_clear`, `.fill_rect == asm_fill_rect`, every other entry still the C function. Pinned in `test_renderer_asm` (`ASM_STEP 3`).

## Basics covered (student practice)

| Assembly basic (design A3) | Where the student types it |
|---|---|
| Store loops: `str`, `stp` for 2 pixels | a3_1 wu 1–2; `asm_clear` (Step 2), `asm_fill_rect` row loop (Step 3) |
| Addressing `[x0, x1, lsl #2]` | a3_1 wu 2; `asm_fill_rect` row start (Step 3) |
| `mul`, `madd` for `y * width + x` | a3_1 wu 3; `asm_fill_rect` (Step 3) |
| `cmp` + `b.lt`/`b.ge`/`b.le`/`b.gt` | a3_2 wu 1–3; clipping in `asm_fill_rect` (Step 3) |
| Signed vs unsigned conditions, `sxtw` | a3_2 wu 2; `asm_fill_rect` (Step 3) |
| `adrp` to a C global (`_pixels`) | a3_1 worked example; `asm_clear` (Step 2) |
| lldb on the game | Step 5 |

---

### Task 1: Game build from the C project

**Files:**
- Modify: `Makefile`

**Interfaces:**
- Consumes (C course, unchanged): `draw.h` (`WIDTH`, `HEIGHT`, `pixels`, `clear`, `fill_rect`, `rgb`), `renderer.h` (`Renderer`, `renderer_c`, `renderer_flat`, `renderer`), `text.h` (`draw_text`), `window.h`.
- [ ] **Step 1: Variables.** `CROOT := ../../c/raycast`, `CDIR := $(CROOT)/lessons`; `C_GAME := main draw color vec2 map player input render ray image font text log actions renderer window` plus `array sprite` if `$(CDIR)/sprite.c` exists; `C_LIB := $(filter-out main window,$(C_GAME))`; per-file renames `C_RENAME_renderer`, `C_RENAME_render`, `C_RENAME_window` (ASM-interfaces §0); `HAS_SPRITES`; `FRAMEWORKS` = exactly the framework flags on the C Makefile's link line (`grep -n framework $(CROOT)/Makefile`).
- [ ] **Step 2: Rules.** `.build/c/%.o: $(CDIR)/%.c` with `$(CFLAGS) $(C_RENAME_$*)`; `.build/asm/%.o: lessons/%.s` with `$(ASFLAGS)`; `.build/glue/%.o: lessons/%.c`; `ASM := clear fill_rect`; `GLUE := asm_renderer asm_hud`; `.build/raycast` links all; `run: .build/raycast` → `cd $(CROOT) && $(CURDIR)/.build/raycast $(ARGS)` with `SHOW` passed through the environment. Game tests: `GAME_TESTS := test_fill test_renderer_asm`, each linking `tests/<t>.c` + `C_LIB` objects + `ASM` objects + `asm_renderer.o` (+ `tests/callee_check.s`).
- [ ] **Step 3: `make check-c`:** fails with a plain-English message if `$(CDIR)/renderer.h` is missing ("finish C M10 first"); compares `C_GAME` with the C Makefile's `GAME` (`make -s -C $(CROOT) -pn 2>/dev/null | sed -n 's/^GAME := //p'`) and prints any difference; checks `nm .build/c/renderer.o` shows `_renderers_c_course`, `nm .build/c/render.o` shows `_render_set_textures_c`, `nm .build/c/window.o` shows `_window_frame_os`. `run` and every game test depend on it.

### Task 2: Renderer glue and HUD

**Files:**
- Create: `lessons/asm.h`, `lessons/asm_renderer.c`, `lessons/asm_hud.c`, `lessons/clear.s`, `lessons/fill_rect.s` (stubs)

**Interfaces:**
- Produces: everything in ASM-interfaces §1; `asm.h` declares all `asm_*` prototypes of §2 with the step each arrives in.
- `asm_renderer.c`: `renderer_asm` starts with **every** entry pointing at the C function, one line each with a comment `// A3: student switches this to asm_clear`, etc.; `.render_frame = render_frame_flat` until A9 (ruling: with textures loaded, the C `render_frame` never calls `draw_wall_column`, so A5's work would be invisible; `ASM` is therefore compared with `C flat`).
- `asm_hud.c` `window_frame` hook, each frame: if `getenv("SHOW")` is `"clear"`, `renderer->clear(0x203040)` (whole picture replaced: a missed pixel shows the 3D view through it); then the HUD strip at rows 188–199 through `renderer->fill_rect`: background `(0,188,320,12, 0x101010)`, swatches `(-6,190,16,8)` (clipped left), `(60,190,24,8)`, `(312,190,16,8)` (clipped right), `(150,196,10,10)` (clipped bottom), `(200,190,0,8)` and `(210,190,8,-3)` (must draw nothing); colours fixed hex; then `draw_text(pixels, 100, 190, renderer->name, 0xFFFFFF)`; then `return window_frame_os(frame);`.
- [ ] **Step 1:** Write the three C files and the two stub `.s` files (each `.global`, `.p2align 2`, `ret`, with the student's comment blocks from Task 4).
- [ ] **Step 2:** `make check-c && make run`. Expected: the C game with a dark HUD strip and the renderer name; Tab cycles `C`, `C flat`, `ASM`; `ASM` looks exactly like `C flat` (its table still points at C).

### Task 3: Tests that fail first

**Files:**
- Create: `tests/test_fill.c`, `tests/test_renderer_asm.c`
- Modify: `tests/callee_check.s` (add `call_dirty`)

**Interfaces:**
- `tests/callee_check.s` adds `void call_dirty(void *fn, unsigned mask, long a, long b, long c, long d, long e, long f);` — for each bit `i` of `mask` sets the upper 32 bits of argument `i` to `0xDEADBEEF`, then calls `fn(a…f)` (models a caller that left junk above an `int`; pointer arguments are left clean by their mask bit).
- [ ] **Step 1: `test_fill.c`:** helper `same_as_c(name, setup)` runs the C function, copies `pixels` to `expect`, refills `pixels` with `0x5A5A5A`, runs the asm one (via `call_dirty` with mask `0b01111`: x, y, w, h dirty), then `buffers_equal`. `clear`: `0`, `0xFF8800`, `0xFFFFFFFF` "clear 0xFFFFFFFF", plus `pixels[0]` and `pixels[63999]` "clear last pixel". `fill_rect`: `(10,20,30,40,0xFF0000)`, `(0,0,320,200,…)` "full screen", `(-10,-10,30,30)`, `(310,190,30,30)`, `(-5,50,330,10)`, `(100,-50,10,40)` "entirely above", `(320,0,5,5)`, `(0,199,320,1)` "last row", `(319,0,1,200)` "last column", `(5,5,0,5)` "w=0", `(5,5,5,-5)` "negative h", `(5,5,-5,5)`.
- [ ] **Step 2: `test_renderer_asm.c`:** `#define ASM_STEP 3`; table checks of Review Focus 5; a list of `{entry name, C pointer, asm pointer, step}`; entries with `step <= ASM_STEP` must be asm, others C (`render_frame`'s C value is `render_frame_flat` until A9).
- [ ] **Step 3: Run `make test`.** Expected: earlier tests ok; `test_fill` FAILs every case except the empty-rect ones and `(320,0,5,5)`/"entirely above"; `test_renderer_asm` FAILs `clear`/`fill_rect` (still C).

### Task 4: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a3_1_store_loops.s` + `lessons/x_a3_1_store_loops_driver.c`, `lessons/a3_2_compare_and_clip.s` + `lessons/x_a3_2_compare_and_clip_driver.c`
- Modify: `lessons/clear.s`, `lessons/fill_rect.s` (comment blocks)

- [ ] **Step 1: `a3_1_store_loops.s` — filling memory.**
  - Explains: `str w1, [x0], #4` ↔ C `*p++ = v` ↔ Python `buf[i] = v; i += 1`; `stp w1, w1, [x0], #8` = two pixels per instruction; counting loop vs end-pointer loop (`cmp x0, x9` / `b.lo`); `[x0, x1, lsl #2]` = `x0 + x1*4` (C `p[i]` for 4-byte elements) and `sxtw` form `[x0, w1, sxtw #2]` for `int` indexes; `mul x2, x1, x3` and `madd x2, x1, x3, x4` (= x1·x3 + x4) ↔ `y * width + x`; reaching a C global array with `adrp _pixels@PAGE` (the same trick as A1's strings).
  - Worked examples (on a driver-owned `uint32_t grid[4*6]`, printed as a 6×4 grid of hex digits): `fill_all(grid, 24, 7)` with `str`; `fill_all_pairs` with `stp` (24 is even); `set_cell(grid, width, x, y, v)` with `madd` + `lsl #2` addressing.
  - Mistakes: `str w1, [x0], #1280` → `error: index must be an integer in range [-256, 255].`; `ldr w0, [x0, x1, lsl #3]` for 4-byte data → `error: expected 'lsl' or 'sxtx' with optional shift of #0 or #2`; `stp` loop with an odd count writes one pixel too many (the driver's guard cell shows it); `lsl #2` forgotten → every row lands in the first quarter (picture in the driver output).
  - Warm-ups: (1) `fill_count(uint32_t *p, long n, uint32_t v)` with `str` post-index: grid filled with `3`; (2) `fill_row(uint32_t *grid, int width, int y, uint32_t v)` using `madd` and `[x, x, lsl #2]`: row 2 all `9`; (3) `cell_index(int x, int y, int width)` returning `y * width + x` with one `madd`: (3, 2, 6) → `15`.
- [ ] **Step 2: `a3_2_compare_and_clip.s` — compares and clipping.**
  - Explains: `cmp w0, w1` sets flags like `subs` without keeping the result; signed conditions `b.lt b.le b.gt b.ge` vs unsigned `b.lo b.ls b.hi b.hs` (a negative `int` is a huge unsigned number), table side-by-side with C `<` on `int` vs `unsigned`; clipping a 1-D span `[x, x+w)` to `[0, 320)` in four lines of C and Python, then in assembly; why `int` args need `sxtw` before they become addresses (Apple leaves the upper half undefined).
  - Worked examples: `clamp(int v, int lo, int hi)` with branches; `span_length(int x, int w, int limit)` (visible length after clipping, 0 if none); `is_on_screen(int x, int y)` → 0/1.
  - Mistakes: `b.lo` used for `x < 0` → `-3 < 0` is false, the driver prints `-3 is on screen: 1`; `cmp w0, #64000` → `error: expected compatible register, symbol or integer in range [0, 4095]` (put 64000 in a register with `movz`/`movk`, or compare a pixel count differently); clipping `w` but not moving `x` (span starts off-screen).
  - Warm-ups: (1) `max_int(int a, int b)` with `cmp`/`b.ge`: (-3, 2) → `2`; (2) `clip_left(int x)` returns 0 for negatives using a signed branch: -7 → `0`, 5 → `5`; (3) `span_length(-10, 30, 320)` → `20`, `(310, 30, 320)` → `10`, `(400, 5, 320)` → `0`.
- [ ] **Step 3: Comment blocks:**
  - `asm_clear` — Approach: address of `pixels`, end = start + 64000·4, loop with `stp` (64000 is even). H1: a3_1 warm-up 1 with `stp`. H2: `adrp x9, _pixels@PAGE` / `add x9, x9, _pixels@PAGEOFF`; 256000 bytes needs `movz`/`movk` or `add x10, x9, #62, lsl #12` + rest. H3: x10 = end; loop: `stp w0, w0, [x9], #8`; `cmp x9, x10`; `b.lo loop`.
  - `asm_fill_rect` — Approach: in C on paper first: x0 = max(x,0), x1 = min(x+w,320), same for y; if x0 ≥ x1 or y0 ≥ y1 return; then rows. Decide registers for x0/x1/y0/y1/row pointer. H1: a3_2 warm-up 3 twice (x then y). H2: `add w9, w0, w2` (x+w) / `cmp w0, #0` / `csel` is A4, so use a branch: `b.ge Lx_ok` / `mov w0, #0` / `Lx_ok:` (`L` labels from A2). H3: clip; `adrp` pixels; row = pixels + (y0·320 + x0)·4 via `madd` and `lsl #2`; for each row: inner `str w4, [x12], #4` (x1 − x0) times; row += 1280.
- [ ] **Step 4: Run the lessons.** Expected: worked examples print their grids; warm-ups show stub values.

### Task 5 (student): Warm-ups, then the two functions in the game

**Files:**
- Modify: lesson warm-ups, `lessons/clear.s`, `lessons/fill_rect.s`, `lessons/asm_renderer.c` (two table lines)

- [ ] **Step 1 (warm-up):** a3_1, a3_2; trigger the `b.lo` mistake once.
- [ ] **Step 2:** `asm_clear`. `make test`: the four `clear` checks ok.
- [ ] **Step 3:** `asm_fill_rect`. `make test`: all `fill_rect` checks ok.
- [ ] **Step 4:** In `asm_renderer.c` switch `.clear = asm_clear` and `.fill_rect = asm_fill_rect`. `make test`: `all checks passed` (incl. `test_renderer_asm`).
- [ ] **Step 5 (lldb):** `lldb .build/test_fill`, `b asm_fill_rect`, `run`, `register read w0 w1 w2 w3 w4`, step to the first store, `memory read -f x -s 4 -c 4 $x12` before and after one `stepi`.
- [ ] **Step 6: Movement check.** `make run`: walk around; Tab between `C flat` and `ASM`: the HUD strip (clipped swatches at both edges, nothing for the empty rects) is pixel-identical; only the name changes. `SHOW=clear make run`: a solid `0x203040` screen with the strip under all three renderers, no stray 3D pixels anywhere (look at the bottom-right corner). Escape quits, `echo $?` → 0.
- [ ] **Step 7:** Agent review: signed conditions, `sxtw`, loop bounds, `stp` alignment (4-byte aligned is fine for `stp w`). Check-in questions: (1) "Why does `(320,0,5,5)` draw nothing, and which compare makes sure?" (2) "What would the screen look like if `asm_clear` stopped 2 pixels early?"
