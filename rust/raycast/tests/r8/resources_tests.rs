// Tests for resources.rs (R7, extended in R8 with the sprites). Don't edit this file.
//
// Include it at the bottom of lessons/resources.rs (BLOCK C already has it):
//
//     #[cfg(test)]
//     #[path = "../tests/r8/resources_tests.rs"]
//     mod resources_tests;
//
// `use super::*;` = Resources, ASSETS_DIR, SPRITE_NAMES, load_sprites, and what resources.rs
// imports (GameError, Path, HashMap).
// Needs the real files lessons/assets/walls.ppm (R7) and lessons/assets/sprites/*.ppm (R8
// guide, step 1), and TODO-4 (load_sprites) for the last three tests.

use super::*;
use crate::texture::Texture;

#[test]
fn placeholder_has_three_solid_tiles() {
    let r = Resources::placeholder();
    for (i, colour) in [0x111111u32, 0x222222, 0x333333].into_iter().enumerate() {
        let tile = r.walls.tile_view(i).expect("tile exists");
        assert_eq!((tile.width(), tile.height()), (4, 4));
        assert!(tile.pixels().iter().all(|&p| p == colour), "tile {i}");
    }
    assert!(r.walls.tile_view(3).is_none());
}

#[test]
fn placeholder_has_three_solid_sprites() {
    let r = Resources::placeholder();
    assert_eq!(r.sprites.len(), 3);
    for (name, colour) in [("barrel", 0x8B4513u32), ("coin", 0x00FF00), ("guard", 0x0000FF)] {
        let img = r.sprites.get(name).expect("sprite exists");
        assert_eq!((img.width(), img.height()), (4, 4));
        assert!(img.pixels().iter().all(|&p| p == colour), "{name}");
    }
}

#[test]
fn missing_dir_is_texture_error() {
    match Resources::load(Path::new("/no/such/dir")) {
        Err(GameError::Texture { path, source }) => {
            assert!(path.ends_with("walls.ppm"), "path was {path}");
            assert!(matches!(source, crate::ppm::PpmError::Io(_)));
        }
        Err(other) => panic!("expected GameError::Texture, got {other:?}"),
        Ok(_) => panic!("expected an error"),
    }
}

#[test]
fn load_sprites_reads_all() {
    let dir = Path::new(ASSETS_DIR).join("sprites");
    let sprites = load_sprites(&dir, &SPRITE_NAMES).expect("the three sprite files load");
    assert_eq!(sprites.len(), 3);
    for name in SPRITE_NAMES {
        let img = sprites.get(name).unwrap_or_else(|| panic!("no sprite {name}"));
        assert_eq!((img.width(), img.height()), (32, 32), "{name}");
    }
    // The corner of every sprite is the see-through colour (magenta).
    assert_eq!(sprites["coin"].texel(0, 0), 0xFF00FF);
}

#[test]
fn load_sprites_missing_file_is_texture_error() {
    let dir = Path::new(ASSETS_DIR).join("sprites");
    match load_sprites(&dir, &["coin", "nope"]) {
        Err(GameError::Texture { path, source }) => {
            assert!(path.ends_with("nope.ppm"), "path was {path}");
            assert!(matches!(source, crate::ppm::PpmError::Io(_)));
        }
        Err(other) => panic!("expected GameError::Texture, got {other:?}"),
        Ok(_) => panic!("expected an error"),
    }
    assert!(load_sprites(&dir, &[]).expect("no names, no work").is_empty());
}

#[test]
fn load_real_assets() {
    let r = Resources::load(Path::new(ASSETS_DIR)).expect("walls.ppm and the sprites load");
    assert_eq!((r.walls.width(), r.walls.height()), (64, 192));
    assert!(r.walls.tile_view(2).is_some());
    assert!(r.walls.tile_view(3).is_none());
    assert_eq!(r.sprites.len(), 3);
    assert!(r.sprites.contains_key("guard"));
}
