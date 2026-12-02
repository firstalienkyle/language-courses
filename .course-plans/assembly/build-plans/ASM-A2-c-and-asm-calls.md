# A2 "C and Assembly Calling Each Other": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, tests incl. the register checker, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows A0–A1 assembly; the calling convention is new and is explained rule by rule next to C and Python.
> Hints are graded and never give the full solution.

**Goal:** `lessons/callconv.s` holds three functions C calls — one with 10 arguments, one that calls back into C through
a function pointer while keeping its state in callee-saved registers, one that calls `printf` — and a C program
`lessons/x_callconv_main.c` uses them to print a small report.

**Architecture:** The test links `tests/callee_check.s` (agent-written): it fills `x19–x28` with known values, calls the
student's function, and flags any register or `sp` that changed. `printf` is called from assembly with Apple's rule:
every variadic argument goes on the stack.

**Tech Stack:** ARM64 assembly (Apple syntax), Apple clang 21 (CLT), make, lldb, `nm`; C17 for drivers/tests.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A2)

## Global Constraints

- As A0/A1 (folder, lesson format, flags, `_` prefix, `.p2align 2`, ok/FAIL tests, no git).
- **AAPCS64, Apple variant**, stated in every lesson that uses it: args `x0–x7` / `s0–s7`, then the stack; result `x0`/`s0`; scratch `x9–x15` (and `x0–x8`, `x16–x17`); preserved `x19–x28`, `x29`, `x30`, `sp`, low halves of `d8–d15`; `x18` reserved by Apple (never written); variadic args **all** on the stack in 8-byte slots; callers extend sub-32-bit args to 32 bits; `sp` 16-aligned at every call.

## Review Focus

1. **Callee-saved registers really preserved**: `apply_sum` uses `x19–x22` and must save/restore them; `call_checked` flags any change of `x19–x28` or `sp`. Pinned in `test_callconv` ("x19-x28 preserved").
2. **Stack arguments**: `sum10(1,…,10)` = 55 and `sum10(0,0,0,0,0,0,0,0,100,1000)` = 1100 (the 9th/10th args are at `[sp]`/`[sp,#8]` **on entry**, i.e. after the frame record they're at `[x29, #16]`/`[x29, #24]`). Pinned.
3. **Variadic args on the stack**: `report("walls", 42)` prints exactly `walls             42\n`; passing them in `x1`/`x2` prints a random number like `walls       6137179504`. Pinned by capturing stdout.
4. **Callback state across `blr`**: `apply_sum({1,2,3}, 3, square)` = 14, with `negate` = -6, `n = 0` → 0 without calling `fn` (a counting callback checks the call count is exactly `n`). Pinned.
5. **Symbols**: `nm .build/callconv` lists `T _sum10`, `T _apply_sum`, `T _report`, `U _printf`, and no `loop`-style labels (they're `L…` assembler-local). Pinned by `make check-symbols` (part of `make test`).

## Basics covered (student practice)

| Assembly basic (design A2) | Where the student types it |
|---|---|
| Argument registers, return values | a2_1 wu 1–2; `sum10` (Step 2) |
| Arguments on the stack | a2_1 wu 2; `sum10` 9th/10th args |
| Caller- vs callee-saved (`x19–x28`) | a2_1 wu 3; `apply_sum` (Step 3) |
| Calling through a pointer (`blr`) | a2_1 worked example; `apply_sum` |
| Apple: variadic args on the stack | a2_2 wu 1–2; `report` (Step 4) |
| `.global`, symbols, local `L` labels, how the linker resolves them | a2_3 wu 1–3; Step 5 (`nm`, rename experiments) |

---

### Task 1: Makefile, register checker, stubs

**Files:**
- Modify: `Makefile`
- Create: `tests/callee_check.s`, `lessons/callconv.s` (stubs), `lessons/x_callconv_main.c`

**Interfaces:**
- Produces (`lessons/callconv.s`, prototypes repeated in the driver and test):
  ```c
  long sum10(long a, long b, long c, long d, long e, long f, long g, long h, long i, long j); // TODO(you)
  long apply_sum(const long *arr, long n, long (*fn)(long));  // TODO(you): fn(arr[0]) + … + fn(arr[n-1])
  void report(const char *label, long value);                 // TODO(you): printf("%-12s%8ld\n", label, value)
  ```
- Produces (`tests/callee_check.s`, agent): `long call_checked(void *fn, long a, long b, long c);` and `int callee_check_failed;` (`.globl _callee_check_failed`, `.zerofill`/`.bss`). Saves its own `x19–x28` first, loads `0x1919…19` … `0x2828…28` patterns, records `sp`, calls `fn(a, b, c)` via `blr`, compares, sets the flag, restores, returns fn's `x0`.
- [ ] **Step 1: Makefile:** `callconv` target (driver + `callconv.s`, sanitizers on); `TESTS += test_callconv`, `DEPS_test_callconv := lessons/callconv.s tests/callee_check.s`; `check-symbols`: builds `callconv`, runs `nm .build/callconv`, greps the four lines in Review Focus 5 and fails if any `t loop`-style local symbol from `callconv.s` appears; `test` depends on it.
- [ ] **Step 2: Stubs** return 0 / do nothing. Driver: an `items[]` of `{label, values[]}`; for each item calls `report(label, apply_sum(values, n, square))`, then `report("sum10", sum10(1,…,10))`. Expected final output in a comment.
- [ ] **Step 3: Run `make callconv`.** Expected: builds, prints nothing (stubs), exit 0.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_callconv.c`

- [ ] **Step 1:** C answer keys `sum10_c`, `apply_sum_c`; callbacks `square`, `negate`, `counting` (increments a global). Checks: `sum10(1..10)` = 55; `(0,…,0,100,1000)` = 1100 "stack args"; `(-1,…,-1)` = -10; `apply_sum` square on `{1,2,3}` = 14, negate = -6, `n=0` → 0 and `counting` called 0 times, 5 elements → called exactly 5 times; through `call_checked(apply_sum, …)`: same result and `callee_check_failed == 0` "x19-x28 preserved"; `call_checked(report, (long)"x", 1, 0)` with stdout captured "report preserves x19-x28" (`sum10` takes 10 args, so `call_checked` can't call it; it has no `bl`, so it has nothing to save). `report` captured via pipe (as A1) vs `snprintf("%-12s%8ld\n")`: `("walls", 42)`, `("", -7)`, `("a-very-long-label", 123456789)`.
- [ ] **Step 2: Run `make test`.** Expected: `test_sum`, `test_print` ok; `test_callconv` FAILs except `n=0` (stub returns 0) and the preserved-register checks (stubs touch nothing); `check-symbols` FAILs on `U _printf`.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a2_1_calling_convention.s` + `lessons/x_a2_1_calling_convention_driver.c`, `lessons/a2_2_printf_from_asm.s` (own `_main`), `lessons/a2_3_symbols.s` + `lessons/x_a2_3_symbols_driver.c`
- Modify: `lessons/callconv.s` (comment blocks)

- [ ] **Step 1: `a2_1_calling_convention.s` — who keeps which register.**
  - Explains: the convention is a contract (C ↔ Python: like everyone agreeing that the first positional arg is `self`); the register table above as a picture; caller-saved = "may be destroyed by any `bl`", callee-saved = "if you use it, put it back"; saving pairs with `stp x19, x20, [sp, #-16]!`; args 9+ on the stack in 8-byte slots (what C pushes, where your function finds them after its own `stp`); `blr x9` = call through a function pointer (C `fn(x)`, Python passing a function); `x18`: Apple reserves it, the OS may wipe it at any moment.
  - Worked examples: `long weighted9(long a, …, long i)` (= a + 2b + … + 9i, reads `i` from the stack); `long twice_then_add(long v, long (*f)(long))` (calls `f` twice, keeps `v` in `x19`); asm calling a C function `long c_square(long)` from the driver with `bl _c_square`.
  - Mistakes: keeping a value in `x9` across `bl` (the driver shows the wrong total; no message); using `x19` without saving it — the driver's C caller then prints a corrupted loop counter (agent records the exact symptom); reading the 9th arg at `[sp]` **after** your own `stp` (gets your saved `x29`: a huge number).
  - Warm-ups: (1) `long add5(long a, long b, long c, long d, long e)`: (1,2,3,4,5) → `15`; (2) `long last_of_nine(long a, …, long i)`: returns `i` → `9`; (3) `long call_twice(long (*f)(long), long v)` = f(f(v)) with `v`/`f` kept in `x19`/`x20`: `call_twice(c_square, 3)` → `81`.
- [ ] **Step 2: `a2_2_printf_from_asm.s` — calling a variadic C function.**
  - Explains: `printf(const char *fmt, ...)`: `fmt` is a normal arg (`x0`); on Apple **every** `...` argument goes into 8-byte stack slots starting at `[sp]` (Linux would use `x1…`); reserve the space with `sub sp, sp, #16` (keep 16-alignment), `str`/`stp` the values, `bl _printf`, `add sp, sp, #16`; doubles for `%f` go on the stack too (`str d0, [sp]`); `printf` returns the count in `w0`; strings in `.cstring` with `.asciz`.
  - Worked examples: print `value = 42`; print `x = 3, y = -4, sum = -1` (three stack args); print `pi is about 3.14159` from a `.double` in `.data` (`ldr d0, [x9]`, `str d0, [sp]`).
  - Mistakes (reproduced): args in `x1` instead of the stack → `value = 6137179504` (changes each run); `stp x9, x10, [sp]` right after `stp x29, x30, [sp, #-16]!` without `sub sp` → overwrites the frame record → `zsh: bus error` (exit 138); `sub sp, sp, #8` for one arg → `zsh: bus error`.
  - Warm-ups: (1) print `3 squared is 9` with two stack args; (2) print `1 2 3 4 5 6 7 8 9 10` with **one** `printf` and ten stack args (80 bytes, rounded up to 80 — already a multiple of 16).
- [ ] **Step 3: `a2_3_symbols.s` — symbols and the linker.**
  - Explains: an object file is code + a symbol table; `nm` letters (`T` global code, `t` local, `D`/`d` data, `U` undefined = "someone else must provide it"); `.global` makes `T`; labels starting with `L` vanish (assembler-local) — use them for loop labels; the linker matches each `U` with exactly one `T`; `_` prefix comes from C names on macOS.
  - Worked examples: a file with `_visible` (global), `helper` (local, shows as `t helper`), `Lloop` (absent); the driver calls `visible`; `make a2_3_symbols` also prints `nm` of the object (`LESSON_EXTRA` runs `nm .build/a2_3_symbols.o` after the program).
  - Mistakes (reproduced): calling a non-`.global` function → `Undefined symbols for architecture arm64: "_helper", referenced from: _main in x_a2_3_symbols_driver-….o` then `ld: symbol(s) not found for architecture arm64`; the same symbol in two files → `duplicate symbol '_visible' in:` + both object paths + `ld: 1 duplicate symbols`; `.global visible` without `_` → `"_visible", referenced from:`.
  - Warm-ups: (1) make `helper` callable from C and see it turn from `t` to `T`; (2) rename the loop label `loop` to `Lloop` and see it disappear from `nm`; (3) cause and read the duplicate-symbol error, then fix it.
- [ ] **Step 4: Comment blocks in `callconv.s`:**
  - `sum10` — Approach: draw the stack on entry (`[sp]` = i, `[sp+8]` = j); no `bl` here, so no frame needed. H1: eight `add`s and two `ldr`s. H2: `ldp x9, x10, [sp]`. H3: add x0…x7 into x0, then x9, x10; `ret`.
  - `apply_sum` — Approach: list what must survive the call (arr, n, fn, total): 4 callee-saved registers; frame 48 bytes. H1: a2_1 warm-up 3. H2: `stp x29, x30, [sp, #-48]!` / `stp x19, x20, [sp, #16]` / `stp x21, x22, [sp, #32]`. H3: total = 0; `cbz n`; loop: `ldr x0, [x19], #8`; `blr x21`; total += x0; `subs`; restore in reverse; `mov x0, total`.
  - `report` — Approach: frame + 16 bytes of argument space; `fmt` in `x0`; label and value in the slots. H1: a2_2 worked example 2. H2: `stp x0, x1, [sp]` after `sub sp, sp, #16` (careful: x0 is about to become fmt). H3: frame; sub sp 16; store label/value; `adrp`/`add` fmt into x0; `bl _printf`; add sp 16; teardown.
- [ ] **Step 5: Run the lessons.** Expected: worked examples print; `a2_3` shows its `nm` listing.

### Task 4 (student): Warm-ups, then `callconv.s`

**Files:**
- Modify: lesson warm-ups, `lessons/callconv.s`

- [ ] **Step 1 (warm-up):** a2_1 → a2_3, outputs matching; reproduce the garbage-printf number once.
- [ ] **Step 2:** `sum10`. `make test`: three `sum10` checks ok.
- [ ] **Step 3:** `apply_sum`. `make test`: callback checks and "x19-x28 preserved" ok.
- [ ] **Step 4:** `report`. `make test`: `all checks passed`; `make callconv` prints the report from the driver's expected-output comment.
- [ ] **Step 5 (symbols):** `nm .build/callconv | grep -E ' [TU] '` — explain each line in a comment at the bottom of `callconv.s`; `make check-symbols` passes.
- [ ] **Step 6:** Agent review: saved/restored pairs match, stack slot math, no `x18`. Check-in questions: (1) "If `apply_sum` kept `total` in `x9`, which test would catch it and why?" (2) "Why does Apple put `printf`'s arguments on the stack when Linux doesn't need to?"
