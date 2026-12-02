// Integration tests for `Game` (R5, TODO-3; R6: the map now comes from parse_map).
// Don't edit this file. Change the path of its [[test]] table in Cargo.toml from
// tests/r5/game.rs to tests/r6/game.rs.
//
// An INTEGRATION test is a separate crate that uses your library like any other user:
// only `pub` items are visible. Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "game"
//     path = "tests/r6/game.rs"
//
// Run it:  cargo test --test game      Expected at the end: 4 passed.
// Until TODO-1 (the split) is done it does not even compile ("unresolved import `raycast`").
// Until TODO-3 (Game) is done, the tests fail with "not yet implemented" or compile errors.

use raycast::game::Game;
use raycast::map::{Map, parse_map};
use raycast::render::ViewMode;
use raycast::window::Key;

fn small_map() -> Map {
    parse_map("#####\n#P..#\n#####").unwrap()
}

#[test]
fn game_starts_first_person_at_start() {
    let game = Game::new(small_map());
    assert_eq!(game.view(), ViewMode::FirstPerson);
    assert_eq!(game.player().pos(), game.map().start());
    assert!(game.minimap_shown());
}

#[test]
fn m_toggles_view_once_per_press() {
    let mut game = Game::new(small_map());
    game.update(&[Key::M], 0.016);
    assert_eq!(game.view(), ViewMode::TopDown);
    game.update(&[Key::M], 0.016); // still held: no second switch
    assert_eq!(game.view(), ViewMode::TopDown);
    game.update(&[], 0.016); // released
    game.update(&[Key::M], 0.016); // pressed again
    assert_eq!(game.view(), ViewMode::FirstPerson);
}

#[test]
fn tab_toggles_minimap() {
    let mut game = Game::new(small_map());
    game.update(&[Key::Tab], 0.016);
    assert!(!game.minimap_shown());
    game.update(&[Key::Tab], 0.016); // held: nothing
    assert!(!game.minimap_shown());
    game.update(&[], 0.016);
    game.update(&[Key::Tab], 0.016);
    assert!(game.minimap_shown());
}

#[test]
fn walking_moves_player() {
    let mut game = Game::new(small_map());
    game.update(&[Key::W], 0.1); // facing east (angle 0): x grows by 3.0 * 0.1
    let x = game.player().pos().x;
    assert!((x - 1.8).abs() < 1e-9, "x = {x}");
}
