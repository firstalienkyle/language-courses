# R8 "Entities": Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Learning-course note:** Tasks 4 and 5 are done **by the student**, not the agent. The agent prepares Tasks 1–3
> (assets, failing tests, lesson programs), reveals hints only when asked, then reviews the student's code.

**Goal:** Sprites in the world, each with its own behaviour: **barrels** stand still, **coins** disappear when you
walk over them (`coin 2/5`), and **guards** patrol, raise an alarm when you come within 3 tiles (then *all* guards
chase you), and send you back to the start if they catch you. Sprites are hidden correctly behind walls.

**Architecture:** `entity.rs` defines `trait Entity`; `Barrel`, `Coin` and `Guard` implement it, and the game keeps
a `Vec<Box<dyn Entity>>` (different types in one list: trait objects, where R7 used generics).
Entities never hold references to each other or to the game. Each `update` gets a read-only `World` (map, player
position) and a `&mut Shared` (alarm, coins, caught): **context passing**. That is the design decision for
the spec's open question: `Rc<RefCell<…>>` is taught and practised in `r8_3`, and the game deliberately keeps context passing
(no runtime borrow panics, no reference cycles, plain data for R9's threads). Sprite textures live in
`Resources::sprites: HashMap<String, Image>`, looked up by `entity.sprite()`, with a `Checker` fallback for a missing
name (the generic `draw_sprite<T: Texture>` handles both). `render_3d` now records each column's wall distance
in a `zbuf`. Sprites are sorted far → near (`sort_by` with `f64::total_cmp`) and drawn column by column, skipping
columns where the wall is closer and texels equal to `TRANSPARENT` (magenta).

**Map format extension (ruling):** `b` barrel, `c` coin, `g` guard, each standing on floor. All R6 rules (closed
border, one `P`, line/column errors) are unchanged.

**Tech Stack:** Rust 1.100 (edition 2024), cargo, `std::collections::HashMap`, `std::rc::Rc`, `std::cell::RefCell` (lesson only).

**Spec:** `course-plans/3-rust-course.md` (step R8)

## Global Constraints

- Rust standard library only. **No crates from crates.io**: `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]` stay empty; the build script uses only `std` (`std::process::Command`, `std::env`, `std::path`).
- Project: `~/Desktop/code/rust/raycast/`, containing only `Cargo.toml`, `lessons/` and `tests/` (plus `Cargo.lock`, and the hidden `.cargo/config.toml` that sets `target-dir = ".build"` so the build output is hidden, as in the C course). Package `raycast`, edition 2024, rustc/cargo 1.100 via rustup at `~/.cargo`.
- `Cargo.toml` paths: `package.build = "lessons/build.rs"`; `autobins = false`, `autoexamples = false`; `[[bin]] name = "raycast", path = "lessons/main.rs"`; from R5, `[lib] path = "lessons/lib.rs"`; each lesson program is an `[[example]]` with `path = "lessons/rN_k_<topic>.rs"`, run with `cargo run --example rN_k_<topic>`. Game modules sit next to `main.rs` in `lessons/`, and assets (maps, textures) in `lessons/assets/`.
- **Lessons are comments in code**, never markdown. Each lesson program starts with the explanation as `//` comments (Python, C and Rust side by side; worked examples as real code that runs; common mistakes with the exact rustc error code and message), followed by warm-up `TODO(you)`s and their expected output. Every game `TODO(you)` has a comment block above it: how to approach it, then `HINT 1`, `HINT 2` and `HINT 3` (each marked "only read if stuck"). Hints never contain the finished code.
- The window (R0–R9): the build script compiles `~/Desktop/code/c/raycast/lessons/window.c` (reached as `$CARGO_MANIFEST_DIR/../../c/raycast/lessons/window.c`; `~` never appears in a path) with `clang -std=c17 -O2 -c` into `OUT_DIR`, archives it with `ar rcs` as `libwindow.a`, and prints `cargo:rustc-link-search=native=<OUT_DIR>`, `cargo:rustc-link-lib=static=window`, `cargo:rustc-link-lib=framework=Cocoa`, `…=framework=CoreGraphics`, `…=framework=QuartzCore`, and `cargo:rerun-if-changed=` for `window.c`, `window.h` and `lessons/build.rs`. R10 replaces it.
- All `unsafe` lives in `lessons/window.rs` (R0–R9) / `lessons/platform/` (R10) behind a safe API, every block with a `// SAFETY:` comment. Enforced by `#![deny(unsafe_code)]` at the crate root, `#[allow(unsafe_code)]` only on that module, and `#![deny(clippy::undocumented_unsafe_blocks)]`. (Lesson programs that teach `unsafe` carry their own `#![allow(unsafe_code)]`; they are not part of the game.)
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test` green before a step is done.
- 320×200 at scale 3 (960×600 window). Pixels are `u32` `0x00RRGGBB`, row-major: pixel (x, y) is `pixels[y * WIDTH + x]`.
- Tests: R0–R4 tests are unit tests in `#[cfg(test)] mod tests` at the bottom of the `lessons/` file they test (a binary crate can't be reached from `tests/`). From R5, when the library crate exists, integration tests go in `tests/`. Tests never open a window: Cocoa must run on the main thread, and `cargo test` runs tests on worker threads.
- No git: no commit steps.

## Review Focus

1. **Sorting by `f64` must not panic**: `partial_cmp(..).unwrap()` panics on NaN; `total_cmp` never does. Pinned by `sort_handles_nan` (Task 2).
2. **Sprites behind the camera or off-screen**: `project` returns `None` for depth ≤ 0.1; a sprite half off the right edge draws its visible half without indexing out of range. Pinned by `project_cases` and `sprite_partly_off_screen`.
3. **Occlusion and transparency**: a sprite behind a wall (zbuf closer) draws nothing; magenta texels are skipped. Pinned by `sprite_hidden_behind_wall` and `transparent_texels_skipped`.
4. **Removing while updating**: a coin is collected exactly once and removed in the same pass (`retain_mut`), with no index juggling. Pinned by `coin_collected_once` and `tests/entities.rs::walking_over_coin_collects_it`.
5. **A missing sprite texture** falls back to the checker pattern instead of panicking (`HashMap::get` → `None`). Pinned by `missing_texture_uses_checker`.

**Movement check:** `cargo run -- lessons/assets/level2.txt` (which has every entity type): walking, turning, sprinting,
collision, M, Tab and F12 all work as in R7. Barrels stay put and are hidden correctly when you step behind a wall. Walking
over a coin removes it and prints `coin 1/5` (and so on). Guards patrol back and forth; get within 3 tiles and they all start
following you (blocked by walls like you); if one reaches you, the console prints `caught! back to start` and you are at `P` again.
Escape quits with code 0.

## Basics covered

| Rust basic (design, R8) | Warm-up (Task 4) | Game TODO (Task 5) |
|---|---|---|
| Trait objects `Box<dyn Entity>` vs generics | `r8_1` W1–W2 | TODO-2 (`impl Entity` ×3), TODO-3 (`spawn` → `Box<dyn Entity>`), TODO-7 (generic `draw_sprite<T>` beside `dyn`) + E0308/E0038 on purpose |
| `Vec` sorting with `sort_by` + closures | `r8_2` W2 | TODO-6 (`sort_far_to_near`) |
| `HashMap` (textures by name) | `r8_2` W1 | TODO-3 (`census`), TODO-4 (`load_sprites`), TODO-7 (`sprites.get`) |
| `Box` | `r8_1` W1 | TODO-3 |
| `Rc`/`RefCell` and when to avoid them | `r8_3` W1–W3 | TODO-5 (context passing in `Game::update`, with a written comparison) + E0499 on purpose |

---

### Task 1: Assets and scaffold

**Files:**
- Create: `raycast/lessons/assets/sprites/barrel.ppm`, `coin.ppm`, `guard.ppm` (32×32, magenta `0xFF00FF` background; agent-generated as in R7)
- Modify: `raycast/lessons/assets/level2.txt` (add 3 `b`, 5 `c`, 2 `g`)
- Create: `raycast/lessons/entity.rs`, `raycast/lessons/render/sprites.rs`
- Modify: `raycast/lessons/map.rs`, `resources.rs`, `render.rs`, `game.rs`, `lib.rs`

**Interfaces:**
- Consumes: R7 `Image`, `Texture`, `Checker`, `sample`, `Resources`, `render_3d`; R6 `parse_map`; R3/R4 `blocked`, `Player`, `Vec2`.
- Produces:
  ```rust
  // map.rs
  #[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SpawnKind { Barrel, Coin, Guard }
  #[derive(Debug, Clone, Copy, PartialEq)] pub struct Spawn { pub kind: SpawnKind, pub pos: Vec2 } // tile centre
  impl Map { pub fn spawns(&self) -> &[Spawn]; }        // provided; filled by parse_map (TODO-1), row-major order
  // entity.rs
  pub trait Entity {
      fn pos(&self) -> Vec2;
      fn sprite(&self) -> &str;                          // key into Resources::sprites
      fn kind_name(&self) -> &'static str;               // "barrel" | "coin" | "guard"
      fn update(&mut self, world: &World<'_>, shared: &mut Shared, dt: f64) -> Action;
  }
  pub struct World<'a> { pub map: &'a Map, pub player_pos: Vec2 }
  #[derive(Debug, Default, Clone, PartialEq)] pub struct Shared { pub alarm: bool, pub coins: u32, pub caught: bool }
  #[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Action { Keep, Remove }
  pub const PICKUP_RADIUS: f64 = 0.5; pub const ALARM_RADIUS: f64 = 3.0; pub const CATCH_RADIUS: f64 = 0.4;
  pub const GUARD_PATROL_SPEED: f64 = 1.5; pub const GUARD_CHASE_SPEED: f64 = 1.0;
  pub struct Barrel { pos: Vec2 }  pub struct Coin { pos: Vec2 }  pub struct Guard { pos: Vec2, heading: f64 } // heading ±1 along x
  impl Barrel { pub fn new(pos: Vec2) -> Barrel; }  // likewise Coin::new, Guard::new (heading +1); provided
  // impl Entity for Barrel / Coin / Guard                                       // TODO-2
  pub fn spawn(s: &Spawn) -> Box<dyn Entity>;                                     // TODO-3
  pub fn census(entities: &[Box<dyn Entity>]) -> HashMap<&'static str, usize>;    // TODO-3
  // resources.rs
  pub const SPRITE_NAMES: [&str; 3] = ["barrel", "coin", "guard"];
  pub struct Resources { pub walls: Image, pub sprites: HashMap<String, Image> }
  pub fn load_sprites(dir: &Path, names: &[&str]) -> Result<HashMap<String, Image>, GameError>; // TODO-4: dir/<name>.ppm
  // Resources::placeholder(): sprites barrel 0x8B4513, coin 0x00FF00, guard 0x0000FF (solid 4×4)
  // render.rs
  pub fn render_3d(pixels: &mut [u32], zbuf: &mut [f64], map: &Map, player: &Player, walls: &Image); // changed: zbuf[x] = hit.dist or INFINITY
  // render/sprites.rs
  pub const TRANSPARENT: u32 = 0xFF00FF;
  pub const MISSING: Checker = Checker { size: 16, cell: 4, a: 0xFFFF00, b: 0x000000 };
  #[derive(Debug, Clone, Copy, PartialEq)] pub struct SpriteDraw<'a> { pub pos: Vec2, pub dist_sq: f64, pub texture: &'a str }
  pub fn sprite_draws<'a>(entities: &'a [Box<dyn Entity>], camera: Vec2) -> Vec<SpriteDraw<'a>>; // TODO-6: map + collect + sort
  pub fn sort_far_to_near(draws: &mut [SpriteDraw<'_>]);                                        // TODO-6
  #[derive(Debug, Clone, Copy, PartialEq)] pub struct Projected { pub screen_x: i32, pub size: i32, pub depth: f64 }
  pub fn project(sprite_pos: Vec2, player: &Player) -> Option<Projected>;                      // provided (formula below)
  pub fn draw_sprite<T: Texture>(pixels: &mut [u32], zbuf: &[f64], p: Projected, tex: &T);     // TODO-7
  pub fn draw_sprites(pixels: &mut [u32], zbuf: &[f64], draws: &[SpriteDraw<'_>], player: &Player, sprites: &HashMap<String, Image>); // TODO-7
  // game.rs (new fields and accessors)
  // Game { …, entities: Vec<Box<dyn Entity>>, shared: Shared, total_coins: usize }
  impl Game { pub fn new(map: Map, resources: Resources) -> Game; pub fn shared(&self) -> &Shared; pub fn entity_count(&self) -> usize; }
  ```
  `project` (provided, commented step by step): `rel = sprite − player.pos`; `inv_det = 1 / (plane.x·dir.y − dir.x·plane.y)`; `tx = inv_det·(dir.y·rel.x − dir.x·rel.y)`; `ty = inv_det·(−plane.y·rel.x + plane.x·rel.y)`; `None` if `ty <= 0.1`; `screen_x = (WIDTH/2)·(1 + tx/ty)`; `size = HEIGHT / ty`; `depth = ty`. The sprite is a square `size` px wide, centred on `screen_x` and on row 100.

- [ ] **Step 1: Generate the sprite PPMs** and check each in Preview (magenta shows as magenta there; in the game it's see-through).
- [ ] **Step 2: Write the provided code and stubs** (Task 5 comment blocks above each TODO). `Game::new` creates entities with `spawn` and counts `total_coins`; `Game::draw` allocates `let mut zbuf = vec![f64::INFINITY; WIDTH];`, calls `render_3d`, then `draw_sprites(…, &sprite_draws(&self.entities, self.player.pos()), …)`. `run()` prints the `census` once: `entities: 3 barrel, 5 coin, 2 guard` (sorted by name).
- [ ] **Step 3: Run `cargo build`.** Expected: it compiles; the stubs `todo!()`.

### Task 2: Failing tests

**Files:**
- Modify: unit tests in `map.rs`, `entity.rs`, `render/sprites.rs`, `resources.rs`
- Create: `raycast/tests/entities.rs`

- [ ] **Step 1: Map and entity tests:**
  - `parse_spawns`: `"#####\n#Pbc#\n#g..#\n#####"` → `spawns() == [Spawn{Barrel,(2.5,1.5)}, Spawn{Coin,(3.5,1.5)}, Spawn{Guard,(1.5,2.5)}]`; `tile(2, 1) == Tile::Floor`; `"#####\n#Px.#\n#####"` is still `UnknownTile { line: 2, column: 3, .. }`.
  - `coin_collected_once`: `Coin::new((2.0, 2.0))`, `World { player_pos: (2.2, 2.0), .. }` → `update` returns `Remove` and `shared.coins == 1`; with `player_pos (5.0, 5.0)` → `Keep`, coins unchanged.
  - `barrel_stays`: 10 updates → `pos()` unchanged, always `Keep`.
  - `guard_patrols_and_turns`: map `"######\n#g...#\n#P...#\n######"`, guard at its spawn, `player_pos (100.0, 100.0)`; 50 × `update(dt 0.1)` → `pos().x` always within `[1.2, 4.8]`, and `x` decreases at least once (it turned around).
  - `guard_raises_alarm_and_chases`: same map, guard at (1.5, 1.5), `player_pos (3.5, 1.5)` → after one update `shared.alarm`; after 5 more, `pos().x > 1.5` and it moved toward the player.
  - `guard_catches`: `player_pos` 0.3 from the guard → `shared.caught == true`.
  - `spawn_makes_right_types`: `spawn(&Spawn { kind: SpawnKind::Coin, pos })` → `kind_name() == "coin"`, `sprite() == "coin"`, `pos() == pos`.
  - `census_counts`: `[barrel, coin, coin, guard]` → `{"barrel": 1, "coin": 2, "guard": 1}`.
- [ ] **Step 2: Sprite tests** (player at (5, 5), angle 0, unless noted):
  - `project_cases`: sprite (7, 5) → `Some(Projected { screen_x: 160, size: 100, depth: 2.0 })` (within 1e-9); (3, 5) → `None`; (7, 5 + 0.66 × 2) → `screen_x == 320`.
  - `sort_handles_nan`: `dist_sq` `[1.0, 9.0, f64::NAN, 4.0]` → after `sort_far_to_near`: the first is NaN, then `9.0, 4.0, 1.0`; no panic.
  - `sprite_draws_sorted`: entities at distances 1, 3, 2 → `texture` order far → near.
  - `sprite_drawn_in_front`: `zbuf` all `INFINITY`, placeholder `"coin"` (0x00FF00), sprite at (7, 5) → pixel `(160, 100) == 0x00FF00`.
  - `sprite_hidden_behind_wall`: `zbuf` all `1.0` → no pixel changed.
  - `transparent_texels_skipped`: a sprite texture filled with `TRANSPARENT` → no pixel changed.
  - `sprite_partly_off_screen`: sprite at (6, 5.66) (`screen_x` 320, size 200) → pixel `(319, 100)` changed, no panic.
  - `missing_texture_uses_checker`: an empty sprite map → pixel `(160, 100)` is `MISSING.a` or `MISSING.b`.
  - `load_sprites_reads_all`: `load_sprites(&sprites_dir, &SPRITE_NAMES)` → 3 entries, each 32×32; `load_sprites(dir, &["nope"])` → `Err(GameError::Texture { path, .. })` with `path` ending `nope.ppm`.
- [ ] **Step 3: `tests/entities.rs`**: `walking_over_coin_collects_it`: `Game::new(parse_map("######\n#Pc..#\n######")?, Resources::placeholder())`, then 3 × `update(&[Key::W], 0.1)` → `shared().coins == 1`, `entity_count() == 0`. `caught_resets_player`: map `"######\n#P.g.#\n######"`; call `update(&[Key::W], 0.1)` up to 10 times, recording whether the player's x ever went *down* between two calls (a reset). Expected: it does (after about 4 calls), and right after it `player().pos() == map().start()` and `shared().caught == false`.
- [ ] **Step 4: Run `cargo test`.** Expected: older tests pass (the `render_3d` tests now pass a `zbuf`); new tests fail on `todo!`.

### Task 3: Lesson programs (explanation first)

**Files:**
- Create: `raycast/lessons/r8_1_trait_objects.rs`, `r8_2_hashmap_and_sorting.rs`, `r8_3_rc_and_refcell.rs`

- [ ] **Step 1: `r8_1_trait_objects.rs`**: `dyn Trait`, `&dyn Trait` and `Box<dyn Trait>`; what a vtable is (exactly the C course's M10 table of function pointers, built by the compiler); `Box<T>` as "one owner on the heap" (vs `malloc` + `free`); static (generic) vs dynamic (`dyn`) dispatch: one list of different types needs `dyn`, while a hot inner loop prefers generics; default methods in traits; dyn compatibility (no generic methods, no `Self` returns). Python contrast: everything is dynamically dispatched.
  - Worked examples: `trait Instrument { fn name(&self) -> &str; fn play(&mut self) -> String; fn describe(&self) -> String { format!("a {}", self.name()) } }` with `Drum` and `Flute`; an orchestra `Vec<Box<dyn Instrument>>`; `fn play_twice<T: Instrument>(i: &mut T)` beside `fn play_any(i: &mut dyn Instrument)`.
  - Mistakes: pushing a `Flute` into `Vec<Drum>` → `error[E0308]: mismatched types … expected \`Drum\`, found \`Flute\``; `Vec<Box<Instrument>>` → `error[E0782]: expected a type, found a trait` (`help: add \`dyn\``); `Vec<dyn Instrument>` → `error[E0277]: the size for values of type \`dyn Instrument\` cannot be known at compilation time`; a generic method in the trait → `error[E0038]: the trait \`Instrument\` is not dyn compatible`.
  - Warm-ups: **W1** `trait Light { fn lumens(&self) -> u32; fn label(&self) -> String { format!("{} lm", self.lumens()) } }` with `Bulb` (800) and `Candle` (30) in a `Vec<Box<dyn Light>>`; expected `800 lm`, `30 lm`, `total 830 lm`. **W2** the same total via a generic `fn total<T: Light>(v: &[T])` on a `Vec<Bulb>`; explain in one comment why it can't take the mixed list.
- [ ] **Step 2: `r8_2_hashmap_and_sorting.rs`**: `HashMap::new`, `insert`, `get` (→ `Option<&V>`), `entry(k).or_insert(0)`, `contains_key`, iteration (order unspecified!), `String` keys looked up with `&str`; `sort`, `sort_by(|a, b| …)`, `sort_by_key`, `Ordering`, `reverse`; `f64` isn't `Ord`, so use `partial_cmp` (panics on NaN if unwrapped) or `total_cmp`; stable sorting. Compared with Python's `dict`/`sorted(key=…)` and C's `qsort` with a comparator (C M11).
  - Worked examples: `example_word_count()` (`entry`); `example_scoreboard()` (score descending, then name); `example_sort_floats()` (shows the `partial_cmp(...).unwrap()` panic on NaN inside `catch_unwind`, then `total_cmp`).
  - Mistakes: `v.sort()` on `Vec<f64>` → `error[E0277]: the trait bound \`f64: Ord\` is not satisfied`; `scores["zoe"]` for a missing key → panic; `let n = map.get("a") + 1;` → `error[E0369]: cannot add \`{integer}\` to \`Option<&{integer}>\``; holding `map.get(..)`'s reference across `map.insert(..)` → `error[E0502]`.
  - Warm-ups: **W1** count the letters of `"raycaster"` with `entry`, then print them sorted by letter; expected `a:2 c:1 e:1 r:2 s:1 t:1 y:1`. **W2** sort `vec![("tree", 4.5), ("rock", 9.0), ("bush", 1.25)]` far → near with `sort_by` + `total_cmp`; expected `rock tree bush`.
- [ ] **Step 3: `r8_3_rc_and_refcell.rs`**: `Rc<T>` (shared ownership via a reference count; `Rc::clone` is cheap; `Rc::strong_count`); `RefCell<T>` (borrow rules checked **at run time**: `borrow()`, `borrow_mut()`, and the panic when they overlap); the `Rc<RefCell<T>>` pattern; cycles leak (`Weak` in one paragraph). **When to avoid them**: when the data can simply be passed in (context passing), or referred to by index, which is the choice in this game. C contrast: Cocoa's retain/release in `window.c` is manual reference counting. Python contrast: every object is reference-counted and mutable by anyone.
  - Worked examples: `struct Alarm { raised: bool }`; two `Sensor { alarm: Rc<RefCell<Alarm>> }`s sharing one alarm; `example_runtime_borrow_panic()` (in `catch_unwind`); `example_context_passing()` (the same logic with `fn check(&self, alarm: &mut Alarm)`, and no `Rc`).
  - Mistakes: `rc.raised = true` on an `Rc<Alarm>` → `error[E0594]: cannot assign to data in an \`Rc\``; overlapping `borrow()`/`borrow_mut()` → panic `already borrowed: BorrowMutError`; sending an `Rc` to a thread → `error[E0277]: \`Rc<…>\` cannot be sent between threads safely` (preview of R9).
  - Warm-ups: **W1** two `Watcher`s share `Rc<RefCell<Alarm>>`; watcher 1 raises it; expected `watcher 2 sees alarm: true` and `strong count: 3`. **W2** hold `alarm.borrow()` in a variable while calling `borrow_mut()`; run it, read the panic, then fix it by ending the first borrow in its own block; expected `fixed: true`. **W3** rewrite W1 with context passing (`&mut Alarm` parameter); expected the same first line, and no `Rc` anywhere.

### Task 4 (student): Warm-ups

- [ ] **Step 1:** For `r8_1`, `r8_2`, `r8_3`: read, run, try every `BROKEN` line, and do the warm-ups until the output matches.

### Task 5 (student): Entities

**Files:**
- Modify: `raycast/lessons/map.rs`, `entity.rs`, `resources.rs`, `game.rs`, `render/sprites.rs`, `lessons/assets/level1.txt` (add a few entities)

- [ ] **Step 1: TODO-1 spawn characters in `parse_map`** (~6 lines). Approach: before `tile_from_char`, `match` `'b' | 'c' | 'g'` to push a `Spawn` at the tile centre and treat the tile as floor. HINT 1: the centre is `Vec2::new(x as f64 + 0.5, y as f64 + 0.5)`, with the *row* index, not the file line. HINT 2: `let kind = match c { 'b' => Some(SpawnKind::Barrel), …, _ => None };`. Check: `cargo test parse_spawns`.
- [ ] **Step 2: TODO-2 `impl Entity` for `Barrel`, `Coin`, `Guard`** (~45 lines). Approach: `Barrel`: return its fields and `Keep`. `Coin`: if `(world.player_pos - self.pos).length() < PICKUP_RADIUS`, add a coin and return `Remove`. `Guard`: measure the distance to the player; within `ALARM_RADIUS` → `shared.alarm = true`; within `CATCH_RADIUS` → `shared.caught = true`; if `shared.alarm`, step toward the player at chase speed (x then y, each only if `!blocked`), else patrol along x, reversing `heading` when blocked. HINT 1: the guard can reuse `crate::player::blocked` (it's `pub(crate)`). HINT 2: chase direction: `let d = world.player_pos - self.pos; let step = d * (GUARD_CHASE_SPEED * dt / d.length());` (guard against `d.length() == 0.0`). HINT 3: patrol: `let nx = self.pos.x + self.heading * GUARD_PATROL_SPEED * dt; if blocked(world.map, nx, self.pos.y) { self.heading = -self.heading } else { self.pos.x = nx }`. Then **on purpose** add `fn draw_with<T: Texture>(&self, t: &T);` to the trait and read **E0038** ("not dyn compatible"), then remove it. Check: `cargo test --lib entity`.
- [ ] **Step 3: TODO-3 `spawn` and `census`** (~15 lines). **First, on purpose**, write `let mut list: Vec<Coin> = Vec::new(); list.push(Barrel::new(p));` → **E0308**; explain in a comment why `Vec<Box<dyn Entity>>` fixes it. Approach: `spawn` matches the kind and boxes the right struct. `census` loops and counts with `entry`. HINT 1: every arm must have the same type, so box each: `Box::new(Coin::new(s.pos))`. HINT 2: `*counts.entry(e.kind_name()).or_insert(0) += 1;`. Check: `cargo test spawn census`.
- [ ] **Step 4: TODO-4 `load_sprites`** (~8 lines). Approach: a `HashMap::new()`; for each name, build `dir.join(format!("{name}.ppm"))`, load it with `load_ppm`, map the error to `GameError::Texture { path, source }`, and `insert(name.to_string(), image)`. HINT 1: the key type is `String` because the map owns its keys; `name` is a borrowed `&str`. HINT 2: `let image = load_ppm(&path).map_err(|source| GameError::Texture { path: path.display().to_string(), source })?;`. Check: `cargo test load_sprites`.
- [ ] **Step 5: TODO-5 `Game::update` with context passing** (~12 lines). **First, on purpose**, write `self.entities.retain_mut(|e| { self.note_coin(); e.update(&world, &mut self.shared, dt) == Action::Keep })` with a `&mut self` helper `note_coin`. Expected: **E0499** (`*self` mutably borrowed twice; the note says the second borrow is "due to use of `*self` in closure"). Explain it: the closure needs all of `self` while `self.entities` is already borrowed. Approach for the real code: build `World { map: &self.map, player_pos: self.player.pos() }`; `retain_mut` with a closure that uses only `&mut self.shared` (disjoint fields are fine); afterwards, compare coins to print `coin n/total`, and handle `caught` (reset the player to `self.map.start()`, print `caught! back to start`, clear the flag). In a comment of 3–5 lines, compare with your `r8_3` W1 `Rc<RefCell>` version: what could panic there that can't here? HINT 1: remember the coin count before `retain_mut` to detect a change. HINT 2: `self.entities.retain_mut(|e| e.update(&world, &mut self.shared, dt) == Action::Keep);`. Check: `cargo test --test entities`.
- [ ] **Step 6: TODO-6 `sprite_draws` and `sort_far_to_near`** (~10 lines). Approach: `map` each entity to a `SpriteDraw` (`dist_sq` = squared distance to the camera: no `sqrt` is needed just to compare), `collect`, then sort far → near. HINT 1: far → near is *descending*, so compare `b` with `a`. HINT 2: `draws.sort_by(|a, b| b.dist_sq.total_cmp(&a.dist_sq));`. HINT 3: the `&'a str` in `SpriteDraw` borrows the entity's `sprite()`. That's why the result has lifetime `'a`, tied to `entities`. Check: `cargo test sort sprite_draws`.
- [ ] **Step 7: TODO-7 `draw_sprite<T: Texture>` and `draw_sprites`** (~30 lines). Approach: in `draw_sprite`, the square spans `screen_x − size/2 .. screen_x + size/2` horizontally and `100 − size/2 .. 100 + size/2` vertically. Clip both ranges to the screen (`clip_span` from R1!); for each visible column, skip it if `p.depth >= zbuf[x]`; for each visible row, `sample` at `u = (x − left)/size`, `v = (y − top)/size`; skip `TRANSPARENT`. In `draw_sprites`, for each draw, `project` it (skip `None`), then `match sprites.get(d.texture) { Some(img) => draw_sprite(.., img), None => draw_sprite(.., &MISSING) }`: two instantiations of one generic function. HINT 1: `clip_span(left, size, WIDTH)` gives the column range as `usize`, already safe to index. HINT 2: keep `left` and `top` as `i32` for the `u`/`v` maths; only the loop variables are `usize`. HINT 3: `let c = sample(tex, (x as i32 - left) as f64 / size as f64, …); if c != TRANSPARENT { pixels[y * WIDTH + x] = c; }`. Check: `cargo test --lib sprites` → all pass.
- [ ] **Step 8:** Add 2–3 entities to your `level1.txt`. Run the **movement check** on both levels. Then `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Expected: clean.
- [ ] **Step 9: Agent review.** Look for `partial_cmp(..).unwrap()`, `Rc`/`RefCell` creeping into the game, `Box<dyn Entity>` in places where a concrete type is known (e.g. inside `Guard`'s own methods), `HashMap` lookups repeated per pixel (look up once per sprite), and `as usize` on possibly negative sprite coordinates. Check-in questions: (1) "Why can a `Vec<Box<dyn Entity>>` hold a coin and a guard, while R7's `sample<T>` couldn't take 'either a checker or an image' in one variable? What does each cost?" (2) "Name one bug the `Rc<RefCell<Shared>>` design could have at run time that context passing turns into a compile error."
