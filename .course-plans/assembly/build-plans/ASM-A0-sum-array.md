# A0 "Adding Up an Array": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows Python and C (the C course is finished) but **no assembly syntax**: every instruction is explained
> next to the C and Python it replaces and typed once in a lesson program before it is needed. Hints are graded and never give the full solution.

**Goal:** The student finishes `lessons/sum.s` (`long sum_array(const long *arr, long n)`), passes a test that compares
it with a C version on fixed and edge-case arrays, and single-steps it in `lldb`.

**Architecture:** Each lesson is an assembly file `lessons/a0_k_<topic>.s` holding small functions plus a C driver
`lessons/x_a0_k_<topic>_driver.c` that calls them and prints results (no printing in assembly until A1). The existing
`hello.s`, `sum.s`, `tests/test_sum.c` stay; the Makefile gains the generic lesson rule, `tests/asm_test.h` and a
`TESTS` list. Interfaces: `ASM-interfaces.md`.

**Tech Stack:** ARM64 assembly (clang integrated assembler, Apple syntax), Apple clang 21 (CLT, macOS 26 SDK), make, lldb; C17 for drivers/tests.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A0)

## Global Constraints

- Folder: `~/Desktop/code/assembly/raycast/` holds only `lessons/`, `tests/`, `Makefile`, `.build/`. Paths below are relative to it.
- Lessons are comments in code: `lessons/aN_k_<topic>.s` (+ optional `lessons/x_aN_k_<topic>_driver.c`), `make aN_k_<topic>` builds and runs one. No markdown lesson files.
- Each lesson: header (title, `Run it: make …`), numbered explanation sections with an **ASM | C | Python** side-by-side table in `//` comments, `THE CODE` (runnable worked examples similar to, not the same as, the task), `COMMON MISTAKES` (exact messages, reproduced on this machine), `YOUR TURN` (warm-up `TODO(you)`s), `EXPECTED OUTPUT` at the bottom.
- Apple ARM64: `_` prefix on every global symbol, `.global`, `.p2align 2` before code; never use `x18`.
- C side: `-std=c17 -Wall -Wextra -Wpedantic -g -O0 -fsanitize=address,undefined -fno-common`; assembly: `-g`. Zero warnings.
- Tests: `ok`/`FAIL` lines, exit code = number of failures. No git: no commit steps.

## Review Focus

1. **`n = 0` reads nothing**: called with `arr = NULL, n = 0` the function must return 0 without a load (a load would crash with `EXC_BAD_ACCESS`; ASan cannot see assembly loads). Pinned in `test_sum` ("NULL, n=0").
2. **64-bit registers throughout**: values above 2³² (`{4294967296, 4294967296}` → `8589934592`) fail if the student adds `w` registers. Pinned ("needs x registers").
3. **Wrap-around matches C**: `{LONG_MAX, 1}` gives `LONG_MIN` (the C reference adds as `unsigned long`). Pinned ("wraps").
4. **Loop count exact**: 1000 elements `1…1000` = `500500`; one element = itself (off-by-one with `b.ne` placed wrong reads one extra element). Pinned ("1..1000", "one element").
5. **Negative numbers**: `{-10, 20, -30}` = `-20`; return value really in `x0` (forgetting `mov x0, x2` returns the pointer). Pinned ("mixed signs").

## Basics covered (student practice)

| Assembly basic (design A0) | Where the student types it |
|---|---|
| Registers `x0–x30` / `w0–w30` | a0_1 wu 1–3; `sum.s` (Step 2) |
| `mov`, `add`, `sub` | a0_1 wu 1–2; `sum.s` |
| `ldr` with post-index | a0_2 wu 2–3; `ldr x3, [x0], #8` in `sum.s` |
| Labels and branches | a0_3 wu 1–3; `loop:` / `done:` in `sum.s` |
| Flags, `subs`/`b.ne`/`cbz` | a0_3 wu 1–3; `sum.s` |
| `lldb` (used from A0) | a0_1 "try it" section; Step 3 |

---

### Task 1: Makefile and test helpers

**Files:**
- Modify: `Makefile`
- Create: `tests/asm_test.h`
- Modify: `tests/test_sum.c`

**Interfaces:**
- Consumes: `lessons/sum.s` (`_sum_array`), `lessons/hello.s`.
- Produces: `tests/asm_test.h`: `static int fails;` `void check(const char *name, bool ok);` `void check_long(const char *name, long expected, long got);` `void check_u32(const char *name, uint32_t expected, uint32_t got);` `void check_float(const char *name, float expected, float got, float eps);` `bool buffers_equal(const char *name, const uint32_t *a, const uint32_t *b, size_t n);` (prints first differing index and both values) `int finish(void);` (prints summary, returns `fails > 255 ? 255 : fails`). All `static` (header-only).

- [ ] **Step 1: Restructure the Makefile** keeping `hello` and `clean`: variables `CC`, `BUILD`, `ASFLAGS := -g -Ilessons`, `CFLAGS` and `LDFLAGS` as in Global Constraints; `LESSONS := $(basename $(notdir $(wildcard lessons/a[0-9]_*.s)))`; one static-pattern rule `$(LESSONS): %:` that assembles `lessons/$@.s` with `$(wildcard lessons/x_$@_driver.c)` and `$(LESSON_EXTRA_$@)`, links with sanitizers when a driver exists, and runs `./$(BUILD)/$@`; `TESTS := test_sum` with `DEPS_test_sum := lessons/sum.s`; `make test` builds each `tests/<t>.c` + `$(DEPS_<t>)` and runs all: `@failed=0; for t in $(TESTS); do ./$(BUILD)/$$t || failed=1; done; exit $$failed`. Header comment lists every target in plain English.
- [ ] **Step 2: Write `tests/asm_test.h`** as above, include guard, one comment per helper.
- [ ] **Step 3: Rewrite `tests/test_sum.c`** to use `asm_test.h` and a C answer key `static long sum_c(const long *a, long n)` (adds as `unsigned long`, casts back). Run `make hello`. Expected: `Hello from ARM64 assembly!`.

### Task 2: Tests that fail first

**Files:**
- Modify: `tests/test_sum.c`

- [ ] **Step 1: Checks** (each compares `sum_array` with `sum_c` and with the literal): `1..5` → 15; "mixed signs" `{-10,20,-30}` → -20; "one element" `{42}` → 42; "empty" `(a, 0)` → 0; "NULL, n=0" `(NULL, 0)` → 0; "needs x registers" `{4294967296, 4294967296}` → 8589934592; "wraps" `{LONG_MAX, 1}` → `LONG_MIN`; "1..1000" (array filled in a loop) → 500500.
- [ ] **Step 2: Run `make test`.** Expected with the untouched `sum.s` (returns 0): "empty", "NULL, n=0" ok, the other six FAIL, `6 check(s) failed`, `make` reports an error.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a0_1_registers.s` + `lessons/x_a0_1_registers_driver.c`, `lessons/a0_2_memory.s` + `lessons/x_a0_2_memory_driver.c`, `lessons/a0_3_branches.s` + `lessons/x_a0_3_branches_driver.c`
- Modify: `lessons/sum.s` (comment block above the TODO), `lessons/hello.s` (pointer at the end: "next: make a0_1_registers")

Drivers declare each assembly function's C prototype and `printf` the results. Warm-up functions exist in the `.s` as stubs (`mov x0, #0` / `ret`) under their `TODO(you)`, so every program builds and runs before the warm-ups are done.

- [ ] **Step 1: `a0_1_registers.s` — registers, `mov`, `add`, `sub`, `neg`.**
  - Explains: a register is a 64-bit variable built into the CPU (31 of them, no names, no types); `x5` is all 64 bits, `w5` is the low 32 (C `long` vs `int`); writing `w5` zeroes the top half; `x0–x7` carry arguments in and `x0` carries the result out (preview, full rules in A2); `mov x0, #5` ↔ C `x = 5` ↔ Python `x = 5`; `add x0, x1, x2` ↔ `a = b + c` (three operands, destination first); immediates with `#`, range of `add`/`sub` immediates 0…4095; `ret`.
  - Worked examples: `long add3(long a, long b, long c)`; `int wrap32(void)` (`mov w0, #-1` then `add w0, w0, #1` → 0); `long top_half_cleared(void)` (`mov x0, #-1`, `mov w0, #7` → 7, not `0xFFFFFFFF00000007`).
  - Mistakes + exact messages: `add x0, w1, w2` → `error: invalid operand for instruction`; `mov x0, #0x12345` → `error: expected compatible register or logical immediate` (fix arrives in A1: `movz`/`movk`); `sub x0, x1, #5000` → `error: expected compatible register, symbol or integer in range [0, 4095]`; forgetting `ret` falls into the next function or off the end: `zsh: illegal hardware instruction` (exit 132); a function without `.global` → `Undefined symbols for architecture arm64: "_add3", referenced from: _main in x_a0_1_registers_driver-….o`.
  - "Try it in lldb": `lldb .build/a0_1_registers`, `breakpoint set -n add3`, `run`, `register read x0 x1 x2`, `stepi`, `register read x0`, `continue`.
  - Warm-ups: (1) `long double_it(long v)`: 21 → `42`; (2) `long diff(long a, long b)` = a − b: (5, 8) → `-3`; (3) `int w_add(int a, int b)`: (2147483647, 1) → `-2147483648` and one sentence on why.
- [ ] **Step 2: `a0_2_memory.s` — `ldr`/`str`, offsets, post- and pre-index.**
  - Explains: memory is a big byte array, a pointer is an index into it; `ldr x1, [x0]` ↔ `v = *p` ↔ `v = mem[p]`; `[x0, #8]` = element 1 of a `long` array (offset in **bytes**); post-index `[x0], #8` = "use x0, then x0 += 8" (C `*p++`); pre-index `[x0, #8]!`; `str x1, [x0]` ↔ `*p = v`; `ldrsw`/`ldr w` for `int` arrays (4-byte steps).
  - Worked examples: `long second(const long *a)`; `void swap_first_two(long *a)`; `long first_plus_third(const long *a)` using one post-indexed load and one offset load.
  - Mistakes: `ldr x0, [w1]` → `error: invalid operand for instruction` (addresses are always `x`); offset `#1` when `#8` was meant (no message: it reads 8 bytes straddling two elements; for `{0, 1}` the driver prints `72057594037927936`, which is 1 << 56, little-endian bytes); `ldr x0, [x1, x2, lsl #2]` for a `long` array → `error: expected 'lsl' or 'sxtx' with optional shift of #0 or #3`.
  - Warm-ups: (1) `long third(const long *a)` on `{5,6,7}` → `7`; (2) `long sum_first_two(const long *a)` with post-index → `11`; (3) `void store_pair(long *out, long a, long b)` then the driver prints `out = {3, 4}`.
- [ ] **Step 3: `a0_3_branches.s` — labels, `b`, `cmp`, flags, `b.cond`, `cbz`, `subs`, loops.**
  - Explains: a label is a name for an address; `b label` ↔ `goto`; flags N Z C V set by `cmp`/`subs`/`adds` (Python has no flags: think "the result of the last comparison is remembered"); `b.eq b.ne b.lt b.le b.gt b.ge`; `cbz`/`cbnz` (compare-with-zero-and-branch, no flags); a `while` loop and a counting loop written both ways (test at top vs. bottom), side-by-side with C `while` and Python `while`.
  - Worked examples: `long count_up_sum(long n)` (1 + … + n, 0 for n ≤ 0); `long max2(long a, long b)`; `long count_set_values(const long *a, long n)` (non-zero elements).
  - Mistakes: `b.ne loopp` (typo) → `error: conditional branch requires assembler-local label. 'loopp' is external.`; `sub` instead of `subs` before `b.ne` (flags never set: the loop runs forever; Ctrl-C); `cbz` on the wrong register reads past the array: crash `zsh: segmentation fault` or garbage.
  - Warm-ups: (1) `long countdown_steps(long n)` (how many `subs` until 0): 7 → `7`; (2) `long abs_val(long v)`: -5 → `5`, 5 → `5`; (3) `long find_index(const long *a, long n, long v)`: `{4,8,15}` find 15 → `2`, find 9 → `-1`.
- [ ] **Step 4: Comment block above `sum.s`'s TODO** (keep the existing instruction list): "How to approach it": write the C loop on paper (`total = 0; while (n != 0) { total += *arr++; n--; }`); decide which register holds what (x0 arr, x1 n, x2 total, x3 the loaded value); put the `cbz` **before** the loop so n = 0 never loads; `make test`. HINT 1: the loop body is exactly four instructions. HINT 2: shape `loop:` / load / add / count down with flags / branch back. HINT 3: `cbz x1, done` · `loop:` · load with post-index · add into x2 · `subs` x1 · `b.ne loop` (then the existing `done:`).
- [ ] **Step 5: Run every lesson** (`make a0_1_registers` … `make a0_3_branches`). Expected: each builds with no warnings and prints the worked-example lines; warm-up lines print the stub value `0` until written.

### Task 4 (student): Warm-ups, then `sum_array`

**Files:**
- Modify: `lessons/a0_1_registers.s` … `lessons/a0_3_branches.s` (warm-up TODOs), `lessons/sum.s`

- [ ] **Step 1 (warm-up):** Read and run a0_1 → a0_3 in order; do each warm-up until the output matches `EXPECTED OUTPUT`. Break one mistake per file on purpose and read the message.
- [ ] **Step 2:** Write `sum_array` in `sum.s`. Run `make test`: `all checks passed` (8 ok).
- [ ] **Step 3 (lldb):** `lldb .build/test_sum`, `breakpoint set -n sum_array`, `run`, `register read x0 x1`, `stepi` five times reading `x2 x3` after each, `memory read -f d -s 8 -c 5 $x0` (shows `1 2 3 4 5` on the first call), `continue`, `quit`. Write the value of `x0` after the first `ldr` (it moved by 8) as a comment at the bottom of `sum.s`.
- [ ] **Step 4:** Agent review: `x` vs `w` choice, the `cbz` guard, flag-setting `subs`, return in `x0`, no use of `x18`. Check-in questions: (1) "What would `sum_array` return for `{-1}` if you used `w2` for the total, and why?" (2) "Why does `subs` need the `s` but `cbz` does not?"
