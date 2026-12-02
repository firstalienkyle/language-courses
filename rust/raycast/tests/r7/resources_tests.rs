// Tests for resources.rs (R7). Don't edit this file.
//
// Include it at the bottom of lessons/resources.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r7/resources_tests.rs"]
//     mod resources_tests;
//
// `use super::*;` = Resources, ASSETS_DIR, and what resources.rs imports (GameError, Path).
// Needs the real atlas in lessons/assets/walls.ppm (guide, step 1) and TODO-3 (load_ppm).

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
fn load_real_assets() {
    let r = Resources::load(Path::new(ASSETS_DIR)).expect("lessons/assets/walls.ppm loads");
    assert_eq!((r.walls.width(), r.walls.height()), (64, 192));
    assert!(r.walls.tile_view(2).is_some());
    assert!(r.walls.tile_view(3).is_none());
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
