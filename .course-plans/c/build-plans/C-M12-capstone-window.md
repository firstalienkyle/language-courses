# M12 "Capstone: You Rewrite window.c": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Task 4 is written **by the student**, not the agent. The agent prepares Tasks 1–3
> (the reference copy kept out of sight, an empty `window.c` with one `TODO(you)` per section, a stronger smoke test,
> lesson programs and the comments above each `TODO(you)`), then reviews. Hints are graded and never give the full
> solution; the original `window.c` is **not** in the student's folder.

**Goal:** The student writes `lessons/window.c` from an empty skeleton: Objective-C runtime calls through
`objc_msgSend`, values read from Apple's headers, frameworks linked. `window.h` doesn't change, so the whole game —
3D view, map, overlay, Tab renderer switch, screenshots, sprites if done — runs on the student's own window code.
Every line of the raycaster is now the student's (the agent-written font data, texture generator and tests excepted).

**Architecture:** Same design as the M1/M10 `window.c`: `NSApplication` + `NSWindow` whose content view has a Core
Animation layer; each frame copies the pixel buffer into a `CGImage` set as `layer.contents` (nearest-neighbour
scaling); events are drained without waiting; key-down/up events update `bool keys[KEY_COUNT]` (cleared when the app
loses focus, ⌘-combinations ignored); frames are paced to 60 Hz with `clock_gettime(CLOCK_MONOTONIC)` + `nanosleep`.
Every helper is `static`; only the three `window.h` functions are exported.

**Tech Stack:** C17, Apple clang, Objective-C runtime (`objc/runtime.h`, `objc/message.h`), CoreGraphics, Cocoa,
QuartzCore, SDK headers under `$(xcrun --show-sdk-path)`.

**Spec:** `course-plans/1-c-course.md` (milestone M12)

## Global Constraints

- `-std=c17 -Wall -Wextra -Wpedantic`, zero warnings in every file, `window.c` included.
- Outside `lessons/window.c`: only the C language and the ISO C17 standard library. No third-party code. Inside it: only Apple's system frameworks and POSIX timing.
- All macOS calls live in `lessons/window.c`, written in plain C (no Objective-C, no `.m` files).
- **`lessons/window.h` is not changed** (the M10 version with `KEY_O`, `KEY_N`, `KEY_Q`, `KEY_E`).
- Internal resolution **320×200**, window scale **3**. Pixel format `uint32_t` `0x00RRGGBB`.
- Every build: `-g -O0 -fsanitize=address,undefined -fno-common`.
- Layout: code and lesson programs in `raycast/lessons/`; tests in `raycast/tests/`; build output in `raycast/.build/`. Paths are relative to `raycast/`.
- Lessons are comments in code (lesson programs + comments above each `TODO(you)`). No markdown lessons.
- No git: no commit steps.
- **Movement rule:** the milestone ends with the full game walkable on the student's `window.c` (Task 4 Step 9); between steps, `make smoke` is the check because the game needs keys.
- **Student knows C from M1–M11.**

## Review Focus

1. **Every `objc_msgSend` cast matches the method exactly** (return type and every argument: `CGRect` by value for `initWithContentRect:styleMask:backing:defer:`, `BOOL` not `bool`, `NSUInteger`, `unsigned short` for `keyCode`). A wrong cast compiles and then crashes or reads garbage. Checked by `make smoke` at each step and by the reviewer against each header declaration.
2. **Memory per frame**: each frame's `CFData`/`CGDataProvider`/`CGImage` is released and an autorelease pool is drained per frame; a 60-second plain (non-sanitized) smoke run shows flat memory and `leaks` reports nothing created in `window.c`. Checked in Task 4 Step 8.
3. **Keys**: ⌘-Tab away while holding D leaves no key stuck; ⌘-combinations aren't reported as game keys; all 17 keys report pressed/released. Checked manually with `make smoke`.
4. **Closing**: Escape and the red close button both end the program with exit code 0; after closing, `window_frame` returns false. Checked by `make smoke` + `echo $?`.
5. **Pacing**: `SMOKE_FRAMES=120 make smoke` reports 59–61 fps; after pausing in `lldb` for a few seconds the game resumes at normal speed without a burst. Pinned by the smoke test's fps line; the lldb check is manual. Also pinned: `make check-window` (only the three API functions are exported; `window.h` unchanged).

## Basics covered (student practice)

| C basic (spec M12) | Where the student types it |
|---|---|
| Calling Cocoa via `objc_msgSend` | m12_1 warm-ups 1–2; helpers and every section of `window.c` (Task 4 Steps 3–7) |
| Casting function pointers | m12_1 warm-up 1; the typed `send_*` helpers (Step 3) and one-off casts in `window_open`, `pump_events` |
| Linking frameworks | m12_3 warm-ups 1–2; the experiment in Step 2 |
| Reading Apple's C headers | m12_2 warm-ups 1–2; constants and `keycodes[]` (Step 2), each prototype looked up before a cast |

---

### Task 1: Put the old file out of reach, write the skeleton

**Files:**
- Create: `~/Desktop/code/c/~/Desktop/code/.course-plans/c/reference/window_m10.c` (tutor-only copy), `~/Desktop/code/c/~/Desktop/code/.course-plans/c/reference/window_m10.h`
- Replace: `lessons/window.c` (skeleton)
- Modify: `tests/window_smoke.c`, `Makefile`

**Interfaces:**
- Consumes/produces (`window.h`, unchanged): `Key` (17 keys + `KEY_COUNT`), `bool window_open(const char *title, int width, int height, int scale)`, `bool window_frame(const uint32_t *pixels)`, `bool window_key_down(Key key)`.
- Skeleton sections (all `static` except the three API functions), each a `TODO(you)`:
  1. Constants: `ActivationPolicyRegular`, `StyleTitled`, `StyleClosable`, `StyleMiniaturizable`, `BackingStoreBuffered`, `EventTypeKeyDown`, `EventTypeKeyUp`, `ModifierCommand`; `static const unsigned short keycodes[KEY_COUNT]`; `extern id const NSDefaultRunLoopMode; extern id const kCAFilterNearest;`.
  2. Helpers: `static SEL sel(const char *name)`, `static id cls(const char *name)`, `static id send(id obj, const char *s)`, `static id send_id(id obj, const char *s, id a)`, `static void send_bool(id obj, const char *s, BOOL a)`, `static void send_long(id obj, const char *s, long a)`, `static BOOL get_bool(id obj, const char *s)`, `static NSUInteger get_uint(id obj, const char *s)`, `static id nsstring(const char *utf8)`.
  3. `window_open`. 4. `static void show_pixels(const uint32_t *pixels)`. 5. `static void set_key(unsigned short code, bool down)` + `static void pump_events(void)`. 6. `static void wait_for_next_frame(void)`. 7. `window_frame`, `window_key_down`.
- [ ] **Step 1: Copy** the current `lessons/window.c` and `window.h` to `~/Desktop/code/.course-plans/c/reference/` (outside `raycast/`, for the tutor's review only).
- [ ] **Step 2: Write the skeleton `lessons/window.c`:** includes, the section headings with the comment blocks of Task 3 Step 4 (the student types every `static` declaration listed above), and only the three API functions as stubs returning `false` (`(void)` on their parameters), so the skeleton compiles with zero warnings.
- [ ] **Step 3: `window_smoke.c`:** at exit print `frames: N  seconds: S  fps: F` (measured with `timespec_get`, `%.2f`/`%.1f`) and return 0; with `SMOKE_FRAMES` unset it still runs until Escape/close.
- [ ] **Step 4: Makefile:** `LESSON_EXTRA_m12_1_objc_messages := -framework Foundation`; `make check-window`: `nm -g .build/window.o | grep ' T '` must list exactly `_window_frame`, `_window_key_down`, `_window_open`, and `diff lessons/window.h ../~/Desktop/code/.course-plans/c/reference/window_m10.h` must be empty; `make smoke-plain`: a non-sanitized `window_smoke` in `.build/plain/`.
- [ ] **Step 5: Run `SMOKE_FRAMES=60 make smoke`.** Expected: builds with no warnings; prints `could not open window` and exits 1 (the stub `window_open` returns false). This is the fail-first state.

### Task 2: Checks

**Files:**
- Modify: `tests/window_smoke.c` (done in Task 1), `Makefile` (done)

- [ ] **Step 1: Write down the pass conditions** in a comment at the top of `window_smoke.c`: (a) `SMOKE_FRAMES=120 make smoke` exits 0 and prints `fps:` between 59.0 and 61.0; (b) 8 sharp colour bars with a white 1-pixel border, no blurring, no fade between frames; (c) each of the 17 keys prints `pressed X`/`released X`; (d) ⌘-Tab while holding D prints `released D`; (e) Escape → `escape`, exit 0; red button → `window closed`, exit 0; (f) `make check-window` prints `window ok`.
- [ ] **Step 2: Run `make test`.** Expected: all game tests still pass (they don't use `window.c`).

### Task 3: Lesson programs and TODO comments

**Files:**
- Create: `lessons/m12_1_objc_messages.c`, `lessons/m12_2_reading_headers.c`, `lessons/m12_3_frameworks_and_linking.c`
- Modify: `lessons/window.c` (comment blocks), `lessons/00_READ_ME_FIRST.c` (M12 now: "you may now edit window.c")

- [ ] **Step 1: `m12_1_objc_messages.c`** (built with `-framework Foundation`).
  - Explains: Objective-C objects and messages (`[obj method:arg]`) and how they look from C: `objc_getClass("NSString")`, `sel_registerName("length")`, `objc_msgSend(obj, sel, …)`; `id`, `SEL`, `BOOL`; why `objc_msgSend` must be **cast** to the exact function type of each method (the SDK declares it as taking no arguments, and on Apple Silicon arguments travel in registers chosen by type); a cast to a function-pointer type, read slowly: `((NSUInteger (*)(id, SEL))objc_msgSend)(s, sel)`; autorelease pools (`alloc`/`init` … `drain`); sending a message to `nil` does nothing and returns 0.
  - Worked example: make an `NSString` from `"raycast"`, print its `length` and `uppercaseString`'s `UTF8String` → `length 7 upper RAYCAST`.
  - Mistakes: calling `objc_msgSend(o, s)` without a cast → `error: too many arguments to function call, expected 0, have 2`; a misspelt selector → at run time `*** Terminating app due to uncaught exception 'NSInvalidArgumentException', reason: '-[NSTaggedPointerString lenght]: unrecognized selector sent to instance 0x…'`; a misspelt class name → `objc_getClass` returns `NULL`, every message to it returns 0, nothing happens and nothing is printed; a cast with the wrong return type (e.g. reading `length` as `id`) → garbage or a crash, never a compiler message.
  - Warm-ups: (1) write a typed helper `static NSUInteger get_length(id s)` and use it on `"hello, window"` → `13`; (2) call `stringByAppendingString:` (cast `id (*)(id, SEL, id)`) to join `"ray"` and `"cast"` → `raycast`.
- [ ] **Step 2: `m12_2_reading_headers.c`.**
  - Explains: where the headers are (`xcrun --show-sdk-path` → `…/System/Library/Frameworks/<Name>.framework/Headers/`); `grep -n` to find a name; reading an `NS_ENUM`/`NS_OPTIONS` (`NSWindowStyleMaskTitled = 1 << 0` in `AppKit.framework/Headers/NSWindow.h`); reading an Objective-C method declaration (`- (void)setTitle:(NSString *)title;`) and turning it into a C cast (`void (*)(id, SEL, id)`); a C function prototype (`CGImageCreate` in `CoreGraphics.framework/Headers/CGImage.h`); key codes in `Carbon.framework/Frameworks/HIToolbox.framework/Headers/Events.h` (`kVK_ANSI_W = 0x0D`); why AppKit headers can't be `#include`d from C (they are Objective-C), so values are copied by hand.
  - Worked example: the program prints values the lesson already looked up: `Titled=1`, `kVK_ANSI_A=0`.
  - Warm-ups: (1) look up and fill in `NSWindowStyleMaskClosable`, `NSEventTypeKeyDown`, `kVK_ANSI_W`, `kVK_F12` → the program prints `Closable=2 KeyDown=10 kVK_ANSI_W=13 kVK_F12=111`; (2) find the declaration of `nextEventMatchingMask:untilDate:inMode:dequeue:` in `NSApplication.h` and write its C cast type in a comment, plus `printf("%s\n", "id (*)(id, SEL, NSUInteger, id, id, BOOL)")` matching it.
- [ ] **Step 3: `m12_3_frameworks_and_linking.c`.**
  - Explains: a framework = headers + a shared library; `-framework Foundation` on the link line; `otool -L <program>` lists the libraries a program loads; what happens when one is missing (link error) vs a misspelt symbol at run time.
  - Worked example: prints `see the comments`; the comment shows real `otool -L .build/raycaster` output (Cocoa, CoreGraphics, QuartzCore, libSystem).
  - Warm-ups: (1) run `otool -L .build/raycaster` and write the four framework/library names in a comment; (2) remove `-framework QuartzCore` from `FRAMEWORKS` in the Makefile, `make run`, read `Undefined symbols for architecture arm64:` / `"_kCAFilterNearest", referenced from:` / `_window_open in window.o`, restore it.
- [ ] **Step 4: Comment blocks above each `TODO(you)` in `window.c`:**
  - **Constants** — Approach: look each one up (m12_2); write the header path next to each value. H1: m12_2 warm-up 1 found four of them. H2: `enum { ActivationPolicyRegular = 0, StyleTitled = 1 << 0, … };`. H3: `ModifierCommand` is `NSEventModifierFlagCommand` in `NSEvent.h`; key codes are `kVK_ANSI_*`/`kVK_*` in `Events.h`, written with designated initialisers `[KEY_W] = 13`.
  - **Helpers** — Approach: one cast per method shape. H1: m12_1 warm-up 1. H2: `return ((id (*)(id, SEL, id))objc_msgSend)(obj, sel(s), a);`. H3: `nsstring` is `stringWithUTF8String:` sent to the class `NSString`.
  - **`window_open`** — Approach (each line commented with the Objective-C it replaces): pool; `sharedApplication`; `setActivationPolicy:`; `finishLaunching`; `alloc` + `initWithContentRect:styleMask:backing:defer:` (a one-off cast with `CGRect` by value); `setReleasedWhenClosed:NO`; `setTitle:`; `center`; `contentView` → `setWantsLayer:YES` → `layer` → `setMagnificationFilter:kCAFilterNearest`; `makeKeyAndOrderFront:`; `activateIgnoringOtherApps:YES`; create the sRGB colour space; start the frame clock; drain. Check after it: `SMOKE_FRAMES=60 make smoke` shows an empty window for one second. H1: return false early for bad sizes and if the window is `NULL`. H2: `CGRect frame = CGRectMake(0, 0, (CGFloat)width * scale, (CGFloat)height * scale);`. H3: the init cast is `id (*)(id, SEL, CGRect, NSUInteger, NSUInteger, BOOL)`.
  - **`show_pixels`** — Approach: bytes = width × height × 4; `CFDataCreate` (copies), `CGDataProviderCreateWithCFData`, `CGImageCreate` with 8 bits per component, 32 per pixel, row bytes `width * 4`, `kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little` (M7's little-endian lesson), then in a `CATransaction` with actions disabled set `layer.contents`; release all three. H1: read `CGImageCreate`'s prototype in `CGImage.h`. H2: `(CGBitmapInfo)kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little`. H3: `send_id(layer, "setContents:", (id)image);` then `CGImageRelease`, `CGDataProviderRelease`, `CFRelease`.
  - **`pump_events` / `set_key`** — Approach: loop `nextEventMatchingMask:untilDate:inMode:dequeue:` with `distantPast` until it returns `NULL`; for key events without ⌘ update `keys[]` and don't forward them (prevents the beep); forward everything else with `sendEvent:`; `updateWindows`; if `isActive` is false clear all keys. H1: event `type` and `modifierFlags` are `NSUInteger`; `keyCode` is `unsigned short`. H2: `bool command_held = (get_uint(event, "modifierFlags") & ModifierCommand) != 0;`. H3: `set_key` loops over `keycodes[]` and sets every matching key.
  - **`wait_for_next_frame`** — Approach: keep `next_frame`; add 1/60 s; sleep until it; if more than a frame late, reset to now (no catch-up burst). H1: nanoseconds carry into seconds at 1,000,000,000. H2: `long long wait_ns = (long long)(next.tv_sec - now.tv_sec) * 1000000000LL + (next.tv_nsec - now.tv_nsec);`. H3: `nanosleep` takes a `struct timespec` split back into seconds and nanoseconds.
  - **`window_frame` / `window_key_down`** — pool; pump; `isVisible`; show if visible; drain; pace if visible; return visible. `window_key_down` returns false for out-of-range keys.
- [ ] **Step 5: Run the lesson programs.** Expected: no warnings; `make m12_1_objc_messages` prints `length 7 upper RAYCAST`.

### Task 4 (student): Warm-ups, then your own `window.c`

**Files:**
- Modify: `lessons/m12_*.c`; `lessons/window.c`

- [ ] **Step 1 (warm-up):** Lessons m12_1 → m12_3 with their warm-ups.
- [ ] **Step 2:** Constants and `keycodes[]`, each with its header path in a comment. Run `make smoke`: still `could not open window` (nothing calls them yet), zero warnings.
- [ ] **Step 3:** The helpers. Run `make smoke`: it builds, but clang warns `unused function 'send_long' [-Wunused-function]` (and similar) — the one temporary exception to the zero-warning rule, gone once Steps 4–6 use every helper.
- [ ] **Step 4:** `window_open`. Run `SMOKE_FRAMES=60 make smoke`: only the `get_bool`/`get_uint` unused warnings remain; a titled 960×600 window flashes up and the smoke test prints `window closed` at once (the stub `window_frame` still returns false); exit 0.
- [ ] **Step 5:** `show_pixels` and the real `window_frame` without pacing. Run `SMOKE_FRAMES=120 make smoke`: 8 sharp bars and the white border; `fps:` is far above 60 (no pacing yet).
- [ ] **Step 6:** `pump_events`, `set_key`, `window_key_down`. Run `make smoke`: every key prints pressed/released; ⌘-Tab while holding D prints `released D`; the red button prints `window closed`, `echo $?` → 0; Escape → `escape`, 0.
- [ ] **Step 7:** `wait_for_next_frame`. Run `SMOKE_FRAMES=120 make smoke`: `frames: 120  seconds: 2.00  fps: 60.0` (59–61 accepted). Run `make check-window`: `window ok`.
- [ ] **Step 8:** Memory: `make smoke-plain`, run `.build/plain/window_smoke` for a minute and watch it in Activity Monitor: memory stays flat. Then `SMOKE_FRAMES=300 leaks --atExit -- .build/plain/window_smoke`: no leak whose stack names a `window.c` function.
- [ ] **Step 9: Movement check (whole game):** `make run ARGS=lessons/level2.txt`: walk, turn, slide in 3D; M map; O overlay shows ~60 fps; N mini-map; Tab switches renderer; F12 saves a screenshot; Q/E rebinding via `keys.txt` works; sprites if M11 was done; Escape and the red button quit with 0. In `lldb .build/raycaster`, interrupt with Ctrl-C for five seconds, `c`: the game continues at normal speed.
- [ ] **Step 10:** Agent review against the reference copy (in `~/Desktop/code/.course-plans/c/reference/`): every cast vs its header declaration, ownership/release of CoreGraphics objects, pool per frame, key handling, pacing. Check-in questions: (1) "Why does C need a different cast of `objc_msgSend` for `length` and for `setTitle:`?" (2) "What is in a framework, and what did the linker say when QuartzCore was missing?" Then: every line of the game is yours.
