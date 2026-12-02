// Integration test for the PUBLIC surface of your library (R5, TODO-1 and TODO-2).
// Don't edit this file.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "public_api"
//     path = "tests/r5/public_api.rs"
//
// Run it:  cargo test --test public_api      Expected at the end: 1 passed.
//
// This file is a separate crate. It can only use what is `pub`. So the line of this test
// that fails to compile tells you which module / item you forgot to make `pub`.
//
// What must NOT compile from here (you prove it in TODO-2; do not leave it in the file):
//     raycast::draw::clip_span(0, 5, 320);   // pub(crate): error[E0603]
//     map.tiles                              // private field: error[E0616]

use raycast::draw::{WIDTH, rgb};
use raycast::map::Map;
use raycast::raycast::cast_ray;
use raycast::vec2::Vec2;

#[test]
fn public_surface_is_usable() {
    assert_eq!(rgb(1, 2, 3), 0x010203);
    assert_eq!(WIDTH, 320);
    assert_eq!(Vec2::new(3.0, 4.0).length(), 5.0);

    let rows: [&[u8]; 3] = [b"#####", b"#P..#", b"#####"];
    let map = Map::from_rows(&rows);
    let hit = cast_ray(&map, map.start(), Vec2::new(1.0, 0.0)).expect("east wall");
    assert_eq!(hit.map_x, 4);
}
