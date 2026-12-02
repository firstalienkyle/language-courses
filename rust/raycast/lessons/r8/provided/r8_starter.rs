// =====================================================================================
//  R8 STARTER CODE: new files and new pieces for your project (the R8 guide says when)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It holds the text of
//  six pieces. You copy each block into the file named in its title.
//
//      BLOCK A  ->  lessons/entity.rs          a NEW file                    (TODO-2, TODO-3)
//      BLOCK B  ->  lessons/render/sprites.rs  a NEW file                    (TODO-6, TODO-7)
//      BLOCK C  ->  lessons/resources.rs       REPLACES the R7 file          (TODO-4)
//      BLOCK D  ->  lessons/map.rs             goes INTO your existing file  (TODO-1)
//      BLOCK E  ->  lessons/render.rs          what changes (zbuf, `pub mod sprites;`)
//      BLOCK F  ->  game.rs, lib.rs, main.rs   what changes                  (TODO-5)
//
//  Everything else of R8 is YOUR existing code. Every stub body is todo!(): the code
//  builds, and the tests fail with "not yet implemented" until you write the bodies.
//
//  What is finished and what is yours:
//    finished:  the Entity trait, World, Shared, Action and the constants, Barrel::new /
//               Coin::new / Guard::new, SpawnKind, Spawn, Map::spawns, Resources (load and
//               placeholder), SPRITE_NAMES, TRANSPARENT, MISSING, SpriteDraw, Projected,
//               `project` (the camera maths), the Game plumbing and `draw`
//    yours:     TODO-1 spawn characters in parse_map                       (map.rs)
//               TODO-2 `impl Entity` for Barrel, Coin, Guard               (entity.rs)
//               TODO-3 spawn and census                                    (entity.rs)
//               TODO-4 load_sprites                                        (resources.rs)
//               TODO-5 Game::update: context passing                       (game.rs)
//               TODO-6 sprite_draws and sort_far_to_near                   (render/sprites.rs)
//               TODO-7 draw_sprite and draw_sprites                        (render/sprites.rs)
//               and the small zbuf change in render_3d                     (render.rs, BLOCK E)
//
//  The pieces use `#![deny(missing_docs)]` from R5: every public item has a `///`.
//
// =====================================================================================
//  BLOCK A: lessons/entity.rs   (a NEW file: copy everything below this line down to BLOCK B)
// =====================================================================================
//! Entities: the things that stand in the world and act (barrels, coins, guards).
//!
//! Every entity implements [`Entity`]. The game keeps them in one `Vec<Box<dyn Entity>>`
//! and gives each one a read-only [`World`] and a `&mut` [`Shared`] on every update
//! ("context passing": entities never hold references to the game or to each other).

use crate::map::{Map, Spawn, SpawnKind};
use crate::player::blocked;
use crate::vec2::Vec2;
use std::collections::HashMap;

/// A coin is picked up when the player is closer than this (map units).
pub const PICKUP_RADIUS: f64 = 0.5;
/// A guard raises the alarm when the player is closer than this.
pub const ALARM_RADIUS: f64 = 3.0;
/// A guard catches the player when closer than this.
pub const CATCH_RADIUS: f64 = 0.4;
/// How fast a guard walks while patrolling (map units per second).
pub const GUARD_PATROL_SPEED: f64 = 1.5;
/// How fast a guard walks while chasing the player.
pub const GUARD_CHASE_SPEED: f64 = 1.0;

/// What an entity can look at: the map and where the player is. Read-only.
#[derive(Clone, Copy)]
pub struct World<'a> {
    /// The level (for collision tests).
    pub map: &'a Map,
    /// The player's position.
    pub player_pos: Vec2,
}

/// The state that ALL entities share. The game owns it and lends it (`&mut`) to each
/// `update` call.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Shared {
    /// Some guard has seen the player: every guard chases now.
    pub alarm: bool,
    /// Coins collected so far.
    pub coins: u32,
    /// A guard caught the player. The game reads this and resets it.
    pub caught: bool,
}

/// What the game does with an entity after its update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Leave it in the list.
    Keep,
    /// Take it out of the list (a coin that was collected).
    Remove,
}

/// Something in the world: it has a position, a picture, and a behaviour.
pub trait Entity {
    /// Where it stands (the centre of its sprite), in map units.
    fn pos(&self) -> Vec2;
    /// The name of its picture: a key into `Resources::sprites`.
    fn sprite(&self) -> &str;
    /// `"barrel"`, `"coin"` or `"guard"`.
    fn kind_name(&self) -> &'static str;
    /// One step of its behaviour, `dt` seconds long.
    fn update(&mut self, world: &World<'_>, shared: &mut Shared, dt: f64) -> Action;
}

/// A barrel: stands still, forever.
#[derive(Debug, Clone, PartialEq)]
pub struct Barrel {
    pos: Vec2,
}

impl Barrel {
    /// A barrel standing at `pos`.
    pub fn new(pos: Vec2) -> Barrel {
        Barrel { pos }
    }
}

/// A coin: disappears when the player walks over it.
#[derive(Debug, Clone, PartialEq)]
pub struct Coin {
    pos: Vec2,
}

impl Coin {
    /// A coin lying at `pos`.
    pub fn new(pos: Vec2) -> Coin {
        Coin { pos }
    }
}

/// A guard: patrols back and forth along x; chases the player once the alarm is on.
#[derive(Debug, Clone, PartialEq)]
pub struct Guard {
    pos: Vec2,
    heading: f64, // +1.0 (east) or -1.0 (west)
}

impl Guard {
    /// A guard at `pos`, walking east first.
    pub fn new(pos: Vec2) -> Guard {
        Guard { pos, heading: 1.0 }
    }
}

// TODO(you) TODO-2: `impl Entity` for Barrel, Coin and Guard (~45 lines in all).
//
//   The `impl` lines are written; every method body is a todo!(). Replace them.
//   Do the three types in this order, running `cargo test --lib entity` after each.
//
//   Barrel: `pos()` returns its position; `sprite()` returns "barrel"; `kind_name()`
//     returns "barrel"; `update` changes nothing and returns Action::Keep.
//   Coin: the same for "coin". In `update`: if the player is closer than PICKUP_RADIUS
//     (strictly less), add 1 to `shared.coins` and return Action::Remove, else Keep.
//   Guard: the same for "guard". `update` has five steps, in this order:
//     1. `d` = player position minus its own, and its length `dist`.
//     2. if dist < ALARM_RADIUS: `shared.alarm = true`.
//     3. if dist < CATCH_RADIUS: `shared.caught = true`.
//     4. if `shared.alarm` (CHASE, also when the alarm came from ANOTHER guard):
//        step toward the player by GUARD_CHASE_SPEED * dt, in the direction of `d`;
//        move along x first, then along y, each only if the new place is not `blocked`.
//        (If dist is 0.0 do not move: you cannot divide by it.)
//        else (PATROL): try to move `heading * GUARD_PATROL_SPEED * dt` along x; if that
//        place is `blocked`, turn around (`heading = -heading`) and do not move this time.
//     5. return Action::Keep.
//   `blocked(map, x, y)` is the function you wrote in R3 for the player (it keeps a
//   radius of 0.2 from walls); the guard reuses it: `blocked(world.map, nx, self.pos.y)`.
//   The tests give exact numbers: a guard on "#g...#" patrols between x = 1.2 and 4.8.
//
//   FIRST, ON PURPOSE (guide, step 5): add to the trait a method
//         fn draw_with<T: Texture>(&self, t: &T);
//   and build. Expected: error[E0038]: the trait `Entity` is not dyn compatible. Read it,
//   then remove the line. (r8_1, mistake 4.)
//
// HOW TO APPROACH IT: Barrel is four one-liners. Coin adds one `if`. Guard is the real
//   work: write steps 1-3 first (the tests for alarm and catch pass), then PATROL, then
//   CHASE. Draw the "#g...#" corridor on paper and walk a guard along it for 3 steps.
// HINT 1 (only read if stuck): `(world.player_pos - self.pos).length()` (Vec2 operators
//        and `length`, R4). For `sprite()`: a string literal is `&'static str`, which
//        fits `&str`.
// HINT 2: chase direction: `let step = d * (GUARD_CHASE_SPEED * dt / dist);` then
//        x first: `if !blocked(world.map, self.pos.x + step.x, self.pos.y) { self.pos.x += step.x; }`
//        and the same for y with the NEW x.
// HINT 3: patrol: `let nx = self.pos.x + self.heading * GUARD_PATROL_SPEED * dt;`
//        `if blocked(world.map, nx, self.pos.y) { self.heading = -self.heading } else { self.pos.x = nx }`
impl Entity for Barrel {
    fn pos(&self) -> Vec2 {
        todo!("TODO-2 Barrel pos")
    }
    fn sprite(&self) -> &str {
        todo!("TODO-2 Barrel sprite")
    }
    fn kind_name(&self) -> &'static str {
        todo!("TODO-2 Barrel kind_name")
    }
    fn update(&mut self, _world: &World<'_>, _shared: &mut Shared, _dt: f64) -> Action {
        todo!("TODO-2 Barrel update")
    }
}

impl Entity for Coin {
    fn pos(&self) -> Vec2 {
        todo!("TODO-2 Coin pos")
    }
    fn sprite(&self) -> &str {
        todo!("TODO-2 Coin sprite")
    }
    fn kind_name(&self) -> &'static str {
        todo!("TODO-2 Coin kind_name")
    }
    fn update(&mut self, _world: &World<'_>, _shared: &mut Shared, _dt: f64) -> Action {
        todo!("TODO-2 Coin update")
    }
}

impl Entity for Guard {
    fn pos(&self) -> Vec2 {
        todo!("TODO-2 Guard pos")
    }
    fn sprite(&self) -> &str {
        todo!("TODO-2 Guard sprite")
    }
    fn kind_name(&self) -> &'static str {
        todo!("TODO-2 Guard kind_name")
    }
    fn update(&mut self, _world: &World<'_>, _shared: &mut Shared, _dt: f64) -> Action {
        todo!("TODO-2 Guard update")
    }
}

// TODO(you) TODO-3 (part 1): spawn (~8 lines). The factory: a Spawn from the map file
//   becomes the right entity, boxed.
//     Spawn { kind: SpawnKind::Coin, pos } -> a Box holding Coin::new(pos)
//
//   FIRST, ON PURPOSE (guide, step 6): in a scratch test write
//         let mut list: Vec<Coin> = Vec::new();   list.push(Barrel::new(p));
//   and read error[E0308] (`expected Coin, found Barrel`). Then, in a comment of 2-3
//   lines in `spawn`, say why `Vec<Box<dyn Entity>>` fixes it (r8_1).
//
// HOW TO APPROACH IT: a `match s.kind` with three arms. All arms must have the SAME type:
//   the return type, `Box<dyn Entity>`.
// HINT 1 (only read if stuck): box each arm: `Box::new(Coin::new(s.pos))`.
// HINT 2: if rustc says "expected `Box<dyn Entity>`, found `Coin`", you forgot the
//        `Box::new`: the `help:` line shows where. If it says the arms have different types,
//        give the function its return type on a `let`: `let e: Box<dyn Entity> = match ...`.
// HINT 3: Rust converts `Box<Coin>` to `Box<dyn Entity>` by itself at a place whose type
//        is known (a return, a `let` with a type): the "unsizing coercion" of r8_1.
/// Makes the entity that a map file asked for.
pub fn spawn(_s: &Spawn) -> Box<dyn Entity> {
    todo!("TODO-3 spawn")
}

// TODO(you) TODO-3 (part 2): census (~6 lines). How many of each kind?
//   `[barrel, coin, coin, guard]` -> {"barrel": 1, "coin": 2, "guard": 1}
//
// HOW TO APPROACH IT: a `HashMap::new()`, a `for e in entities`, and the `entry` way of
//   counting (r8_2, W1). The key is `e.kind_name()`.
// HINT 1 (only read if stuck): the key type is `&'static str`: no allocation needed.
// HINT 2: `*counts.entry(e.kind_name()).or_insert(0) += 1;`
/// How many entities of each kind there are (key: `kind_name()`).
pub fn census(_entities: &[Box<dyn Entity>]) -> HashMap<&'static str, usize> {
    todo!("TODO-3 census")
}

#[cfg(test)]
#[path = "../tests/r8/entity_tests.rs"]
mod entity_tests;
// =====================================================================================
//  BLOCK B: lessons/render/sprites.rs   (a NEW file: copy everything below down to BLOCK C)
// =====================================================================================
//! Drawing sprites: flat pictures that always face the camera, hidden behind walls.
//!
//! The steps: `sprite_draws` (what to draw, far to near) -> `project` (where on the
//! screen) -> `draw_sprite` (the pixels, column by column, against the depth buffer).

use crate::draw::{HEIGHT, WIDTH, clip_span};
use crate::entity::Entity;
use crate::player::Player;
use crate::texture::{Checker, Image, Texture, sample};
use crate::vec2::Vec2;
use std::collections::HashMap;

/// Texels of this colour (magenta) are see-through: the sprite's background.
pub const TRANSPARENT: u32 = 0xFF00FF;

/// The picture used when a sprite's name is not in `Resources::sprites`: a loud
/// yellow-black checker, so a missing file is obvious and nothing crashes.
pub const MISSING: Checker = Checker {
    size: 16,
    cell: 4,
    a: 0xFFFF00,
    b: 0x000000,
};

/// A sprite nearer than this (in front of the camera) is not drawn.
const MIN_DEPTH: f64 = 0.1;

/// One thing to draw: where it is, how far from the camera (SQUARED: no `sqrt` is needed
/// just to compare distances) and the name of its picture. The name BORROWS from the
/// entity (that is the `'a`, r7_3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteDraw<'a> {
    /// Position in the world.
    pub pos: Vec2,
    /// Squared distance to the camera.
    pub dist_sq: f64,
    /// The key into `Resources::sprites`.
    pub texture: &'a str,
}

// TODO(you) TODO-6 (part 1): sprite_draws (~6 lines). Entities in, draw list out, FAR TO NEAR.
//   One SpriteDraw per entity: its `pos()`, its squared distance to `camera`
//   (`dx * dx + dy * dy`), and its `sprite()`. Then sort the result with
//   `sort_far_to_near` (part 2).
//
// HOW TO APPROACH IT: `entities.iter().map(|e| ...).collect()` (r7_1) into a
//   `Vec<SpriteDraw<'a>>`, then `sort_far_to_near(&mut draws)` and return it.
// HINT 1 (only read if stuck): a closure that makes ONE SpriteDraw from `e`: `let p = e.pos();`
//        and `let d = p - camera;` (Vec2 operators), then `d.x * d.x + d.y * d.y`.
// HINT 2: `texture: e.sprite()`. Why does the result have lifetime `'a`? The `&str` points
//        into the entity, and the entities live in the slice `'a`. If rustc says
//        "lifetime may not live long enough", read the signature again (r7_3).
// HINT 3: `let mut draws: Vec<SpriteDraw<'a>> = ...collect();`
/// The draw list of all entities, sorted far to near (the painter's algorithm).
pub fn sprite_draws<'a>(
    _entities: &'a [Box<dyn Entity>],
    _camera: Vec2,
) -> Vec<SpriteDraw<'a>> {
    todo!("TODO-6 sprite_draws")
}

// TODO(you) TODO-6 (part 2): sort_far_to_near (~1 line). Biggest `dist_sq` first, IN PLACE.
//   Must not panic if some `dist_sq` is NaN: the NaN goes first (the test checks).
//
// HOW TO APPROACH IT: r8_2, W2. Far to near is DESCENDING.
// HINT 1 (only read if stuck): `sort_by` with a closure of two items `a` and `b`.
// HINT 2: descending: compare `b` with `a`, not `a` with `b`.
// HINT 3: `draws.sort_by(|a, b| b.dist_sq.total_cmp(&a.dist_sq));` Not `partial_cmp(..).unwrap()`.
/// Sorts the draw list far to near (so near sprites are painted over far ones).
pub fn sort_far_to_near(_draws: &mut [SpriteDraw<'_>]) {
    todo!("TODO-6 sort_far_to_near")
}

/// Where a sprite lands on the screen: its centre column, its size, and its depth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projected {
    /// The screen column of the sprite's centre.
    pub screen_x: i32,
    /// Width AND height of the sprite on screen, in pixels (it is a square).
    pub size: i32,
    /// Distance in front of the camera (compare it with the depth buffer).
    pub depth: f64,
}

/// Where does a point of the world appear on the screen? (PROVIDED, with the maths shown.)
///
/// It undoes the camera: `dir` is where the player looks, `plane` is the camera plane
/// (R4). A sprite at `rel` (relative to the player) is `ty` in FRONT of the camera and
/// `tx` to its RIGHT, found by solving `rel = dir * ty + plane * tx`; the inverse of the
/// 2x2 matrix [plane dir] does that. Returns `None` for a point behind the camera (or
/// nearer than 0.1, where the size would explode).
pub fn project(sprite_pos: Vec2, player: &Player) -> Option<Projected> {
    let rel = sprite_pos - player.pos();
    let (dir, plane) = (player.dir(), player.plane());
    // The determinant of [plane dir]; its inverse is applied by hand below.
    let inv_det = 1.0 / (plane.x * dir.y - dir.x * plane.y);
    let tx = inv_det * (dir.y * rel.x - dir.x * rel.y);
    let ty = inv_det * (-plane.y * rel.x + plane.x * rel.y);
    // `!(ty > ..)` (not `ty <= ..`) so that a NaN is rejected too.
    if !(ty > MIN_DEPTH) {
        return None;
    }
    // tx / ty runs from -1 (left edge of the screen) to +1 (right edge).
    let screen_x = (WIDTH as f64 / 2.0 * (1.0 + tx / ty)).round() as i32;
    // The same perspective as a wall: height = HEIGHT / distance.
    let size = (HEIGHT as f64 / ty).round() as i32;
    Some(Projected {
        screen_x,
        size,
        depth: ty,
    })
}

// TODO(you) TODO-7 (part 1): draw_sprite (~20 lines). Draws ONE sprite: a `size` x `size`
//   square of the texture, centred on column `p.screen_x` and on screen row 100.
//     left = screen_x - size / 2     top = 100 - size / 2    (HEIGHT / 2 - size / 2)
//   Column x (left <= x < left + size) and row y (top <= y < top + size) show the texel
//     u = (x - left) / size,  v = (y - top) / size      (as f64, in [0, 1))   -> `sample`
//   Rules:
//     - a COLUMN whose wall is nearer is hidden: skip it if `p.depth >= zbuf[x]`;
//     - a texel equal to TRANSPARENT is not drawn;
//     - the square may be half off the screen (or much bigger than it): only the visible
//       columns and rows are visited. Use `clip_span` (R1) on both ranges.
//   `<T: Texture>`: the same function draws an Image (a loaded sprite) and the MISSING
//   Checker (r7_2).
//     Example: Projected { screen_x: 160, size: 100, depth: 2.0 } covers columns 110..210
//     and rows 50..150.
//
// HOW TO APPROACH IT: in this order, running `cargo test --lib sprites` after each step:
//   1. `left`, `top`, and the two clipped ranges. Fill the visible square with a FIXED
//      colour (no texture yet).
//   2. skip the columns that are behind a wall (`zbuf`).
//   3. `sample` the texture and skip TRANSPARENT.
//   4. then the half off-screen cases (screen_x 0 and 320).
// HINT 1 (only read if stuck): `clip_span(left, p.size, WIDTH)` gives `(first, end)` as
//        `usize`, already safe to index, so `for x in first..end`. The rows the same with HEIGHT.
// HINT 2: keep `left` and `top` as `i32` for the `u`/`v` maths (they can be negative);
//        only the loop variables are `usize`.
// HINT 3: inside the loops, `let c = sample(tex, (x as i32 - left) as f64 / p.size as f64,
//        (y as i32 - top) as f64 / p.size as f64);` then
//        `if c != TRANSPARENT { pixels[y * WIDTH + x] = c; }`. The `zbuf` test belongs to the
//        OUTER (column) loop: one comparison per column, not per pixel.
/// Draws one sprite, column by column, skipping hidden columns and transparent texels.
pub fn draw_sprite<T: Texture>(_pixels: &mut [u32], _zbuf: &[f64], _p: Projected, _tex: &T) {
    todo!("TODO-7 draw_sprite")
}

// TODO(you) TODO-7 (part 2): draw_sprites (~10 lines). Draws a whole (already sorted) list,
//   in order: later draws paint over earlier ones.
//   For each draw: `project` its `pos` (skip it if None), look its `texture` name up in
//   `sprites` ONCE (not per pixel), and call `draw_sprite` with the Image, or with
//   `&MISSING` when the name is not in the map (no panic).
//
// HOW TO APPROACH IT: a `for d in draws`, a `let Some(p) = project(..) else { continue };`
//   (or a `match`), then a `match sprites.get(d.texture)` with two arms.
// HINT 1 (only read if stuck): `get` takes a `&str` although the keys are Strings (r8_2).
// HINT 2: the two arms call the SAME generic function with two different types
//        (`&Image` and `&Checker`): the compiler makes two copies of `draw_sprite`.
// HINT 3: `Some(img) => draw_sprite(pixels, zbuf, p, img),` and
//        `None => draw_sprite(pixels, zbuf, p, &MISSING),`
/// Draws all sprites of an already sorted list.
pub fn draw_sprites(
    _pixels: &mut [u32],
    _zbuf: &[f64],
    _draws: &[SpriteDraw<'_>],
    _player: &Player,
    _sprites: &HashMap<String, Image>,
) {
    todo!("TODO-7 draw_sprites")
}

#[cfg(test)]
#[path = "../../tests/r8/sprites_tests.rs"]
mod sprites_tests;
// =====================================================================================
//  BLOCK C: lessons/resources.rs   (REPLACES your R7 file: copy everything below down to BLOCK D)
// =====================================================================================
//! Everything the game loads from disk, loaded once, before the window opens.

use crate::error::GameError;
use crate::ppm::load_ppm;
use crate::texture::Image;
use std::collections::HashMap;
use std::path::Path;

/// Where `walls.ppm` and the `sprites` folder live: the `lessons/assets` folder.
pub const ASSETS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/lessons/assets");

/// The sprite pictures the game needs: `<name>.ppm` in `lessons/assets/sprites/`.
pub const SPRITE_NAMES: [&str; 3] = ["barrel", "coin", "guard"];

/// The loaded assets.
#[derive(Debug, Clone)]
pub struct Resources {
    /// The wall atlas: three 64 x 64 tiles stacked vertically (stone, brick, wood).
    pub walls: Image,
    /// The sprite pictures, by name (`"coin"`). Magenta texels are see-through.
    pub sprites: HashMap<String, Image>,
}

impl Resources {
    /// Loads `walls.ppm` and the sprites from `dir`. A problem comes back as
    /// `GameError::Texture` with the path of the file.
    pub fn load(dir: &Path) -> Result<Resources, GameError> {
        let path = dir.join("walls.ppm");
        let walls = load_ppm(&path).map_err(|source| GameError::Texture {
            path: path.display().to_string(),
            source,
        })?;
        let sprites = load_sprites(&dir.join("sprites"), &SPRITE_NAMES)?;
        Ok(Resources { walls, sprites })
    }

    /// Solid colours for tests: three wall tiles (0x111111, 0x222222, 0x333333) and
    /// three 4 x 4 sprites (barrel 0x8B4513, coin 0x00FF00, guard 0x0000FF). No file needed.
    pub fn placeholder() -> Resources {
        let mut pixels = Vec::new();
        for colour in [0x111111, 0x222222, 0x333333] {
            pixels.extend(std::iter::repeat_n(colour, 16));
        }
        let mut sprites = HashMap::new();
        for (name, colour) in [("barrel", 0x8B4513), ("coin", 0x00FF00), ("guard", 0x0000FF)] {
            sprites.insert(name.to_string(), Image::new(4, 4, vec![colour; 16]));
        }
        Resources {
            walls: Image::new(4, 12, pixels),
            sprites,
        }
    }
}

// TODO(you) TODO-4: load_sprites (~8 lines). Loads `<name>.ppm` from `dir` for every name.
//     load_sprites(".../sprites", &["coin"])  -> a map with ONE entry: "coin" -> its Image
//   A file that cannot be loaded gives `GameError::Texture { path, source }` with the full
//   path (the same as `Resources::load` does for walls.ppm), and the function stops at the
//   first problem.
//
// HOW TO APPROACH IT: a `HashMap::new()`; a `for name in names`; the path is
//   `dir.join(format!("{name}.ppm"))`; `load_ppm(&path)`; turn its error into a
//   GameError with `map_err` (look at `Resources::load` above: the same four lines);
//   `insert`; at the end `Ok(map)`.
// HINT 1 (only read if stuck): the key type is `String` because the map OWNS its keys;
//        `name` is a borrowed `&str`: `name.to_string()`.
// HINT 2: `let image = load_ppm(&path).map_err(|source| GameError::Texture { path: path.display().to_string(), source })?;`
// HINT 3: `names` is `&[&str]`: `for name in names` gives `&&str`, and `format!` / `to_string`
//        work on it as they are. (If a type error complains, write `for &name in names`.)
/// Loads one sprite picture per name from `dir`.
pub fn load_sprites(_dir: &Path, _names: &[&str]) -> Result<HashMap<String, Image>, GameError> {
    todo!("TODO-4 load_sprites")
}

#[cfg(test)]
#[path = "../tests/r8/resources_tests.rs"]
mod resources_tests;
// =====================================================================================
//  BLOCK D: lessons/map.rs   (goes INTO your file; TODO-1)
// =====================================================================================
//
//  Add these two types (anywhere above `Map`), the new FIELD of Map, and the accessor:

/// What kind of thing a map file puts on a floor tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnKind {
    /// `b`: a barrel.
    Barrel,
    /// `c`: a coin.
    Coin,
    /// `g`: a guard.
    Guard,
}

/// A thing to create at the start of the game: its kind and where (a tile CENTRE).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spawn {
    /// What it is.
    pub kind: SpawnKind,
    /// Where it stands, in map units: tile (x, y) has the centre (x + 0.5, y + 0.5).
    pub pos: Vec2,
}

//  In `struct Map` add a field (and give it a value everywhere a Map is built):
//
//          spawns: Vec<Spawn>,
//
//  In `impl Map` add:

/// The things to spawn, in reading order (row by row, left to right).
pub fn spawns(&self) -> &[Spawn] {
    &self.spawns
}

//  Also add the second test include at the bottom of map.rs (the R6 one stays):
//
//      #[cfg(test)]
//      #[path = "../tests/r8/spawn_tests.rs"]
//      mod spawn_tests;
//
// TODO(you) TODO-1: spawn characters in parse_map (~6 lines).
//
//   The map format grows three characters, each standing ON FLOOR:
//       b  a barrel     c  a coin     g  a guard
//   "#####/#Pbc#/#g..#/#####": a barrel at tile (2, 1), a coin at (3, 1), a guard at (1, 2).
//   Each one pushes a `Spawn` onto the list (centre of the tile: (2.5, 1.5) for the barrel)
//   and the tile itself is `Tile::Floor`. Everything else of R6 is unchanged: one `P`,
//   the closed border (so a `b` on the border is an OpenEdge error: it IS a floor tile),
//   unknown characters with their line and column.
//
// HOW TO APPROACH IT: in the loop of your `parse_text` that goes over the characters, BEFORE
//   the call to `tile_from_char`, a `match` on the character: for 'b' | 'c' | 'g' push a
//   Spawn and give the tile `Floor`; for everything else the old code runs. Then store the
//   list in the Map you build at the end.
//   Check: cargo test spawn
// HINT 1 (only read if stuck): the centre is `Vec2::new(x as f64 + 0.5, y as f64 + 0.5)`,
//        with the ROW index `y` (counting from 0), not the line number of the error messages.
// HINT 2: `let kind = match c { 'b' => Some(SpawnKind::Barrel), 'c' => Some(SpawnKind::Coin),
//        'g' => Some(SpawnKind::Guard), _ => None };` then `if let Some(kind) = kind { ... }`.
// HINT 3: if your loop turns a character into a Tile with `tile_from_char(c).ok_or(...)`,
//        decide `Floor` for a spawn character BEFORE that call, so UnknownTile cannot fire for it.
// =====================================================================================
//  BLOCK E: lessons/render.rs   (what changes: three small edits, no new logic)
// =====================================================================================
//
//  (1) At the top, next to `pub mod minimap;` add
//
//          pub mod sprites;
//
//  (2) Change the test include at the bottom of render.rs from tests/r7/ to tests/r8/:
//          #[path = "../tests/r8/render_tests.rs"]
//
//  (3) render_3d gets a depth buffer. NEW SIGNATURE (zbuf is the second parameter):
//
//          pub fn render_3d(pixels: &mut [u32], zbuf: &mut [f64], map: &Map, player: &Player, walls: &Image)
//
//      `zbuf` has one number per screen column (WIDTH of them). For every column x, after
//      you cast its ray, store the wall's distance: `zbuf[x] = hit.dist` when the ray hits a
//      wall, and `f64::INFINITY` when it hits nothing (the `None` case that draws no wall).
//      Sprites compare their own depth with this number, column by column, to know whether
//      a wall is in front of them. (C M11 did the same with its depth buffer.)
//      HINT 1 (only read if stuck): in your `for x in 0..WIDTH` loop, the `match` / `if let` on the
//             cast_ray result: the `Some(hit)` arm gets one line, and so does the `None` arm.
//      HINT 2: store it EARLY in the iteration, before any `continue`, so that no column is
//             forgotten (`cargo test render_3d_fills_zbuf` checks all of them).
//      Every other line of render_3d stays as it is.
//
// =====================================================================================
//  BLOCK F: game.rs, lib.rs, main.rs   (what changes; TODO-5)
// =====================================================================================
//
//  lessons/lib.rs: add one line:
//          pub mod entity;
//
//  (the `render::sprites` module is declared inside render.rs, BLOCK E (1)).
//
//  lessons/game.rs: add to the `use` lines
//
//          use crate::entity::{Action, Entity, Shared, World, spawn};
//          use crate::render::sprites::{draw_sprites, sprite_draws};
//          use crate::draw::WIDTH;        (if you do not have it)
//
//  Add three fields to `struct Game`:
//
//          entities: Vec<Box<dyn Entity>>,
//          shared: Shared,
//          total_coins: usize,
//
//  PROVIDED: in `Game::new`, BEFORE the map is moved into the struct, make the entities:
//
//          // `spawn` takes a `&Spawn`, and `iter()` hands out `&Spawn`: `map(spawn)` works.
//          let entities: Vec<Box<dyn Entity>> = map.spawns().iter().map(spawn).collect();
//          let total_coins = entities.iter().filter(|e| e.kind_name() == "coin").count();
//
//  and put `entities, shared: Shared::default(), total_coins` into the Game you return.
//
//  PROVIDED: in `Game::draw` (first-person mode), the depth buffer and the sprites:
//
//          let mut zbuf = vec![f64::INFINITY; WIDTH];
//          render_3d(pixels, &mut zbuf, &self.map, &self.player, &self.resources.walls);
//          let draws = sprite_draws(&self.entities, self.player.pos());
//          draw_sprites(pixels, &zbuf, &draws, &self.player, &self.resources.sprites);
//
//  PROVIDED: three accessors in `impl Game` (all `pub`, with a `///` each):
//
//          /// The state all entities share (alarm, coins, caught).
//          pub fn shared(&self) -> &Shared { &self.shared }
//          /// How many entities are still in the world.
//          pub fn entity_count(&self) -> usize { self.entities.len() }
//          /// The entities (for `census`).
//          pub fn entities(&self) -> &[Box<dyn Entity>] { &self.entities }
//
//  PROVIDED: in `main.rs`, `run`, right after `Game::new` (add `use raycast::entity::census;`):
//
//          // HashMap iteration order is unspecified: collect and sort before printing (r8_2).
//          let counts = census(game.entities());
//          let mut kinds: Vec<(&str, usize)> = counts.into_iter().collect();
//          kinds.sort();
//          let parts: Vec<String> = kinds.iter().map(|(name, n)| format!("{n} {name}")).collect();
//          println!("entities: {}", parts.join(", "));
//
//      With lessons/assets/level2.txt it prints:   entities: 3 barrel, 5 coin, 2 guard
//      (`game` must be a variable: `let game = Game::new(map, resources);`, and `let mut`
//      if your loop calls `game.update`.)
//
// TODO(you) TODO-5: Game::update with context passing (~12 lines).
//
//   Where: in `Game::update`, AFTER the player has moved for this frame (the entities
//   must see the NEW position; the tests depend on this order).
//   What, in order:
//     1. `let before = self.shared.coins;`
//     2. build the read-only context: `World { map: &self.map, player_pos: self.player.pos() }`
//     3. update EVERY entity, and take out those that answer `Action::Remove`, in ONE pass:
//        `self.entities.retain_mut(|e| ...)`. The closure calls
//        `e.update(&world, &mut self.shared, dt)` and keeps the entity when the answer is Keep.
//     4. if `self.shared.coins` changed, print `coin n/total` (e.g. `coin 2/5`).
//     5. if `self.shared.caught`: print `caught! back to start`, put the player back at
//        `self.map.start()` (make it exactly the way `Game::new` makes the player), and set
//        `self.shared.caught = false`.
//
//   FIRST, ON PURPOSE (guide, step 7): write step 3 with a helper method:
//         self.entities.retain_mut(|e| {
//             self.note_coin();                       // a `&mut self` method of Game
//             e.update(&world, &mut self.shared, dt) == Action::Keep
//         });
//   (give Game a method `fn note_coin(&mut self) {}`). Expected: TWO errors, E0501 and
//   E0500, both about `*self` being borrowed twice (see the guide). Remove the helper.
//
//   AFTERWARDS, in a comment of 3-5 lines, compare this with your r8_3 W1 (`Rc<RefCell<Alarm>>`):
//   what could panic THERE at run time that cannot happen here? Why is the compiler happy
//   with `&self.map` in `world` AND `&mut self.shared` in the closure at the same time?
//
// HOW TO APPROACH IT: first only steps 2-3 (and run `cargo test --test entities walking_over_coin`),
//   then the print of step 4, then step 5 (`caught_resets_player`).
// HINT 1 (only read if stuck): the closure may use `self.shared` while `self.entities` is
//        borrowed: they are DIFFERENT FIELDS, and Rust tracks fields separately inside one
//        method. It may NOT call a method on `self`, which borrows ALL of `self`.
// HINT 2: `self.entities.retain_mut(|e| e.update(&world, &mut self.shared, dt) == Action::Keep);`
// HINT 3: `world` must not live past the `retain_mut` call if you then want `&mut self`
//        things (step 5): the borrow of `self.map` ends at its last use anyway (r2_2).
