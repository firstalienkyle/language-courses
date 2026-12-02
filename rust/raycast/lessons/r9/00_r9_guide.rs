// =====================================================================================
//  R9 GUIDE: PARALLEL RENDERING (all CPU cores, the same picture, a live stats line)
// =====================================================================================
//
//  This file is only comments. Read sections 1-2, do the lesson programs, then work
//  through section 3 step by step.
//
//  ---------------------------------------------------------------------------------
//  1. WHAT YOU'LL BUILD AND SEE
//  ---------------------------------------------------------------------------------
//
//  The 3D view is 320 columns, and each column is worked out on its own (one ray, one
//  wall slice). Until now ONE CPU core did all of it. Now the columns are shared out
//  over all cores. Two promises:
//
//    - THE PICTURE IS EXACTLY THE SAME. Bit for bit, for 1 thread, 7 threads, or 1000
//      threads (more threads than columns). The tests check every pixel.
//    - A BACKGROUND THREAD reports once a second, on the console:
//
//          fps 60 | wall hits/s 19200 | render 0.84 ms | 8 threads
//
//      (the numbers are examples; yours differ). The thread count is how many threads
//      your Mac can run at once; `RAYCAST_THREADS=3 cargo run --release` forces 3.
//
//      cargo run --release -- lessons/assets/level2.txt
//
//  Everything of R8 still works. Escape quits within a second, with exit code 0: the
//  reporter thread is stopped and joined (waited for) on the way out.
//
//  What you already know and is NOT taught again: timing and benchmarking (assembly A9.2:
//  r9_4 says what is different in Rust), closures, `move` and iterators (R7: `zip`,
//  `enumerate`, `chunks_mut` are iterators), `Rc` and `RefCell` (R8: you will see why
//  `Arc` and `Mutex` are their thread-safe twins), RAII guards (R0 `Drop`). The C course
//  and the assembly course had no threads: the C lines in the lessons are pthreads, for
//  comparison only.
//
//  The NEW ideas, one lesson program each (do them in order):
//
//    a. lessons/r9/r9_1_threads_and_scope.rs   `thread::spawn` and `join`, `thread::scope`
//                                              (threads that BORROW), `chunks_mut` (each
//                                              thread gets its OWN piece)
//    b. lessons/r9/r9_2_send_and_sync.rs       `Send` and `Sync`: the compiler decides
//                                              which values may cross threads
//    c. lessons/r9/r9_3_arc_mutex_atomics.rs   `Arc`, `Mutex` and atomics for data that
//                                              really is shared
//    d. lessons/r9/r9_4_bench_render.rs        how much faster? You write the benchmark
//                                              (after step 6)
//
//  ---------------------------------------------------------------------------------
//  2. NEW IDEAS FOR THIS STEP (the lessons have the details)
//  ---------------------------------------------------------------------------------
//
//  2.1 THE SPLIT (r9_1). `thread::scope` starts threads that may borrow local variables,
//      because the scope waits for all of them before it returns. `chunks_mut(n)` cuts a
//      buffer into non-overlapping `&mut` pieces: one piece per thread. That is the whole
//      trick: "two threads writing the same memory" does not compile (E0499), and "each
//      thread writing its own piece" does. In C the first one compiles and corrupts data.
//
//  2.2 WHY A SECOND BUFFER. Your frame is row-major (pixel (x, y) is `pixels[y * WIDTH + x]`).
//      A COLUMN is not a contiguous piece of it, so `chunks_mut` cannot hand out columns.
//      So the threads draw into a COLUMN-MAJOR scratch buffer (column x is
//      `scratch[x * HEIGHT ..][..HEIGHT]`), whose chunks ARE whole columns. After the scope,
//      one `transpose_into` copies the picture into the window's row-major buffer. (The two
//      other ways: horizontal bands, which need two passes; and `unsafe` raw-pointer writes,
//      which the course never allows outside the window code.)
//
//  2.3 SEND AND SYNC (r9_2). Everything a thread reads must be `Sync`, everything it takes
//      must be `Send`. Your `Window` is neither on purpose (Cocoa is main-thread-only), and
//      your `Vec<Box<dyn Entity>>` is not `Sync`. So the renderer gets a `Scene`: references
//      to the map, the player and the pictures, plus the sprites as plain data
//      (`Vec<SpriteDraw>`). That is `Sync`, so every thread shares one `&Scene`.
//
//  2.4 SHARED STATS (r9_3). The render threads add their wall hits to ONE counter
//      (`AtomicU64`). The frame times go into a `Mutex<Vec<Duration>>`. The reporter thread
//      reads and resets both once a second, and stops when an `AtomicBool` says so. The
//      reporter is started with `thread::spawn` (it outlives the function that starts
//      it), so it must OWN its data: `Arc<Stats>` and `Arc<AtomicBool>`. The renderer uses
//      `thread::scope`, so it just borrows: no Arc.
//
//  2.5 WHAT DIFFERS FROM THE ONE-THREAD GAME
//        - The result must not depend on how many threads ran or in which order: no thread
//          ever writes a pixel another thread writes, and no thread reads a pixel another
//          thread writes. That is why the picture is identical, not "about the same".
//        - `chunks_mut` makes the LAST chunk shorter when the width does not divide: 320
//          columns over 7 threads is 6 groups of 46 columns and one of 44. The first column
//          of group `i` is `i * 46`, NOT "the sum of the lengths so far" you might be tempted
//          to keep in a counter.
//        - A sprite that spans two groups is drawn by BOTH threads, each doing only its own
//          columns (`render_columns` does this for you).
//
//  2.6 WHAT CHANGES IN YOUR PROJECT
//
//        lessons/render.rs          + `pub mod parallel;`, Scene, render_columns (PROVIDED;
//                                     your R8 render_3d / draw_sprites stay as the reference)
//        lessons/render/parallel.rs NEW   default_threads, cols_per_thread, transpose_into,
//                                         Renderer (TODO-1, TODO-2, TODO-3)
//        lessons/stats.rs           NEW   Stats, Report, format_report, spawn_reporter
//                                         (TODO-4, TODO-5)
//        lessons/cli.rs             + threads_from_env (PROVIDED)
//        lessons/game.rs           + scene(); draw(renderer, pixels, stats)
//        lessons/lib.rs             + pub mod stats;
//        lessons/main.rs            the renderer, the stats, the reporter and the join
//        lessons/r9/r9_4_bench_render.rs   TODO-6 (the benchmark)
//
//      The ready-made code and all the stubs are in lessons/r9/provided/r9_starter.rs
//      (BLOCKS A to D). Same way of working as in R5 to R8.
//
//  2.7 THE TESTS. They are in tests/r9/, both integration tests (a separate crate that
//      uses your public API; no window opens):
//
//        parallel.rs (11)   cols_per_thread, transpose, the picture of N threads == 1
//                           thread == your R8 picture, a sprite across a thread border
//        stats.rs (6)       8 threads x 1000 additions == 8000, take_report resets, the
//                           reporter stops within 500 ms
//
//  ---------------------------------------------------------------------------------
//  3. STEP BY STEP
//  ---------------------------------------------------------------------------------
//
//  All commands run inside ~/Desktop/code/rust/raycast.
//
//  ===== STEP 1: baseline, the new files, and two experiments on purpose =====
//
//  (a) cargo test 2>&1 | grep "test result"     Write the numbers down (R8: they are in
//      the R8 guide, section 5).
//  (b) Do the lessons r9_1, r9_2 and r9_3 now (each says how to run it). Read the
//      explanation of r9_4; its code comes in step 7.
//  (c) NEW FILES from lessons/r9/provided/r9_starter.rs: BLOCK B -> lessons/render/parallel.rs,
//      BLOCK C -> lessons/stats.rs. INTO YOUR FILES: BLOCK A (render.rs: `pub mod parallel;`,
//      the `use` lines, and the block at the end) and BLOCK D (lib.rs, cli.rs, game.rs,
//      main.rs). Copy exactly what the block says. In `Game::draw` the call of
//      `render_3d` and the sprites become one `renderer.render(..)` call.
//  (d) Cargo.toml: add the two integration tests,
//
//          [[test]]
//          name = "parallel"
//          path = "tests/r9/parallel.rs"
//          [[test]]
//          name = "stats"
//          path = "tests/r9/stats.rs"
//
//      and remove the `# ` from the three lines of `r9_4_bench_render` in the R9 part of
//      the [[example]] list (it uses your library, so it could not build before this step).
//
//  Check:  cargo build     Expected: builds, with warnings (fields `scratch` and `zbuf`
//          never read, unused variables in the stubs). Fix errors with the `help:` lines
//          first. Most likely: a missing `use` line; `Game::draw` called with the old
//          arguments in main.rs (it has three now).
//          cargo test --test parallel     and then     cargo test --test stats
//          Expected: `parallel`: 2 pass (`threads_from_env_cases`, `scene_can_cross_threads`),
//          the rest fail with "not yet implemented: TODO-N". `stats`: 1 passes
//          (`report_line_format`), 5 fail.
//          (Run them one at a time: cargo stops after the first test binary that fails,
//          so `--test parallel --test stats` together would never reach `stats`.)
//
//  TWO EXPERIMENTS ON PURPOSE (do them, read the errors, then undo them):
//
//  (1) The window cannot leave the main thread. In `run` in main.rs, right after the window
//      is opened, add
//
//          std::thread::spawn(move || { let _w = window; });
//
//      (use the name of your window variable). Expected (trimmed; your closure position
//      differs):
//
//      error[E0277]: `*const ()` cannot be sent between threads safely
//        |     std::thread::spawn(move || { let _w = window; });
//        |     ------------------ -------^^^^^^^^^^^^^^^^^^^^^
//        |     |                  |
//        |     |                  `*const ()` cannot be sent between threads safely
//        |     |                  within this `{closure@..}`
//        |     required by a bound introduced by this call
//        = help: within `{closure@..}`, the trait `Send` is not implemented for `*const ()`
//        note: required because it appears within the type `PhantomData<*const ()>`
//        note: required because it appears within the type `Window`
//        note: required by this field   (your `_main_thread_only: PhantomData<*const ()>`)
//
//      Read it bottom-up: the closure holds a `Window`, which holds a `PhantomData<*const ()>`,
//      which is a raw pointer, and raw pointers are not `Send`. That field is R0's way of
//      saying "main thread only". The compiler enforces what Cocoa demands. Write one
//      sentence in a comment on why this error is GOOD here. Remove the line.
//
//  (2) The entities cannot be shared. In `main`, after `Game::new`, add
//
//          std::thread::scope(|s| { s.spawn(|| println!("{}", game.entity_count())); });
//
//      Expected (trimmed):
//
//      error[E0277]: `dyn Entity` cannot be shared between threads safely
//        |     std::thread::scope(|s| { s.spawn(|| println!("{}", game.entity_count())); });
//        |                              ----- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `dyn Entity` cannot be shared between threads safely
//        |                              |
//        |                              required by a bound introduced by this call
//        = help: the trait `Sync` is not implemented for `dyn Entity`
//        note: required because it appears within the type `Box<dyn Entity>`
//        note: required because it appears within the type `Vec<Box<dyn Entity>>`
//        note: required because it appears within the type `Game`
//
//      Why? A `dyn Entity` could be anything, also something with an `Rc` inside. That is why
//      `Scene` holds plain data instead of the entities. Remove the line.
//
//  ===== STEP 2: TODO-1 cols_per_thread (2 lines) =====
//
//  The block in render/parallel.rs has the approach and three hints. On paper first: 320
//  columns, 7 threads: how many columns per thread, rounded up? How many are left for the
//  last thread? (46; 320 - 6 * 46 = 44.)
//
//  Check:  cargo test --test parallel cols_per_thread     Expected: 1 passed.
//
//  ===== STEP 3: TODO-2 transpose_into (~4 lines) =====
//
//  Column-major in, row-major out. Where does column x = 2, row y = 1 live in each of the
//  two buffers? (columns[2 * 200 + 1] = columns[401]; pixels[1 * 320 + 2] = pixels[322].)
//
//  Check:  cargo test --test parallel transpose     Expected: 2 passed.
//
//  ===== STEP 4: TODO-3 Renderer::render (~15 lines): the heart of R9 =====
//
//  Read `render_columns` in BLOCK A first. It draws ONE group of columns into its own piece
//  of memory, and it needs no threads: it is your R8 picture, indexed by column. The
//  tests `columns_match_the_old_path` and `render_columns_subrange_matches_the_whole`
//  pin that (they need your R8 code to be right: if they fail, the first differing pixel
//  tells you where to look).
//
//  HOW TO APPROACH IT, in three goes (the block has the same, with hints):
//    1. NO threads: one call of `render_columns(scene, 0, &mut self.scratch, &mut self.zbuf)`
//       and `transpose_into`. Run `cargo test --test parallel single_thread`.
//       Expected: `single_thread_matches_the_old_path` passes.
//    2. The scope with ONE spawn per chunk. `cargo test --test parallel parallel_matches`.
//    3. The wall hits (`wall_hits_are_counted`) and the sprite border (`sprite_across_boundary`).
//
//  FIRST, ON PURPOSE (r9_1, mistake 2): in step 2 of the three goes, before you split into
//  chunks, write it with a closure that uses `self.scratch` in two spawns:
//
//          thread::scope(|s| {
//              s.spawn(|| render_columns(scene, 0, &mut self.scratch, &mut self.zbuf));
//              s.spawn(|| render_columns(scene, 160, &mut self.scratch, &mut self.zbuf));
//          });
//
//  Expected (trimmed): TWO errors, one per buffer,
//
//      error[E0499]: cannot borrow `*self.scratch` as mutable more than once at a time
//        |         s.spawn(|| render_columns(scene, 0, &mut self.scratch, &mut self.zbuf));
//        |         |       first mutable borrow occurs here
//        |         s.spawn(|| render_columns(scene, 160, &mut self.scratch, &mut self.zbuf));
//        |                 ^^ second mutable borrow occurs here
//      error[E0499]: cannot borrow `*self.zbuf` as mutable more than once at a time
//
//  The compiler does not know that the two threads draw different columns. `chunks_mut`
//  is how you TELL it. Replace the two spawns with the chunked version.
//
//  HINT 1 (only read if stuck, repeated from the block): the pair of pieces
//         `self.scratch.chunks_mut(per * HEIGHT)` and `self.zbuf.chunks_mut(per)` always
//         belong together: piece `i` of both is the same columns. `zip` them.
//  HINT 2: the first column of piece `i` is `i * per`.
//  HINT 3: `stats.wall_hits.fetch_add(hits, Ordering::Relaxed)` inside each thread.
//
//  Then write 2 lines in a comment: this code has no Mutex around the pixels, and still
//  no thread can corrupt another's. Why? (r9_1, section 2c.)
//
//  Check:  cargo test --test parallel     Expected: 11 passed (with a working R8).
//          cargo run --release -- lessons/assets/level2.txt
//          The picture is exactly as before. (`spawn_reporter` and `take_report` are still
//          stubs: until steps 5 and 6 the game panics at start. Comment out the
//          reporter and `record_frame` lines of main.rs for now, or do steps 5 and 6 first.)
//
//  ===== STEP 5: TODO-4 Stats::record_frame and take_report (~12 lines) =====
//
//  The blocks in stats.rs have the approach and hints. Do `record_frame` first (3 lines),
//  then `take_report`.
//
//  For `take_report`, think about WHY the counters are read with `swap(0, ..)`: suppose it
//  were `load` followed by `store(0)`, and a render thread added a hit between the two.
//  Where would that hit go? Write the answer in a comment.
//
//  Check:  cargo test --test stats take_report     Expected: 2 passed.
//          cargo test --test stats stats_counts    Expected: 1 passed (8 threads, 8000).
//
//  ===== STEP 6: TODO-5 spawn_reporter (~15 lines) =====
//
//  FIRST, ON PURPOSE (r9_3, mistake 3): write the function with `stats: &Stats` and
//  `thread::spawn(move || ...)`. Expected (trimmed):
//
//      error[E0521]: borrowed data escapes outside of function
//        |     `stats` is only valid in the function body
//        |     `stats` escapes the function body here
//        |     argument requires that `'1` must outlive `'static`
//
//  (With a closure WITHOUT `move` you get E0373 instead, "may outlive borrowed value".)
//  Then explain in 2 lines why `thread::scope` could borrow `stats` in TODO-3 but a spawned
//  thread cannot, and switch to the `Arc<Stats>` signature.
//
//  HOW TO APPROACH IT: the block has it: first the loop that only sleeps and stops
//  (`reporter_stops_quickly`), then the print.
//
//  Check:  cargo test --test stats     Expected: 6 passed (it takes a bit more than 1.5 s:
//          `reporter_reports` waits for one report).
//          cargo run --release -- lessons/assets/level2.txt
//          Once a second a line like  fps 60 | wall hits/s 19200 | render 0.84 ms | 8 threads
//          (`wall hits/s` is about 320 x 60 = 19200 in a closed room; yours may differ).
//          Escape quits within a second. `echo $?` prints 0.
//
//  ===== STEP 7: TODO-6 the benchmark, and the movement check =====
//
//  Open lessons/r9/r9_4_bench_render.rs: read its explanation, do W1 and W2, then TODO-6
//  (`time_frames`). Run it with --release:
//
//      cargo run --release --example r9_4_bench_render
//
//  You get one line per thread count. The speed-up is above 1.00x and below the thread
//  count. Write your numbers and your two sentences at the bottom of that file, as it says.
//
//  MOVEMENT CHECK (section 5): everything of R8 must still work.
//
//  ===== STEP 8: fmt, clippy, review =====
//
//      cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//
//  Expected: nothing from fmt, no clippy errors, every test passes. Typical clippy messages
//  here: `needless_range_loop` (an index loop where `enumerate` or `chunks` is clearer),
//  `manual_div_ceil` (the `(a + b - 1) / b` trick: use `div_ceil`), `type_complexity`.
//  Follow each `help:` line. NO #[allow(...)] and NO `unsafe`.
//  Then tell Claude in the chat: Claude reviews the step. It looks for a `Mutex` around the
//  frame buffer (it would serialise the threads: `chunks_mut` is the point), an `Arc` inside
//  the scoped renderer (not needed: scoped threads borrow), `SeqCst` where `Relaxed` is
//  enough (and whether you can say why it is harmless there), `unsafe` anywhere (there
//  must be none), `unwrap()` on `available_parallelism` (it can fail: `default_threads`
//  handles it), and a reporter that sleeps a whole second without looking at the flag.
//
//  ---------------------------------------------------------------------------------
//  4. COMPILER ERRORS AND EXPERIMENTS TO DO ON PURPOSE (each: do it, read it, undo it)
//  ---------------------------------------------------------------------------------
//
//  (1) Step 1: the window sent to a thread, E0277 (`*const ()`).
//  (2) Step 1: the entities shared with a scoped thread, E0277 (`dyn Entity`, `Sync`).
//  (3) Step 4: two spawns that both use `self.scratch`, E0499.
//  (4) Step 6: `spawn_reporter` borrowing `stats`, E0521.
//  (5) In `Renderer::render`, change `chunks_mut(per * HEIGHT)` to `chunks_mut(per)` (the
//      length of the zbuf chunks, by mistake): it compiles, and the tests fail with
//      `render_columns`' assertion "out must hold HEIGHT pixels for each column of zbuf".
//      Mistakes about SIZES are not caught by the compiler: the tests and the assertion do.
//  (6) In `take_report`, take the average with `/ times.len()` (a `usize`): error[E0308],
//      "expected `u32`, found `usize`" (r9_4, mistake 1).
//  (7) Put a `Mutex` around `pixels` and lock it in each thread for the whole call (do not
//      keep it): the tests pass and `r9_4` shows no speed-up at all. Correct and useless:
//      the lock makes the threads wait in line.
//
//  ---------------------------------------------------------------------------------
//  5. HOW TO CHECK THE WHOLE STEP
//  ---------------------------------------------------------------------------------
//
//    cargo test
//        R8's tests (unchanged) + `parallel` 11 + `stats` 6. (If your numbers differ by
//        your own extra tests: fine.)
//    cargo run --release -- lessons/assets/level2.txt
//        MOVEMENT CHECK: walking, turning, sprinting, collision, coins, guards, M, Tab and
//        F12 all work as in R8. Once a second the console prints a stats line with `60`
//        fps (the game is paced to 60) and your thread count.
//    RAYCAST_THREADS=1 cargo run --release -- lessons/assets/level2.txt
//        Looks and plays the same. The stats line says `1 threads` and a higher `render` time.
//    RAYCAST_THREADS=abc cargo run --release -- lessons/assets/level2.txt
//        Not a number: it falls back to your computer's count.
//    Escape, then  echo $?
//        0, within a second.
//    cargo run --release --example r9_4_bench_render
//        the table of step 7.
//    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
//        clean. (The lesson programs may warn about warm-ups you have not done.)
//
//  ---------------------------------------------------------------------------------
//  6. QUESTIONS (answer them in the chat)
//  ---------------------------------------------------------------------------------
//
//    1. Why can each render thread write to `scratch` without a lock? What would the
//       compiler say if two threads could receive overlapping pieces, and why can
//       `chunks_mut` never give you that?
//    2. `Renderer::render` borrows `stats` and `scene`, but `spawn_reporter` needs
//       `Arc<Stats>`. What is the difference between `thread::scope` and `thread::spawn`
//       that decides this?
//    3. `Scene` holds `&Map`, `&Player`, `&Resources` and a `Vec<SpriteDraw>`. Why not
//       `&[Box<dyn Entity>]`? Name the two ways to fix that and which one the game uses.
//    4. The counters use `Ordering::Relaxed` and the stop flag `SeqCst`. Why is `Relaxed`
//       enough for `wall_hits`? What would you change if the stop flag also announced
//       "the data you read next is ready"?
//    5. Your benchmark shows a speed-up below the thread count. Using your measured
//       numbers and the three reasons of r9_4, which limit do you think dominates, and what
//       experiment would tell you? (Hint: change the number of threads from 4 to 8, or
//       time the transpose alone.)
//    6. 320 columns over 7 threads: how many columns does each thread get, and which
//       thread has fewer? What if the first column of each group were found by adding up
//       the lengths of the groups before it: would it be wrong, or only awkward?
// =====================================================================================
