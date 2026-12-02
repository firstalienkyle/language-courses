# A4 "Colours in Assembly: `rgb`, `shade_color` and Friends": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A3; bitwise instructions, bitfields, byte order, `csel`, `.macro` and `.equ` are new and are
> explained next to C and Python. Hints are graded and never give the full solution.

**Goal:** `lessons/color.s` implements `asm_rgb`, `asm_shade_color`, `asm_color_byte` and `asm_add_color_sat`, each
identical to the C version on fixed, edge and 10 000 pseudo-random inputs; walls in the game are shaded by the
student's `asm_shade_color` when Tab selects `ASM` (compared with `C flat`), and the HUD swatches use `renderer->rgb`.

**Architecture:** One file `color.s` with four functions sharing constants and a channel macro from a new
`lessons/raycast.inc` (`.include`d; written partly by the student). The renderer table gains `.rgb` and
`.shade_color`; `render.c` already calls `renderer->shade_color` for every wall slice (ASM uses the flat path until A9), so the swap is visible at once.

**Tech Stack:** ARM64 assembly (Apple syntax), Apple clang 21 (CLT), make, lldb; C17 + the C course's `color.c`.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A4; C milestone M7 — covered by the finished course)

## Global Constraints

- As A3 (C course compiled from `$(CDIR)`, not copied; Apple ARM64 rules; ok/FAIL tests; no git).
- **Movement rule:** ends with `make run`, Tab `C flat` ↔ `ASM`, identical walls.
- Results always have the top byte 0 (`0x00RRGGBB`), even when an input has it set.
- No `mul` by a power of two and no branch where a shift or `csel` does the job (the point of this step).

## Review Focus

1. **Top byte cleared**: `shade_color(0xFF123456, 256)` = `0x00123456`; `add_color_sat(0xFF000000, 0)` = `0`. Pinned in `test_color` ("input top byte").
2. **Factor 256 and 0**: `shade_color(c, 256)` = `c & 0xFFFFFF`, `(c, 0)` = 0, `(0xFFFFFF, 255)` = `0xFEFEFE`, `(0x808080, 128)` = `0x404040`. Pinned (256 does not fit a byte: a `ubfx`/`bfi` width mistake shows here).
3. **Saturation per channel**: `add_color_sat(0xF0F0F0, 0x202020)` = `0xFFFFFF`; `(0x10F010, 0x101010)` = `0x20FF20` (only green clamps — a whole-word compare would get this wrong). Pinned.
4. **Byte order**: `color_byte(0x00112233, 0)` = `0x33` (blue first in memory), index 3 = `0x00`. Pinned.
5. **Random agreement + table**: 10 000 inputs from a fixed xorshift seed agree with C for all four functions; `test_renderer_asm` at `ASM_STEP 4` sees `.rgb`, `.shade_color` as asm. Pinned.

## Basics covered (student practice)

| Assembly basic (design A4) | Where the student types it |
|---|---|
| `and`, `orr`, `eor`, `lsl`, `lsr` | a4_1 wu 1–2; `asm_rgb` (Step 2), `asm_shade_color` (Step 3) |
| Bitfields `ubfx`, `bfi` | a4_1 wu 3; `asm_shade_color` (Step 3) |
| Endianness (`str` then `ldrb`) | a4_2 wu 1–2; `asm_color_byte` (Step 4) |
| `csel` (choose without branching) | a4_3 wu 1; `asm_add_color_sat` (Step 5) |
| `.macro` and `.equ` | a4_3 wu 2–3; `raycast.inc` (Step 1), the `CHANNEL` macro in `color.s` (Steps 3, 5) |

---

### Task 1: Makefile, include file, stubs

**Files:**
- Modify: `Makefile`, `lessons/asm_hud.c`
- Create: `lessons/raycast.inc`, `lessons/color.s` (stubs)

**Interfaces:**
- Produces (`lessons/color.s`, declared in `asm.h` since A3):
  ```c
  uint32_t asm_rgb(uint8_t r, uint8_t g, uint8_t b);           // TODO(you): (r << 16) | (g << 8) | b
  uint32_t asm_shade_color(uint32_t color, uint32_t factor);   // TODO(you): each channel * factor >> 8, top byte 0
  uint8_t  asm_color_byte(uint32_t color, int index);          // TODO(you): byte at memory index 0..3
  uint32_t asm_add_color_sat(uint32_t a, uint32_t b);          // TODO(you): per-channel add, clamp at 255
  ```
- Produces (`lessons/raycast.inc`): agent writes the header comment and `.equ WIDTH, 320` as the example; the student adds `HEIGHT`, `ROW_BYTES`, `PIXEL_COUNT` (Step 1 of Task 4) and the `CHANNEL` macro.
- [ ] **Step 1:** `ASM += color`; `GAME_TESTS += test_color`; `asm_hud.c` builds its swatch colours with `renderer->rgb(r, g, b)` instead of hex literals.
- [ ] **Step 2:** `color.s` starts with `.include "raycast.inc"`; stubs return `mov w0, #0`.
- [ ] **Step 3:** `make run`. Expected: game unchanged under all three renderers (`renderer_asm.rgb` still points at C `rgb`). Note in the `asm_renderer.c` comment that switching `.rgb` to the stub would turn the swatches black under `ASM` only: a quick visual test.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_color.c`
- Modify: `tests/test_renderer_asm.c` (`ASM_STEP 4`)

- [ ] **Step 1:** Fixed checks: `rgb(0,0,0)`=0, `(255,255,255)`=`0xFFFFFF`, `(0x12,0x34,0x56)`=`0x123456`, `(255,0,0)`=`0xFF0000`; `shade_color` as Review Focus 2 plus `(0x123456, 1)` = `0x000000` and `(0xFF00FF, 129)` = `0x800080`; "input top byte"; `color_byte(0x00112233, 0..3)` = `0x33, 0x22, 0x11, 0x00`; `color_byte(0xAABBCCDD, 3)` = `0xAA`; `add_color_sat` as Review Focus 3 plus `(0, 0)`=0 and `(0x7F7F7F, 0x808080)` = `0xFFFFFF`. Each also compared with the C function.
- [ ] **Step 2:** Random: xorshift32 seeded `0x12345678`, 10 000 rounds: `rgb` on 3 random bytes, `shade_color` on random colour (top byte random too) and `factor = rand % 257`, `add_color_sat` on two random colours, `color_byte` on index `rand & 3`. Report the first mismatch per function with inputs, then stop counting that function.
- [ ] **Step 3: Run `make test`.** Expected: `test_color` FAILs except the checks whose answer is 0 ((0,0,0), factor 0, `(0x123456, 1)`, `add (0,0)`, byte index 3 of `0x00112233`); `test_renderer_asm` FAILs `rgb`/`shade_color`.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a4_1_bits.s` + `lessons/x_a4_1_bits_driver.c`, `lessons/a4_2_byte_order.s` + `lessons/x_a4_2_byte_order_driver.c`, `lessons/a4_3_csel_and_macros.s` + `lessons/x_a4_3_csel_and_macros_driver.c`
- Modify: `lessons/color.s`, `lessons/raycast.inc` (comment blocks)

- [ ] **Step 1: `a4_1_bits.s` — bitwise ops, shifts, bitfields.**
  - Explains: `and orr eor mvn bic` ↔ C `& | ^ ~` and `& ~` ↔ Python; shifts `lsl lsr asr` and the shifted-operand form `orr w0, w0, w1, lsl #8` (shift for free); logical immediates are patterns, not any number (`#0xFF`, `#0xFF00FF`, `#0xFFFFFF` OK; `#0x123` not); `ubfx w1, w0, #8, #8` = `(c >> 8) & 0xFF` ↔ Python `(c >> 8) & 0xFF`; `bfi w0, w1, #8, #8` = put the low 8 bits of `w1` at bit 8 (C: `c = (c & ~0xFF00) | ((v & 0xFF) << 8)`); `uxtb`.
  - Worked examples: `pack565(r, g, b)` (RGB565 for a phone screen: `(r>>3)<<11 | (g>>2)<<5 | b>>3`); `swap_red_blue(c)` with `ubfx`/`bfi`; `count_bits(v)` loop with `and`/`lsr`.
  - Mistakes: `and w2, w2, #0x123` → `error: expected compatible register or logical immediate`; `ubfx w0, w1, #16, #20` → `error: requested extract overflows register`; `lsr` on a signed value where `asr` was meant (driver shows `0x7FFFFFF8` vs `-8`); forgetting the result's top byte (shown as `0xFF123456`).
  - Warm-ups: (1) `green_of(c)` with `lsr` + `and`: `0x123456` → `0x34`; (2) `make_gray(v)` = `v·0x010101` using `orr … lsl`: 0x80 → `0x808080`; (3) `set_blue(c, v)` with `bfi`: `(0x123456, 0xAB)` → `0x1234AB`.
- [ ] **Step 2: `a4_2_byte_order.s` — endianness.**
  - Explains: a 4-byte word in memory is 4 bytes; Apple Silicon is little-endian: the lowest byte (blue in `0x00RRGGBB`) is at the lowest address; `str w0, [sp]` then `ldrb w1, [sp, #1]` = green; C's `ColorBytes` union from C M7 is exactly this; Python `int.to_bytes(4, "little")`; `rev` reverses bytes (big-endian files like PPM headers).
  - Worked examples: dump the 4 bytes of `0x00112233` (`33 22 11 00`); read a `long` back from bytes; `rev w0, w0` turns `0x11223344` into `0x44332211`.
  - Mistakes: `ldrb x0, [sp]` → `error: invalid operand for instruction`; storing to the stack without reserving it (below `sp`: works by luck here, explained why it's wrong); `ldrb w0, [sp, w1]` → `error: expected 'uxtw' or 'sxtw' with optional shift of #0` (use `[sp, w1, sxtw]` or `sxtw x1, w1` first).
  - Warm-ups: (1) `byte_at(uint32_t v, int i)` via the stack: (`0xA1B2C3D4`, 0) → `0xD4`, (…, 3) → `0xA1`; (2) `bytes_reversed(v)` with `rev`: `0x00112233` → `0x33221100`.
- [ ] **Step 3: `a4_3_csel_and_macros.s` — `csel`, `.equ`, `.macro`, `.include`.**
  - Explains: `csel w0, w1, w2, gt` ↔ C `w0 = cond ? w1 : w2` ↔ Python `a if c else b` (no branch, so nothing to mispredict — measured in A5); `cset`, `csinc`; `.equ NAME, value` ↔ `#define` ↔ a Python constant; `.macro NAME args` … `\arg` … `.endm` ↔ a C macro that pastes instructions; `.include "raycast.inc"` and the `-Ilessons` flag.
  - Worked examples: `min_u8(a, b)` with `csel`; `.equ PIXEL_BYTES, 4` used in an address; a macro `CLAMP255 reg, tmp` used three times.
  - Mistakes: `csel x0, x1, #0, lt` → `error: invalid operand for instruction` (use `xzr`/`wzr`); a macro called with a missing argument → `<instantiation>:1:5: error: unknown token in expression`; `.include "raycst.inc"` → `error: Could not find include file 'raycst.inc'`; two `.equ` with the same name: no message, the second silently wins (show it).
  - Warm-ups: (1) `clamp255(int v)` with `cmp` + `csel` (and `wzr` for the low side): 300 → `255`, -4 → `0`, 77 → `77`; (2) a macro `PACK dst, r, g, b` used in `pack_twice` (prints `0x102030 0x405060`); (3) `.equ`-based `row_offset(y)` = `y * ROW_BYTES` from `raycast.inc`: 2 → `2560`.
- [ ] **Step 4: Comment blocks:**
  - `raycast.inc` — the student adds `HEIGHT`, `ROW_BYTES`, `PIXEL_COUNT` and `.macro CHANNEL dst, src, lsb` (extracts the 8-bit channel starting at bit `lsb`); used by `color.s` from Step 3 on. Approach: values from `draw.h`; the macro is one `ubfx`. H1: a row is 320 pixels of 4 bytes. H2: `.equ` accepts expressions (`WIDTH * 4`). H3: inside the macro, arguments are written `\dst`, `\src`, `#\lsb`.
  - `asm_rgb` — Approach: write the C one-liner; two `orr` with shifted operands. H1: no masking needed (Apple callers extend `uint8_t` to 32 bits). H2: `orr w0, w2, w1, lsl #8`. H3: then `orr` the red with `lsl #16`.
  - `asm_shade_color` — Approach: per channel: extract, multiply, shift right 8, put back; start from 0 so the top byte is 0. H1: `CHANNEL`, `mul`, `lsr`, `bfi`. H2: `CHANNEL w9, w0, 16` / `mul w9, w9, w1` / `lsr w9, w9, #8`. H3: three times into a zeroed `w10` with `bfi w10, w9, #16, #8` etc.; `mov w0, w10`.
  - `asm_color_byte` — Approach: put the word in memory, then index it. H1: a4_2 warm-up 1. H2: `sub sp, sp, #16` / `str w0, [sp]`. H3: `ldrb w0, [sp, x1]` after `sxtw x1, w1`; `add sp, sp, #16`.
  - `asm_add_color_sat` — Approach: per channel add (max 510), clamp with `cmp`/`csel`, `bfi` back. H1: a4_3 warm-up 1 on each channel. H2: `mov w11, #255` once; `cmp w9, w11` / `csel w9, w9, w11, lo`. H3: three channels × (two `CHANNEL`, `add`, `cmp`, `csel`, `bfi`).
- [ ] **Step 5: Run the lessons.** Expected: worked examples print; warm-ups show stubs.

### Task 4 (student): Warm-ups, then `color.s` in the game

**Files:**
- Modify: lesson warm-ups, `lessons/raycast.inc`, `lessons/color.s`, `lessons/asm_renderer.c`

- [ ] **Step 1 (warm-up):** a4_1 → a4_3; then fill in `raycast.inc` (`make a4_3_csel_and_macros` warm-up 3 uses it).
- [ ] **Step 2:** `asm_rgb`. `make test`: `rgb` fixed + random ok.
- [ ] **Step 3:** `asm_shade_color`. `make test`: `shade_color` checks ok.
- [ ] **Step 4:** `asm_color_byte`. `make test`: byte-order checks ok.
- [ ] **Step 5:** `asm_add_color_sat`. `make test`: all `test_color` checks ok.
- [ ] **Step 6:** Switch `.rgb = asm_rgb`, `.shade_color = asm_shade_color` in `asm_renderer.c`. `make test`: `all checks passed`.
- [ ] **Step 7: Movement check.** `make run`: walk up to a wall and away (shade changes with distance), look at N/S vs E/W faces (3/4 darker); Tab between `C flat` and `ASM` at the same spot: no visible change, HUD swatches the same colours. Then break `asm_shade_color` on purpose (drop the `lsr`), rebuild, and see the walls go wrong only under `ASM`; restore.
- [ ] **Step 8:** Agent review: immediates, top byte, macro readability, `csel` conditions (`lo` vs `lt`). Check-in questions: (1) "Why is `factor` 0…256 and not 0…255, and what does that mean for the multiply's width?" (2) "On a big-endian machine, what would `color_byte(c, 0)` return?"
