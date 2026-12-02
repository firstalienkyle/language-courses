// =====================================================================================
//  R2 STARTER CODE: copy this into lessons/main.rs (the R2 guide, step 1, says where)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It is a block of code
//  for you to paste into main.rs, BELOW your R1 drawing functions (rgb, clear,
//  put_pixel, clip_span, fill_rect) and ABOVE `fn main`.
//
//  What is finished and what is yours:
//    finished:  the constants, Input, Player (the struct), held_keys, direction, draw_line
//    yours:     TODO-1 input_from_keys     TODO-2 impl Player (5 methods)
//               TODO-3 clamp_dt            TODO-4 draw_player      (TODO-5 is in main)
//
//  Every stub body is todo!("TODO-n"): the code builds, and the tests fail with
//  "not yet implemented" until you write the bodies.
//
//  These `use` lines go at the TOP of main.rs (next to your existing `use window::...`):
//
//      use std::f64::consts::TAU;
//      use std::time::{Duration, Instant};
//      use window::{Key, Window};
//
//  ---- start of the block to paste ------------------------------------------------

// ---- The room and the tuning numbers --------------------------------------------------
// World units: 1 unit = 16 pixels. The room is 20 x 12.5 units = 320 x 200 pixels.
const TILE: usize = 16; // pixels per world unit
const ROOM_W: f64 = 20.0; // room size in world units
const ROOM_H: f64 = 12.5;
const PLAYER_RADIUS: f64 = 0.2; // how close to a wall the player's centre may come
const MOVE_SPEED: f64 = 3.0; // units per second
const TURN_SPEED: f64 = 2.5; // radians per second
const SPRINT: f64 = 2.0; // speed multiplier while Space is held
const MAX_DT: f64 = 0.1; // seconds: longest frame time we believe
const PLAYER_COLOR: u32 = 0xFFFF00;
const DIR_COLOR: u32 = 0xFFFFFF;

// ---- What the player wants this frame: data, so we can test without a window ----------
// Each axis is -1.0, 0.0 or 1.0:  forward (+1 = ahead), strafe (+1 = to the right),
// turn (+1 = clockwise on screen, because y points DOWN).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Input {
    forward: f64,
    strafe: f64,
    turn: f64,
    sprint: bool,
}

// ---- The player: x, y in world units; angle in radians, 0 = facing right ---------------
#[derive(Debug)]
struct Player {
    x: f64,
    y: f64,
    angle: f64,
}

impl Player {
    // TODO(you) TODO-2: the five methods of the player. ~25 lines in all.
    //
    //   new           a struct literal. Field-init shorthand, r2_1.
    //   turn          add `radians` to angle, then bring angle back into 0 <= angle < TAU
    //                 with two `while` loops (r2_3 W2). TAU = a full turn = 2 * PI.
    //   walk          move `forward` units along the facing direction and `strafe`
    //                 units to the player's right. `direction(angle)` gives the unit
    //                 vector (cos, sin) of the facing direction.
    //   clamp_to_room keep x in PLAYER_RADIUS..=ROOM_W - PLAYER_RADIUS and y likewise.
    //   update        turn by input.turn * TURN_SPEED * dt; walk with the speed
    //                 MOVE_SPEED (times SPRINT if input.sprint) * dt; clamp.
    //
    // HOW TO APPROACH IT: do them in the order above; after each run its tests:
    //   cargo test player_new, cargo test turn, cargo test walk, cargo test clamp_to,
    //   cargo test update.
    //   For `walk`, draw on paper: the facing arrow (dx, dy) with y pointing DOWN, and
    //   the arrow to the player's RIGHT. Check your drawing against walk_follows_facing.
    // HINT 1 (only read if stuck): the right-hand side of the arrow (dx, dy) is the arrow
    //        (-dy, dx): turn it a quarter turn clockwise on screen.
    // HINT 2: x changes by  dx * forward - dy * strafe;  work out y the same way.
    // HINT 3: update: let speed = MOVE_SPEED * if input.sprint { SPRINT } else { 1.0 };
    //        then call self.turn(...), self.walk(...), self.clamp_to_room().
    //        (f64 has .clamp(min, max) like the integers did in R1.)
    fn new(_x: f64, _y: f64, _angle: f64) -> Player {
        todo!("TODO-2 new")
    }

    fn turn(&mut self, _radians: f64) {
        todo!("TODO-2 turn")
    }

    fn walk(&mut self, _forward: f64, _strafe: f64) {
        todo!("TODO-2 walk")
    }

    fn clamp_to_room(&mut self) {
        todo!("TODO-2 clamp_to_room")
    }

    fn update(&mut self, _input: Input, _dt: f64) {
        todo!("TODO-2 update")
    }
}

// ---- Provided: which keys are held right now? ----------------------------------------
fn held_keys(window: &Window) -> Vec<Key> {
    let mut keys = Vec::new();
    for key in Key::ALL {
        if window.key_down(key) {
            keys.push(key);
        }
    }
    keys
}

// ---- Provided: the unit vector of an angle (R4 explains the f64 methods) ---------------
fn direction(angle: f64) -> (f64, f64) {
    (angle.cos(), angle.sin())
}

// TODO(you) TODO-1: input_from_keys (~12 lines).
//
//   Turns the list of held keys into one Input.
//     W or Up     forward +1       S or Down   forward -1
//     D           strafe  +1       A           strafe  -1
//     Right       turn    +1       Left        turn    -1
//     Space       sprint = true
//   Opposite keys CANCEL (W and S together: forward 0.0). Every other key is ignored.
//
// HOW TO APPROACH IT: start from an Input with everything zero. Loop over the slice and
//   `match` each key to the field it changes (`+= 1.0` or `-= 1.0`). Adding and
//   subtracting is what makes opposite keys cancel without any extra code.
// HINT 1 (only read if stuck): r2_3's grade() is a match that returns a value; here each
//        arm is a STATEMENT that changes a field, and `_ => {}` ignores the rest.
// HINT 2: for key in keys { match key { Key::W | Key::Up => input.forward += 1.0, ... _ => {} } }
// HINT 3: `keys` is &[Key], so `key` is a &Key. Match on `*key`, or write the patterns
//        as `&Key::W`; the compiler accepts both.
fn input_from_keys(_keys: &[Key]) -> Input {
    todo!("TODO-1")
}

// TODO(you) TODO-3: clamp_dt (1 line).
//
//   The frame time in seconds, but never more than MAX_DT. After a pause (Ctrl-Z, a
//   Cmd-Tab, a breakpoint) `elapsed` may be 20 seconds, and the player would teleport
//   through the wall. 0.1 s is the longest frame we believe.
// HINT 1 (only read if stuck): Duration has .as_secs_f64() (r2_3).
// HINT 2: f64 has .min(other): the smaller of the two.
fn clamp_dt(_elapsed: Duration) -> f64 {
    todo!("TODO-3")
}

// ---- Provided: a line, Bresenham style. A READING exercise for `loop` + `break` --------
// Draws from (x0, y0) to (x1, y1), both ends included, using put_pixel (so any part off
// screen is skipped). Read it once: where is the `loop`, and which condition `break`s?
fn draw_line(pixels: &mut [u32], x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let (mut x, mut y) = (x0, y0);
    loop {
        put_pixel(pixels, x, y, color);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

// TODO(you) TODO-4: draw_player (~5 lines).
//
//   Draws the player seen from above: a 5 x 5 yellow body (PLAYER_COLOR) centred on the
//   player, and a white line (DIR_COLOR) from the centre 10 pixels in the facing
//   direction. World -> pixels: multiply by TILE (a usize: convert it with `as f64`),
//   then `as i32`.
//   NOTICE THE TYPES: `pixels` is &mut (we write into it), `player` is & (we only
//   read it). That is r2_2 in one function signature.
//
// HOW TO APPROACH IT: centre pixel first (cx, cy), then the line, then the body.
// HINT 1 (only read if stuck): draw the line FIRST so the body covers its start.
// HINT 2: let cx = (player.x * TILE as f64) as i32;   (and cy)
// HINT 3: the line's end is (cx + (dx * 10.0) as i32, cy + (dy * 10.0) as i32), with
//        (dx, dy) = direction(player.angle). The body is fill_rect(pixels, cx - 2, cy - 2, 5, 5, ...).
fn draw_player(_pixels: &mut [u32], _player: &Player) {
    todo!("TODO-4")
}

//  ---- end of the block to paste --------------------------------------------------
//
//  And in `fn main`, replace the R1 square loop with a loop like this (TODO-5, in the
//  guide, step 7). It is yours to write; here is only the skeleton of the idea:
//
//      let mut player = Player::new(ROOM_W / 2.0, ROOM_H / 2.0, 0.0);
//      let mut last = Instant::now();
//      loop {
//          // TODO(you) TODO-5: dt, keys, quit on Escape, update, clear, draw, frame
//      }
