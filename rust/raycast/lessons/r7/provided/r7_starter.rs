
// =====================================================================================
//  R7 STARTER CODE: new files and new pieces for your project (the R7 guide says when)
// =====================================================================================
//
//  This file is NOT compiled by cargo (it is not in Cargo.toml). It holds the text of
//  seven pieces. You copy each block into the file named in its title.
//
//      BLOCK A  ->  lessons/texture.rs    a NEW file                  (TODO-1, TODO-2)
//      BLOCK B  ->  lessons/ppm.rs        a NEW file                  (TODO-3, TODO-6)
//      BLOCK C  ->  lessons/resources.rs  a NEW file, ready-made
//      BLOCK D  ->  lessons/raycast.rs    goes INTO your existing file (TODO-4)
//      BLOCK E  ->  lessons/render.rs     goes INTO your existing file (TODO-5, TODO-6)
//      BLOCK F  ->  map.rs, error.rs, lib.rs: three small ready-made additions
//      BLOCK G  ->  lessons/main.rs       what changes in `run` (TODO-6)
//
//  Everything else of R7 is YOUR existing code. Every stub body is todo!(): the code
//  builds, and the tests fail with "not yet implemented" until you write the bodies.
//
//  What is finished and what is yours:
//    finished:  Image::new and Image::pixels, Checker, the Texture trait, PpmError (all
//               its impls), read_header, Resources, Step, RaySteps::new, Map::tiles,
//               WallKind::atlas_index, the new arm of GameError
//    yours:     TODO-1 TextureView and the three `impl Texture`     (texture.rs)
//               TODO-2 sample                                       (texture.rs)
//               TODO-3 parse_ppm, load_ppm, encode_ppm              (ppm.rs)
//               TODO-4 RaySteps::next, and cast_ray as a chain      (raycast.rs)
//               TODO-5 tex_u, draw_textured_column, render_3d       (render.rs)
//               TODO-6 wall_count, next_screenshot_path, F12        (render.rs, ppm.rs, main.rs)
//
//  The pieces use `#![deny(missing_docs)]` from R5: every public item has a `///`.
//
// =====================================================================================
//  BLOCK A: lessons/texture.rs   (a NEW file: copy everything below this line down to BLOCK B)
// =====================================================================================
//! Textures: anything you can ask "which colour is at column x, row y?".

/// Anything that has a width, a height and one colour (`0x00RRGGBB`) per texel.
///
/// A texel is a pixel of a texture. Three types implement this trait: [`Image`] (owns its
/// pixels), [`TextureView`] (borrows a part of an `Image`) and [`Checker`] (computes its
/// colours, stores nothing).
pub trait Texture {
    /// The width in texels.
    fn width(&self) -> usize;
    /// The height in texels.
    fn height(&self) -> usize;
    /// The colour at column `x`, row `y` (row 0 is the TOP row). Panics if outside.
    fn texel(&self, x: usize, y: usize) -> u32;
}

/// A picture that OWNS its pixels, row by row: texel (x, y) is `pixels[y * width + x]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

impl Image {
    /// Builds an image. Panics if `pixels.len()` is not `width * height`:
    /// that is a bug in the caller, not bad input (r6_2).
    pub fn new(width: usize, height: usize, pixels: Vec<u32>) -> Image {
        assert!(
            pixels.len() == width * height,
            "Image::new: {} pixels for {width}x{height}",
            pixels.len()
        );
        Image {
            width,
            height,
            pixels,
        }
    }

    /// All the pixels, row by row.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    // TODO(you) TODO-1 (part 1): view (~2 lines).
    //
    //   The whole image as a TextureView: the same width, the same height, and a BORROW of
    //   all the pixels. No copy.
    //
    // HOW TO APPROACH IT: write TextureView::new first (part 2). This function is one call
    //   of it. The `'_` in the return type says "the view borrows from `self`" (r7_3).
    // HINT 1 (only read if stuck): you need the Vec as a slice: `&self.pixels`.
    // HINT 2: the three arguments of TextureView::new are the width, the height and the slice.
    // HINT 3: there is no hint 3 for two lines. Read r7_3's Grid::row.
    /// The whole image as a view: no pixel is copied.
    pub fn view(&self) -> TextureView<'_> {
        todo!("TODO-1 view")
    }

    // TODO(you) TODO-1 (part 3): tile_view (~6 lines).
    //
    //   The atlas has SQUARE tiles stacked on top of each other: the tile side is
    //   `self.width`. Tile `index` is the rows index*side .. (index+1)*side, which is ONE
    //   contiguous part of `pixels`. Return a view of it (a borrow, no copy), or None if
    //   there is no such tile (the part would end after the last pixel).
    //     64 x 192 atlas:  tile_view(0), (1), (2) -> Some,    tile_view(3) -> None
    //
    // HOW TO APPROACH IT: on paper: 2 wide, 6 tall, `tile_view(1)`: which pixel numbers
    //   (0..12) does it cover? (4..8.) Then: `start`, `end`, and a slice of
    //   `self.pixels` that does NOT panic when `end` is too big.
    // HINT 1 (only read if stuck): slices have `.get(range)`, which returns an Option
    //        instead of panicking (r4_3: Option; r1_3: slices).
    // HINT 2: `self.pixels.get(start..end)` is an Option<&[u32]>. `.map(|p| ...)` turns the
    //        slice inside into a TextureView.
    // HINT 3: watch out for `index * side * side` overflowing for a silly index: use
    //        `checked_mul`, or test the tile count first (`self.height / side`).
    /// Tile number `index` of an atlas of square tiles stacked vertically, or `None`.
    pub fn tile_view(&self, _index: usize) -> Option<TextureView<'_>> {
        todo!("TODO-1 tile_view")
    }
}

// TODO(you) TODO-1 (part 2): TextureView (~12 lines). A texture that BORROWS its pixels.
//
//   The struct is written for you. Do this FIRST, ON PURPOSE (guide, step 2): delete the
//   `<'a>` after the name AND the `'a` before `[u32]` and build. Read error[E0106].
//   Put them back.
//
//   `new(width, height, pixels)`: panics with  "TextureView::new: 3 pixels for 2x2"  when
//   the length is not width * height (the same rule as Image::new).
//   `pixels(&self)`: the slice. Look at the return type: `&'a [u32]`, NOT `&[u32]`.
//   That `'a` is the lifetime of the OWNER's data, which is longer than the borrow of
//   `self`. r7_3's `Grid::row` is the same thing.
//
// HOW TO APPROACH IT: `new` is an `assert!` (copy the shape from Image::new) and a struct
//   literal. `pixels` is one line.
// HINT 1 (only read if stuck): the struct is Copy (derive below): copying a TextureView
//        copies 3 words, never the pixels.
// HINT 2: `TextureView { width, height, pixels }` (field init shorthand, r2_1).
// HINT 3: `self.pixels` is already a `&'a [u32]`, and `&'a [u32]` is Copy: just return it.
/// A rectangle of texels borrowed from somewhere else (an [`Image`], usually).
#[derive(Debug, Clone, Copy)]
pub struct TextureView<'a> {
    width: usize,
    height: usize,
    pixels: &'a [u32],
}

impl<'a> TextureView<'a> {
    /// A view of `pixels`, row by row. Panics if the length is not `width * height`.
    pub fn new(_width: usize, _height: usize, _pixels: &'a [u32]) -> TextureView<'a> {
        todo!("TODO-1 TextureView::new")
    }

    /// The borrowed pixels. They live as long as the OWNER of the data, not as long as
    /// this view.
    pub fn pixels(&self) -> &'a [u32] {
        todo!("TODO-1 TextureView::pixels")
    }
}

/// A computed chessboard: no pixels stored at all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Checker {
    /// The width AND the height, in texels.
    pub size: usize,
    /// The side of one square, in texels.
    pub cell: usize,
    /// The colour of the square at (0, 0).
    pub a: u32,
    /// The colour of the other squares.
    pub b: u32,
}

// TODO(you) TODO-1 (part 4): the three `impl Texture` blocks (about 3 lines each).
//
//   Image:         width and height are the fields; texel is the row-major formula.
//   TextureView:   the same, on its borrowed `pixels`.
//   Checker:       width and height are `size`; the colour is `a` where
//                  (x / cell + y / cell) is even, otherwise `b`.
//     Checker { size: 8, cell: 4, a: 1, b: 2 }:  texel(0,0) = 1, texel(4,0) = 2,
//                                                texel(4,4) = 1, texel(7,3) = 2
//
// HOW TO APPROACH IT: the Image one first, then copy it for the view. `Texture for Image`
//   is r4_2's "implement a trait" with three methods.
// HINT 1 (only read if stuck): for the view the header must be `impl Texture for
//        TextureView<'_>`. Without the `<'_>` you get error[E0726] (r7_3 explains `'_`).
// HINT 2: texel(x, y) = self.pixels[y * self.width + x]
// HINT 3: Checker::texel: an `if` on `(x / self.cell + y / self.cell) % 2 == 0`.
impl Texture for Image {
    fn width(&self) -> usize {
        todo!("TODO-1 Image::width")
    }
    fn height(&self) -> usize {
        todo!("TODO-1 Image::height")
    }
    fn texel(&self, _x: usize, _y: usize) -> u32 {
        todo!("TODO-1 Image::texel")
    }
}

impl Texture for TextureView<'_> {
    fn width(&self) -> usize {
        todo!("TODO-1 TextureView::width")
    }
    fn height(&self) -> usize {
        todo!("TODO-1 TextureView::height")
    }
    fn texel(&self, _x: usize, _y: usize) -> u32 {
        todo!("TODO-1 TextureView::texel")
    }
}

impl Texture for Checker {
    fn width(&self) -> usize {
        todo!("TODO-1 Checker::width")
    }
    fn height(&self) -> usize {
        todo!("TODO-1 Checker::height")
    }
    fn texel(&self, _x: usize, _y: usize) -> u32 {
        todo!("TODO-1 Checker::texel")
    }
}

// TODO(you) TODO-2: sample (~5 lines). The texture lookup with (u, v) in [0, 1).
//
//   `u` runs across the texture (0 = left edge, 1 = right edge) and `v` down it. Return
//   the colour of the texel that (u, v) falls in. Any f64 must work:
//     u = 1.0 wraps to 0 ("the texture repeats");  u = -0.25 wraps to 0.75;
//     u just below 1.0 must give the LAST column, never one past it.
//   4 x 4 image with texel(x, y) = x + 10 * y:
//     sample(0.99, 0.0) = 3    sample(1.0, 0.0) = 0    sample(-0.25, 0.0) = 3
//     sample(0.5, 0.5) = 22    sample(0.999999999, 0.999999999) = 33
//
//   The `<T: Texture>` means: "any type that implements Texture" (r7_2). The compiler
//   makes one copy of this function per type you call it with.
//
// HOW TO APPROACH IT: three steps per axis: wrap into [0, 1), scale by the size, make it
//   an integer. The integer can still be `size` (one too big): why? (Try u = -1e-17 on
//   paper: what does rem_euclid give?) Then the last step is a clamp.
// HINT 1 (only read if stuck): `x.rem_euclid(1.0)` wraps ANY f64 into [0, 1]. Yes, "]":
//        for a tiny negative x the result is rounded UP to exactly 1.0 (r4_1).
// HINT 2: `(u.rem_euclid(1.0) * tex.width() as f64) as usize` is the column, then
//        `.min(tex.width() - 1)` is the clamp.
// HINT 3: the same for v with height(); then `tex.texel(x, y)`.
/// The colour of `tex` at `(u, v)`; both wrap around, so any `f64` is fine.
pub fn sample<T: Texture>(_tex: &T, _u: f64, _v: f64) -> u32 {
    todo!("TODO-2")
}

#[cfg(test)]
#[path = "../tests/r7/texture_tests.rs"]
mod texture_tests;
// =====================================================================================
//  BLOCK B: lessons/ppm.rs   (a NEW file: copy everything below this line down to BLOCK C)
// =====================================================================================
//! Reading and writing binary PPM ("P6") pictures.
//!
//! A P6 file is a text header, then raw bytes: `P6`, width, height, 255 (separated by
//! white space; `#` starts a comment up to the end of the line), ONE white-space byte,
//! then width * height * 3 bytes: red, green, blue of each pixel, row by row.
//! You met the format in C M9. What is new here: the header may contain comments and any
//! kind of white space (C M9 refused comments), and every problem is a [`PpmError`].

use crate::texture::Image;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
// (You will add `use std::fs;` yourself, in TODO-3.)

/// Everything that can be wrong with a PPM file.
#[derive(Debug)]
pub enum PpmError {
    /// The file could not be read.
    Io(io::Error),
    /// The first two bytes are not `P6` (a text PPM, "P3", is not supported).
    NotP6,
    /// The header is missing a number, or a number is not a number.
    BadHeader,
    /// The largest colour value is not 255 (16-bit pictures are not supported).
    BadMaxval(usize),
    /// Fewer pixel bytes than `width * height * 3`.
    TooShort {
        /// How many bytes the header promised.
        expected: usize,
        /// How many bytes the file has.
        found: usize,
    },
}

// Provided: the text for people. (You wrote the same three impls for MapError in R6.)
impl fmt::Display for PpmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PpmError::Io(e) => write!(f, "{e}"),
            PpmError::NotP6 => write!(f, "not a binary PPM (expected 'P6')"),
            PpmError::BadHeader => write!(f, "bad PPM header"),
            PpmError::BadMaxval(m) => write!(f, "unsupported maxval {m} (only 255)"),
            PpmError::TooShort { expected, found } => {
                write!(
                    f,
                    "pixel data too short: expected {expected} bytes, found {found}"
                )
            }
        }
    }
}

impl std::error::Error for PpmError {}

impl From<io::Error> for PpmError {
    fn from(e: io::Error) -> PpmError {
        PpmError::Io(e)
    }
}

// Provided: the header. Returns (width, height, offset), where `offset` is the index of
// the first pixel byte. Read it: it is a small parser with a `&mut usize` position,
// exactly the kind of loop you wrote for the map in R6.
fn read_header(bytes: &[u8]) -> Result<(usize, usize, usize), PpmError> {
    if !bytes.starts_with(b"P6") {
        return Err(PpmError::NotP6);
    }
    let mut pos = 2;
    let width = read_number(bytes, &mut pos)?;
    let height = read_number(bytes, &mut pos)?;
    let maxval = read_number(bytes, &mut pos)?;
    if maxval != 255 {
        return Err(PpmError::BadMaxval(maxval));
    }
    if !(1..=65535).contains(&width) || !(1..=65535).contains(&height) {
        return Err(PpmError::BadHeader);
    }
    // Exactly ONE white-space byte separates the header from the pixel bytes.
    match bytes.get(pos) {
        Some(b) if b.is_ascii_whitespace() => Ok((width, height, pos + 1)),
        _ => Err(PpmError::BadHeader),
    }
}

// Skips white space and `#` comments (a comment runs to the end of its line).
fn skip_blanks(bytes: &[u8], pos: &mut usize) {
    while let Some(&b) = bytes.get(*pos) {
        if b.is_ascii_whitespace() {
            *pos += 1;
        } else if b == b'#' {
            while bytes.get(*pos).is_some_and(|&c| c != b'\n') {
                *pos += 1;
            }
        } else {
            break;
        }
    }
}

// Reads one decimal number and moves `pos` past it.
fn read_number(bytes: &[u8], pos: &mut usize) -> Result<usize, PpmError> {
    skip_blanks(bytes, pos);
    let start = *pos;
    while bytes.get(*pos).is_some_and(|b| b.is_ascii_digit()) {
        *pos += 1;
    }
    std::str::from_utf8(&bytes[start..*pos])
        .ok()
        .and_then(|digits| digits.parse().ok())
        .ok_or(PpmError::BadHeader)
}

// TODO(you) TODO-3 (part 1): parse_ppm (~10 lines).
//
//   The bytes of a whole P6 file -> an Image, or the first thing that is wrong:
//     header problems        the error `read_header` returns (use `?`)
//     too few pixel bytes    Err(TooShort { expected: width * height * 3, found: how many
//                            bytes are really there after the header })
//     MORE bytes than needed are fine (they are ignored)
//   Pixel (r, g, b) becomes the u32 0x00RRGGBB (r << 16 | g << 8 | b).
//     b"P6\n2 1\n255\n" + [255, 0, 0, 0, 0, 255]  ->  pixels [0xFF0000, 0x0000FF]
//
// HOW TO APPROACH IT: header first. Then `data = &bytes[offset..]` (a slice: no copy,
//   r6_1), and the length check BEFORE you build anything: `data.len()` against
//   `width * height * 3`. Then ONE iterator chain turns the bytes into pixels, three at a
//   time (r7_1's chunks_exact). Then `Image::new`.
// HINT 1 (only read if stuck): `data.chunks_exact(3)` gives slices of exactly 3 bytes.
//        `.take(width * height)` ignores any extra ones.
// HINT 2: inside `.map(|c| ...)` the closure sees c[0], c[1], c[2] as u8: widen them with
//        `as u32` BEFORE shifting (r1_2: a u8 shifted left by 16 is an overflow).
// HINT 3: `.collect::<Vec<u32>>()`, or give the `let` a type (r7_1, mistake 1).
/// Parses the bytes of a whole P6 file.
pub fn parse_ppm(_bytes: &[u8]) -> Result<Image, PpmError> {
    todo!("TODO-3 parse_ppm")
}

// TODO(you) TODO-3 (part 2): load_ppm (1 line). Read the whole file, then parse_ppm it.
//   `fs::read` gives a Vec<u8> and an io::Error; `?` turns the error into a PpmError
//   because of `From<io::Error>` above (r6_2).
// HINT 1 (only read if stuck): a `&Vec<u8>` is accepted where `&[u8]` is wanted.
// HINT 2: parse_ppm(&fs::read(path)?)
// HINT 3: none needed.
/// Reads a P6 file.
pub fn load_ppm(_path: &Path) -> Result<Image, PpmError> {
    todo!("TODO-3 load_ppm")
}

// TODO(you) TODO-3 (part 3): encode_ppm (~6 lines). The other direction (screenshots).
//
//   `pixels` (0x00RRGGBB, row by row) -> the bytes of a P6 file: the header text
//   "P6\n<width> <height>\n255\n" and then 3 bytes per pixel, r then g then b. The top
//   byte of each u32 is NOT written.
//     encode_ppm(&[0x112233], 1, 1)  ->  b"P6\n1 1\n255\n" + [0x11, 0x22, 0x33]
//   It never fails: no Result.
//
// HOW TO APPROACH IT: start from `format!("P6\n{width} {height}\n255\n").into_bytes()`
//   (a String turned into a Vec<u8>), then add the 3 * n bytes. Think: `extend` with an
//   iterator, and one pixel gives THREE bytes.
// HINT 1 (only read if stuck): `.flat_map(|&p| ...)` is `map` where each item becomes
//        several items (r7_1). The closure may return an array: `[a, b, c]` is iterable.
// HINT 2: red is `(p >> 16) as u8`; `as u8` keeps only the low 8 bits, so green is
//        `(p >> 8) as u8` and blue is `p as u8`.
// HINT 3: `out.extend(pixels.iter().flat_map(|&p| [ ... ]));`
/// The bytes of a P6 file with these pixels.
pub fn encode_ppm(_pixels: &[u32], _width: usize, _height: usize) -> Vec<u8> {
    todo!("TODO-3 encode_ppm")
}

// TODO(you) TODO-6 (part 2): next_screenshot_path (~4 lines).
//
//   The first of  <dir>/raycast-screenshot-1.ppm, -2.ppm, -3.ppm ... that does NOT exist
//   yet. (Press F12 twice and you get two files, not one overwritten.)
//   `Path::exists()` asks the file system.
//
// HOW TO APPROACH IT: you are looking for the first number n for which a test is true.
//   `(1..)` is an ENDLESS range (r7_1): `map` each n to a path, `find` the first free one.
//   `find` returns an Option, because in general a search can fail. Here the range never
//   ends, so it cannot. What does that make `.expect("...")` (r4_3)? Write that reason in
//   the expect message.
// HINT 1 (only read if stuck): `dir.join(format!("raycast-screenshot-{n}.ppm"))` builds
//        the path (r6_1: a Path is not a string, but format! gives you one to join).
// HINT 2: (1..).map(|n| dir.join(...)).find(|p| !p.exists())
// HINT 3: the closure in `map` is `|n| ...`; the closure in `find` receives a `&PathBuf`.
/// The first screenshot file name in `dir` that is not taken.
pub fn next_screenshot_path(_dir: &Path) -> PathBuf {
    todo!("TODO-6 next_screenshot_path")
}

#[cfg(test)]
#[path = "../tests/r7/ppm_tests.rs"]
mod ppm_tests;
// =====================================================================================
//  BLOCK C: lessons/resources.rs   (a NEW file, ready-made: copy down to BLOCK D)
// =====================================================================================
//! Everything the game loads from disk, loaded once, before the window opens.

use crate::error::GameError;
use crate::ppm::load_ppm;
use crate::texture::Image;
use std::path::Path;

/// Where `walls.ppm` lives: the `lessons/assets` folder of this project.
pub const ASSETS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/lessons/assets");

/// The loaded assets. R8 adds the sprites.
#[derive(Debug, Clone)]
pub struct Resources {
    /// The wall atlas: three 64 x 64 tiles stacked vertically (stone, brick, wood).
    pub walls: Image,
}

impl Resources {
    /// Loads `walls.ppm` from `dir`. A problem comes back as `GameError::Texture` with
    /// the path of the file, like `GameError::Map` in R6.
    pub fn load(dir: &Path) -> Result<Resources, GameError> {
        let path = dir.join("walls.ppm");
        // `map_err` turns the PpmError into a GameError. The closure KNOWS `path` (it
        // captures it by reference): that is why `?` with a From impl could not do this.
        let walls = load_ppm(&path).map_err(|source| GameError::Texture {
            path: path.display().to_string(),
            source,
        })?;
        Ok(Resources { walls })
    }

    /// Three solid 4 x 4 tiles (0x111111, 0x222222, 0x333333) for tests: no file needed.
    pub fn placeholder() -> Resources {
        let mut pixels = Vec::new();
        for colour in [0x111111, 0x222222, 0x333333] {
            pixels.extend(std::iter::repeat_n(colour, 16));
        }
        Resources {
            walls: Image::new(4, 12, pixels),
        }
    }
}

#[cfg(test)]
#[path = "../tests/r7/resources_tests.rs"]
mod resources_tests;
// =====================================================================================
//  BLOCK D: lessons/raycast.rs   (goes INTO your file; TODO-4)
// =====================================================================================
//
//  Add these `use` lines if you do not have them: nothing new from other modules.
//  Paste everything below ABOVE your cast_ray. Keep your old cast_ray until step 5 of
//  the guide, in a scratch file, so you can compare.
//  Change the test include at the bottom of raycast.rs from tests/r6/ to tests/r7/.

/// One cell the ray enters, in order along the ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// Column of the cell.
    pub map_x: i32,
    /// Row of the cell.
    pub map_y: i32,
    /// Which kind of grid line the ray crossed to enter this cell.
    pub side: Side,
    /// Where the ray enters the cell: the PERPENDICULAR distance, in units of the length
    /// of `dir`. Exactly the `dist` of the Hit if this cell is a wall.
    pub dist: f64,
}

/// The cells a ray enters, one after the other, until it leaves the map.
///
/// It is an [`Iterator`]: it does NOT stop at walls (that is `cast_ray`'s job).
/// It BORROWS the map, so it cannot outlive it: that is the `'a`.
pub struct RaySteps<'a> {
    map: &'a Map,
    map_x: i32,
    map_y: i32,
    step_x: i32,
    step_y: i32,
    side_dist: Vec2, // distance along the ray to the NEXT vertical / horizontal line
    delta: Vec2,     // distance along the ray between two vertical / two horizontal lines
}

impl<'a> RaySteps<'a> {
    /// The setup of your R4 DDA: the starting cell, the step directions, the first
    /// `side_dist`s. A zero component of `dir` gives an infinite distance (r4_1).
    pub fn new(map: &'a Map, origin: Vec2, dir: Vec2) -> RaySteps<'a> {
        let map_x = origin.x.floor() as i32;
        let map_y = origin.y.floor() as i32;
        // Distance along the ray between two grid lines; infinite if it never crosses them.
        let between_lines = |d: f64| {
            if d == 0.0 {
                f64::INFINITY
            } else {
                (1.0 / d).abs()
            }
        };
        let delta = Vec2::new(between_lines(dir.x), between_lines(dir.y));
        let (step_x, first_x) = if dir.x < 0.0 {
            (-1, (origin.x - map_x as f64) * delta.x)
        } else if dir.x > 0.0 {
            (1, (map_x as f64 + 1.0 - origin.x) * delta.x)
        } else {
            (1, f64::INFINITY)
        };
        let (step_y, first_y) = if dir.y < 0.0 {
            (-1, (origin.y - map_y as f64) * delta.y)
        } else if dir.y > 0.0 {
            (1, (map_y as f64 + 1.0 - origin.y) * delta.y)
        } else {
            (1, f64::INFINITY)
        };
        RaySteps {
            map,
            map_x,
            map_y,
            step_x,
            step_y,
            side_dist: Vec2::new(first_x, first_y),
            delta,
        }
    }
}

// TODO(you) TODO-4 (part 1): RaySteps::next (~15 lines).
//
//   ONE step of your R4 DDA loop, WITHOUT the wall check:
//     1. pick the axis with the smaller side_dist (a tie may go to either axis);
//     2. `dist` = that side_dist (the line you are about to cross is `dist` away);
//     3. add that axis's `delta` to its side_dist, and move map_x (or map_y) by its step;
//     4. if `self.map.get(map_x, map_y)` is None, the ray left the map: return None;
//        otherwise return Some(Step { map_x, map_y, side, dist }).
//   Returning None means "the iterator is finished": `for` and `collect` stop there.
//   The first steps from (1.5, 1.5) going east (1, 0) on "#####/#P..#/#####":
//       Step { 2, 1, X, 0.5 }, Step { 3, 1, X, 1.5 }, Step { 4, 1, X, 2.5 }, then None.
//
//   NOTE the difference from R4: there `dist` was `side_dist - delta` AFTER the step. Here
//   you take `side_dist` BEFORE adding the delta. It is the same number.
//
// HOW TO APPROACH IT: copy the body of your R4 loop into `next`, delete the `loop` and the
//   Tile::Wall arm, and turn the `return`s into the return value of this one call. The
//   state that the loop kept in local variables lives in `self` now (that is the whole
//   idea of r7_2: an iterator is a struct with a `next` method).
//   Run `cargo test ray_steps` and look at which tests change.
// HINT 1 (only read if stuck): `self.side_dist.x < self.side_dist.y` chooses the axis. Two
//        branches, each ending in `Side::X` or `Side::Y`.
// HINT 2: inside an `if` branch: `let dist = self.side_dist.x; self.side_dist.x += self.delta.x;
//        self.map_x += self.step_x;`
// HINT 3: after the branches: `self.map.get(self.map_x, self.map_y)?;` is a legal line:
//        `?` on an Option returns None from the function (r4_3 and r6_2). You do not need
//        the tile itself here.
impl Iterator for RaySteps<'_> {
    type Item = Step;

    fn next(&mut self) -> Option<Step> {
        todo!("TODO-4 next")
    }
}

// TODO(you) TODO-4 (part 2): cast_ray as an iterator chain (~12 lines, and DELETE your loop).
//
//   The same signature, the same results (EVERY R4 and R6 test of cast_ray must pass
//   unchanged), but now the body is ONE chain:
//
//       RaySteps::new(map, origin, dir)
//           .take_while( ... )      // stop when the distance passes MAX_RAY_DIST
//           .find_map( ... )        // the first step that is a wall -> Some(Hit)
//
//   `find_map` calls your closure on each Step until it returns Some, and returns that.
//   If the steps run out (or take_while stops) it returns None.
//   The closure: look at `map.get(step.map_x, step.map_y)`; for `Some(Tile::Wall(kind))`
//   build the Hit, for anything else return None. `wall_x` is computed as in R4, with
//   `step.dist` where R4 had its dist. (The `Hit` struct is unchanged.)
//
// HOW TO APPROACH IT: first build the chain with a closure that always returns None and
//   check that the code compiles. Then fill the closure. The closure uses `map`, `origin`
//   and `dir` from the function around it: it CAPTURES them (r7_1). Nothing needs `move`.
// HINT 1 (only read if stuck): `|s| s.dist <= MAX_RAY_DIST` for take_while. The closure
//        gets `&Step`; field access works through the reference (auto-deref).
// HINT 2: .find_map(|s| match map.get(s.map_x, s.map_y) {
//            Some(Tile::Wall(kind)) => Some(Hit { /* ... */ }),
//            _ => None,
//        })
// HINT 3: the wall_x formula moves unchanged from your R4 loop into that arm. The hit
//        point is `origin + dir * s.dist` (Vec2 operators, R4): use its x or y by side.

// =====================================================================================
//  BLOCK E: lessons/render.rs   (goes INTO your file; TODO-5 and TODO-6)
// =====================================================================================
//
//  Add to the `use` lines at the top of render.rs (adjust to your own style):
//      use crate::draw::{HEIGHT, WIDTH, shade};
//      use crate::map::{Map, Tile};
//      use crate::raycast::{Hit, Side, cast_ray};
//      use crate::texture::{Image, Texture, sample};
//      use crate::vec2::Vec2;
//  Change the test include at the bottom of render.rs from tests/r6/ to tests/r7/.
//  render_3d CHANGES: it gets a fourth parameter, `walls: &Image` (TODO-5, below).

// TODO(you) TODO-5 (part 1): tex_u (~8 lines).
//
//   Which column of the texture, as a fraction in [0, 1): `hit.wall_x`, but MIRRORED on
//   the two kinds of face where the texture would otherwise read backwards:
//     Side::X (an east or west face) when ray_dir.x > 0     -> 1.0 - wall_x
//     Side::Y (a north or south face) when ray_dir.y < 0    -> 1.0 - wall_x
//     every other case                                      -> wall_x
//   (C M9 had the same rule. Why these two? Stand in front of a wall and look at it:
//   as you walk AROUND a pillar, your "left to right" is the wall's "high to low" on
//   half of its faces. wall_x always grows with x or y, not with what you see.)
//     Hit { side: X, wall_x: 0.25 }:  dir (1, 0) -> 0.75     dir (-1, 0) -> 0.25
//     Hit { side: Y, wall_x: 0.25 }:  dir (0, -1) -> 0.75    dir (0, 1) -> 0.25
//
// HOW TO APPROACH IT: a `match hit.side` with an `if` inside each arm, or one `let flip =
//   match ... { ... };` and one `if flip`. Write the four rows above as your four test cases.
// HINT 1 (only read if stuck): the result is `1.0 - wall_x` or `wall_x`: decide `flip` (a bool) first.
// HINT 2: let flip = match hit.side { Side::X => ray_dir.x > 0.0, Side::Y => ray_dir.y < 0.0 };
// HINT 3: if flip { 1.0 - hit.wall_x } else { hit.wall_x }
/// The horizontal position on the texture (0 to 1) of the place a ray hit.
pub fn tex_u(_hit: &Hit, _ray_dir: Vec2) -> f64 {
    todo!("TODO-5 tex_u")
}

// TODO(you) TODO-5 (part 2): draw_textured_column (~15 lines). The textured version of
//   the wall slice of your R4 render_3d.
//
//   Draws ONE screen column `x`: the wall slice of `hit`, each row coloured with the
//   texture. ONLY the wall rows are written: the ceiling and the ground are already there.
//     - the rows are `column_span(hit.dist)`: (top, bottom), clipped to the screen (R4);
//     - the slice is `h = HEIGHT / hit.dist` rows tall BEFORE clipping, and its top row is
//       `(HEIGHT - h) / 2`, which can be NEGATIVE (a wall right in front of you). Row y
//       of the screen shows texture height fraction  v = (y - that top) / h.
//       So when the wall is clipped you see the MIDDLE of the texture; squeezing the
//       whole texture into the visible rows would look wrong: the test checks it.
//     - u = tex_u(hit, ray_dir) for the whole column;
//     - the colour is `sample(tex, u, v)`; for Side::Y faces it is darker:
//       shade(colour, Y_SIDE_SHADE) (R4).
//   `<T: Texture>`: it works with an Image, a TextureView or a Checker (r7_2).
//
//   THE COLUMN WALK, with an iterator (r7_1). In R4 you wrote `pixels[y * WIDTH + x] = c`
//   in a `for y` loop. Here the loop is
//       for (px, y) in pixels.iter_mut().skip(top * WIDTH + x).step_by(WIDTH).zip(top..bottom)
//   `iter_mut` hands out `&mut u32` to each pixel, `skip` starts at pixel (x, top),
//   `step_by(WIDTH)` jumps one screen row at a time, so only the pixels of column x come out;
//   `zip(top..bottom)` pairs each with its row number y and ends the loop at `bottom`.
//   (That is the whole point: no index arithmetic in the loop body, and no bounds check.)
//
// HOW TO APPROACH IT: in this order, running `cargo test textured_column` after each:
//   1. step by step on paper for dist 2.5: h = 80, top = 60, row 100 -> v = 0.5.
//   2. the loop with a FIXED colour: the rows 60..140 appear.
//   3. `sample` with v and u, then the shade.
//   4. then the clipped case (dist 0.5): h = 400, top = -100: rows 0..200 and v from 0.25.
// HINT 1 (only read if stuck): `step_by(WIDTH)` after `skip(n)`: the first pixel is n, then
//        n + WIDTH, n + 2 * WIDTH ... Draw 3 rows of a 4-wide grid on paper.
// HINT 2: all in f64 for the maths: `let h = HEIGHT as f64 / hit.dist;`
//        `let top_f = (HEIGHT as f64 - h) / 2.0;`  and v = (y as f64 - top_f) / h
// HINT 3: inside the loop: `let colour = sample(tex, u, v);` then
//        `*px = if hit.side == Side::Y { shade(colour, Y_SIDE_SHADE) } else { colour };`
/// Draws the wall slice of `hit` in screen column `x`, textured with `tex`.
pub fn draw_textured_column<T: Texture>(
    _pixels: &mut [u32],
    _x: usize,
    _hit: &Hit,
    _ray_dir: Vec2,
    _tex: &T,
) {
    todo!("TODO-5 draw_textured_column")
}

// TODO(you) TODO-5 (part 3): render_3d uses it. Your R4 render_3d changes in two places:
//   - the signature: `pub fn render_3d(pixels: &mut [u32], map: &Map, player: &Player, walls: &Image)`
//   - where it drew the slice with a flat colour, it now gets the texture of the wall's
//     kind and calls draw_textured_column:
//         if let Some(tex) = walls.tile_view(hit.kind.atlas_index()) {
//             draw_textured_column(pixels, x, &hit, ray, &tex);
//         }
//     (`tile_view` returns an Option: there is nothing to draw if the atlas has too few
//     tiles; Game then shows only ceiling and ground for that wall. Think: is that the
//     right behaviour or should it panic? Write your answer in a comment.)
//   Game::new and Game::draw change as well: guide, step 1.

// TODO(you) TODO-6 (part 1): wall_count (~3 lines).
//
//   How many tiles of the map are walls (of any kind)?  "#####/#P..#/#####" -> 12.
//   ONE iterator chain over `map.tiles()` (BLOCK F gives you the accessor): `filter` and
//   `count` (r7_1). No loop, no counter variable.
//
// HINT 1 (only read if stuck): `.iter()` gives `&Tile`. The predicate for `filter` gets a
//        reference to THAT, so a `&&Tile` (r7_1, mistake 2).
// HINT 2: the test "is it a wall" is `matches!(t, Tile::Wall(_))`. Does it work on a `&&Tile`? Try.
// HINT 3: map.tiles().iter().filter(|t| matches!(t, Tile::Wall(_))).count()
/// The number of wall tiles in the map.
pub fn wall_count(_map: &Map) -> usize {
    todo!("TODO-6 wall_count")
}

// =====================================================================================
//  BLOCK F: three small ready-made additions
// =====================================================================================
//
//  (1) lessons/map.rs: add inside your `impl Map`, and a new `impl WallKind` block:

/// The tiles, row by row (tile (x, y) is `tiles()[y * width + x]`).
pub fn tiles(&self) -> &[Tile] {
    &self.tiles
}

impl WallKind {
    /// Which tile of the wall atlas this kind uses: stone 0, brick 1, wood 2.
    pub fn atlas_index(self) -> usize {
        match self {
            WallKind::Stone => 0,
            WallKind::Brick => 1,
            WallKind::Wood => 2,
        }
    }
}

//  (2) lessons/error.rs: add the `use` line and the new variant, and the new arms.
//      (If your WindowError / GameError names differ, adapt.)
//
//      use crate::ppm::PpmError;
//
//      inside `enum GameError`:
//          /// A texture file could not be loaded: the path, and why.
//          Texture {
//              /// The path of the texture file.
//              path: String,
//              /// What was wrong with it.
//              source: PpmError,
//          },
//
//      inside `impl fmt::Display for GameError`'s match:
//          GameError::Texture { path, source } => write!(f, "{path}: {source}"),
//
//      inside `fn source` of `impl Error for GameError`:
//          GameError::Texture { source, .. } => Some(source),
//      (and change the test include to tests/r7/error_tests.rs)
//
//  (3) lessons/lib.rs: add three lines:
//          pub mod ppm;
//          pub mod resources;
//          pub mod texture;

// =====================================================================================
//  BLOCK G: lessons/main.rs   (what changes in `run`; TODO-6 part 3)
// =====================================================================================
//
//  Your `run` from R6 changes in four places. The steps, in order:
//
//   1. After the map loads and BEFORE the window opens (a bad texture must not flash a
//      window either):
//          let resources = Resources::load(Path::new(ASSETS_DIR))?;
//      The `?` works because Resources::load returns a GameError already.
//   2. Print the level size and wall count (this is where wall_count is used):
//          level: 20x12, 96 walls          (your own numbers)
//      Do it BEFORE `Game::new(map, ...)`: that moves the map (r2_2).
//   3. `Game::new(map, resources)`: Game gets a new field `resources: Resources`, and
//      Game::draw passes `&self.resources.walls` to render_3d.
//   4. F12 (an edge, like M and Tab: one screenshot per press). In the loop, after
//      game.draw(&mut pixels):
//        - a KeyEdge `shot_key`, created before the loop; `shot_key.pressed(keys.contains(&Key::F12))`
//          EVERY frame (r4_3: an edge detector must see every frame);
//        - on a press: the folder is  $HOME/Desktop  (std::env::var("HOME") is a Result
//          (r6_2); `unwrap_or_else(|_| ".".to_string())` falls back to the current folder);
//          path = next_screenshot_path(&dir); bytes = encode_ppm(&pixels, WIDTH, HEIGHT);
//          fs::write(&path, bytes);
//        - on success print  saved <path>   (path.display());
//          on Err(e) print  screenshot failed: <e>  with eprintln! and KEEP PLAYING.
//          A `match` on the write result, NOT `?`: a failed screenshot must not end the
//          game (compare: a bad map in `run` DOES end it). Say that in a comment.
//
//  HINT 1 (only read if stuck): the screenshot is taken AFTER game.draw and BEFORE (or
//         after, it is the same pixels) window.frame.
//  HINT 2: `HOME` is missing only in very odd environments; a missing Desktop folder gives
//         an io::Error from fs::write: the `match` covers it.
//  HINT 3: `let dir = std::path::PathBuf::from(home).join("Desktop");`
//
