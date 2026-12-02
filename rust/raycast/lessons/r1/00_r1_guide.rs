// =====================================================================================
//  R1 GUIDE: A SQUARE YOU MOVE WITH WASD
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the three lesson programs, then
//  work through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  The same 960 x 600 window as R0 (320 x 200 pixels, each drawn 3 x 3), but now it
//  shows a dark grey screen with a 20 x 20 square. W/A/S/D move the square 2 pixels per
//  frame; hold Space and it moves 4. The square's colour slowly pulses from red to
//  yellow and back to red (the green channel counts up and WRAPS from 255 to 0 on
//  purpose). The square can't leave the screen. Escape quits.
//
//  What you write: only lessons/main.rs. You REPLACE the R0 gradient (delete
//  fill_gradient, keep WIDTH / HEIGHT / SCALE and the `mod window;` lines).
//
//  Order of work:
//    a. Lesson programs, in order (each says how to run it):
//         lessons/r1/r1_1_variables.rs           let, mut, shadowing, blocks, const
//         lessons/r1/r1_2_numbers_and_tuples.rs  integer types, overflow, `as`, tuples, format!
//         lessons/r1/r1_3_vec_and_slices.rs      Vec, slices, ranges, bounds checks
//    b. Section 3 of this guide, steps 1-10.
//    c. Section 5: the checks. Then tell Claude in the chat.
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 DRAWING INTO A BORROWED BUFFER. In the C course, draw.c had functions like
//  `void fill_rect(uint32_t *pixels, ...)`. In Rust the same functions take
//  `pixels: &mut [u32]`: a slice, which is a pointer PLUS a length (r1_3). The Vec that
//  owns the 64000 pixels lives in `main`; the drawing functions only borrow it. The
//  length travels with the pointer, so a write past the end is a clean panic, not
//  silent memory damage.
//
//  2.2 COORDINATES ARE i32, INDEXES ARE usize. A rectangle may start at x = -5 or end
//  past the right edge, so coordinates need negative numbers: i32. But an index into a
//  slice must be usize. The only safe order is: CHECK the range while the number is
//  still an i32, THEN cast with `as usize`. Casting first turns -1 into
//  18446744073709551615 (r1_2). You will see that panic on purpose in step 4.
//
//  2.3 CLIPPING WITHOUT OVERFLOW. `x + w` can overflow an i32 when x is near
//  i32::MAX. In a debug build that PANICS; in C it was undefined behaviour. clip_span
//  does the arithmetic in i64, which has room for any sum of two i32s.
//
//  2.4 WRAP-AROUND ON PURPOSE. A u8 counts 0..=255. `p + 1` at 255 panics in a debug
//  build and silently wraps in a release build. When you WANT the wrap, say so:
//  p.wrapping_add(1) (r1_2).
//
//  2.5 WHERE THE TESTS COME FROM. tests/r1/ holds two test files, 9 tests in all.
//  Like R0's, they are included as modules at the bottom of lessons/main.rs, and they
//  start with `use super::*;` so they see your private functions:
//
//      #[cfg(test)]
//      #[path = "../tests/r1/draw_tests.rs"]
//      mod draw_tests;
//
//      #[cfg(test)]
//      #[path = "../tests/r1/square_tests.rs"]
//      mod square_tests;
//
//  draw_tests (rgb, clear, put_pixel, clip_span, fill_rect) need WIDTH and HEIGHT from
//  main.rs. square_tests (step, next_pulse, describe) are R1 only: R2 deletes them with
//  the functions. The R0 tests in window.rs keep running too.
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: clean main.rs and write the stubs (all 8 functions) =====
//
//  (a) In main.rs delete fill_gradient and the R0 loop body that called it. Keep the
//      window setup, `let mut pixels = vec![0u32; ...]` and a loop that only does
//      `if !window.frame(&pixels) || window.key_down(Key::Escape) { break; }`.
//  (b) Add the test includes from section 2.5 at the very bottom of main.rs.
//  (c) Add the constant and the eight function SIGNATURES below, each with the body
//      todo!("TODO-n"). todo!() compiles anywhere and panics "not yet implemented" when
//      run, so every test starts out red. Put the TODO comment blocks above each one
//      (copy the steps' approach lines from below if you like).
//
//          const SQUARE: i32 = 20;                                             // side, in pixels
//          fn rgb(r: u8, g: u8, b: u8) -> u32;                                 // TODO-1
//          fn clear(pixels: &mut [u32], color: u32);                           // TODO-2
//          fn put_pixel(pixels: &mut [u32], x: i32, y: i32, color: u32);       // TODO-3
//          fn clip_span(start: i32, len: i32, limit: usize) -> (usize, usize); // TODO-4
//          fn fill_rect(pixels: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32); // TODO-5
//          fn step(pos: (i32, i32), dx: i32, dy: i32) -> (i32, i32);           // TODO-6
//          fn next_pulse(p: u8) -> u8;                                         // TODO-7
//          fn describe(pos: (i32, i32)) -> String;                             // TODO-8
//
//      (A function with a todo!() body and unused parameters gives "unused variable"
//      warnings: that's fine for now. Write `_color` or ignore them until the real body.)
//
//  Check:  cargo test
//  Expected: R0's 6 tests pass; the 9 new tests FAIL ("not yet implemented: TODO-n").
//  If cargo test doesn't compile, fix that first: a test that can't compile is not a
//  failing test.
//
//  ===== STEP 2: TODO-1 rgb (1-3 lines) =====
//
//      fn rgb(r: u8, g: u8, b: u8) -> u32
//
//  Packs three channels into one pixel, 0x00RRGGBB: red in bits 16-23, green in
//  8-15, blue in 0-7 (the diagram is in your C course's draw.c).
//
//  HOW TO APPROACH IT: on paper, write rgb(0x12, 0x34, 0x56) in hex digits and see
//  which two digits go where. Then think about what `r << 16` would do to a u8.
//  HINT 1 (only read if stuck): shifting a u8 left by 16 loses all its bits, so widen
//         to u32 FIRST. (r1_2: `as`)
//  HINT 2: (r as u32) << 16
//  HINT 3: combine the three shifted values with `|`, in the order red, green, blue.
//
//  Check:  cargo test rgb     Expected: 1 passed.
//
//  ===== STEP 3: TODO-2 clear (3 lines) =====
//
//      fn clear(pixels: &mut [u32], color: u32)
//
//  Sets every pixel to `color`.
//
//  HOW TO APPROACH IT: visit every element of the slice and overwrite it.
//  HINT 1: r1_3's double_all does exactly this shape to numbers.
//  HINT 2: for p in pixels.iter_mut() { ... }
//  HINT 3: inside the loop, assign through the reference: *p = ...
//         (After it works you may read about .fill() in r1_3 and see what clippy says.)
//
//  Check:  cargo test clear   Expected: 1 passed.
//
//  ===== STEP 4: TODO-3 put_pixel (4 lines), with a panic on purpose =====
//
//      fn put_pixel(pixels: &mut [u32], x: i32, y: i32, color: u32)
//
//  Writes one pixel; does NOTHING if (x, y) is outside the screen (WIDTH x HEIGHT).
//
//  FIRST, ON PURPOSE: write only
//          pixels[y as usize * WIDTH + x as usize] = color;
//  and run cargo test put_pixel. Expected (the test that tries x = -1):
//          index out of bounds: the len is 64000 but the index is 18446744073709551615
//  Explain to yourself where that number comes from (-1 as usize, r1_2). Then write
//  it properly.
//
//  HOW TO APPROACH IT: test the range while x and y are still i32 (negatives exist
//  there), and only then cast.
//  HINT 1: four comparisons joined with &&, against 0 and against WIDTH / HEIGHT
//         (which are usize: convert them with `as i32` for the comparison).
//  HINT 2: if x >= 0 && x < WIDTH as i32 && ... { ... }
//  HINT 3: inside the if, shadow: let (x, y) = (x as usize, y as usize); then the
//         index is y * WIDTH + x.
//
//  Check:  cargo test put_pixel   Expected: 1 passed.
//
//  ===== STEP 5: TODO-4 clip_span (~6 lines) =====
//
//      fn clip_span(start: i32, len: i32, limit: usize) -> (usize, usize)
//
//  The span start..start+len, cut down to the part inside 0..limit. Returns
//  (begin, end), end not included. Rules:
//      begin = clamp(start, 0, limit)
//      end   = clamp(start + len, 0, limit)
//      if end < begin (a negative len), then end = begin  (an empty span)
//  Do the arithmetic in i64 so start + len can't overflow.
//
//  HOW TO APPROACH IT: on paper, work out the answer for each of the seven cases in
//  tests/r1/draw_tests.rs (clip_span_cases) BEFORE coding. Then code the three rules.
//  HINT 1: i64 has room for i32::MAX + i32::MAX. Convert with `as i64`.
//  HINT 2: let begin = (start as i64).clamp(0, limit as i64);   (.clamp(min, max) is
//         a method on integers)
//  HINT 3: end the same way from start as i64 + len as i64, then
//         let end = end.max(begin);   (shadowing, r1_1). Return the pair with both
//         values converted back: (begin as usize, end as usize).
//
//  Check:  cargo test clip_span   Expected: 1 passed.
//
//  ===== STEP 6: TODO-5 fill_rect (~6 lines) =====
//
//      fn fill_rect(pixels: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32)
//
//  Fills the rectangle with top-left corner (x, y), width w, height h. The part
//  outside the screen is simply not drawn. Zero or negative sizes draw nothing.
//
//  HOW TO APPROACH IT: clip x and y separately with clip_span, then two nested for
//  loops over the CLIPPED ranges. After clipping, every index is valid, so the inner
//  loop needs no checks (and no put_pixel).
//  HINT 1: destructure each tuple:  let (x0, x1) = clip_span(x, w, WIDTH);
//  HINT 2: for row in y0..y1 { for col in x0..x1 { ... } }
//  HINT 3: the index is row * WIDTH + col.
//
//  Check:  cargo test fill_rect   Expected: 2 passed (fill_rect_inside, fill_rect_clips).
//
//  ===== STEP 7: TODO-6 step (3 lines) =====
//
//      fn step(pos: (i32, i32), dx: i32, dy: i32) -> (i32, i32)
//
//  The square's new position after moving by (dx, dy), kept fully on screen: x stays in
//  0..=WIDTH-SQUARE (that is 0..=300) and y in 0..=HEIGHT-SQUARE (0..=180).
//  HINT 1: i32 has .clamp(min, max) (as in step 5).
//  HINT 2: let x = (pos.0 + dx).clamp(0, WIDTH as i32 - SQUARE);
//  HINT 3: the same for y with HEIGHT, then return (x, y).
//
//  Check:  cargo test step   Expected: 1 passed.
//
//  ===== STEP 8: TODO-7 next_pulse, with an overflow panic on purpose =====
//
//      fn next_pulse(p: u8) -> u8
//
//  Returns p + 1, but 255 wraps around to 0.
//
//  FIRST, ON PURPOSE: write `p + 1` and run cargo test pulse. Expected:
//          attempt to add with overflow
//  Then run  cargo test --release pulse  and see it PASS: a release build wraps
//  silently (the C behaviour). Two build modes disagreeing is the danger. Fix it so
//  both agree, by saying what you mean.
//  HINT 1: r1_2's example_overflow_kinds.
//  HINT 2: u8 has a method that wraps on purpose: wrapping_add.
//
//  Check:  cargo test pulse && cargo test --release pulse   Expected: passes in both.
//
//  ===== STEP 9: TODO-8 describe (1 line) =====
//
//      fn describe(pos: (i32, i32)) -> String
//
//  The text "square at (10, -3)" for pos (10, -3).
//  HINT 1: format! works like println! but RETURNS the text (r1_2).
//  HINT 2: format!("square at ({}, {})", ...) with the two tuple fields.
//
//  Check:  cargo test describe   Expected: 1 passed.
//
//  ===== STEP 10: TODO-9 the game loop in main (~20 lines) =====
//
//  Replace the minimal loop from step 1. Before the loop:
//      let mut pixels = vec![...];            // WIDTH * HEIGHT, as in R0
//      let mut pos = (150, 90);               // the square's top-left corner
//      let mut pulse: u8 = 0;                 // the green channel of the colour
//  Each frame:
//      1. speed: 2 normally; 4 while Space is held.
//      2. dx, dy from W/A/S/D: W is up, so dy = -1 (y grows DOWNWARDS on screen).
//      3. new_pos = step(pos, dx * speed, dy * speed). If it differs from pos,
//         println!("{}", describe(new_pos)). Store it in pos.
//      4. pulse = next_pulse(pulse).
//      5. clear to 0x202020, fill_rect the square with colour rgb(255, pulse, 0).
//      6. if !window.frame(&pixels) || window.key_down(Key::Escape) { break; }
//
//  `loop { ... }` repeats until `break` (R2 explains it fully). A tuple compares with
//  == like a number does.
//
//  HOW TO APPROACH IT: first get the square drawn and standing still. Then add keys.
//  Then speed. Then the pulse. Run after each.
//  HINT 1: start each frame with `let mut dx = 0;` and add or subtract 1 per key.
//  HINT 2: shadow the speed: let speed = 2; ... let speed = if window.key_down(Key::Space) { speed * 2 } else { speed };
//  HINT 3: fill_rect(&mut pixels, pos.0, pos.1, SQUARE, SQUARE, rgb(255, pulse, 0));
//
//  Check: the movement check in section 5.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND PANICS TO CAUSE ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 4: the index-out-of-bounds panic from `-1 as usize`.
//  (2) Step 8: `attempt to add with overflow` in a debug build, silence in a release one.
//  (3) In the game loop, write  let dx = 0;  and then  dx += 1;  ->
//          error[E0384]: cannot assign twice to immutable variable `dx`
//          help: consider making this binding mutable: `mut dx`
//  (4) Pass the Vec instead of a slice: clear(pixels, 0);  ->
//          error[E0308]: mismatched types ... expected `&mut [u32]`, found `Vec<u32>`
//      (and note that after the fix, `clear(&mut pixels, 0)`, `pixels` is still yours.)
//  (5) Index with an i32 in fill_rect: pixels[y * WIDTH as i32 + x] ->
//          error[E0277]: the type `[u32]` cannot be indexed by `i32`
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        test result: ok. 15 passed  (R0's 6 + R1's 9).
//    cargo run
//        MOVEMENT CHECK: a dark grey 960 x 600 window with a 20 x 20 square (it starts
//        near the middle). W/A/S/D move it 2 px per frame, 4 px with Space held. It
//        stops flush against every edge (try each corner while moving diagonally).
//        Letting go of all keys stops it at once. Its colour cycles between red and
//        yellow. The terminal prints "square at (x, y)" ONLY on frames where it moved.
//        Escape quits; `echo $?` prints 0.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        no output from fmt, no clippy warnings, 15 tests pass.
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. In C, fill_rect with x = INT_MAX - 1 was undefined behaviour. What does each
//       Rust build mode (debug, release) do with `x + w` there, and what did you do
//       instead?
//    2. Why does clear take `&mut [u32]` and not `Vec<u32>`? What would the caller
//       lose?
// =====================================================================================
