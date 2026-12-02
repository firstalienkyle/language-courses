# A1 "A Pure-Assembly Program That Prints Numbers": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (Makefile, tests that fail first, lesson programs and the comments above each `TODO(you)`), then reviews the student's code.
> The student knows Python and C but has only A0's assembly: every new directive and instruction is explained next to
> C and Python and typed once in a lesson before it is needed. Hints are graded and never give the full solution.

**Goal:** `lessons/print.s` provides `print_str`, `format_uint`, `format_int`, `print_uint`, `print_int` using only
system calls (no C library), and `lessons/numbers.s` is a complete assembly program (`_main`) that prints a table of
numbers, including 0, `ULONG_MAX` and `LONG_MIN`.

**Architecture:** `format_*` write decimal digits into a caller's buffer and return the length (pure, testable against
`snprintf`); `print_*` put a 32-byte buffer on the stack, call `format_*` with `bl`, and `write` it with `svc #0x80`.
`numbers.s` calls them from its own `_main`. Lesson programs are pure-assembly programs with their own `_main`.

**Tech Stack:** ARM64 assembly (Apple syntax), Apple clang 21 (CLT), make, lldb; C17 for the test only.

**Spec:** `.course-plans/assembly/assembly-course.md` (step A1)

## Global Constraints

- As A0 (folder, lesson format, flags, `_` prefix, `.p2align 2`, no `x18`, ok/FAIL tests, no git).
- `print.s` and `numbers.s` use **no C library**: output only through syscall 4 (`write`), `x16` = syscall number, `svc #0x80`.
- Every function that calls another saves `x29, x30` with `stp x29, x30, [sp, #-16]!` and `mov x29, sp`; `sp` stays a multiple of 16.
- The test (agent-written) may use POSIX `pipe`/`dup`/`dup2`/`read` to capture fd 1; student code may not.

## Review Focus

1. **Zero prints `0`**: a digit loop that tests before dividing prints nothing for 0. Pinned in `test_print` (`format_uint 0` → `"0"`, length 1).
2. **`LONG_MIN` and `ULONG_MAX`**: `format_int(LONG_MIN)` is `-9223372036854775808` (20 chars: `neg` overflows back to itself, which is right if then treated as unsigned with `udiv`); `format_uint(ULONG_MAX)` is `18446744073709551615` (needs `udiv`, not `sdiv`). Pinned.
3. **Stack discipline**: `print_uint`/`print_int` keep `sp` 16-aligned and restore `x30`; a missing `x30` save hangs, a misaligned `sp` gives `zsh: bus error` (exit 138). Pinned by `test_print` calling each print function 3 times in a row and checking the captured bytes.
4. **Exact bytes written**: `print_str("")` writes 0 bytes; `print_str("hi\n")` exactly 3; no NUL written. Pinned ("empty string", "no NUL").
5. **Digit order**: `1234` → `"1234"`, not `"4321"`; `10` and `100` (trailing zeros) correct. Pinned.

## Basics covered (student practice)

| Assembly basic (design A1) | Where the student types it |
|---|---|
| `.data`, `.bss`, `.text`, `.cstring`, `.asciz`, `.space` | a1_1 wu 1–3; `numbers.s` strings (Step 6) |
| Loading big constants `movz`/`movk` | a1_2 wu 1; the last line of `numbers.s` (`0xDEADBEEFCAFE` built in a register, Step 6) |
| System calls | a1_1 wu 1–2; `print_str` (Step 2) |
| Bytes and strings, `ldrb`/`strb` | a1_1 wu 2–3; `print_str` length loop, `format_uint` digit stores (Steps 2–3) |
| `udiv` + `msub` remainder | a1_2 wu 2–3; `format_uint` (Step 3) |
| The stack: `sp`, 16-byte alignment, a buffer on the stack | a1_3 wu 2–3; `print_uint` (Step 5) |
| `bl`/`ret`, saving `x30`, `stp`/`ldp`, frame pointer | a1_3 wu 1–2; `format_int`, `print_uint`, `print_int`, `_main` (Steps 4–6) |
| `adrp` + `@PAGE`/`@PAGEOFF` | a1_1 wu 1; `numbers.s` (Step 6) |
| `.p2align` | every function (`.p2align 2`, Steps 2–6); `.p2align 3` before the `.quad` table in `numbers.s` (Step 6) |

---

### Task 1: Makefile and stubs

**Files:**
- Modify: `Makefile`
- Create: `lessons/print.s` (stubs), `lessons/numbers.s` (skeleton)

**Interfaces:**
- Produces (C view, declared in `tests/test_print.c`):
  ```c
  void print_str(const char *s);                 // TODO(you): write(1, s, strlen(s)) by syscall
  long format_uint(char *out, unsigned long n);  // TODO(you): digits into out[0..len-1], returns len (1..20)
  long format_int(char *out, long n);            // TODO(you): optional '-', then digits; returns len (1..20)
  void print_uint(unsigned long n);              // TODO(you): stack buffer + format_uint + write
  void print_int(long n);                        // TODO(you): stack buffer + format_int + write
  ```
- [ ] **Step 1: Makefile:** `numbers` target (assemble `lessons/numbers.s lessons/print.s`, no sanitizers, run); `TESTS += test_print`, `DEPS_test_print := lessons/print.s`.
- [ ] **Step 2: Stubs:** each function `ret`s (`format_*` return `mov x0, #0`). `numbers.s`: `.cstring` title and labels, `.data` table of eight `.quad` values left as `TODO(you)` (see Task 3 Step 5), `_main` with frame setup, a `TODO(you)` loop, `mov w0, #0`, frame teardown, `ret`.
- [ ] **Step 3: Run `make numbers`.** Expected: builds, prints nothing, exit 0.

### Task 2: Tests that fail first

**Files:**
- Create: `tests/test_print.c`

- [ ] **Step 1:** `format_uint` vs `snprintf("%lu")` (string and length): 0, 7, 10, 100, 1234, 4294967296, `ULONG_MAX`. `format_int` vs `snprintf("%ld")`: 0, -1, 42, -1234, `LONG_MAX`, `LONG_MIN`. A sentinel byte `'#'` after the buffer stays untouched "no overrun".
- [ ] **Step 2:** `capture_begin()`/`capture_end(char *out, size_t cap)` helpers (pipe + `dup2` on fd 1, then restore). Checks: `print_str("hi\n")` → `"hi\n"` (3 bytes) "no NUL"; `print_str("")` → 0 bytes "empty string"; `print_uint(0); print_uint(1234); print_uint(ULONG_MAX)` → `"0123418446744073709551615"` "three calls in a row"; `print_int(-5); print_int(LONG_MIN)` → `"-5-9223372036854775808"`.
- [ ] **Step 3: Run `make test`.** Expected: `test_sum` all ok; in `test_print` everything FAILs except "empty string" and the sentinel checks; `make` reports an error.

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/a1_1_sections_and_strings.s`, `lessons/a1_2_big_numbers_and_division.s`, `lessons/a1_3_stack_and_calls.s`
- Modify: `lessons/print.s`, `lessons/numbers.s` (comment blocks above each `TODO(you)`)

All three are pure-assembly programs (own `_main`), so their output uses `write` directly, exactly like `hello.s`.

- [ ] **Step 1: `a1_1_sections_and_strings.s` — sections, data directives, `adrp`, syscalls, bytes.**
  - Explains: sections (`.text` code, `.data` initialised variables, `.bss` zero-filled space, `.cstring` read-only strings) ↔ C globals / string literals ↔ Python module-level values; `.ascii` vs `.asciz` (adds `'\0'`), `.byte`, `.quad`, `.space n`; `msg_len = . - msg`; why code can't hold a full 64-bit address and how `adrp x1, msg@PAGE` + `add x1, x1, msg@PAGEOFF` builds it (position-independent: the program may load anywhere); syscalls: number in `x16`, args in `x0…`, `svc #0x80`, result in `x0` (`write` returns bytes written), table of the two used (1 exit, 4 write); `ldrb w2, [x1]` / `strb` ↔ C `char` ↔ Python `s[i]` as a number; `.p2align 3` before a `.quad` table.
  - Worked examples: print two `.cstring` messages with one helper sequence; copy a string into a `.bss` buffer turning lower case to upper (`sub w2, w2, #32` when `'a' ≤ c ≤ 'z'`) and print it; exit with the length of a string as the status (`echo $?`).
  - Mistakes: `add x1, x1, msg` (no `@PAGEOFF`) → `error: expected compatible register, symbol or integer in range [0, 4095]`; `.global main` without `_` → `Undefined symbols for architecture arm64: "_main", referenced from: <initial-undefines>`; writing to a `.cstring` byte → `zsh: bus error` (read-only page); `.ascii` where `.asciz` was needed (the length loop runs into the next string).
  - Warm-ups: (1) print `I can write to the terminal\n` three times with a counted loop (`adrp`, syscall); (2) count the `'a'` bytes in `"banana bandana"` and exit with it: `echo $?` → `6`; (3) reverse `"stressed"` into a `.bss` buffer and print `desserts`.
- [ ] **Step 2: `a1_2_big_numbers_and_division.s` — `movz`/`movk`, `mul`, `udiv`, `sdiv`, `msub`.**
  - Explains: an instruction is 32 bits so it holds at most 16 bits of constant; `movz x0, #0xBEEF` + `movk x0, #0xDEAD, lsl #16` (… `lsl #32`, `#48`) ↔ C `0xDEADBEEF` ↔ Python; `mov x0, #-1` is a special case the assembler accepts; `udiv x2, x0, x1` (unsigned, rounds down) vs `sdiv` (toward zero, like C); remainder = `msub x3, x2, x1, x0` (x0 − x2·x1) ↔ C `%` ↔ Python `%` (and Python differs for negatives: `-7 % 3` is 2, C gives -1); division by zero gives 0, no crash (unlike Python `ZeroDivisionError`).
  - Worked examples: print the last digit of 1987 as a character (`'0' + n % 10`); print the digits of 4096 **backwards** (`6904`) with a `udiv`/`msub` loop; build `0x0123456789ABCDEF` with four moves and exit with its low byte (`echo $?` → 239).
  - Mistakes: `movk x0, #0x1234, lsl #8` → `error: expected 'lsl' with optional integer 0, 16, 32 or 48`; `sdiv` instead of `udiv` on 18446744073709551615 (which is -1 as a signed number) prints `/` (the "digit" `'0' + -1`), no message; `udiv` by 0 silently gives 0 (exit status `0`).
  - Warm-ups: (1) build `0xCAFE0000BEEF` with `movz`/`movk` and exit with `(value >> 40) & 0xFF`: `echo $?` → `202`; (2) print `1000 / 7` and `1000 % 7` as digits: `142 6`; (3) print the digits of 90210 **backwards**: `01209` (forwards needs a buffer on the stack: a1_3).
- [ ] **Step 3: `a1_3_stack_and_calls.s` — `sp`, alignment, `bl`/`ret`, `x30`, `stp`/`ldp`, frame pointer.**
  - Explains: the stack as a C local-variable area that grows **down**; `sp` must be a multiple of 16 whenever memory is accessed through it (hardware rule on Apple Silicon); `sub sp, sp, #32` ↔ C `char buf[32];`; `bl f` stores the return address in `x30` (link register) and jumps; `ret` jumps to `x30`; so a function that calls another must save `x30` first; the frame record `stp x29, x30, [sp, #-16]!` / `mov x29, sp` / … / `ldp x29, x30, [sp], #16` (pre-/post-index from A0) and why lldb's `bt` needs `x29`; Python's call stack shown for comparison.
  - Worked examples: `_say` (prints a string, called twice from `_main`); `_digits_forward` (fills a 32-byte stack buffer **from the end** with `udiv`/`msub`/`strb`, then writes the used part: prints `90210`); a three-level call chain `_main → _a → _b` printing `a b a` with frame records, plus `bt` in lldb.
  - Mistakes (all reproduced): no `x30` save before `bl` → `ret` returns to itself, the program hangs (Ctrl-C); `sub sp, sp, #8` then `str x0, [sp]` → `zsh: bus error` (exit 138); storing locals at `[sp]` right after `stp x29, x30, [sp, #-16]!` overwrites the saved `x30` → crash on `ret` (exit 138); forgetting to add back what you subtracted from `sp` → crash on return from `_main`.
  - Warm-ups: (1) `_twice` calls `_say` two times; `_main` calls `_twice` twice: 4 lines; (2) print 12345 forwards using a 32-byte stack buffer: `12345`; (3) print `0` with the same code (fix the loop if it prints nothing): `0`.
- [ ] **Step 4: Comment blocks in `print.s`** (each: what, "How to approach it", the `make test` check, HINT 1/2/3):
  - `print_str` — Approach: find the length first (loop `ldrb` until 0), then one `write`. H1: two pointers, start and moving. H2: `ldrb w9, [x10], #1` / `cbnz w9, …`. H3: len = end − start − 1; x0 = 1, x1 = start, x2 = len, x16 = 4, `svc #0x80`.
  - `format_uint` — Approach: digits come out last-first; fill a temporary area from its end, then copy forward into `out`; handle 0 by using a "do at least once" loop. H1: a1_3 warm-up 2 with a `do`/`while` shape. H2: `udiv x9, x1, x10` / `msub x11, x9, x10, x1` / `add w11, w11, #'0'`. H3: 20-byte scratch on the stack; loop: digit, `strb` with pre-decrement, n = quotient, `cbnz`; then copy `count` bytes to `out`; return count.
  - `format_int` — Approach: negative → write `'-'`, negate, call `format_uint` on `out + 1`, add 1. H1: `LONG_MIN` negated is itself, but as unsigned it's the right magnitude. H2: `cmp x1, #0` / `b.ge`; `neg x1, x1`. H3: frame; if negative store `'-'`, out+1, neg; `bl _format_uint`; add 1 if negative (keep the flag in a callee-saved register you saved, or on the stack).
  - `print_uint` / `print_int` — Approach: draw the frame on paper (16 frame record + 32 buffer = 48). H1: a1_3 worked example. H2: `stp x29, x30, [sp, #-48]!` puts the record at the bottom and the buffer at `[sp, #16]`. H3: x1 = n, x0 = sp + 16, `bl _format_uint`, then write(1, sp + 16, x0).
- [ ] **Step 5: Comment block in `numbers.s`:** print the title `Numbers from pure assembly`, then for each of the eight values `0, 7, 1234, 4294967296, ULONG_MAX, -1, -1234, LONG_MIN` a line `u: <print_uint>   i: <print_int>`; the table in `.data` (`.p2align 3`, `.quad`); a last line `big: 244837814094590` whose value is **not** in the table but built with `movz`/`movk` from `0xDEADBEEFCAFE`; expected output in the comment. Hints: H1 loop over the table with post-index `ldr`; H2 keep the pointer and counter in `x19`/`x20` (saved with `stp` like `x29`/`x30`, explained fully in A2) because `bl` may change `x0–x15`; H3 frame (32 bytes: x29/x30, x19/x20), loop: load, print label, `print_uint`, label, `print_int`, newline.
- [ ] **Step 6: Run the lessons** (`make a1_1_sections_and_strings` …). Expected: worked examples print; warm-up output missing until written.

### Task 4 (student): Warm-ups, then the printing library and `numbers`

**Files:**
- Modify: `lessons/a1_1_…s` … `lessons/a1_3_…s` (warm-ups), `lessons/print.s`, `lessons/numbers.s`

- [ ] **Step 1 (warm-up):** Lessons a1_1 → a1_3 in order, output matching `EXPECTED OUTPUT`; trigger the `bus error` and the hang once on purpose.
- [ ] **Step 2:** `print_str`. `make test`: "no NUL", "empty string" ok.
- [ ] **Step 3:** `format_uint`. `make test`: all seven `format_uint` checks ok.
- [ ] **Step 4:** `format_int`. `make test`: six `format_int` checks ok.
- [ ] **Step 5:** `print_uint`, `print_int`. `make test`: `all checks passed`.
- [ ] **Step 6:** `numbers.s`. `make numbers` prints the title, the eight lines and `big: 244837814094590`; the `ULONG_MAX` line reads `u: 18446744073709551615   i: -1`; `echo $?` → 0.
- [ ] **Step 7 (lldb):** `lldb .build/numbers`, `b print_uint`, `run`, `register read sp x29 x30`, `stepi` past the `stp`, `memory read -f x -s 8 -c 2 $sp` (the saved x29/x30), `bt`. Note in a comment why `sp` ends in `0`.
- [ ] **Step 8:** Agent review: frame records, `udiv` vs `sdiv`, `LONG_MIN`, buffer sizes. Check-in questions: (1) "Why can't `print_uint` keep `n` in `x0` across `bl _format_uint`?" (2) "What would `sub sp, sp, #40` break, and when?"
