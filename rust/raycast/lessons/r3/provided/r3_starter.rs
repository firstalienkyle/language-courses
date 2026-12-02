// =====================================================================================
//  R3 STARTER CODE: copy this into lessons/main.rs (the R3 guide, step 1, says where)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It is a block of code
//  for you to paste into main.rs, BELOW your R2 code (the Player impl, draw_player, ...)
//  and ABOVE `fn main`.
//
//  What is finished and what is yours:
//    finished:  FLOOR_COLOR, MAP_W, MAP_H, the struct Map, width / height / start / at,
//               count_walls
//    yours:     TODO-1 WallKind::color         TODO-2 tile_from_byte
//               TODO-3 LEVEL1 and Map::from_rows
//               TODO-4 Map::tile and Map::is_wall_at
//               TODO-5 draw_map                TODO-6 blocked and Player::try_move
//    and also yours (in your own R2 code): the derives (guide step 2) and the changes to
//    Player::walk / Player::update (guide step 9).
//
//  Every stub body is todo!("TODO-n"): the code builds, and the tests fail with "not
//  yet implemented" until you write the bodies. The ONE exception is the derives:
//  until you add them, `cargo build` fails on purpose (E0369, then E0507). That is
//  exercise number one (guide step 2).
//
//  No new `use` lines are needed.
//
//  ---- start of the block to paste ------------------------------------------------

// ---- Tiles ---------------------------------------------------------------------------
// A wall has a kind (the colour now; a texture in R7). No derives yet: step 2 of the
// guide adds them, from the compiler's error messages.
enum WallKind {
    Stone,
    Brick,
    Wood,
}

impl WallKind {
    // TODO(you) TODO-1: the colour of each kind of wall (~5 lines).
    //
    //   Stone 0x808080 (grey)    Brick 0xA0402A (red-brown)    Wood 0x8B5A2B (brown)
    //
    // HOW TO APPROACH IT: one `match` with one arm per variant, and the match IS the
    //   value of the function (no `return`, no `;` after the match). r3_1 section 2.
    // HINT 1 (only read if stuck): `self` is the WallKind. Match on `self`.
    // HINT 2: match self { WallKind::Stone => 0x808080, ... }
    // HINT 3: NO `_ =>` arm. If you later add WallKind::Glass the compiler must tell
    //        you that this match needs a new arm (r3_1, mistake (a)).
    fn color(self) -> u32 {
        todo!("TODO-1")
    }
}

// What is on one square of the map: floor, or a wall of some kind. ONE value says both
// "is it a wall?" and "which wall?".
enum Tile {
    Floor,
    Wall(WallKind),
}

// ---- The map in the source code ------------------------------------------------------
// Characters:  #  stone wall    %  brick wall    =  wood wall    .  floor
//              P  the player starts here (floor underneath). Exactly one P.
const MAP_W: usize = 20;
const MAP_H: usize = 12;
const FLOOR_COLOR: u32 = 0x303030;

// TODO(you) TODO-3 (part 1): design your own 20 x 12 level (guide step 5). All 12 rows
//   must be exactly 20 bytes long. Replace the placeholder rows below (it compiles, but
//   it has no P, so Map::from_rows will refuse it once you write it).
const LEVEL1: [&[u8]; MAP_H] = [
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
    b"####################",
];

// TODO(you) TODO-2: tile_from_byte (~7 lines).
//
//   One map character -> one Tile.     '#' -> Wall(Stone)   '%' -> Wall(Brick)
//   '=' -> Wall(Wood)    '.' -> Floor    'P' -> Floor (from_rows notices the P itself).
//   Any other byte: panic with the message  unknown tile 'x'  where x is that character.
//
// HOW TO APPROACH IT: a `match` on the byte with byte-literal patterns (`b'#'`, r3_2
//   section 2). The last arm catches everything else and panics.
// HINT 1 (only read if stuck): panic! works like println!: panic!("... {}", value).
// HINT 2: the last arm can BIND the byte: `other => panic!("unknown tile '{}'", other as char)`
//        (`as char` turns the u8 back into a character, r3_2).
// HINT 3: `b'.' | b'P' => Tile::Floor` is one arm for two bytes.
fn tile_from_byte(_b: u8) -> Tile {
    todo!("TODO-2")
}

// ---- The map -------------------------------------------------------------------------
// `tiles` is row-major, like the pixel buffer in R1: tile (x, y) is tiles[y * width + x].
// `start` is the CENTRE of the P tile, in world units (1 unit = one tile = TILE pixels).
struct Map {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    start: (f64, f64),
}

impl Map {
    // TODO(you) TODO-3 (part 2): from_rows (~20 lines).
    //
    //   Builds a Map from rows of bytes (LEVEL1, or the small maps the tests use).
    //     width  = the length of row 0;  height = the number of rows.
    //     tiles  = tile_from_byte of every byte, row after row.
    //     start  = (x + 0.5, y + 0.5) for the tile where the byte is b'P'.
    //   It PANICS (loudly, naming the row) when the map is broken:
    //     "row 2 has 4 tiles, expected 5"   a row of the wrong length (rows count from 1)
    //     "no player start 'P'"             no P at all
    //     "more than one player start"      a second P
    //
    // HOW TO APPROACH IT: first only the tiles (no checks): two loops, push into a
    //   Vec::with_capacity(width * height). Run `cargo test from_rows`; the first test
    //   passes. Then add the three checks one at a time, running the tests each time.
    // HINT 1 (only read if stuck): `for (y, row) in rows.iter().enumerate()` gives the row
    //        AND its number y. Same for the bytes: `for (x, &b) in row.iter().enumerate()`.
    //        (Iterators are R7. This one pattern is all you need today.)
    // HINT 2: the length check:  if row.len() != width { panic!("row {} has {} tiles, expected {}", y + 1, row.len(), width); }
    // HINT 3: keep  let mut start: Option<(f64, f64)> = None;  (an Option is "Some(value)
    //        or None", r1_3). When you see a 'P': if start is already Some -> panic;
    //        otherwise start = Some((x as f64 + 0.5, y as f64 + 0.5)). After the loops:
    //        let Some(start) = start else { panic!("no player start 'P'") };   (r3_1, section 3)
    fn from_rows(_rows: &[&[u8]]) -> Map {
        todo!("TODO-3")
    }

    // ---- Provided -----------------------------------------------------------------
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn start(&self) -> (f64, f64) {
        self.start
    }

    // The tile at position `index` of `tiles` (a plain index, no x / y, no bounds logic).
    fn at(&self, index: usize) -> Tile {
        self.tiles[index]
    }

    // TODO(you) TODO-4 (part 1): tile (~8 lines).
    //
    //   The tile at column x, row y. ANYTHING OUTSIDE THE MAP IS A STONE WALL:
    //   negative numbers, x >= width, y >= height. So no other code ever needs its own
    //   bounds check. Must never panic, even for i32::MIN or i32::MAX.
    //
    // HOW TO APPROACH IT: first reject the outside cases (return Tile::Wall(WallKind::Stone)),
    //   THEN compute the index y * width + x and call self.at(index).
    // HINT 1 (only read if stuck): you did this in R1's put_pixel. Test the SIGN while the
    //        numbers are still i32. `x as usize` of -1 is a huge number, not an error.
    // HINT 2: if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height { return ...; }
    //        (the `as usize` casts only run after the `x < 0 || y < 0` part said no: || stops early)
    // HINT 3: self.at(y as usize * self.width + x as usize)
    fn tile(&self, _x: i32, _y: i32) -> Tile {
        todo!("TODO-4 tile")
    }

    // TODO(you) TODO-4 (part 2): is_wall_at (~3 lines).
    //
    //   Is the point (x, y), given in WORLD units (f64), inside a wall tile?
    //   Floor tiles and the P tile: false. Outside the map: true.
    //
    // HOW TO APPROACH IT: world -> tile: the tile column of x = 2.7 is 2, and of x = -0.5
    //   is -1 (the tile left of the map). Then ask self.tile(...) and look only at
    //   "is it a wall, of any kind?".
    // HINT 1 (only read if stuck): `as i32` CUTS toward zero: (-0.5) as i32 is 0, not -1,
    //        and 0 is a real tile. Call .floor() on the f64 FIRST (R1 / r1_2 told you).
    // HINT 2: let tx = x.floor() as i32;  (and ty)
    // HINT 3: matches!(self.tile(tx, ty), Tile::Wall(_))   (r3_1, section 3)
    fn is_wall_at(&self, _x: f64, _y: f64) -> bool {
        todo!("TODO-4 is_wall_at")
    }
}

// ---- Provided: how many wall tiles does the map have? --------------------------------
// (main prints "LEVEL1: N wall tiles" with it.) This function COMPARES tiles with `!=`.
fn count_walls(map: &Map) -> usize {
    let mut n = 0;
    for i in 0..map.tiles.len() {
        if map.at(i) != Tile::Floor {
            n += 1;
        }
    }
    n
}

// TODO(you) TODO-5: draw_map (~8 lines).
//
//   Draws the whole map seen from above: every tile is a TILE x TILE square at pixel
//   (x * TILE, y * TILE): a wall in its kind's colour (kind.color()), a floor in
//   FLOOR_COLOR. A 20 x 12 map fills 320 x 192 pixels.
//
// HOW TO APPROACH IT: two nested `for` loops over the tile columns and rows (use
//   map.width() and map.height()). Per tile, ask map.tile(x as i32, y as i32), then pick
//   the colour, then fill_rect (your R1 function; it takes i32s).
// HINT 1 (only read if stuck): `if let Tile::Wall(kind) = ... { ... } else { ... }` picks
//        the colour in one go (r3_1, section 3). The value of the whole `if let` can be
//        the colour: let color = if let ... { kind.color() } else { FLOOR_COLOR };
// HINT 2: the pixel position is (x * TILE) as i32; w and h are TILE as i32.
// HINT 3: after this, the placeholder LEVEL1 draws as 20 x 12 solid grey.
fn draw_map(_pixels: &mut [u32], _map: &Map) {
    todo!("TODO-5")
}

// TODO(you) TODO-6 (part 1): blocked (~4 lines).
//
//   Would the player's box, centred at (x, y), touch a wall? The box is the square from
//   (x - PLAYER_RADIUS, y - PLAYER_RADIUS) to (x + PLAYER_RADIUS, y + PLAYER_RADIUS).
//   Test its FOUR CORNERS with map.is_wall_at. (The box is smaller than a tile, so if no
//   corner is in a wall, no part of the box is.)
//
// HINT 1 (only read if stuck): four calls to map.is_wall_at joined with ||.
// HINT 2: map.is_wall_at(x - PLAYER_RADIUS, y - PLAYER_RADIUS) || map.is_wall_at(x + PLAYER_RADIUS, y - PLAYER_RADIUS) || ...
fn blocked(_map: &Map, _x: f64, _y: f64) -> bool {
    todo!("TODO-6 blocked")
}

impl Player {
    // TODO(you) TODO-6 (part 2): try_move (~8 lines).
    //
    //   Move the player by (dx, dy) unless a wall is in the way. ONE AXIS AT A TIME:
    //     1. try x + dx with the OLD y;   apply it only if not blocked
    //     2. try y + dy with the NEW x;   apply it only if not blocked
    //   Walking diagonally into a wall: the blocked axis stays, the free one moves.
    //   That is SLIDING along the wall. Write one comment in the code saying why testing
    //   both axes at once would make the player stick to the wall instead.
    //
    // HOW TO APPROACH IT: first only the x part, run the game, walk into a wall (you stop).
    //   Then add the y part and walk diagonally into the wall (you slide).
    // HINT 1 (only read if stuck): you need `blocked(map, new_x, self.y)`.
    // HINT 2: if !blocked(map, self.x + dx, self.y) { self.x += dx; }
    // HINT 3: for y the call is blocked(map, self.x, self.y + dy), and self.x is already updated.
    fn try_move(&mut self, _dx: f64, _dy: f64, _map: &Map) {
        todo!("TODO-6 try_move")
    }
}

//  ---- end of the block to paste --------------------------------------------------
//
//  And in `fn main`, after you have a working LEVEL1 and from_rows:
//
//      let map = Map::from_rows(&LEVEL1);
//      println!("LEVEL1: {} wall tiles", count_walls(&map));
//      let (sx, sy) = map.start();
//      let mut player = Player::new(sx, sy, 0.0);
//      ...   in the loop:  player.update(input_from_keys(&keys), dt, &map);
//      ...                 clear(...);  draw_map(&mut pixels, &map);  draw_player(...);
