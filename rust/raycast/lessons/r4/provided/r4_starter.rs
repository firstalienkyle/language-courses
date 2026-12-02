// =====================================================================================
//  R4 STARTER CODE: copy this into lessons/main.rs (the R4 guide, step 1, says where)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It is a block of code
//  for you to paste into main.rs, BELOW your R3 code (Map, draw_map, blocked, ...) and
//  ABOVE `fn main`. Then step 2 of the guide changes your R3 code to fit (Player and
//  Map use Vec2 now): that part is yours, and the compiler lists every place.
//
//  What is finished and what is yours:
//    finished:  the render constants, Vec2 (struct, `new`, `perp`), Side, Hit, ViewMode,
//               KeyEdge, shade, and the model test `ray_east_hits_wall`
//    yours:     TODO-1 Vec2: from_angle, length, and the four operators
//               TODO-2 Player::dir, Player::plane (here) and turn / update (in YOUR code)
//               TODO-3 Map::get (here) and Map::tile (in YOUR code)
//               TODO-4 cast_ray         TODO-5 column_span       TODO-6 render_3d
//               TODO-7 four tests of your own in `mod dda_tests`, at the end
//
//  Every stub body is todo!("TODO-n"): the code builds, and the tests fail with "not
//  yet implemented" until you write the bodies.
//
//  Add this line at the TOP of main.rs (next to your other `use` lines):
//
//      use std::ops::{Add, AddAssign, Mul, Sub};
//
//  ---- start of the block to paste ------------------------------------------------

// ---- Render tuning -------------------------------------------------------------------
const FOV_PLANE: f64 = 0.66; // length of the camera plane: about a 66 degree field of view
const MAX_RAY_DIST: f64 = 64.0; // a ray that goes further than this (in units) gives up
const CEILING_COLOR: u32 = 0x383850;
const GROUND_COLOR: u32 = 0x505050;
const Y_SIDE_SHADE: f64 = 0.7; // walls hit on a horizontal grid line are drawn darker

// ---- Vec2: a 2D vector of f64 ---------------------------------------------------------
// Copy, because two f64s are cheap to copy and the operators take `self` by value (r4_2).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    // Provided. `const fn`: can also be used to build constants. Same as a struct literal.
    const fn new(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    // Provided: the vector turned 90 degrees CLOCKWISE ON SCREEN (y points down): (1, 0)
    // becomes (0, 1). The same trick as "the player's right" in R2's walk.
    fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }

    // TODO(you) TODO-1 (part 1): from_angle and length (~2 lines).
    //
    //   from_angle(a): the UNIT vector pointing at angle a (radians; 0 = right, y down):
    //                  (cos a, sin a). It replaces R2's `direction` function.
    //   length(self):  the length of the vector: sqrt(x * x + y * y).
    //
    // HOW TO APPROACH IT: r4_1, section 1. Each is one line.
    // HINT 1 (only read if stuck): the maths functions are METHODS of f64: a.cos().
    // HINT 2: Vec2::new(angle.cos(), angle.sin())
    // HINT 3: (self.x * self.x + self.y * self.y).sqrt()   or   self.x.hypot(self.y)
    fn from_angle(_angle: f64) -> Vec2 {
        todo!("TODO-1 from_angle")
    }

    fn length(self) -> f64 {
        todo!("TODO-1 length")
    }
}

// TODO(you) TODO-1 (part 2): the four operators (~16 lines). The shapes are given; write
//   the bodies. `a + b` adds x and y separately. `v * k` multiplies both parts by the
//   number k (right side is an f64: there is NO `k * v`). `a += b` changes `a` in place.
//
// HOW TO APPROACH IT: r4_2 has all four shapes (Meters: Add, Sub, Mul<f64>; Money:
//   AddAssign). The output of every operator here is a Vec2.
// HINT 1 (only read if stuck): Add and Sub: build a new Vec2 from the two sums / differences.
// HINT 2: fn mul(self, k: f64) -> Vec2 { Vec2::new(self.x * k, self.y * k) }
// HINT 3: AddAssign takes &mut self and returns nothing:  self.x += rhs.x;  and the same for y.
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, _rhs: Vec2) -> Vec2 {
        todo!("TODO-1 add")
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, _rhs: Vec2) -> Vec2 {
        todo!("TODO-1 sub")
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, _k: f64) -> Vec2 {
        todo!("TODO-1 mul")
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, _rhs: Vec2) {
        todo!("TODO-1 add_assign")
    }
}

// ---- The camera: derived from the player's angle -------------------------------------
// (This is a SECOND `impl Player` block. A type may have as many as you like. Or move
// the two methods into your existing block: same thing.)
impl Player {
    // TODO(you) TODO-2 (part 1): dir and plane (~2 lines).
    //
    //   dir():   the unit vector the player faces:  Vec2::from_angle(self.angle).
    //   plane(): the CAMERA PLANE: a vector at 90 degrees to dir, of length FOV_PLANE.
    //            Ray number i of the screen goes along  dir + plane * camera_x,  with
    //            camera_x from -1 (left edge) to +1 (right edge). The longer the plane,
    //            the wider the field of view.
    //
    // HINT 1 (only read if stuck): you wrote `perp` in your head in R2 ("the player's right").
    //        It is provided on Vec2.
    // HINT 2: self.dir().perp() * FOV_PLANE
    fn dir(&self) -> Vec2 {
        todo!("TODO-2 dir")
    }

    fn plane(&self) -> Vec2 {
        todo!("TODO-2 plane")
    }
}

// ---- Option: a map lookup that can say "outside" --------------------------------------
impl Map {
    // TODO(you) TODO-3 (part 1): get (~6 lines).
    //
    //   The tile at column x, row y, or None when (x, y) is outside the map (negative,
    //   x >= width, y >= height). It is YOUR R3 `tile`, but instead of returning a stone
    //   wall for the outside, it returns None. Never panics.
    //
    // HOW TO APPROACH IT: copy the body of your R3 `tile`. The early `return` of the stone
    //   wall becomes `return None`. The last line becomes `Some(...)`.
    // HINT 1 (only read if stuck): r4_3 `byte_at`. The sign check on the i32s comes BEFORE
    //        any `as usize`, exactly as in R3 (and as in `byte_at`).
    // HINT 2: if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height { return None; }
    // HINT 3: Some(self.at(y as usize * self.width + x as usize))
    //
    //   TODO-3 (part 2) is in YOUR code: `tile` becomes ONE line on top of `get`:
    //   the tile, or Tile::Wall(WallKind::Stone) when `get` says None (`unwrap_or`).
    fn get(&self, _x: i32, _y: i32) -> Option<Tile> {
        todo!("TODO-3 get")
    }
}

// ---- Rays ----------------------------------------------------------------------------
// Which kind of grid line did the ray cross LAST, on the way to the wall?
//   Side::X  a VERTICAL line (x = a whole number): it hit an east or west face
//   Side::Y  a HORIZONTAL line (y = a whole number): it hit a north or south face
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    X,
    Y,
}

// What a ray found.
//   dist    the PERPENDICULAR distance to the wall, in units of the ray's own length |dir|:
//           the hit point is  origin + dir * dist.  (A ray of length 2 reports half the
//           distance of a ray of length 1 to the same wall.)
//   side    see Side
//   map_x, map_y   the tile that was hit
//   wall_x  where along the face the ray landed, in [0, 1): the fractional part of the
//           hit's y for Side::X, of the hit's x for Side::Y. (R7 uses it for textures.)
//   kind    the kind of the wall that was hit
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hit {
    dist: f64,
    side: Side,
    map_x: i32,
    map_y: i32,
    wall_x: f64,
    kind: WallKind,
}

// TODO(you) TODO-4: cast_ray (~30 lines). THE HEART OF THE STEP.
//
//   Shoots one ray from `origin` in direction `dir` (NOT necessarily a unit vector) and
//   returns the first wall it meets, with the numbers in `Hit`'s comment above.
//   Returns None when the ray reaches the outside of the map (map.get gives None) or when
//   its distance passes MAX_RAY_DIST.
//
//   This is the DDA of C M5-M7 (and asm A6). If you do not remember it, redo it ON PAPER
//   first with origin (1.5, 1.5), dir (1, 0.5) on the 5 x 5 map of TODO-7's second test.
//   Only the NEW things are Rust:
//     - positions are Vec2 (origin.x, dir.y, ...), cells are i32
//     - `map.get(x, y)` returns an OPTION: you must `match` it
//     - dir.x == 0.0 gives 1.0 / dir.x == inf: that is fine for f64 (r4_1), and means
//       "this ray never reaches the next vertical line"
//     - the answer is an Option<Hit>
//
// HOW TO APPROACH IT, in this order (run `cargo test ::ray_` after each stage):
//   1. cell = origin.x.floor() as i32, origin.y.floor() as i32.
//   2. delta_x = distance along the ray between two vertical lines = |1 / dir.x|,
//      delta_y likewise. (inf when the component is 0.)
//   3. per axis: step (+1 or -1) and the first side_dist (distance along the ray to the
//      FIRST grid line in that direction).
//   4. a `loop`: step along the axis with the smaller side_dist, add its delta to its
//      side_dist, remember the side. Look at the new cell with `match map.get(..)`:
//        None -> return None      Some(Tile::Floor) -> keep looping
//        Some(Tile::Wall(kind)) -> compute dist and wall_x, return Some(Hit { .. })
//      and return None if the distance went over MAX_RAY_DIST.
// HINT 1 (only read if stuck): dist is  side_dist - delta  of the axis you JUST stepped on
//        (the side_dist already moved on to the NEXT line, so take one delta back). This is
//        the PERPENDICULAR distance: no sqrt, no cos, no fisheye.
// HINT 2: the guard for a zero component:
//        let delta_x = if dir.x == 0.0 { f64::INFINITY } else { (1.0 / dir.x).abs() };
//        and the first side_dist for step +1 is (cell_x as f64 + 1.0 - origin.x) * delta_x,
//        for step -1 it is (origin.x - cell_x as f64) * delta_x. Careful: 0.0 * inf is NaN
//        (r4_1), and a ray with dir.x == 0 that starts exactly ON a vertical grid line
//        (origin.x = 2.0) can produce it. So when dir.x == 0, set side_dist_x to
//        f64::INFINITY directly, and the same for y.
// HINT 3: wall_x: the hit point's coordinate ALONG the face is  origin.y + dist * dir.y
//        for Side::X, and  origin.x + dist * dir.x  for Side::Y. Subtract its own floor()
//        to keep the fraction. Choose the axis with `<`: `if side_dist_x < side_dist_y`.
fn cast_ray(_map: &Map, _origin: Vec2, _dir: Vec2) -> Option<Hit> {
    todo!("TODO-4")
}

// TODO(you) TODO-5: column_span (~5 lines).
//
//   For a wall at perpendicular distance `dist`, which pixel rows of the screen does its
//   slice cover? Returns (top, bottom): rows top..bottom (bottom NOT included), centred on
//   the middle row of the screen, never outside 0..=HEIGHT.
//     slice height h = HEIGHT / dist    top = (HEIGHT - h) / 2     bottom = (HEIGHT + h) / 2
//     dist 1.0 -> (0, 200)   dist 2.0 -> (50, 150)   dist 4.0 -> (75, 125)
//   Extremes must work: dist 0.0 (h = inf) -> (0, 200); dist inf (h = 0) -> (100, 100).
//
// HOW TO APPROACH IT: do the maths in f64, CLAMP to 0.0..=HEIGHT as f64 in f64, and only
//   THEN cast with `as usize`. (Casting first and clamping later would put a huge number
//   into an integer, r1_2.)
// HINT 1 (only read if stuck): f64 has .max(a) and .min(b) (r4_1), and inf is an ordinary
//        number to them.
// HINT 2: let h = HEIGHT as f64 / dist;   let top = ((HEIGHT as f64 - h) / 2.0).max(0.0);
// HINT 3: the bottom is the same with + and .min(HEIGHT as f64); the result is
//        (top as usize, bottom as usize).
fn column_span(_dist: f64) -> (usize, usize) {
    todo!("TODO-5")
}

// Provided: scale the red, green and blue parts of a colour by `factor` (0.0 = black,
// 1.0 = unchanged). Each part is cut to a whole number (r1_2): 0x80 * 0.7 = 89.6 -> 89.
fn shade(color: u32, factor: f64) -> u32 {
    let r = (((color >> 16) & 0xFF) as f64 * factor) as u32;
    let g = (((color >> 8) & 0xFF) as f64 * factor) as u32;
    let b = ((color & 0xFF) as f64 * factor) as u32;
    (r << 16) | (g << 8) | b
}

// TODO(you) TODO-6: render_3d (~20 lines).
//
//   Draws the first-person view of `map` as seen by `player` into `pixels`:
//     1. rows 0..HEIGHT/2 in CEILING_COLOR, rows HEIGHT/2..HEIGHT in GROUND_COLOR
//     2. for EVERY screen column x (0..WIDTH): one ray.
//          camera_x = 2 * x / WIDTH - 1          (-1 at the left edge, 0 in the middle)
//          ray      = player.dir() + player.plane() * camera_x
//          cast_ray(map, player.pos, ray)
//        `Some(hit)`: colour = hit.kind.color(), shaded by Y_SIDE_SHADE when hit.side is
//        Side::Y; (top, bottom) = column_span(hit.dist); write the colour into rows
//        top..bottom of column x.
//        `None`: leave the column as it is (ceiling and ground only).
//
// HOW TO APPROACH IT: first only step 1 (a flat two-colour picture), then the loop with a
//   fixed grey column, then the real colours. Run `cargo run` (after the main changes of
//   guide step 8) and look.
// HINT 1 (only read if stuck): fill_rect (R1) does the two background halves in two calls.
// HINT 2: let camera_x = 2.0 * x as f64 / WIDTH as f64 - 1.0;
// HINT 3: `if let Some(hit) = cast_ray(map, player.pos, ray) { ... }`; inside, a `for y in
//        top..bottom { pixels[y * WIDTH + x] = color; }`; the colour is
//        let color = if hit.side == Side::Y { shade(base, Y_SIDE_SHADE) } else { base };
fn render_3d(_pixels: &mut [u32], _map: &Map, _player: &Player) {
    todo!("TODO-6")
}

// ---- Which view are we in? M toggles. --------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    TopDown,
    FirstPerson,
}

// Provided: turns "the key is DOWN now" (true every frame while held) into "the key was
// JUST pressed" (true for one frame). Without it, holding M flips the view 60 times a second.
//   pressed(false) -> false     (key up)
//   pressed(true)  -> true      (it was up, now down: the edge)
//   pressed(true)  -> false     (still held)
#[derive(Debug, Default)]
struct KeyEdge {
    was_down: bool,
}

impl KeyEdge {
    fn pressed(&mut self, down: bool) -> bool {
        let edge = down && !self.was_down;
        self.was_down = down;
        edge
    }
}

// ---- Tests you write (TODO-7) ----------------------------------------------------------
// The model test is finished. Add your four tests in this module (the list is in the guide,
// step 9). Copy the model and change the map, the ray and the expected numbers. Run:
//     cargo test dda_tests
#[cfg(test)]
mod dda_tests {
    use super::*;

    // Floats: compare with a tolerance (r4_1), unless the value is exact.
    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    // A small map from text rows (same helper as in the tests/r4 files).
    fn test_map(rows: &[&str]) -> Map {
        let rows: Vec<&[u8]> = rows.iter().map(|r| r.as_bytes()).collect();
        Map::from_rows(&rows)
    }

    // THE MODEL. The player stands in the middle of tile (1, 1) of a 5 x 3 room and shoots
    // a ray EAST. The wall is tile (4, 1), whose west face is at x = 4: 4 - 1.5 = 2.5 away.
    #[test]
    fn ray_east_hits_wall() {
        let map = test_map(&["#####", "#P..#", "#####"]);
        // `cast_ray` returns an Option. `.expect(..)` is like unwrap with a message: fine
        // in a test, where None means the test should fail anyway.
        let hit = cast_ray(&map, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0))
            .expect("the ray should hit the east wall");
        assert!(close(hit.dist, 2.5), "dist = {}", hit.dist); // perpendicular distance
        assert_eq!(hit.side, Side::X); // it crossed a vertical grid line last
        assert_eq!((hit.map_x, hit.map_y), (4, 1)); // the tile it hit
        assert!(close(hit.wall_x, 0.5), "wall_x = {}", hit.wall_x); // middle of the face
        assert_eq!(hit.kind, WallKind::Stone);
    }

    // TODO(you) TODO-7: your four tests go here (guide, step 9).
}

//  ---- end of the block to paste --------------------------------------------------
//
//  The guide (step 8) says how `fn main` changes: a `ViewMode` that starts as
//  FirstPerson, a `KeyEdge` for Key::M, `render_3d` or `draw_map` + `draw_player`
//  depending on the mode, and Player::new(map.start(), 0.0) with the new Vec2.
