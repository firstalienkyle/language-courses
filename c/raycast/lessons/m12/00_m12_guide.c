// =====================================================================================
//  M12 GUIDE: CAPSTONE: YOU REWRITE window.c
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    The last file you didn't write. lessons/window.c opens the macOS window, shows your
//    pixels, reports keys and keeps 60 frames per second. You rewrite it from an empty
//    skeleton, section by section, calling Cocoa through objc_msgSend from plain C. When it
//    works, EVERY line of the raycaster is yours.
//
//    window.h doesn't change at all: the game never notices the swap.
//
//  IN THIS ORDER
//    1. Lessons:  make m12_1_objc_messages   make m12_2_reading_headers
//                 make m12_3_frameworks_and_linking
//    2. STEP 1 ... STEP 9 below.
//
// =====================================================================================
//  PART 1: THE IDEAS
// =====================================================================================
//
//    - Cocoa objects are reached by NAME: objc_getClass("NSWindow"), sel_registerName(...)
//    - every message is objc_msgSend CAST to that method's exact type (lesson m12_1)
//    - every number (style masks, event types, key codes) is looked up in a header (m12_2)
//    - each frame: make an autorelease pool, handle the waiting events, show the pixels as
//      an image in the window's layer, drain the pool, wait for the next 1/60 s
//    - the image is your pixels COPIED into a CGImage that says "32 bits per pixel, little
//      endian, skip the top byte": exactly your 0x00RRGGBB (M7)
//
//  How to test without the game: make smoke runs tests/window_smoke.c, a tiny program that
//  uses only window.h: 8 colour bars, every key's name printed, the fps at the end. Its top
//  comment lists the pass conditions (a)-(f).
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the skeleton
//  ---------------------------------------------------------------------------------
//
//    cp lessons/m12/window_skeleton.c lessons/window.c
//    (Claude keeps a copy of the old file for reviewing yours.)
//
//    Check: SMOKE_FRAMES=60 make smoke -> builds with no warnings, prints
//    "could not open window" and stops (the stub returns false). make test still passes
//    (the tests never open a window). make test now says "You're at M12".
//
//  ---------------------------------------------------------------------------------
//  STEP 2: SECTION 1 and 2 (constants, helpers)
//  ---------------------------------------------------------------------------------
//
//    Follow the TODOs in the skeleton. For every constant, write the header file next to it.
//    Experiment (lesson m12_3 warm-up 2): what happens to the link if a framework is missing?
//
//    Check: it still builds without warnings (unused static helpers give "unused function"
//    warnings until STEP 3 uses them: that's fine for now).
//
//  ---------------------------------------------------------------------------------
//  STEP 3: SECTION 3: window_open
//  ---------------------------------------------------------------------------------
//
//    Check: SMOKE_FRAMES=60 make smoke -> an empty window titled "window smoke test" appears,
//    centred, for a moment (window_frame still returns false, so it ends at once).
//
//    If nothing appears: print each id you get (printf("%p\n", (void *)window)). 0x0 = nil:
//    a misspelt class or selector, or a wrong cast.
//
//  ---------------------------------------------------------------------------------
//  STEP 4: SECTION 4 and window_frame: show_pixels
//  ---------------------------------------------------------------------------------
//
//    Write show_pixels and a first window_frame: pool, (no events yet), show, drain, return
//    true.
//
//    Check: the 8 colour bars with the white border, SHARP (if they're blurry, the
//    magnification filter isn't set). The window can't be closed or used yet: stop it with
//    Ctrl-C in the terminal.
//
//  ---------------------------------------------------------------------------------
//  STEP 5: SECTION 5: keys and events
//  ---------------------------------------------------------------------------------
//
//    pump_events and set_key; window_frame calls pump_events first and returns false once
//    the window is no longer visible. window_key_down.
//
//    Check: make smoke -> every key prints pressed / released (all 17), Escape -> "escape",
//    the red close button -> "window closed". echo $? -> 0. Hold D and Cmd-Tab away:
//    "released D". Cmd-Q style combinations do NOT print as game keys.
//
//  ---------------------------------------------------------------------------------
//  STEP 6: SECTION 6: pacing
//  ---------------------------------------------------------------------------------
//
//    wait_for_next_frame, called at the end of window_frame when the window is visible.
//
//    Check: SMOKE_FRAMES=120 make smoke -> "frames: 120  seconds: 2.00  fps: 60.0" (59 to 61).
//    Then the lldb test: lldb .build/window_smoke, run, Ctrl-C to pause for 5 seconds, c:
//    the program continues at normal speed (no burst of fast frames).
//
//  ---------------------------------------------------------------------------------
//  STEP 7: make check-window
//  ---------------------------------------------------------------------------------
//
//    Check: make check-window -> "window ok": window.o exports EXACTLY window_open,
//    window_frame and window_key_down (everything else static), and window.h is unchanged.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: memory
//  ---------------------------------------------------------------------------------
//
//    make smoke-plain builds a smoke test without the sanitizer. Run it for a minute
//    (SMOKE_FRAMES=3600 ./.build/plain/window_smoke) and watch it in Activity Monitor: the
//    memory must stay flat. If it grows every frame: a CGImage, CGDataProvider or CFData not
//    released, or the per-frame pool not drained.
//
//  ---------------------------------------------------------------------------------
//  STEP 9: THE GAME
//  ---------------------------------------------------------------------------------
//
//    make run: the whole game, on your own window.c. Every key works, 60 fps in the overlay,
//    Escape and the close button both quit with exit code 0.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make smoke          -> the pass conditions (a)-(e) at the top of tests/window_smoke.c
//    make check-window   -> window ok
//    make test           -> all checks passed
//    make run            -> the game, entirely yours
//    Then tell Claude in the chat for the review. Congratulations: that's the C course.
//
//  CHECK YOURSELF
//    1. Why does every objc_msgSend call need a cast, and what happens with a wrong one?
//    2. Why must CFData, CGDataProvider and CGImage be released every frame?
//    3. Why does the CGImage say "little endian, skip first" for your 0x00RRGGBB pixels?
// =====================================================================================
