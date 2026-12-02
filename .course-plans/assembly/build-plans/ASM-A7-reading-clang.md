# A7 "Reading What clang Writes": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (listing/disassembly targets, the anti-copy check, extra tests, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A6; clang's output format, what the optimiser does, and lldb beyond `register read`/`stepi`
> are new and explained next to C and Python. Hints are graded and never give the full solution.

**Goal:** The student reads clang's `-O0` and `-O2` assembly for the C functions they rewrote in A3–A6, records a
comparison table, applies one optimiser idea to their own `asm_clear` and `asm_fill_rect` (wider stores, unrolling
with a correct tail), keeps every test green, and finds a planted bug with an lldb watchpoint.

**Architecture:** New Makefile targets `listing`, `disasm`, `count` and `check-own` (ASM-interfaces §0). The rewrite
keeps the same symbols, so the game picks it up without table changes. `tests/callee_check.s` now also checks
`d8–d15`, because the rewrite may use vector registers.

**Tech Stack:** ARM64 assembly (Apple syntax), Apple clang 21 (`clang -S`), `objdump`/`otool -tv`, `nm`, lldb, make.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A7)

## Global Constraints

- As A3–A6 (C course compiled from `$(CDIR)`; Apple ARM64 rules; ok/FAIL tests; no git).
- **Movement rule:** ends with `make run`, Tab `C flat` ↔ `ASM`, identical picture with the rewritten functions.
- **Anti-goal enforced:** clang's output is read, never pasted. `make check-own` (part of `make test`) fails if a student `.s` contains `.cfi_`, `; %bb.`, `Ltmp`, `Lloh`, `.build_version` or `.subsections_via_symbols`.
- Listings are made without sanitizers (instrumentation would bury the code); explained in the Makefile comment.
- Compiler Explorer (godbolt.org) is mentioned as optional; every exercise uses local tools.

## Review Focus

1. **Rewritten `asm_clear` still exact**: whole-buffer compare and "clear last pixel" (256000 bytes = 8000 × 32, so a 32-byte loop has no tail; any other unroll factor needs one). Pinned in `test_fill`.
2. **Unrolled inner loop has a correct tail**: `fill_rect` width sweep `w = 1…17` at `x = 0…3`, `y = 7`, `h = 3`, plus the A3 clipping cases. Pinned ("width sweep").
3. **Callee-saved incl. vector registers**: the new `asm_clear`/`asm_fill_rect` called through `call_checked` leave `x19–x28` and the low halves of `d8–d15` unchanged (`v0–v7`, `v16–v31` are free). Pinned ("x19-x28, d8-d15 preserved").
4. **Own work**: `make check-own` passes; a planted clang line in a scratch copy makes it fail with the file and line. Pinned (part of `make test`).
5. **Behaviour unchanged elsewhere**: all A3–A6 tests and `test_renderer_asm` (`ASM_STEP 6`) still pass. Pinned by `make test`.

## Basics covered (student practice)

| Assembly basic (design A7) | Where the student types it |
|---|---|
| `clang -S` / `make listing`, `otool -tv`, `objdump` | a7_1 wu 1; Step 1 (comparison table) |
| Reading clang's directives and labels | a7_1 wu 3; Step 1 |
| Inlining, unrolling, registers instead of stack, vectorised stores, strength reduction | a7_2 wu 1–2; Steps 2–3 (rewrite) |
| lldb `register read`, `memory read`, `disassemble`, `stepi`, watchpoints | a7_3 wu 1–3; Step 4 |

---

### Task 1: Makefile targets

**Files:**
- Modify: `Makefile`

- [ ] **Step 1: `listing`:** `SRC=draw` means `$(CDIR)/draw.c`; a path is used as is. Writes `.build/listing/<name>.O0.s` and `.O2.s` with `clang -S -std=c17 -I$(CDIR) -Ilessons -O0`/`-O2`, prints both paths.
- [ ] **Step 2: `disasm FN=x`:** `objdump -d --no-show-raw-insn --disassemble-symbols=_$(FN) .build/raycast` (builds the game first); `count FN=x`: the same piped to a count of instruction lines, printed as `x: N instructions`.
- [ ] **Step 3: `check-own`:** `grep -nE '\.cfi_|; %bb\.|Ltmp|Lloh|\.build_version|\.subsections_via_symbols'` over `lessons/*.s` except lesson programs' quoted examples (a `// quoted:` prefix is allowed); prints `ok    check-own` or each offending `file:line` and exits 1. `test` depends on it.
- [ ] **Step 4:** Run `make listing SRC=draw` and `make disasm FN=asm_clear`. Expected: two listing paths printed; the student's `asm_clear` instructions with addresses.

### Task 2: Tests

**Files:**
- Modify: `tests/callee_check.s` (`call_checked` also loads known bit patterns into `d8–d15` and compares them), `tests/test_fill.c`

- [ ] **Step 1:** `test_fill` adds "width sweep" (Review Focus 2, 68 cases, one named check per `x`), and `call_checked` runs of `asm_clear(0x123456)` and `asm_fill_rect(3,4,50,60,…)` → "x19-x28, d8-d15 preserved".
- [ ] **Step 2: Run `make test`.** Expected: all pass with the A3 versions (the sweep and preservation checks pass on simple loops); this is the safety net for the rewrite.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a7_1_reading_clang.s` + `lessons/x_a7_1_reading_clang_driver.c`, `lessons/a7_2_optimiser_tricks.s` + `lessons/x_a7_2_optimiser_tricks_driver.c`, `lessons/a7_3_lldb.s` + `lessons/x_a7_3_lldb_driver.c`
- Modify: `lessons/clear.s`, `lessons/fill_rect.s` (new comment block above a `TODO(you) A7` section)

- [ ] **Step 1: `a7_1_reading_clang.s` — anatomy of a listing.**
  - Explains: `make listing SRC=lessons/x_a7_1_reading_clang_driver.c`; line by line through `clamp255_c` at `-O0`: `.section __TEXT,__text,regular,pure_instructions`, `.globl`, `.p2align 2`, `; -- Begin function`, `.cfi_startproc` (unwind info for debuggers, ignore), `; %bb.0:` (a basic block), `sub sp, sp, #16` + `str w0, [sp, #12]` (every C variable lives on the stack at `-O0`), `LBB0_2` labels, `; =0x0` annotations, `.subsections_via_symbols`; `;` is clang's comment character (both `;` and `//` work in your files); `otool -tv .build/a7_1_reading_clang` and `objdump -d` show the same code from the binary; Python's `dis` module as the analogy.
  - Worked examples: the driver's C `clamp255_c`, `sum_c`, `scale_c`; their hand-written assembly twins in the lesson file; the driver checks twin == C for 1000 inputs and prints the instruction counts of both (from `make count`).
  - Mistakes: pasting a listing into a `.s` (`make check-own` output shown); reading `-O0` code as "what the CPU must do" (it's what clang does without trying); assuming `-O2` keeps your function (it may be inlined away: `nm` shows it missing).
  - Warm-ups: (1) make both listings and write the instruction counts of `clamp255_c` at `-O0` and `-O2` into the comment; (2) hand-write `clamp255` in the `-O2` shape (`cmp`, `csel`, no stack): driver prints `clamp255 ok`; (3) one sentence each on `.cfi_startproc`, `; %bb.0:` and `LBB0_2`.
- [ ] **Step 2: `a7_2_optimiser_tricks.s` — what `-O2` does.**
  - Explains (each with a snippet from `make listing SRC=draw`): registers instead of stack; inlining (`rgb` disappears into callers); strength reduction (`y * 320` → `lsl #8` + `lsl #6` adds); unrolling; vectorised stores in `clear` (`dup v0.4s, w0` + `stp q0, q0, [x8], #32`: 8 pixels per instruction — vector registers are A8, here only "a `q` register is 16 bytes"); `csel` instead of branches; why `-O2` code is hard to step in lldb.
  - Worked examples: `times320(y)` with two shifted adds; an unrolled-by-4 `sum4` with a tail loop; `fill32(p, n, v)` with `dup` + `stp q0, q0` and a scalar tail.
  - Mistakes: unrolling without a tail (driver shows the missed last elements for n = 6); `stp q0, q0, [x0], #16` (stores 32 bytes but moves 16: the loop ends halfway and the second half of the buffer is never written; driver picture); using `v8` without saving `d8` (callee-saved low half: `call_checked` complains).
  - Warm-ups: (1) the comparison table for your A3–A6 functions: yours / `-O0` / `-O2` instruction counts (`make count FN=asm_clear`, listing of `draw`, `color`, `ray`); (2) `times320(int y)` without `mul`: 7 → `2240`.
- [ ] **Step 3: `a7_3_lldb.s` — lldb as an assembly debugger.** The driver calls a lesson function `fill_n(uint32_t *p, int n, uint32_t v)` with a planted off-by-one (writes `n + 1` elements) into an array followed by a guard.
  - Explains: `breakpoint set -n fill_n`, `-a 0x…`; `register read`, `register read -f binary cpsr` (bits 31–28 = N Z C V); `memory read -f x -s 4 -c 8 $x0`; `disassemble -n fill_n`, `disassemble --pc`; `stepi` vs `nexti` (steps over `bl`); `watchpoint set expression -w write -s 4 -- $x0 + 4*n`; `bt`; `frame variable` doesn't help in assembly (no types) — `memory read` does. One transcript per command, reproduced by the agent on this machine (first use may ask to enable Developer Mode for lldb: `DevToolsSecurity -status`).
  - Warm-ups: (1) find the overrun with the watchpoint; note the faulty instruction's address and fix the loop: driver prints `guard intact`; (2) after `cmp w0, w1` with (3, 5), read `cpsr` and decode N=1 Z=0 C=0 V=0 in a comment; (3) `disassemble -n asm_fill_rect` in the game binary and match three lines to your source.
- [ ] **Step 4: Comment blocks for the rewrite** (`clear.s`, `fill_rect.s`): Approach: read your table; for `asm_clear`, 32 bytes per round (`dup v0.4s, w0`, `stp q0, q0`) — 8000 rounds, no tail; for `asm_fill_rect`, the inner row loop with `stp w4, w4` pairs plus a 1-pixel tail when the width is odd. H1: a7_2 worked example `fill32`. H2: `tbz w_count, #0, Lno_tail` tests the lowest bit. H3: pairs = count >> 1 (`lsr`); loop pairs; if count odd, one `str`.

### Task 4 (student): Reading, rewriting, debugging

**Files:**
- Modify: lesson warm-ups, `lessons/clear.s`, `lessons/fill_rect.s`

- [ ] **Step 1:** Warm-ups a7_1 → a7_3, including the comparison table (a7_2 wu 1).
- [ ] **Step 2:** Rewrite `asm_clear`. `make test`: `test_fill` all ok, "x19-x28, d8-d15 preserved" ok; `make count FN=asm_clear` is not more than before.
- [ ] **Step 3:** Rewrite the `asm_fill_rect` row loop. `make test`: "width sweep" all ok; `all checks passed`, `ok    check-own`.
- [ ] **Step 4 (lldb on the game):** `lldb .build/raycast` (from `$(CROOT)`: `cd ../../c/raycast && lldb ~/Desktop/code/assembly/raycast/.build/raycast`), `b asm_draw_wall_column`, `run`, Tab to `ASM` (the breakpoint hits), `register read w1 w2 w3`, `disassemble --pc`, `memory read -f x -s 4 -c 4 $x0`, `breakpoint delete`, `continue`.
- [ ] **Step 5: Movement check.** `make run` and `SHOW=clear make run`: Tab `C flat` ↔ `ASM`, the HUD strip and the clear card identical.
- [ ] **Step 6:** Agent review: is the rewrite measurably simpler/faster or just longer, tail handling, register choice. Check-in questions: (1) "Why does `-O0` code store every argument to the stack first?" (2) "Name one thing clang `-O2` did in `fill_rect` that you chose not to copy, and why."
