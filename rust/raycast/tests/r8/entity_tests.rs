// Tests for entity.rs (R8, TODO-2 and TODO-3). Don't edit this file.
//
// Include it at the bottom of lessons/entity.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r8/entity_tests.rs"]
//     mod entity_tests;
//
// `use super::*;` = the trait, World, Shared, Action, the constants, Barrel, Coin, Guard,
// spawn, census, and what entity.rs imports (Map, Spawn, SpawnKind, Vec2, HashMap).
// Before TODO-2 / TODO-3 these panic with "not yet implemented".

use super::*;
use crate::map::test_map;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// A 4 x 2 room (tiles x = 1..=4, y = 1..=2), with the guard's spawn at (1, 1).
fn corridor() -> Map {
    test_map(&["######", "#g...#", "#P...#", "######"])
}

#[test]
fn barrel_stays() {
    let map = corridor();
    let mut barrel = Barrel::new(Vec2::new(2.5, 1.5));
    let mut shared = Shared::default();
    for _ in 0..10 {
        // even with the player standing on it
        let world = World {
            map: &map,
            player_pos: Vec2::new(2.5, 1.5),
        };
        assert_eq!(barrel.update(&world, &mut shared, 0.1), Action::Keep);
    }
    assert_eq!(barrel.pos(), Vec2::new(2.5, 1.5));
    assert_eq!(shared, Shared::default(), "a barrel changes nothing");
}

#[test]
fn coin_collected_once() {
    let map = corridor();
    let mut coin = Coin::new(Vec2::new(2.0, 2.0));
    let mut shared = Shared::default();

    // Far away (5, 5): nothing happens.
    let far = World {
        map: &map,
        player_pos: Vec2::new(5.0, 5.0),
    };
    assert_eq!(coin.update(&far, &mut shared, 0.1), Action::Keep);
    assert_eq!(shared.coins, 0);

    // Just outside the pickup radius (0.5): still nothing.
    let near_miss = World {
        map: &map,
        player_pos: Vec2::new(2.5, 2.0),
    };
    assert_eq!(coin.update(&near_miss, &mut shared, 0.1), Action::Keep);
    assert_eq!(shared.coins, 0);

    // Close (0.2 away): collected, and the coin asks to be removed.
    let close_by = World {
        map: &map,
        player_pos: Vec2::new(2.2, 2.0),
    };
    assert_eq!(coin.update(&close_by, &mut shared, 0.1), Action::Remove);
    assert_eq!(shared.coins, 1);
    assert!(!shared.alarm && !shared.caught);
}

#[test]
fn guard_patrols_and_turns() {
    // Guard spawned at tile (1, 1) = (1.5, 1.5). Walls keep it between x = 1.2 and 4.8
    // (the 0.2 clearance of `blocked`). It walks 0.15 per step and must turn around.
    let map = corridor();
    let mut guard = Guard::new(Vec2::new(1.5, 1.5));
    let mut shared = Shared::default();
    let world = World {
        map: &map,
        player_pos: Vec2::new(100.0, 100.0),
    };
    let mut last_x = guard.pos().x;
    let mut turned = false;
    let mut went_east = false;
    for _ in 0..50 {
        assert_eq!(guard.update(&world, &mut shared, 0.1), Action::Keep);
        let x = guard.pos().x;
        assert!((1.2 - 1e-9..=4.8 + 1e-9).contains(&x), "x = {x} left the corridor");
        assert!(close(guard.pos().y, 1.5), "patrol must not change y");
        if x > last_x {
            went_east = true;
        }
        if x < last_x {
            turned = true;
        }
        last_x = x;
    }
    assert!(went_east, "it starts by walking east");
    assert!(turned, "it must turn around at the wall");
    assert!(!shared.alarm && !shared.caught, "player far away: no alarm");
}

#[test]
fn guard_raises_alarm_and_chases() {
    // The player is 2.0 away (< ALARM_RADIUS 3.0, > CATCH_RADIUS 0.4).
    let map = corridor();
    let mut guard = Guard::new(Vec2::new(1.5, 1.5));
    let mut shared = Shared::default();
    let world = World {
        map: &map,
        player_pos: Vec2::new(3.5, 1.5),
    };
    guard.update(&world, &mut shared, 0.1);
    assert!(shared.alarm, "within 3 tiles: alarm");
    assert!(!shared.caught);
    for _ in 0..5 {
        guard.update(&world, &mut shared, 0.1);
    }
    // 6 updates of 0.1 s at chase speed 1.0: 0.6 toward the player (east), and not sideways.
    assert!(guard.pos().x > 1.5, "it must move toward the player");
    assert!(close(guard.pos().x, 2.1), "x = {}", guard.pos().x);
    assert!(close(guard.pos().y, 1.5));
}

#[test]
fn alarm_makes_every_guard_chase() {
    // This guard is 3.16 away from the player: it would NOT raise the alarm by itself,
    // but another guard already did (shared.alarm is true), so it chases.
    let map = corridor();
    let mut guard = Guard::new(Vec2::new(1.5, 1.5));
    let mut shared = Shared {
        alarm: true,
        ..Shared::default()
    };
    let world = World {
        map: &map,
        player_pos: Vec2::new(4.5, 2.5),
    };
    guard.update(&world, &mut shared, 0.1);
    assert!(guard.pos().x > 1.5, "moves toward the player in x");
    assert!(guard.pos().y > 1.5, "and in y");
    assert!(shared.alarm);
}

#[test]
fn guard_catches() {
    let map = corridor();
    let mut guard = Guard::new(Vec2::new(1.5, 1.5));
    let mut shared = Shared::default();
    let world = World {
        map: &map,
        player_pos: Vec2::new(1.8, 1.5), // 0.3 away: < CATCH_RADIUS
    };
    guard.update(&world, &mut shared, 0.1);
    assert!(shared.caught);
    assert!(shared.alarm);
}

#[test]
fn guard_exactly_on_the_player_does_not_produce_nan() {
    let map = corridor();
    let mut guard = Guard::new(Vec2::new(2.5, 1.5));
    let mut shared = Shared::default();
    let world = World {
        map: &map,
        player_pos: Vec2::new(2.5, 1.5),
    };
    guard.update(&world, &mut shared, 0.1);
    assert!(shared.caught);
    assert!(guard.pos().x.is_finite() && guard.pos().y.is_finite());
}

#[test]
fn spawn_makes_right_types() {
    let pos = Vec2::new(2.5, 1.5);
    for (kind, name) in [
        (SpawnKind::Barrel, "barrel"),
        (SpawnKind::Coin, "coin"),
        (SpawnKind::Guard, "guard"),
    ] {
        let e = spawn(&Spawn { kind, pos });
        assert_eq!(e.kind_name(), name);
        assert_eq!(e.sprite(), name);
        assert_eq!(e.pos(), pos);
    }
}

#[test]
fn census_counts() {
    let list: Vec<Box<dyn Entity>> = vec![
        Box::new(Barrel::new(Vec2::new(1.5, 1.5))),
        Box::new(Coin::new(Vec2::new(2.5, 1.5))),
        Box::new(Coin::new(Vec2::new(3.5, 1.5))),
        Box::new(Guard::new(Vec2::new(4.5, 1.5))),
    ];
    let counts = census(&list);
    let expected: HashMap<&'static str, usize> =
        [("barrel", 1), ("coin", 2), ("guard", 1)].into_iter().collect();
    assert_eq!(counts, expected);
    assert!(census(&[]).is_empty());
}
