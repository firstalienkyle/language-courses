# Learn ARM64 Assembly by Rebuilding the Raycaster: Course Design

*2026-11-22 · Status: draft, waiting for approval · Second course of three (C → ARM64 assembly → Rust)*

## Intent

Learn **ARM64 (AArch64) assembly on Apple Silicon**, covering all the basics, **project first**.
The project: **replace pieces of your C raycaster with hand-written assembly, one function at a
time**, until the whole frame is drawn by your assembly.

Why this project works well for assembly:
- **Your C version is the answer key.** Every assembly function is tested against the C function it
  replaces: same inputs, same outputs. You always know whether you're right.
- **You see the result immediately.** A wrong assembly function shows up as a broken picture.
- **You can compare speed.** Measure your assembly against clang's `-O0` and `-O2` versions.

## Rules

- Your assembly files (`.s`) plus your own C. No libraries beyond what the C course already allows.
- Assembler: the one built into clang (Apple syntax: `_` symbol prefix, `@PAGE`/`@PAGEOFF`, `svc #0x80`).

## Starting point

- `~/Desktop/code/assembly/warmup/` already exists: `hello.s` (works) and the `sum.s` exercise (your TODO).
- A0–A2 are short warm-ups with terminal output. The live, walkable window comes in at A3.
- Timing: steps A0–A2 can start **any time** (they don't need the raycaster). From A3 on, the C raycaster
  must have reached the milestone named in that step.

## Goals

1. Every basic in the topic checklist is used in real code.
2. By the end, `render_frame` (everything that draws a frame) is your assembly, still passing the C tests.
3. You can read clang's assembly output and debug assembly in `lldb`.
4. **From A3 on you play the raycaster with your assembly inside it.** Press **Tab** while walking around to
   switch between the C and assembly versions live, so any difference shows up immediately on screen.

## Non-goals

- x86/x86-64 assembly (mentioned for comparison only).
- Writing a whole program in assembly with no C at all (the window and game loop stay in C).
- Kernel-level or bare-metal programming.

## Anti-goals

- Copying clang's output and calling it your own.
- Functions that "seem to work" without a test against the C version.

## Approaches considered

| Option | Trade-off | Chosen |
|---|---|---|
| **Port the C raycaster to assembly piece by piece** | Answer key built in, visual, reuses everything; needs the C course first | **Yes** |
| A separate pure-assembly project (e.g. a terminal game) | Independent of C, but no answer key, and printing numbers alone takes a week | Only as the warm-up (A1) |
| Learn x86-64 instead | More tutorials exist, but it doesn't run natively on your Mac | No |

## Steps

| # | What you build | Assembly basics learned on the way | Needs C milestone |
|---|---|---|---|
| **A0** | Finish `sum.s` (adding up an array) | Registers `x0–x30`/`w0–w30` · `mov`, `add`, `sub` · `ldr` with post-index · labels and branches · flags and `subs`/`b.ne`/`cbz` | — |
| **A1** | **A pure-assembly program that prints numbers**: `print_str`, `print_uint`, `print_int` | `.data`, `.bss`, `.text` sections · loading big constants with `movz`/`movk` · system calls · bytes and strings, `ldrb`/`strb` · `udiv` + `msub` for remainders · **the stack**: `sp`, 16-byte alignment, a buffer on the stack · `bl`/`ret` and saving `x30` · `stp`/`ldp`, frame pointer | — |
| **A2** | **C and assembly calling each other**: assembly calls `printf`; C calls your functions | The calling convention (AAPCS64): argument registers, return values, caller- vs callee-saved (`x19–x28`) · **Apple's difference**: variadic arguments go on the stack · `.global`, symbols, how the linker resolves them | — |
| **A3** | **`clear_screen` and `fill_rect` in assembly** | Store loops: `str`, `stp` for 2 pixels at once · addressing modes `[x0, x1, lsl #2]` · `mul`, `madd` for `y * width + x` · `cmp` + conditional branches (`b.lt`, `b.ge`) | M1 |
| **A4** | **`pack_rgb` / `shade_color` in assembly** | Bitwise: `and`, `orr`, `eor`, `lsl`, `lsr` · bitfields `ubfx`, `bfi` · `csel` (choose without branching) · `.macro` and `.equ` to keep code readable | M7 |
| **A5** | **`draw_wall_column` in assembly** (one vertical slice) | Loops with a stride (row step = `width * 4`) · clamping with `csel` · counting cycles, why fewer branches is faster | M6 |
| **A6** | **The DDA ray step in assembly** | **Floating point**: `d0–d31` registers, `fadd`/`fmul`/`fdiv`/`fsqrt`, `fcmp` + flags · converting with `scvtf`/`fcvtzs` · floats in the calling convention | M5–M6 |
| **A7** | **Reading what clang writes**: compare your A3–A6 with clang `-O0` and `-O2` output | `clang -S`, `otool -tv`, Compiler Explorer · what the optimiser does (inlining, loop unrolling, using registers instead of the stack) · `lldb`: `register read`, `memory read`, `disassemble`, `stepi` | — |
| **A8** | **Shading 4 pixels at once with SIMD (NEON)** | Vector registers `v0–v31` · `ld1`/`st1` · lane arithmetic (`umull`, `ushr`, `uzp`) · when SIMD helps and when it doesn't | M7 |
| **A9** | **Capstone: `render_frame` entirely in assembly**, timed against C `-O2` | Combining everything · keeping large functions organised (frame layout, saved registers, local labels) · measuring with `time.h` from C | M9 |

## Topic checklist ("all the basics") → where each is learned

| Topic | Step | Topic | Step |
|---|---|---|---|
| Registers, 64- vs 32-bit (`x`/`w`) | A0 | Calling convention (AAPCS64, Apple variant) | A2 |
| Moves, arithmetic | A0 | Linking with C, symbols | A2 |
| Loads/stores, addressing modes | A0, A3 | Multiply, divide, remainder | A1, A3 |
| Flags, compares, conditional branches | A0, A3 | Bitwise ops, shifts, bitfields | A4 |
| Labels, loops | A0 | Conditional select (`csel`) | A4, A5 |
| Sections, data, strings | A1 | Directives and macros (`.macro`, `.equ`, `.p2align`) | A1, A4 |
| System calls | A1 | Floating point | A6 |
| Stack, alignment, frames | A1 | SIMD / NEON basics | A8 |
| Function calls, `x30`, `bl`/`ret` | A1 | Reading compiler output, disassembly | A7 |
| Position-independent addressing (`adrp`) | A1 | Debugging in `lldb` | A7 (used from A0) |
| Endianness | A4 | Performance measuring | A9 |

## How each step works

**You know programming but not assembly syntax, so every step explains first and asks second.**
Concepts can move fast; syntax is never assumed.

1. **Lesson notes, explanation first.** For every new piece of syntax:
   - the assembly syntax **next to the Python** you already know,
   - a **fully worked, runnable example** that is similar to the exercise but not the same
     (e.g. a loop that counts to 10 before you write a loop over pixels),
   - the **common mistakes**, with the exact error message each one produces and how to read it.
2. **Warm-up.** 2–4 tiny exercises in `~/Desktop/code/assembly/warmup/` that practise only the new syntax, each with its
   expected output, so you've typed every new construct once before using it in the project.
3. **The real task.** Starter code with `TODO(you)`, and for each TODO a step-by-step
   "how to approach it": what to work out on paper first, which syntax from the notes to use, in what order.
4. **Graded hints, only when you ask:** Hint 1 is a nudge, Hint 2 shows the shape of the syntax,
   Hint 3 is near-solution pseudo-code. Never the finished answer.
5. **A check** you can run or see, then a **review** of your code and one or two questions.

In the early steps, explanation clearly outweighs exercises. That shifts as you get fluent.

## Decisions left to the builder

- Which exact C functions are cut out for each step; their signatures follow the C code as it is by then.
- How C and assembly versions are swapped (proposal: a table of function pointers that Tab flips at runtime,
  which reuses what you learned in C M10).
