# Learn C by Building a Raycaster: Course Design

*2026-11-22 · Status: draft, waiting for approval · Part of a three-course set (C → ARM64 assembly → Rust)*

## Intent

You want to **learn C properly, covering all the basics**, by building one real project from the
first day: a **real-time 3D raycaster**, a first-person view of a maze you walk through with WASD,
drawn in a real macOS window.

**Project first.** There are no separate "theory" lessons. Each milestone adds a feature to the
raycaster, and the C basics are taught **at the moment the feature needs them**. The topic checklist
at the end makes sure that nothing basic is skipped.

You already know Python and have started ARM64 assembly, so explanations focus on what's new in C:
types and sizes, pointers, memory, compiling and linking, and having no garbage collector.

**Learning style:** for each step I set up the files and the surrounding code, and **you write the
important part** (usually 5–30 lines). Each step ends with something you can run and **see in the window**.

## Rules (from you)

- **No prewritten code that isn't part of normal C.** Allowed: the C language and the ISO C17
  standard library (`stdio.h`, `stdlib.h`, `math.h`, `string.h`, `stdint.h`, `time.h`, `assert.h`,
  `stdarg.h`, …). Not allowed: third-party libraries (SDL, raylib, ncurses…) or copied engine code.
- **The one unavoidable exception is macOS itself.** A window can only be opened by asking the OS
  (Cocoa). All of that lives in **one file, `window.c`**, written in plain C. Nothing else talks to macOS.

## Goals

1. Every basic in the topic checklist is used in real project code, not just explained.
2. **Pixels in a window from milestone 1, and you can move from milestone 2.** Every milestone from M2 on
   ends with something you steer with the keyboard. You walk around the map from M3 (walls block you), and the
   3D view is walkable the moment it appears (M6). A step that breaks movement isn't finished.
3. A finished raycaster: walls, shading, textures, collision, map files, WASD + turning.
4. In the capstone you **rewrite `window.c` yourself**, so in the end you wrote every line.
5. The finished C raycaster becomes the **reference** that the assembly and Rust courses are checked against.

## Non-goals

- C++, Objective-C, Windows/Linux support, sound, networking, multiplayer.
- Heavy optimisation (SIMD, threads). That's for the assembly and Rust courses.

## Anti-goals (would make this a failure even if it "works")

- I write the renderer and you just read it.
- A step where you write no code.
- Copying a tutorial raycaster wholesale.
- Moving on while a step's checks fail, or with memory errors the sanitizer would catch.

## Approaches considered

| Decision | Options | Chosen |
|---|---|---|
| How the window is made | **A. `window.c` in plain C calling Cocoa via `objc_msgSend`** · B. Objective-C `window.m` · terminal text output | **A**: everything stays C, and the odd parts are in one file |
| Course shape | Basics first, then project (the previous draft) · **Project from day one, basics taught on the way** | **Project first** (your choice): more motivating, and every concept has an immediate use |

## Toolchain

- Apple clang (Command Line Tools 26.6), SDK 26.5.
- `-std=c17 -Wall -Wextra -Wpedantic`. Warnings are treated as things to fix.
- `make debug` → `-g -fsanitize=address,undefined` (catches out-of-bounds, use-after-free, overflow UB).
- `make release` → `-O2` for smooth frames.
- `lldb` for stepping through code. `window.c` is linked with `-framework Cocoa -framework CoreGraphics`.

## Project layout

```
~/Desktop/code/c/raycast/      (only these two folders, plus the Makefile)
  lessons/   all code: game files, window.c/.h, assets, and the lessons themselves as
             commented lesson programs (m1_1_hello.c, ...); 00_READ_ME_FIRST.c is the guide
  tests/     test programs that print ok/FAIL
  .build/    hidden build output
~/Desktop/code/assembly/raycast/   the assembly course, same layout
~/Desktop/code/rust/raycast/       the Rust course, same layout
~/Desktop/code/.course-plans/      hidden: these designs and the build plans (tutor only)
```

The `window.h` API you get on day one is deliberately tiny:

```c
bool window_open(const char *title, int width, int height, int scale);
bool window_frame(const uint32_t *pixels);   // show pixels, handle events; false = closed
bool window_key_down(Key key);               // KEY_W, KEY_A, KEY_LEFT, KEY_ESCAPE, ...
```

## Milestones

Each milestone is **one visible feature** plus **the C basics it teaches**. Most take 1–3 sessions.

| # | Feature you build | C basics learned on the way |
|---|---|---|
| **M1** | **A window full of your own colours**: a gradient, then a rectangle | Compile → link → run, `make`, warnings · `main` and return codes · `int`/`unsigned`/`uint32_t`/`size_t`, `sizeof` · `for` loops · a global array as the pixel buffer · hex literals · writing functions and prototypes |
| **M2** | **A square you move with WASD**, at the same speed on any computer | The game loop · `if`/`else`, `switch`, `do`/`while`, the ternary `?:` · `bool` · `float` vs `int`, integer division, casts · `time.h` and delta time · `printf` formats for debugging · `static` local variables |
| **M3** | **A top-down map you walk around in**: WASD moves, ←/→ turns, walls block you | 2D arrays · `char` and C strings, `'\0'` · `const`, `#define` · `struct`, `typedef`, `enum` (`Vec2`, `Player`, `Tile`) · operators and precedence pitfalls · first use of `math.h` (`cos`/`sin` to walk the way you face) · collision: check the tile before stepping into it |
| **M4** | **The code split into modules**: `map`, `player`, `render` | Header files, include guards · declarations vs definitions · `static` and `extern` linkage · the preprocessor (`#include`, macros, `#if`) · Makefile dependencies · how the linker joins `.o` files |
| **M5** | **Rays drawn on the top-down map**, sweeping as you walk and turn, stopping at walls (DDA) | `math.h`: `sin`/`cos`/`sqrt`, radians · float precision · functions returning structs · **pointers**: `&`, `*`, passing `Player *` so functions can change it, `NULL` |
| **M6** | **The first 3D view, walkable straight away**: one wall slice per screen column, fisheye fixed; M (map) toggles back to top-down | Pointer arithmetic: walking the pixel buffer column by column · arrays decaying to pointers · bounds checking · `lldb`: breakpoints, stepping, watching a variable · undefined behaviour and how the sanitizer catches it |
| **M7** | **Walls that look solid**: distance shading, darker N/S sides, floor and ceiling, sliding along walls instead of stopping dead | Bitwise operators `& \| ^ ~ << >>` to unpack and repack colours · `uint8_t` and overflow wrap-around · a `union` of a `uint32_t` and 4 bytes, showing endianness |
| **M8** | **Maps loaded from text files** (`./raycaster assets/level2.txt`), with clear error messages | `argc`/`argv` · `fopen`, `fgets`, `fclose` · return codes, `errno`, `perror` · **heap memory**: `malloc`/`calloc`/`realloc`/`free` for any map size · leaks, double free, AddressSanitizer · **recursion**: flood fill to check the map is closed · `assert` |
| **M9** | **Screenshots and textured walls**: F12 saves a `.ppm`; walls use `.ppm` textures | Binary file I/O (`fwrite`/`fread`) · parsing a file header · heap arrays of structs · `string.h` (`memcpy`, `strcmp`, `strncpy` pitfalls) · `const` pointers vs pointers to `const` |
| **M10** | **A debug overlay and key-binding table**: FPS counter, toggle mini-map, rebindable keys | **Function pointers** (a table of key → action) · callbacks · `stdarg.h`: your own `log_debug(fmt, ...)` · `snprintf` · small bitmap font drawing |
| **M11** *(optional)* | **Sprites**: objects in the world, hidden behind walls correctly | `qsort` with a comparator function · `void *` generic pointers · a depth buffer · arrays of pointers |
| **M12** | **Capstone: you rewrite `window.c`** | Calling Cocoa via `objc_msgSend` · casting function pointers · linking frameworks · reading Apple's C headers. **Every line is now yours.** |

## Topic checklist ("all the basics") → where each is learned

| Topic | M | Topic | M |
|---|---|---|---|
| Compiling, linking, Makefiles | 1, 4 | Pointers, `&`, `*`, `NULL` | 5 |
| Types, sizes, `sizeof` | 1 | Pointer arithmetic | 6 |
| Signed/unsigned, overflow | 1, 7 | Arrays ↔ pointers | 6 |
| Casts, integer division, float | 2 | Undefined behaviour, sanitizers | 6, 8 |
| Control flow, `switch` | 2 | Debugging with `lldb` | 6 |
| Functions, prototypes | 1 | Bitwise operations | 7 |
| Scope, `static` locals | 2 | `union`, endianness | 7 |
| Arrays (1D, 2D) | 1, 3 | Command-line arguments | 8 |
| Strings, `char`, `'\0'` | 3, 9 | File I/O (text and binary) | 8, 9 |
| `const` | 3, 9 | Error handling, `errno` | 8 |
| `struct`, `typedef`, `enum` | 3 | Heap memory, leaks | 8 |
| Operators and precedence | 3 | Recursion | 8 |
| Headers, include guards | 4 | `assert` | 8 |
| `extern`, `static` linkage | 4 | Function pointers, callbacks | 10 |
| Preprocessor, macros | 4 | Variadic functions | 10 |
| `math.h` | 5 | `qsort` | 11 (or 10 if M11 skipped) |
| `time.h` | 2 | Reading OS headers, `objc_msgSend` | 12 |
| `do`/`while`, ternary `?:` | 2 | `void *` generic pointers | 11 (or 10 if M11 skipped) |

## How each step works

**You know programming but not C syntax, so every step explains first and asks second.**
Concepts can move fast; syntax is never assumed.

1. **Lesson notes, explanation first.** For every new piece of syntax:
   - the C syntax **next to the Python** you already know,
   - a **fully worked, runnable example** that is similar to the exercise but not the same
     (e.g. filling only the top row before you write `clear`),
   - the **common mistakes**, with the exact error message each one produces and how to read it.
2. **Warm-up.** 2–4 tiny exercises as lesson programs in `~/Desktop/code/c/raycast/lessons/` (e.g. `m2_1_*.c`, run with `make m2_1_...`) that practise only the new syntax, each with its
   expected output, so you've typed every new construct once before using it in the project.
3. **The real task.** Starter code with `TODO(you)`, and for each TODO a step-by-step
   "how to approach it": what to work out on paper first, which syntax from the notes to use, in what order.
4. **Graded hints, only when you ask:** Hint 1 is a nudge, Hint 2 shows the shape of the syntax,
   Hint 3 is near-solution pseudo-code. Never the finished answer.
5. **A check** you can run or see, then a **review** of your code and one or two questions.

In the early steps, explanation clearly outweighs exercises. That shifts as you get fluent.

## Decisions left to the builder

- Exact exercises and tests in each milestone.
- How `window.c` draws (proposal: a `CGImage` drawn into an `NSView` each frame); resolution 320×200 scaled 3×.
- Map format (proposal: a text grid, `#` = wall, `.` = floor, `P` = player start).
- Whether M11 is done; this depends on how you're doing by then.
