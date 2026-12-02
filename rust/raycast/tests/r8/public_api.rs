// Integration test for the PUBLIC surface of your library (R5, TODO-1 and TODO-2; R6: the
// map comes from parse_map; R7: the texture API is public too; R8: so are entities and sprites). Don't edit this file.
// Change the path of its [[test]] table in
// Cargo.toml from tests/r7/public_api.rs to tests/r8/public_api.rs.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "public_api"
//     path = "tests/r8/public_api.rs"
//
// Run it:  cargo test --test public_api      Expected at the end: 4 passed.
//
// This file is a separate crate. It can only use what is `pub`. So the line of this test
// that fails to compile tells you which module / item you forgot to make `pub`.
//
// What must NOT compile from here (you prove it in TODO-2; do not leave it in the file):
//     raycast::draw::clip_span(0, 5, 320);   // pub(crate): error[E0603]
//     map.tiles                              // private field: error[E0616]

use raycast::draw::{HEIGHT, WIDTH, rgb};
use raycast::entity::{Action, Barrel, Coin, Entity, Shared, World, census, spawn};
use raycast::game::Game;
use raycast::map::{Spawn, SpawnKind, parse_map};
use raycast::ppm::{encode_ppm, parse_ppm};
use raycast::raycast::RaySteps;
use raycast::raycast::cast_ray;
use raycast::render::sprites::{MISSING, TRANSPARENT, draw_sprites, project, sprite_draws};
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

// R8: the new public surface. Each line fails to compile if you forgot a `pub`.
#[test]
fn entity_surface_is_usable() {
    let map = parse_map("#####\n#Pbc#\n#g..#\n#####").unwrap();
    assert_eq!(map.spawns().len(), 3);

    // The factory and the census, through the trait object.
    let mut entities: Vec<Box<dyn Entity>> = map.spawns().iter().map(spawn).collect();
    assert_eq!(census(&entities)["coin"], 1);
    entities.push(Box::new(Barrel::new(Vec2::new(1.5, 1.5))));
    assert_eq!(entities.len(), 4);

    // An entity update with the public context types.
    let mut coin = Coin::new(Vec2::new(2.0, 2.0));
    let mut shared = Shared::default();
    let world = World {
        map: &map,
        player_pos: Vec2::new(2.1, 2.0),
    };
    assert_eq!(coin.update(&world, &mut shared, 0.1), Action::Remove);
    assert_eq!(shared.coins, 1);
    let _ = Spawn {
        kind: SpawnKind::Guard,
        pos: Vec2::new(0.0, 0.0),
    };
}

#[test]
fn sprite_surface_is_usable() {
    let map = parse_map("#####\n#P.c#\n#####").unwrap();
    let game = Game::new(map, Resources::placeholder());
    assert_eq!(game.entity_count(), 1);
    assert_eq!(game.shared().coins, 0);

    let player = game.player();
    let p = project(Vec2::new(3.5, 1.5), player).expect("2 tiles in front of the player");
    assert_eq!(p.screen_x, 160);
    assert_eq!(MISSING.size, 16);
    assert_eq!(TRANSPARENT, 0xFF00FF);

    let draws = sprite_draws(game.entities(), player.pos());
    assert_eq!(draws.len(), 1);
    let resources = Resources::placeholder();
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    draw_sprites(&mut pixels, &[f64::INFINITY; WIDTH], &draws, player, &resources.sprites);
    assert_eq!(pixels[(HEIGHT / 2) * WIDTH + WIDTH / 2], 0x00FF00, "the coin");
}
