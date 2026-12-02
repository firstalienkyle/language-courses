// Integration tests for `Game` (R5, TODO-3; R6: the map comes from parse_map; R7: Game::new takes the Resources).
// Don't edit this file. Change the path of its [[test]] table in Cargo.toml from
// tests/r6/game.rs to tests/r7/game.rs.
//
// An INTEGRATION test is a separate crate that uses your library like any other user:
// only `pub` items are visible. Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "game"
//     path = "tests/r7/game.rs"
//
// Run it:  cargo test --test game      Expected at the end: 5 passed.
// This is the R7 version: Game::new takes the Resources (guide, step 1).
// Before that, the file does not compile.

use raycast::game::Game;
use raycast::map::{Map, parse_map};
use raycast::render::ViewMode;
use raycast::resources::Resources;
use raycast::window::Key;

fn small_map() -> Map {
    parse_map("#####\n#P..#\n#####").unwrap()
}

#[test]
fn game_starts_first_person_at_start() {
    let game = Game::new(small_map(), Resources::placeholder());
    assert_eq!(game.view(), ViewMode::FirstPerson);
    assert_eq!(game.player().pos(), game.map().start());
    assert!(game.minimap_shown());
}

#[test]
fn m_toggles_view_once_per_press() {
    let mut game = Game::new(small_map(), Resources::placeholder());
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
    let mut game = Game::new(small_map(), Resources::placeholder());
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
    let mut game = Game::new(small_map(), Resources::placeholder());
    game.update(&[Key::W], 0.1); // facing east (angle 0): x grows by 3.0 * 0.1
    let x = game.player().pos().x;
    assert!((x - 1.8).abs() < 1e-9, "x = {x}");
}

#[test]
fn first_person_frame_uses_the_atlas() {
    // The placeholder atlas has solid tiles, so the middle of the screen (the stone wall
    // 2.5 away, facing east) is exactly the colour of tile 0. If this fails, `Game::draw`
    // does not pass the atlas on to render_3d.
    use raycast::draw::{HEIGHT, WIDTH};
    let game = Game::new(small_map(), Resources::placeholder());
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    game.draw(&mut pixels);
    assert_eq!(pixels[(HEIGHT / 2) * WIDTH + WIDTH / 2], 0x111111);
}
