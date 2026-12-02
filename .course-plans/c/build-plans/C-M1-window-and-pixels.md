# M1 "A Window Full of Your Own Colours": Implementation Plan

> **Note:** this plan predates the layout change. The files now live in `c/raycast/lessons/` (code, window.c, lessons) and `c/raycast/tests/`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 3 is written **by the student**, not the agent. The agent prepares Tasks 1–2,
> explains the C concepts, then reviews the student's code.

**Goal:** Set up the raycaster project and a macOS window that shows a pixel buffer, then have the student
draw a gradient and a rectangle into it.

**Architecture:** `platform/window.c` is the only file that talks to macOS. It calls Cocoa through `objc_msgSend`
and shows a 320×200 `uint32_t` buffer scaled 3× with crisp, nearest-neighbour pixels. `src/draw.c`
holds the student's drawing functions, which write to a global pixel buffer. These functions are
pure C, so they're tested in `tests/test_draw.c` without a window.

**Tech Stack:** C17, Apple clang (CLT 26.6, SDK 26.5), make, Cocoa + CoreGraphics + QuartzCore (in `window.c` only).

**Spec:** `course-plans/1-c-course.md` (milestone M1)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in student-facing files.
- Outside `window.c`: only the C language and the ISO C17 standard library. No third-party code.
- All macOS calls live in `platform/window.c`, written in plain C (no Objective-C, no `.m` files).
- Internal resolution **320×200**, window scale **3** (960×600 window).
- Pixel format: `uint32_t` as `0x00RRGGBB`.
- Debug builds use `-g -fsanitize=address,undefined`. Release builds use `-O2`.
- No git: the student's VS Code has git turned off, so there are no commit steps.

## Review Focus

1. **`fill_rect` partly or fully off-screen** (negative `x`/`y`, `x + w > 320`): only the visible part is drawn, and nothing is written outside the buffer. Pinned in Task 2's tests, with ASan catching stray writes.
2. **Zero or negative width/height**: draws nothing. Pinned in Task 2.
3. **Gradient end colours must be exactly 255.** Dividing by `WIDTH` instead of `WIDTH - 1` gives 254. Pinned in Task 2.
4. **Closing the window with the red button or Escape** must end the program with exit code 0, not hang. Checked by Task 1's smoke run.
5. **Switching to another app while holding a key** must not leave the key stuck "down". Task 1 clears key state when the app loses focus; checked manually in the Task 1 smoke run.

---

### Task 1: Project scaffold, Makefile and `window.c`

**Files:**
- Create: `raycaster/Makefile`
- Create: `raycaster/platform/window.h`, `raycaster/platform/window.c`
- Test: `raycaster/tests/window_smoke.c`

**Interfaces:**
- Produces (`window.h`):
  ```c
  typedef enum { KEY_W, KEY_A, KEY_S, KEY_D, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT,
                 KEY_SPACE, KEY_TAB, KEY_M, KEY_ESCAPE, KEY_F12, KEY_COUNT } Key;
  bool window_open(const char *title, int width, int height, int scale);
  bool window_frame(const uint32_t *pixels); // show buffer, pump events, wait to ~60 fps; false once closed
  bool window_key_down(Key key);
  ```
- Makefile targets: `make` (debug build of `build/raycaster`), `make run`, `make test`, `make smoke`, `make release`, `make clean`.

- [ ] **Step 1: Write `tests/window_smoke.c`.** It opens a 320×200 window at scale 3. It fills the buffer with a test pattern: 8 vertical colour bars, and a white 1-pixel border so clipping at the edges is visible. Each frame it prints the name of any key that has just gone down. It exits with 0 when `window_frame` returns false or Escape is pressed. With `SMOKE_FRAMES=<n>` in the environment, it exits by itself after n frames.

- [ ] **Step 2: Run `make smoke` and check that it fails to link**, because `window.c` doesn't exist yet.

- [ ] **Step 3: Implement `window.c`.** Approach decisions:
  - NSApplication `sharedApplication` → `setActivationPolicy:` Regular → `finishLaunching` → `activateIgnoringOtherApps:YES`.
  - An NSWindow (titled, closable, miniaturizable; not resizable), with `setReleasedWhenClosed:NO`, centred, `makeKeyAndOrderFront:`.
  - Content view `setWantsLayer:YES`. Each frame: copy the buffer into a `CFData` → `CGDataProvider` → `CGImage` (sRGB, 32 bpp, `kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little`), then set it as `layer.contents` inside a `CATransaction` with actions disabled. Set `magnificationFilter` to `kCAFilterNearest`.
  - Events: drain with `nextEventMatchingMask:untilDate:inMode:dequeue:`. Key down/up events update `bool keys[KEY_COUNT]` using these keyCodes: W 13, A 0, S 1, D 2, Up 126, Down 125, Left 123, Right 124, Space 49, Tab 48, M 46, Escape 53, F12 111. Don't forward key events (that stops the system beep); forward everything else with `sendEvent:`.
  - When the app isn't active, clear all keys. When the window isn't visible, `window_frame` returns false.
  - Pace frames to 60 Hz with `clock_gettime(CLOCK_MONOTONIC)` + `nanosleep`.
  - Keep the `objc_msgSend` casts inside a few small typed helper macros, and comment every Cocoa call: the student rewrites this file in M12.

- [ ] **Step 4: Run `SMOKE_FRAMES=120 make smoke`.** Expected: it builds with no warnings, the window shows 8 crisp colour bars with a white border for about 2 seconds, and it exits with code 0. Take a screenshot (`screencapture -x`) and check it by eye.

- [ ] **Step 5: Manual focus check.** Run `make smoke`, hold D, ⌘-Tab away and back, then let go: no key stays reported as down. Also check that both Escape and the red close button end the program with code 0.

### Task 2: Drawing module stubs, tests, and the M1 scene

**Files:**
- Create: `raycaster/src/draw.h`, `raycaster/src/draw.c` (stubs with `TODO(you)`)
- Create: `raycaster/src/main.c`
- Test: `raycaster/tests/test_draw.c`

**Interfaces:**
- Consumes: `window_open`, `window_frame`, `window_key_down`, `KEY_ESCAPE` from Task 1.
- Produces (`draw.h`):
  ```c
  #define WIDTH  320
  #define HEIGHT 200
  extern uint32_t pixels[WIDTH * HEIGHT];
  uint32_t rgb(uint8_t r, uint8_t g, uint8_t b);           // provided: returns 0x00RRGGBB
  void put_pixel(int x, int y, uint32_t color);           // TODO(you): ignore if off-screen
  void clear(uint32_t color);                             // TODO(you): every pixel
  void fill_gradient(void);                               // TODO(you): see test
  void fill_rect(int x, int y, int w, int h, uint32_t color); // TODO(you): clipped
  ```

- [ ] **Step 1: Write `tests/test_draw.c`** using a tiny `check(name, condition)` helper that prints `ok`/`FAIL` and counts failures. The exit code is the number of failures. Assertions:
  - `clear(0x123456)` → `pixels[0]`, `pixels[WIDTH*HEIGHT-1]` and `pixels[WIDTH*100+160]` all equal `0x123456`.
  - `fill_gradient()` → corner `(0,0)` is `rgb(0,0,0)`, `(319,0)` is `rgb(255,0,0)`, `(0,199)` is `rgb(0,0,255)`, `(319,199)` is `rgb(255,0,255)`, and `(160,100)` is `rgb(160*255/319, 0, 100*255/199)`.
  - `put_pixel(-1,0,…)`, `put_pixel(320,0,…)`, `put_pixel(0,200,…)` after `clear(0)` → every pixel is still 0.
  - `clear(0); fill_rect(10,20,5,3,0xFF)` → exactly 15 pixels are `0xFF`; `(10,20)` and `(14,22)` are set; `(15,20)` and `(10,23)` are not.
  - Clipping: `fill_rect(-5,-5,10,10,c)` sets exactly 25 pixels; `fill_rect(315,195,100,100,c)` sets exactly 25 pixels; `fill_rect(400,10,5,5,c)` and `fill_rect(10,10,0,5,c)` and `fill_rect(10,10,5,-3,c)` set 0 pixels.
- [ ] **Step 2: Write the stubs in `draw.c`.** `rgb` works; the four TODO functions have empty bodies, and each has a comment saying what it must do and which C idea it practises.
- [ ] **Step 3: Write `main.c`.** Open the window ("Raycaster", 320, 200, 3). Loop: `fill_gradient()`, `fill_rect(130, 70, 60, 60, rgb(255,255,255))`, `window_frame(pixels)`, quit on Escape. Return 0.
- [ ] **Step 4: Run `make test`.** Expected: it builds with no warnings. Every check that expects pixels to be drawn FAILs (the stubs do nothing); the checks that expect *nothing* drawn (off-screen `put_pixel`, zero/negative/off-screen `fill_rect`) already pass.
- [ ] **Step 5: Run `make run`.** Expected: a black 960×600 window that closes on Escape.

### Task 3 (student): Write the drawing functions

**Files:**
- Modify: `raycaster/src/draw.c`, only the four `TODO(you)` bodies

- [ ] **Step 1:** Write `put_pixel`, then `clear`. Run `make test`: the clear and put_pixel checks pass.
- [ ] **Step 2:** Write `fill_gradient`. Run `make test`: the gradient checks pass, including the exact 255 corners.
- [ ] **Step 3:** Write `fill_rect` with clipping. Run `make test`: everything prints `ok`, with no AddressSanitizer report.
- [ ] **Step 4:** Run `make run`: a red/blue gradient with a white square in the middle.
- [ ] **Step 5:** Agent review: correctness, loop order (row by row, and why it matters for memory), integer division, signed vs unsigned in comparisons. Then 1–2 check-in questions, and M1 is done.
