// Integration tests for the parallel renderer (R9, TODO-1, TODO-2, TODO-3). Don't edit this file.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "parallel"
//     path = "tests/r9/parallel.rs"
//
// Run it:  cargo test --test parallel      Expected at the end: 11 passed.
//
// What they pin: the picture of N threads is BIT-FOR-BIT the picture of one thread, and
// that picture is the picture of your R8 code (`render_3d` + `draw_sprites`). So the
// refactor to columns changed nothing you can see.
//
// Which test needs which TODO:
//     cols_per_thread_cases                         TODO-1
//     transpose_round_trip, transpose_is_exact      TODO-2
//     single_thread_matches_the_old_path,
//     parallel_matches_single, sprite_across_boundary,
//     wall_hits_are_counted                         TODO-1, 2, 3 (and a working R8)
//     the others                                    nothing of R9 (they test the PROVIDED code,
//                                                   and need a working R8)
// Before the TODOs the tests above panic with "not yet implemented".

use raycast::cli::threads_from_env;
use raycast::draw::{HEIGHT, WIDTH};
use raycast::map::{Map, parse_map};
use raycast::player::Player;
use raycast::render::parallel::{Renderer, cols_per_thread, default_threads, transpose_into};
use raycast::render::sprites::{SpriteDraw, draw_sprites};
use raycast::render::{Scene, render_3d, render_columns};
use raycast::resources::Resources;
use raycast::stats::Stats;
use raycast::vec2::Vec2;
use std::sync::atomic::Ordering;

// ---- The fixed scene -------------------------------------------------------------------

// A closed room of 12 x 10 tiles, one brick pillar, one wooden pillar. The player stands
// at (5, 5) looking east. (The P is only there because parse_map wants a start tile.)
const GOLDEN_MAP: &str = "\
############
#..........#
#.......%..#
#..........#
#..........#
#....P.....#
#..........#
#.....=....#
#..........#
############";

fn golden_map() -> Map {
    parse_map(GOLDEN_MAP).unwrap()
}

fn golden_player() -> Player {
    Player::new(Vec2::new(5.0, 5.0), 0.0)
}

// The placeholder sprites, but with a wall atlas whose texels are all different (so a wrong
// column or a wrong texel shows up). Tile k is rows 4k..4k+4 of a 4 x 12 image.
fn golden_resources() -> Resources {
    let mut res = Resources::placeholder();
    let pixels: Vec<u32> = (0..48u32).map(|i| 0x101010 + i * 0x030507).collect();
    res.walls = raycast::texture::Image::new(4, 12, pixels);
    res
}

fn sprite(name: &'static str, x: f64, y: f64) -> SpriteDraw<'static> {
    let (dx, dy) = (x - 5.0, y - 5.0);
    SpriteDraw {
        pos: Vec2::new(x, y),
        dist_sq: dx * dx + dy * dy,
        texture: name,
    }
}

// Far to near, as sprite_draws would give them. With the camera at (5, 5) looking east:
//   "ghost" (8.0, 5.0)  is a name that is NOT loaded -> the MISSING checker. Centre column 160,
//                       size 67: covers columns 127..194 (it crosses two 7-thread borders).
//   "coin"  (7.0, 4.06) centre column 46, size 100: covers -4..96: crosses the borders at 46 and 92.
//   "guard" (6.5, 6.0)  centre column 322, size 133: half off the right edge.
fn golden_draws() -> Vec<SpriteDraw<'static>> {
    let mut draws = vec![
        sprite("ghost", 8.0, 5.0),
        sprite("coin", 7.0, 4.06),
        sprite("guard", 6.5, 6.0),
    ];
    draws.sort_by(|a, b| b.dist_sq.total_cmp(&a.dist_sq));
    draws
}

// The OLD way (your R8 code): render_3d, then draw_sprites, into a row-major buffer.
fn old_frame(map: &Map, player: &Player, res: &Resources, draws: &[SpriteDraw<'_>]) -> Vec<u32> {
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    let mut zbuf = vec![f64::INFINITY; WIDTH];
    render_3d(&mut pixels, &mut zbuf, map, player, &res.walls);
    draw_sprites(&mut pixels, &zbuf, draws, player, &res.sprites);
    pixels
}

// The first pixel that differs, as (x, y), for a readable failure message.
fn first_diff(a: &[u32], b: &[u32]) -> Option<(usize, usize)> {
    a.iter()
        .zip(b)
        .position(|(p, q)| p != q)
        .map(|i| (i % WIDTH, i / WIDTH))
}

fn render_with(threads: usize) -> (Vec<u32>, Stats) {
    let (map, player, res) = (golden_map(), golden_player(), golden_resources());
    let scene = Scene {
        map: &map,
        player: &player,
        resources: &res,
        draws: golden_draws(),
    };
    let stats = Stats::default();
    let mut renderer = Renderer::new(threads);
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    renderer.render(&scene, &mut pixels, &stats);
    (pixels, stats)
}

// ---- TODO-1 ----------------------------------------------------------------------------

#[test]
fn cols_per_thread_cases() {
    assert_eq!(cols_per_thread(320, 1), 320);
    assert_eq!(cols_per_thread(320, 4), 80);
    assert_eq!(cols_per_thread(320, 7), 46, "round UP: 320 / 7 = 45.7");
    assert_eq!(cols_per_thread(320, 8), 40);
    assert_eq!(cols_per_thread(320, 320), 1);
    assert_eq!(cols_per_thread(320, 1000), 1, "more threads than columns");
    assert_eq!(cols_per_thread(320, 0), 320, "0 threads counts as 1");
}

// ---- TODO-2 ----------------------------------------------------------------------------

#[test]
fn transpose_round_trip() {
    // columns[x * HEIGHT + y] holds a number that names its own place.
    let mut columns = vec![0u32; WIDTH * HEIGHT];
    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            columns[x * HEIGHT + y] = (x * 1000 + y) as u32;
        }
    }
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    transpose_into(&columns, &mut pixels);
    for (x, y) in [(0, 0), (319, 0), (0, 199), (319, 199), (123, 45)] {
        assert_eq!(
            pixels[y * WIDTH + x],
            (x * 1000 + y) as u32,
            "pixel ({x}, {y})"
        );
    }
}

#[test]
fn transpose_is_exact() {
    // Every pixel, not only five.
    let columns: Vec<u32> = (0..(WIDTH * HEIGHT) as u32).collect();
    let mut pixels = vec![u32::MAX; WIDTH * HEIGHT];
    transpose_into(&columns, &mut pixels);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            assert_eq!(
                pixels[y * WIDTH + x],
                columns[x * HEIGHT + y],
                "pixel ({x}, {y})"
            );
        }
    }
}

// ---- The provided pieces (they pass once R8 works) -------------------------------------

#[test]
fn columns_match_the_old_path() {
    // render_columns (PROVIDED) draws the same picture as your R8 render_3d + draw_sprites,
    // only column-major. Transpose by hand here (not with YOUR transpose_into).
    let (map, player, res) = (golden_map(), golden_player(), golden_resources());
    let old = old_frame(&map, &player, &res, &golden_draws());
    let scene = Scene {
        map: &map,
        player: &player,
        resources: &res,
        draws: golden_draws(),
    };
    let mut columns = vec![0u32; WIDTH * HEIGHT];
    let mut zbuf = vec![f64::INFINITY; WIDTH];
    let hits = render_columns(&scene, 0, &mut columns, &mut zbuf);
    let mut rows = vec![0u32; WIDTH * HEIGHT];
    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            rows[y * WIDTH + x] = columns[x * HEIGHT + y];
        }
    }
    if let Some((x, y)) = first_diff(&rows, &old) {
        panic!(
            "render_columns and the R8 path differ first at ({x}, {y}): is your R8 render_3d / draw_sprite exactly as the R7/R8 text says?"
        );
    }
    assert_eq!(hits, WIDTH as u64, "a closed room: every ray hits a wall");
}

#[test]
fn render_columns_subrange_matches_the_whole() {
    // 46 columns starting at column 46 = what the 2nd of 7 threads does.
    let (map, player, res) = (golden_map(), golden_player(), golden_resources());
    let scene = Scene {
        map: &map,
        player: &player,
        resources: &res,
        draws: golden_draws(),
    };
    let mut whole = vec![0u32; WIDTH * HEIGHT];
    render_columns(&scene, 0, &mut whole, &mut vec![0.0; WIDTH]);
    let mut part = vec![0u32; 46 * HEIGHT];
    render_columns(&scene, 46, &mut part, &mut vec![0.0; 46]);
    assert!(
        part == whole[46 * HEIGHT..92 * HEIGHT],
        "columns 46..92 differ"
    );
}

#[test]
fn threads_from_env_cases() {
    assert_eq!(threads_from_env(Some("4")), 4);
    assert_eq!(threads_from_env(Some("1")), 1);
    assert_eq!(threads_from_env(None), default_threads());
    assert_eq!(threads_from_env(Some("0")), default_threads());
    assert_eq!(threads_from_env(Some("lots")), default_threads());
    assert_eq!(threads_from_env(Some("-2")), default_threads());
    assert!(default_threads() >= 1);
    assert_eq!(Renderer::new(0).threads(), 1, "0 threads counts as 1");
}

#[test]
fn scene_can_cross_threads() {
    // Compile-time check: if this builds, `&Scene` may be shared with threads (Sync).
    // It stops building if someone puts a Box<dyn Entity> or an Rc into Scene (r9_2).
    fn assert_sync<T: Sync>() {}
    assert_sync::<Scene<'static>>();
}

// ---- TODO-3 (with TODO-1 and TODO-2) ---------------------------------------------------

#[test]
fn single_thread_matches_the_old_path() {
    let (map, player, res) = (golden_map(), golden_player(), golden_resources());
    let old = old_frame(&map, &player, &res, &golden_draws());
    let (one, _) = render_with(1);
    if let Some((x, y)) = first_diff(&one, &old) {
        panic!("Renderer::new(1) differs from the R8 picture first at ({x}, {y})");
    }
}

#[test]
fn parallel_matches_single() {
    let (single, _) = render_with(1);
    for threads in [2, 3, 4, 7, 8, 320, 1000] {
        let (many, _) = render_with(threads);
        if let Some((x, y)) = first_diff(&many, &single) {
            panic!("{threads} threads differ from 1 thread first at ({x}, {y})");
        }
    }
}

#[test]
fn sprite_across_boundary() {
    // The coin is centred on column 46 and is 100 wide: with 7 threads the border between
    // thread 0 (columns 0..46) and thread 1 (46..92) runs through its middle. No seam.
    let (single, _) = render_with(1);
    let (seven, _) = render_with(7);
    assert!(seven == single, "7 threads differ from 1 thread");
    let coin = 0x00FF00; // the placeholder coin picture: solid green
    assert_eq!(
        seven[100 * WIDTH + 45],
        coin,
        "pixel (45, 100): last column of thread 0"
    );
    assert_eq!(
        seven[100 * WIDTH + 46],
        coin,
        "pixel (46, 100): first column of thread 1"
    );
    assert_eq!(seven[100 * WIDTH + 91], coin, "pixel (91, 100)");
    assert_eq!(
        seven[100 * WIDTH + 92],
        coin,
        "pixel (92, 100): thread 2 starts"
    );
}

#[test]
fn wall_hits_are_counted() {
    // A closed room: 320 rays, 320 hits per frame, however many threads add them up.
    let (_, stats) = render_with(7);
    assert_eq!(stats.wall_hits.load(Ordering::SeqCst), WIDTH as u64);
    let (_, stats) = render_with(1);
    assert_eq!(stats.wall_hits.load(Ordering::SeqCst), WIDTH as u64);
    assert_eq!(
        stats.frames.load(Ordering::SeqCst),
        0,
        "render does not count frames: main does"
    );
}
