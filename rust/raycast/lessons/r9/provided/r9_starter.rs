// =====================================================================================
//  R9 STARTER CODE: new files and new pieces for your project (the R9 guide says when)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It holds the text of
//  four pieces. You copy each block into the file named in its title.
//
//      BLOCK A  ->  lessons/render.rs          goes INTO your existing file  (Scene, render_columns)
//      BLOCK B  ->  lessons/render/parallel.rs a NEW file                    (TODO-1, TODO-2, TODO-3)
//      BLOCK C  ->  lessons/stats.rs           a NEW file                    (TODO-4, TODO-5)
//      BLOCK D  ->  game.rs, cli.rs, lib.rs, main.rs   what changes          (wiring; no TODO)
//
//  Everything else of R9 is YOUR existing code. Every stub body is todo!(): the code
//  builds, and the tests fail with "not yet implemented" until you write the bodies.
//
//  What is finished and what is yours:
//    finished:  `Scene`, `render_columns` (your R8 picture, column by column: read it, it
//               is the ONLY new maths of the step), `default_threads`, `Renderer::new`,
//               `Stats` and `Report` (the types), `format_report`, `threads_from_env`,
//               the wiring of Game and main
//    yours:     TODO-1 cols_per_thread                       (render/parallel.rs)
//               TODO-2 transpose_into                        (render/parallel.rs)
//               TODO-3 Renderer::render                      (render/parallel.rs)
//               TODO-4 Stats::record_frame and take_report   (stats.rs)
//               TODO-5 spawn_reporter                        (stats.rs)
//               TODO-6 time_frames                           (lessons/r9/r9_4_bench_render.rs)
//
//  The pieces use `#![deny(missing_docs)]` from R5: every public item has a `///`.
//
// =====================================================================================
// =====================================================================================
//  BLOCK A: lessons/render.rs   (goes INTO your file; copy it below your R8 code)
// =====================================================================================
//
//  (1) At the top, next to `pub mod minimap;` and `pub mod sprites;` add
//
//          pub mod parallel;
//
//  (2) Add to the `use` lines at the top (skip any you already have):
//
//          use crate::draw::{HEIGHT, WIDTH, clip_span, shade};
//          use crate::map::Map;
//          use crate::player::Player;
//          use crate::raycast::{Hit, Side, cast_ray};
//          use crate::render::sprites::{MISSING, Projected, SpriteDraw, TRANSPARENT, project};
//          use crate::resources::Resources;
//          use crate::texture::{Texture, sample};
//          use crate::vec2::Vec2;
//
//  (3) Paste the rest of this block at the END of render.rs, above the test include.
//
//  KEEP your R8 `render_3d`, `draw_textured_column` and `draw_sprites`: the old path stays
//  as the REFERENCE. The tests draw a frame with it and with the new code, and compare.
//
//  WHY A NEW FUNCTION. Your frame buffer is row-major: pixel (x, y) is `pixels[y * WIDTH + x]`.
//  One screen COLUMN is spread over the whole buffer, 320 pixels apart. You cannot hand
//  "columns 0..80" to one thread and "columns 80..160" to another with `chunks_mut`: the
//  pieces would interleave. So the new code draws into a COLUMN-MAJOR buffer: column `x`
//  is the HEIGHT numbers `out[x * HEIGHT ..][..HEIGHT]`, one after the other. Then
//  `chunks_mut(cols * HEIGHT)` gives each thread whole columns, no overlap (r9_1). When all
//  threads are done, TODO-2 copies the picture into the row-major `pixels` the window wants.
//  (This costs one 64,000-pixel copy per frame. Measured on this Mac: about 0.05 ms in a
//  release build. r9_4 explains why that is fine.)

/// Everything a render thread reads, in one value that all threads may share (`Sync`,
/// r9_2): references to the level, the camera and the pictures, plus the sprites as plain
/// data. It holds no `Box<dyn Entity>` on purpose: trait objects are not `Sync`.
pub struct Scene<'a> {
    /// The level.
    pub map: &'a Map,
    /// Where the camera is and where it looks.
    pub player: &'a Player,
    /// The loaded pictures (wall atlas and sprites).
    pub resources: &'a Resources,
    /// What to draw as sprites, FAR TO NEAR (the output of `sprite_draws`).
    pub draws: Vec<SpriteDraw<'a>>,
}

/// Draws the screen columns `first_col .. first_col + zbuf.len()` of `scene` into `out`,
/// COLUMN-MAJOR: the column `first_col + i` is `out[i * HEIGHT ..][..HEIGHT]`. `zbuf`
/// (one slot per column of this group) gets each wall's distance, `f64::INFINITY` where no
/// wall was hit. Returns how many rays hit a wall. Same picture as `render_3d` followed by
/// `draw_sprites`, one group of columns at a time.
pub fn render_columns(
    scene: &Scene<'_>,
    first_col: usize,
    out: &mut [u32],
    zbuf: &mut [f64],
) -> u64 {
    assert_eq!(
        out.len(),
        zbuf.len() * HEIGHT,
        "out must hold HEIGHT pixels for each column of zbuf"
    );
    let pos = scene.player.pos();
    let (dir, plane) = (scene.player.dir(), scene.player.plane());
    let mut hits = 0;
    // 1. Ceiling, ground and wall of every column of the group (the loop of render_3d).
    for (i, (col, z)) in out
        .chunks_exact_mut(HEIGHT)
        .zip(zbuf.iter_mut())
        .enumerate()
    {
        col[..HEIGHT / 2].fill(CEILING_COLOR);
        col[HEIGHT / 2..].fill(GROUND_COLOR);
        let camera_x = 2.0 * (first_col + i) as f64 / WIDTH as f64 - 1.0;
        let ray = dir + plane * camera_x;
        match cast_ray(scene.map, pos, ray) {
            Some(hit) => {
                *z = hit.dist;
                hits += 1;
                if let Some(tex) = scene.resources.walls.tile_view(hit.kind.atlas_index()) {
                    draw_wall_column(col, &hit, ray, &tex);
                }
            }
            None => *z = f64::INFINITY,
        }
    }
    // 2. The sprites, far to near, over the walls (the loop of draw_sprites).
    for d in &scene.draws {
        let Some(p) = project(d.pos, scene.player) else {
            continue;
        };
        match scene.resources.sprites.get(d.texture) {
            Some(img) => draw_sprite_columns(out, zbuf, first_col, p, img),
            None => draw_sprite_columns(out, zbuf, first_col, p, &MISSING),
        }
    }
    hits
}

// The wall slice of `hit` in ONE column `col` (HEIGHT pixels): the maths of your
// `draw_textured_column`, writing to `col[y]` instead of `pixels[y * WIDTH + x]`.
fn draw_wall_column<T: Texture>(col: &mut [u32], hit: &Hit, ray: Vec2, tex: &T) {
    let (top, bottom) = column_span(hit.dist);
    let h = HEIGHT as f64 / hit.dist;
    let top_f = (HEIGHT as f64 - h) / 2.0;
    let u = tex_u(hit, ray);
    for (y, px) in col.iter_mut().enumerate().take(bottom).skip(top) {
        let v = (y as f64 - top_f) / h;
        let c = sample(tex, u, v);
        *px = if hit.side == Side::Y {
            shade(c, Y_SIDE_SHADE)
        } else {
            c
        };
    }
}

// The maths of your `draw_sprite`, but only for the columns of THIS group. `zbuf[i]` is
// the wall distance of column `first_col + i`; `out` is column-major. A sprite that spans
// two groups is drawn by BOTH threads, each doing its own columns: no seam.
fn draw_sprite_columns<T: Texture>(
    out: &mut [u32],
    zbuf: &[f64],
    first_col: usize,
    p: Projected,
    tex: &T,
) {
    let left = p.screen_x - p.size / 2;
    let top = HEIGHT as i32 / 2 - p.size / 2;
    let (x0, x1) = clip_span(left, p.size, WIDTH);
    let (y0, y1) = clip_span(top, p.size, HEIGHT);
    // Only the columns of this group: `max` / `min` cut the sprite's range to it.
    for x in x0.max(first_col)..x1.min(first_col + zbuf.len()) {
        let i = x - first_col;
        if p.depth >= zbuf[i] {
            continue; // a wall is nearer in this column
        }
        let u = (x as i32 - left) as f64 / p.size as f64;
        let col = &mut out[i * HEIGHT..(i + 1) * HEIGHT];
        for (y, px) in col.iter_mut().enumerate().take(y1).skip(y0) {
            let c = sample(tex, u, (y as i32 - top) as f64 / p.size as f64);
            if c != TRANSPARENT {
                *px = c;
            }
        }
    }
}

// =====================================================================================
//  BLOCK B: lessons/render/parallel.rs   (a NEW file: copy everything below down to BLOCK C)
// =====================================================================================
//! The multithreaded renderer: the 320 columns of the picture are shared out over threads.
//!
//! The steps: `cols_per_thread` (how many columns each thread gets) -> `Renderer::render`
//! (one scoped thread per group of columns, each drawing into its OWN piece of a
//! column-major buffer) -> `transpose_into` (column-major to the row-major window buffer).

use crate::draw::{HEIGHT, WIDTH};
use crate::render::Scene;
use crate::stats::Stats;

/// How many threads this computer can run at once (1 if it cannot tell). PROVIDED.
pub fn default_threads() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

// TODO(you) TODO-1: cols_per_thread (2 lines). How many columns does each thread get when
//   `width` columns are shared over `threads` threads? ROUND UP, so that no column is
//   left over:   (320, 4) -> 80    (320, 7) -> 46    (320, 1000) -> 1    (320, 1) -> 320
//   `threads == 0` counts as 1:   (320, 0) -> 320.
//   Seven groups of 46 columns would be 322 columns: the last group is SHORTER (44). That is
//   fine: `chunks_mut` makes the last piece short by itself (TODO-3).
//
// HOW TO APPROACH IT: r9_1 (the `div_ceil`). First the three cases on paper.
// HINT 1 (only read if stuck): 320 / 7 in integers is 45: one column short per thread.
// HINT 2: `usize::div_ceil`. And what must `threads` be to avoid dividing by 0?
// HINT 3: `width.div_ceil(threads.max(1))`
/// How many columns each thread draws (rounded up; 0 threads counts as 1).
pub fn cols_per_thread(_width: usize, _threads: usize) -> usize {
    todo!("TODO-1 cols_per_thread")
}

// TODO(you) TODO-2: transpose_into (~4 lines). `columns` is column-major (pixel (x, y) is
//   `columns[x * HEIGHT + y]`); write the same picture, row-major, into `pixels` (pixel (x, y)
//   is `pixels[y * WIDTH + x]`). Both hold WIDTH * HEIGHT numbers.
//     columns[1 * 200 + 0] (x = 1, y = 0)  ->  pixels[0 * 320 + 1]
//
// HOW TO APPROACH IT: two nested `for` loops are fine. Check on paper where (x = 2, y = 1)
//   lives on each side. Then `cargo test --test parallel transpose`.
// HINT 1 (only read if stuck): the outer loop can walk the columns as slices:
//        `columns.chunks_exact(HEIGHT).enumerate()` gives `(x, column)`.
// HINT 2: then `for (y, &c) in column.iter().enumerate()` gives `(y, colour)`.
// HINT 3: `pixels[y * WIDTH + x] = c;`  (Why is this loop slower per pixel than the
//        threads' work? It jumps 320 numbers between writes. r9_4 measures the cost.)
/// Copies a column-major picture into a row-major one.
pub fn transpose_into(_columns: &[u32], _pixels: &mut [u32]) {
    todo!("TODO-2 transpose_into")
}

/// Draws a frame on several threads. It owns the buffers it needs, so that no frame
/// allocates: `scratch` is the column-major picture, `zbuf` the depth of every column.
pub struct Renderer {
    threads: usize,
    scratch: Vec<u32>,
    zbuf: Vec<f64>,
}

impl Renderer {
    /// A renderer that uses `threads` threads (at least 1). PROVIDED.
    pub fn new(threads: usize) -> Renderer {
        Renderer {
            threads: threads.max(1),
            scratch: vec![0; WIDTH * HEIGHT],
            zbuf: vec![f64::INFINITY; WIDTH],
        }
    }

    /// How many threads `render` uses.
    pub fn threads(&self) -> usize {
        self.threads
    }

    // TODO(you) TODO-3: render (~15 lines). Draw `scene` into the row-major `pixels`, on
    //   `self.threads` threads, and make EVERY pixel exactly what ONE thread would make.
    //   Each thread also adds the wall hits of its columns to `stats.wall_hits`.
    //
    //   (The guide, step 1, has two experiments on purpose with `Send` and `Sync` that you do
    //   in or near this function. Do them first.)
    //
    // HOW TO APPROACH IT, in this order (run `cargo test --test parallel` after each):
    //   1. `let per = cols_per_thread(WIDTH, self.threads);` Make it work with ONE call of
    //      `render_columns(scene, 0, &mut self.scratch, &mut self.zbuf)` and your
    //      `transpose_into` (no threads yet: `parallel_matches_single` passes for 1 thread
    //      only, but `single_thread_matches_the_old_path` already checks your pipeline).
    //   2. open a `std::thread::scope` (r9_1).
    //   3. walk `self.scratch.chunks_mut(per * HEIGHT)` and `self.zbuf.chunks_mut(per)`
    //      TOGETHER (`zip`, r7_1) with their index (`enumerate`). Piece `i` of the first is
    //      exactly the pixels of the columns of piece `i` of the second.
    //   4. spawn ONE thread per pair. Its closure calls `render_columns` with the first
    //      column `i * per` (NOT "the sum of the earlier lengths": the last group is
    //      shorter) and adds the returned hits to `stats.wall_hits` (r9_3).
    //   5. after the scope: `transpose_into(&self.scratch, pixels)`.
    // HINT 1 (only read if stuck): `scene` and `stats` are references, which are `Copy`: a
    //        `move` closure copies them. `cols` and `z` (the two pieces) move in. `i` and
    //        `per` are plain numbers: copied.
    // HINT 2: you must write `self.scratch` and `self.zbuf` as two separate FIELDS in the
    //        same method (not via a `&mut self` helper method), or the borrow checker sees
    //        two `&mut self` at once (the same field-by-field rule as R8's `retain_mut`).
    // HINT 3: the shape is
    //        thread::scope(|s| {
    //            for (i, (cols, z)) in self.scratch.chunks_mut(..).zip(self.zbuf.chunks_mut(..)).enumerate() {
    //                s.spawn(move || { let hits = render_columns(scene, i * per, cols, z); ... });
    //            }
    //        });
    //        `stats.wall_hits.fetch_add(hits, Ordering::Relaxed)`: Relaxed is enough, it is an
    //        independent counter, and the scope's join makes the total visible afterwards.
    //   And think (a comment of 2 lines): why does this NOT need a Mutex around the pixels?
    /// Draws one frame of `scene` into `pixels` on all the threads, and counts the wall hits.
    pub fn render(&mut self, _scene: &Scene<'_>, _pixels: &mut [u32], _stats: &Stats) {
        todo!("TODO-3 render")
    }
}

// =====================================================================================
//  BLOCK C: lessons/stats.rs   (a NEW file: copy everything below down to BLOCK D)
// =====================================================================================
//! Numbers that several threads share: the counters of the renderer, and the reporter
//! thread that prints them once a second.

use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// The statistics. Every field can be changed through a shared `&Stats`: the counters
/// are atomics, the list of times sits behind a `Mutex` (r9_3). That makes `Stats` `Sync`.
#[derive(Debug, Default)]
pub struct Stats {
    /// Frames drawn since the last report.
    pub frames: AtomicU64,
    /// Walls hit by rays since the last report (added by the render threads).
    pub wall_hits: AtomicU64,
    /// The time of each frame since the last report.
    pub render_times: Mutex<Vec<Duration>>,
}

/// What one second of the game looked like: numbers read (and reset) by `take_report`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    /// Frames drawn.
    pub frames: u64,
    /// Walls hit.
    pub wall_hits: u64,
    /// The mean time of a frame (`Duration::ZERO` if there was none).
    pub avg_render: Duration,
}

impl Stats {
    // TODO(you) TODO-4 (part 1): record_frame (~3 lines). One more frame took `render_time`:
    //   add 1 to `frames`, push `render_time` onto `render_times`.
    //
    // HOW TO APPROACH IT: r9_3: an atomic for the counter, the Mutex for the list.
    // HINT 1 (only read if stuck): `fetch_add(1, Ordering::Relaxed)`.
    // HINT 2: `self.render_times.lock().unwrap().push(render_time);`. The guard is a
    //        temporary: the lock is released at the `;` (Drop, r0_4).
    // HINT 3: `use std::sync::atomic::Ordering;` at the top.
    /// Counts one frame and remembers how long it took.
    pub fn record_frame(&self, _render_time: Duration) {
        todo!("TODO-4 record_frame")
    }

    // TODO(you) TODO-4 (part 2): take_report (~8 lines). READ the numbers and START OVER:
    //   the report holds `frames`, `wall_hits` and the mean of `render_times`; afterwards
    //   all three are empty again (0, 0, and a cleared list).
    //   Mean = the sum of the times divided by how many there are; no frames: Duration::ZERO.
    //
    // HOW TO APPROACH IT: `swap(0, ..)` reads AND resets a counter in one step. Why is
    //   `load` followed by `store(0)` wrong? (A frame counted in between would be lost:
    //   write the sentence in a comment.) Then lock the list, compute the mean, `clear()`.
    // HINT 1 (only read if stuck): `let frames = self.frames.swap(0, Ordering::Relaxed);`
    //        (the same for `wall_hits`).
    // HINT 2: `let mut times = self.render_times.lock().unwrap();` then
    //        `times.iter().sum::<Duration>()` and `times.clear()`. Keep the lock short.
    // HINT 3: dividing a Duration: `total / times.len() as u32` (a Duration divides by a
    //        `u32`). Check `times.is_empty()` first: no division by zero.
    /// Reads the counters and the times, and resets them for the next second.
    pub fn take_report(&self) -> Report {
        todo!("TODO-4 take_report")
    }
}

/// The text of one report line, e.g. `fps 60 | wall hits/s 19200 | render 0.84 ms | 8 threads`.
/// PROVIDED. (`fps` is the frames of the report: it is taken once a second.)
pub fn format_report(report: &Report, threads: usize) -> String {
    format!(
        "fps {} | wall hits/s {} | render {:.2} ms | {} threads",
        report.frames,
        report.wall_hits,
        report.avg_render.as_secs_f64() * 1000.0,
        threads
    )
}

// TODO(you) TODO-5: spawn_reporter (~15 lines). Starts a thread that, once a second, takes a
//   report of `stats` and prints `format_report(&report, threads)` with `println!`. It stops
//   (soon) when `stop` becomes true. Returns the thread's handle, so that main can `join` it.
//     - the thread must notice `stop` within ~100 ms, NOT after a whole second: sleep in
//       steps of 100 ms (ten steps = one second) and check `stop` after each step;
//     - when `stop` is true it leaves its loop and ends (no last print needed).
//
//   FIRST, on purpose (r9_3, mistake 3): write the signature with `stats: &Stats` and
//   `thread::spawn(move || ...)`. Expected: error[E0521]: borrowed data escapes outside of
//   function, "`stats` escapes the function body here", "argument requires that `'1` must
//   outlive `'static`". Write 2 lines in a comment: why can `thread::scope` (TODO-3) borrow
//   `stats`, but this thread cannot? Then use the real signature (`Arc<Stats>`).
//
// HOW TO APPROACH IT: first only `thread::spawn(move || { ... })` with a `loop` that
//   sleeps 100 ms and breaks when `stop` is true, and run `cargo test --test stats
//   reporter_stops`. Then the once-a-second print.
// HINT 1 (only read if stuck): `loop { for _ in 0..10 { if stop.load(Ordering::SeqCst) { return; }
//        thread::sleep(Duration::from_millis(100)); } ...print... }`: `return` leaves the
//        closure, which ends the thread.
// HINT 2: the two parameters are `Arc`s: the closure takes them with `move`. The caller keeps
//        its own clones (`Arc::clone(&stats)`, BLOCK D).
// HINT 3: `let report = stats.take_report();` works on an `Arc<Stats>` directly (auto-deref).
//        `println!("{}", format_report(&report, threads));`
/// Starts the reporter thread: one stats line per second until `stop` is set.
pub fn spawn_reporter(
    _stats: Arc<Stats>,
    _stop: Arc<AtomicBool>,
    _threads: usize,
) -> JoinHandle<()> {
    todo!("TODO-5 spawn_reporter")
}

// =====================================================================================
//  BLOCK D: game.rs, cli.rs, lib.rs, main.rs   (what changes; no TODO)
// =====================================================================================
//
//  lessons/lib.rs: add one line
//          pub mod stats;
//
//  lessons/cli.rs: add (PROVIDED), with `use crate::render::parallel::default_threads;`
//
//          /// The thread count from `RAYCAST_THREADS` (`value` is the variable's text):
//          /// `Some("4")` is 4; nothing, text that is not a number, or 0 give `default_threads()`.
//          pub fn threads_from_env(value: Option<&str>) -> usize {
//              value
//                  .and_then(|v| v.trim().parse::<usize>().ok())
//                  .filter(|&n| n > 0)
//                  .unwrap_or_else(default_threads)
//          }
//
//  lessons/game.rs: add to the `use` lines
//
//          use crate::render::Scene;
//          use crate::render::parallel::Renderer;
//          use crate::stats::Stats;
//
//  PROVIDED: a new method in `impl Game` (it gathers what the render threads read):
//
//          /// Everything a render thread needs, as one `Sync` value.
//          pub fn scene(&self) -> Scene<'_> {
//              Scene {
//                  map: &self.map,
//                  player: &self.player,
//                  resources: &self.resources,
//                  draws: sprite_draws(&self.entities, self.player.pos()),
//              }
//          }
//
//  CHANGED: `Game::draw` gets two more parameters, and in first-person mode the four R8
//  lines (the zbuf, `render_3d`, `sprite_draws`, `draw_sprites`) become ONE:
//
//          pub fn draw(&self, renderer: &mut Renderer, pixels: &mut [u32], stats: &Stats) {
//              match self.view {
//                  ViewMode::FirstPerson => {
//                      renderer.render(&self.scene(), pixels, stats);
//                      if self.show_minimap { draw_minimap(pixels, &self.map, &self.player); }
//                  }
//                  ViewMode::TopDown => { /* exactly as before */ }
//              }
//          }
//
//  (Keep your own R8 lines for TopDown. `render_3d` and `draw_sprites` stay in their files:
//  the tests use them as the reference. They are `pub`, so there is no dead-code warning.)
//
//  lessons/main.rs, in `run`:
//
//    (a) add the `use` lines
//          use raycast::cli::threads_from_env;
//          use raycast::render::parallel::Renderer;
//          use raycast::stats::{Stats, spawn_reporter};
//          use std::sync::Arc;
//          use std::sync::atomic::{AtomicBool, Ordering};
//          use std::time::Instant;
//
//    (b) BEFORE the loop (after `Game::new` and the census print):
//          let threads = threads_from_env(std::env::var("RAYCAST_THREADS").ok().as_deref());
//          let mut renderer = Renderer::new(threads);
//          let stats = Arc::new(Stats::default());
//          let stop = Arc::new(AtomicBool::new(false));
//          let reporter = spawn_reporter(Arc::clone(&stats), Arc::clone(&stop), renderer.threads());
//
//    (c) In the loop, the call of `game.draw` becomes
//          let started = Instant::now();
//          game.draw(&mut renderer, &mut pixels, &stats);
//          stats.record_frame(started.elapsed());
//        (`&stats` is a `&Arc<Stats>`; Rust turns it into the `&Stats` that `draw` wants.)
//
//    (d) AFTER the loop, before `Ok(())`: stop the reporter and wait for it
//          stop.store(true, Ordering::SeqCst);
//          reporter.join().expect("the reporter thread panicked");
//        Without the join, Escape would still quit (the process ends), but a thread that is
//        never joined is a thread you do not control: this is the clean way.
//
//    Until TODO-3 and TODO-5 exist, `cargo run` panics with "not yet implemented": the
//    stubs. After them the console prints a stats line once a second.
