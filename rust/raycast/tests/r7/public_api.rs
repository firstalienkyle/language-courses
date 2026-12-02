// Integration test for the PUBLIC surface of your library (R5, TODO-1 and TODO-2; R6: the
// map comes from parse_map; R7: the texture API is public too). Don't edit this file.
// Change the path of its [[test]] table in
// Cargo.toml from tests/r6/public_api.rs to tests/r7/public_api.rs.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "public_api"
//     path = "tests/r7/public_api.rs"
//
// Run it:  cargo test --test public_api      Expected at the end: 2 passed.
//
// This file is a separate crate. It can only use what is `pub`. So the line of this test
// that fails to compile tells you which module / item you forgot to make `pub`.
//
// What must NOT compile from here (you prove it in TODO-2; do not leave it in the file):
//     raycast::draw::clip_span(0, 5, 320);   // pub(crate): error[E0603]
//     map.tiles                              // private field: error[E0616]

use raycast::draw::{WIDTH, rgb};
use raycast::map::parse_map;
use raycast::ppm::{encode_ppm, parse_ppm};
use raycast::raycast::RaySteps;
use raycast::raycast::cast_ray;
use raycast::resources::Resources;
use raycast::texture::{Checker, Texture, sample};
use raycast::vec2::Vec2;

#[test]
fn public_surface_is_usable() {
    assert_eq!(rgb(1, 2, 3), 0x010203);
    assert_eq!(WIDTH, 320);
    assert_eq!(Vec2::new(3.0, 4.0).length(), 5.0);

    let map = parse_map("#####\n#P..#\n#####").unwrap();
    let hit = cast_ray(&map, map.start(), Vec2::new(1.0, 0.0)).expect("east wall");
    assert_eq!(hit.map_x, 4);
}

// R7: the new public surface. Each line fails to compile if you forgot a `pub`.
#[test]
fn texture_surface_is_usable() {
    let checker = Checker {
        size: 8,
        cell: 4,
        a: 1,
        b: 2,
    };
    assert_eq!(checker.width(), 8);
    assert_eq!(sample(&checker, 0.6, 0.1), 2);

    let resources = Resources::placeholder();
    assert_eq!(resources.walls.width(), 4);
    let tile = resources.walls.tile_view(1).expect("brick tile");
    assert_eq!(sample(&tile, 0.5, 0.5), 0x222222);

    let bytes = encode_ppm(&[0x010203], 1, 1);
    assert_eq!(parse_ppm(&bytes).unwrap().pixels(), &[0x010203]);

    let map = parse_map("#####\n#P..#\n#####").unwrap();
    let steps = RaySteps::new(&map, map.start(), Vec2::new(1.0, 0.0)).count();
    assert_eq!(steps, 3);
}
