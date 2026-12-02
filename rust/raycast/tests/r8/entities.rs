// Integration tests for entities in the whole game (R8, TODO-5). Don't edit this file.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "entities"
//     path = "tests/r8/entities.rs"
//
// Run it:  cargo test --test entities      Expected at the end: 4 passed.
//
// These tests run the real `Game` (no window): they press keys by passing a slice of
// `Key`s to `update`, as the main loop does. They need TODO-1, TODO-2, TODO-3 and TODO-5.
//
// Order of work inside Game::update (the tests depend on it): the player moves FIRST, then
// every entity is updated with the player's NEW position.

use raycast::game::Game;
use raycast::map::parse_map;
use raycast::resources::Resources;
use raycast::window::Key;

#[test]
fn walking_over_coin_collects_it() {
    // The player starts at x = 1.5 facing east and walks 0.3 per update (dt 0.1). The coin
    // is at x = 2.5: after two updates the player is at 2.1, 0.4 away (< 0.5): collected.
    let map = parse_map("######\n#Pc..#\n######").unwrap();
    let mut game = Game::new(map, Resources::placeholder());
    assert_eq!(game.entity_count(), 1);
    assert_eq!(game.shared().coins, 0);
    game.update(&[Key::W], 0.1);
    assert_eq!(game.shared().coins, 0, "0.7 away: not yet");
    for _ in 0..2 {
        game.update(&[Key::W], 0.1);
    }
    assert_eq!(game.shared().coins, 1, "collected exactly once");
    assert_eq!(game.entity_count(), 0, "and removed from the list");
}

#[test]
fn barrels_and_far_guards_change_nothing() {
    // A barrel is never removed. The guard is 6 tiles away along the corridor: no alarm.
    let map = parse_map("#########\n#Pb....g#\n#########").unwrap();
    let mut game = Game::new(map, Resources::placeholder());
    assert_eq!(game.entity_count(), 2);
    game.update(&[], 0.1);
    assert_eq!(game.entity_count(), 2);
    assert_eq!(game.shared().coins, 0);
    assert!(!game.shared().alarm);
    assert!(!game.shared().caught);
}

#[test]
fn guard_raises_the_alarm_for_everyone() {
    // Two guards; only the near one is close enough to raise the alarm by itself.
    // Player at 1.5, guard A at 3.5 (2.0 away: alarm), guard B at 9.5 (8.0 away).
    let map = parse_map("###########\n#P.g.....g#\n###########").unwrap();
    let mut game = Game::new(map, Resources::placeholder());
    game.update(&[], 0.1);
    assert!(game.shared().alarm, "guard A saw the player");
    assert_eq!(game.entity_count(), 2, "guards are never removed");
}

#[test]
fn caught_resets_player() {
    // The player walks east, the guard (at 3.5) comes west. They meet after about 5 updates
    // of 0.1 s; then the game puts the player back at the start and clears `caught`.
    let map = parse_map("######\n#P.g.#\n######").unwrap();
    let mut game = Game::new(map, Resources::placeholder());
    let start = game.map().start();
    let mut last_x = game.player().pos().x;
    let mut reset_seen = false;
    for call in 1..=10 {
        game.update(&[Key::W], 0.1);
        let x = game.player().pos().x;
        if x < last_x {
            // The only way the player's x can go DOWN here is the reset.
            reset_seen = true;
            assert_eq!(game.player().pos(), start, "call {call}: back at the start");
            assert!(!game.shared().caught, "the flag is cleared again");
            break;
        }
        last_x = x;
    }
    assert!(reset_seen, "the guard must catch the player within 10 updates");
}
