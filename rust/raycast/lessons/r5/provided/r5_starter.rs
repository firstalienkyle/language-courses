// =====================================================================================
//  R5 STARTER CODE: two NEW files for the new structure (the R5 guide says when)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It holds the full text
//  of TWO files that do not exist yet. You create each one and paste its block in:
//
//      BLOCK A  ->  lessons/render/minimap.rs      (guide, step 2e; TODO-4 is in it)
//      BLOCK B  ->  lessons/game.rs                (guide, step 2g; TODO-3 is in it)
//
//  Everything else of R5 is YOUR existing code, moved. Every stub body is todo!(): the
//  code builds, and the tests fail with "not yet implemented" until you write the bodies.
//
//  What is finished and what is yours:
//    finished:  the minimap constants, the helper `in_box` (careful: clippy will have an
//               opinion about it, TODO-6), the getters of Game, the test includes
//    yours:     TODO-3 Game::new, Game::update, Game::draw       TODO-4 draw_minimap
//
// =====================================================================================
//  BLOCK A: lessons/render/minimap.rs     (start of the block to paste)
// =====================================================================================

use crate::draw::fill_rect;
use crate::map::Map;
use crate::player::Player;

pub const MINIMAP_TILE: usize = 4; // pixels per map tile
pub const MINIMAP_X: usize = 4; // top-left corner of the box
pub const MINIMAP_Y: usize = 4;
pub const MINIMAP_W: usize = 96; // the box is 96 x 64 pixels; a bigger map is CROPPED
pub const MINIMAP_H: usize = 64;
pub const MINIMAP_PLAYER: u32 = 0xFF0000; // red

// Provided: is the pixel (x, y) inside the mini-map box?
// LINT-1: clippy complains about this function. You fix it in TODO-6, not now.
fn in_box(x: usize, y: usize) -> bool {
    x >= MINIMAP_X && x < MINIMAP_X + MINIMAP_W && y >= MINIMAP_Y && y < MINIMAP_Y + MINIMAP_H
}

// TODO(you) TODO-4: draw_minimap (~20 lines).
//
//   Draws a small copy of the map in the box at (MINIMAP_X, MINIMAP_Y), 4 pixels per tile:
//     - every tile that FITS COMPLETELY in the box is a 4 x 4 square: walls in
//       `kind.color()`, floor in FLOOR_COLOR (the colours of draw_map);
//     - tiles that would cross the right or bottom edge of the box are skipped (a bigger
//       map is cropped, never drawn outside the box);
//     - on top, the player: a 2 x 2 red dot (MINIMAP_PLAYER) centred at
//       player.pos() * 4 plus the corner of the box. Skip it if it is outside the box.
//   Nothing outside the box changes, whatever the size of the map.
//
// HOW TO APPROACH IT: first one loop over ALL tiles that draws the squares and ignores
//   the box (it will draw outside: tests fail, but you see the picture). Then add the
//   crop. Then the dot. Run `cargo test minimap` after each stage.
// HINT 1 (only read if stuck): how many tiles fit? MINIMAP_W / MINIMAP_TILE columns and
//        MINIMAP_H / MINIMAP_TILE rows. Loop only over x < map.width().min(that), and
//        the same for y.
// HINT 2: fill_rect takes i32, but the arithmetic is nicer in usize (the loop variables
//        are usize). Compute  MINIMAP_X + x * MINIMAP_TILE  in usize, and cast with
//        `as i32` only in the call. map.tile(x as i32, y as i32) gives the tile.
// HINT 3: the dot: let px = MINIMAP_X + (player.pos().x * MINIMAP_TILE as f64) as usize;
//        the same for py; then, if in_box(px, py), fill_rect(px as i32 - 1, py as i32 - 1,
//        2, 2, MINIMAP_PLAYER). (Careful: px - 1 on a usize 0 would panic; the cast first.)
pub fn draw_minimap(_pixels: &mut [u32], _map: &Map, _player: &Player) {
    todo!("TODO-4")
}

// The tests of the mini-map. The path starts with TWO `..` because this file is one
// folder deeper (lessons/render/) than lessons/.
#[cfg(test)]
#[path = "../../tests/r5/minimap_tests.rs"]
mod minimap_tests;

// =====================================================================================
//  BLOCK A: end of the block to paste.
// =====================================================================================
//
//  Also add, in lessons/render.rs, the line   pub mod minimap;   (near the top, below
//  its `use` lines). That line is what makes the folder module: render.rs stays where it
//  is, and its child lives in lessons/render/minimap.rs.
//
// =====================================================================================
//  BLOCK B: lessons/game.rs     (start of the block to paste)
// =====================================================================================
//
//  Adjust the `use` lines to YOUR module and item names if they differ. The compiler's
//  `help: consider importing ...` lines will tell you.

use crate::input::{KeyEdge, input_from_keys};
use crate::map::Map;
use crate::player::Player;
use crate::render::minimap::draw_minimap;
use crate::render::{ViewMode, draw_map, draw_player, render_3d};
use crate::window::Key;

/// All the state that used to live in the local variables of `main`.
/// The fields are private: the rest of the program works through the methods below.
pub struct Game {
    map: Map,
    player: Player,
    view: ViewMode,
    show_minimap: bool,
    map_key: KeyEdge,     // edge detector for M (view switch)
    minimap_key: KeyEdge, // edge detector for Tab (mini-map on/off)
}

impl Game {
    // TODO(you) TODO-3 (part 1): new (~6 lines).
    //
    //   A game on `map`: the player at map.start(), looking at angle 0.0, view FirstPerson,
    //   the mini-map ON, both KeyEdges at their default.
    //
    // HOW TO APPROACH IT: one struct literal, `Game { map, player: ..., .. }`. Compute
    //   the player BEFORE the literal: the literal moves `map` into the struct, and
    //   map.start() is needed first (r2_2, moves).
    // HINT 1 (only read if stuck): KeyEdge derives Default (R4): KeyEdge::default().
    // HINT 2: let player = Player::new(map.start(), 0.0);
    // HINT 3: Game { map, player, view: ViewMode::FirstPerson, show_minimap: true,
    //        map_key: KeyEdge::default(), minimap_key: KeyEdge::default() }
    pub fn new(_map: Map) -> Game {
        todo!("TODO-3 new")
    }

    // TODO(you) TODO-3 (part 2): update (~12 lines). One frame of game logic.
    //
    //   - if the M edge fired (self.map_key.pressed(keys.contains(&Key::M))), switch the
    //     view to the other one (the match of R4 step 8);
    //   - if the Tab edge fired, flip show_minimap;
    //   - then  self.player.update(input_from_keys(keys), dt, &self.map);
    //   Call BOTH `pressed` methods every frame (an edge detector must see every frame,
    //   also the ones where the key is up), and BEFORE any `if` that might skip them.
    //
    // HINT 1 (only read if stuck): `pressed` needs `&mut self`, so the fields of Game are
    //        borrowed mutably one at a time: that is fine, they are different fields.
    // HINT 2: let m = self.map_key.pressed(keys.contains(&Key::M));  (same for Tab),
    //        then use the two bools.
    // HINT 3: self.view = match self.view { ViewMode::TopDown => ViewMode::FirstPerson,
    //        ViewMode::FirstPerson => ViewMode::TopDown };   and  self.show_minimap = !self.show_minimap;
    pub fn update(&mut self, _keys: &[Key], _dt: f64) {
        todo!("TODO-3 update")
    }

    // TODO(you) TODO-3 (part 3): draw (~12 lines). Draws one frame into `pixels`.
    //
    //   FirstPerson: render_3d(...), and on top draw_minimap(...) if self.show_minimap.
    //   TopDown:     clear the buffer (0x202020 as in R3), draw_map, draw_player.
    //   It takes `&self`: drawing must not change the game.
    //
    // HOW TO APPROACH IT: it is the `match view { ... }` of your R4 main, moved here and
    //   reading `self.` fields. `clear` is in the draw module: `use crate::draw::clear;`.
    // HINT 1 (only read if stuck): `&self` means you cannot write `self.x = ...`. If the
    //        compiler says "cannot assign ... behind a `&` reference" in draw, something
    //        in draw is changing the game: it should not.
    // HINT 2: match self.view { ViewMode::FirstPerson => { ... } ViewMode::TopDown => { ... } }
    // HINT 3: render_3d(pixels, &self.map, &self.player);
    //        if self.show_minimap { draw_minimap(pixels, &self.map, &self.player); }
    pub fn draw(&self, _pixels: &mut [u32]) {
        todo!("TODO-3 draw")
    }

    // ---- Provided: read-only access for main and for the tests ------------------------
    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn map(&self) -> &Map {
        &self.map
    }

    pub fn view(&self) -> ViewMode {
        self.view
    }

    pub fn minimap_shown(&self) -> bool {
        self.show_minimap
    }
}

// =====================================================================================
//  BLOCK B: end of the block to paste.
// =====================================================================================
