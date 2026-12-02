# Rust Raycaster: Interfaces Across R0–R10

Reference for the agent: every public (or crate-visible) type, trait, enum, module and function the build plans
introduce, step by step, with its module path, exact signature and a one-line purpose. Later steps list only what is
**new or changed**; anything not listed carries over unchanged. Project root: `~/Desktop/code/rust/raycast/`; package and
library name `raycast`; all sources in `lessons/`.

**Paths:** R0–R4 form a binary crate only. Items live in `lessons/main.rs` (path `crate::…`), except the window module
(`crate::window`). From R5 the library crate `raycast` (`lessons/lib.rs`) owns everything, and `lessons/main.rs` uses `raycast::…`.
From R10, `raycast::window` is a re-export of `raycast::platform`.

## R0: C window in Rust (`RUST-R0-c-window-in-rust.md`)

| Path | Signature | Purpose |
|---|---|---|
| `lessons/build.rs` | `fn main()` | clang → `window.o` → `ar` → `libwindow.a`; prints the 7 `cargo:` lines |
| `crate::window` (FFI, private) | `unsafe extern "C" { fn window_open(title: *const c_char, width: c_int, height: c_int, scale: c_int) -> bool; fn window_frame(pixels: *const u32) -> bool; fn window_key_down(key: c_int) -> bool; }` | the C API |
| `crate::window` | `pub const KEY_COUNT: usize = 13;` | number of keys |
| `crate::window` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] #[repr(i32)] pub enum Key { W = 0, A, S, D, Up, Down, Left, Right, Space, Tab, M, Escape, F12 }` | keys, in `window.h` order |
| `crate::window` | `impl Key { pub const ALL: [Key; KEY_COUNT]; }` | all keys in order |
| `crate::window` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum WindowError { AlreadyOpen, BadTitle, BadSize, OpenFailed }` | why `open` failed |
| `crate::window` | `pub struct Window { width: usize, height: usize, _claim: Claim, _main_thread_only: PhantomData<*const ()> }` | safe window handle (`!Send`, `!Sync`) |
| `crate::window` | `pub fn Window::open(title: &str, width: usize, height: usize, scale: usize) -> Result<Window, WindowError>` | open the one window |
| `crate::window` | `pub fn Window::frame(&mut self, pixels: &[u32]) -> bool` | show pixels, pump events, pace to 60 fps; `false` once closed |
| `crate::window` | `pub fn Window::key_down(&self, key: Key) -> bool` | is the key held |
| `crate::window` | `pub fn Window::width(&self) -> usize`, `pub fn Window::height(&self) -> usize` | buffer size |
| `crate::window` | `pub(crate) struct Claim { _private: () }` + `impl Drop for Claim` | RAII "one window per process" |
| `crate::window` | `pub(crate) fn claim() -> Option<Claim>` | take the claim (`AtomicBool` swap) |
| `crate::window` | `pub(crate) fn check_args(title: &str, width: usize, height: usize, scale: usize) -> Result<(CString, c_int, c_int, c_int), WindowError>` | validate before FFI |
| `crate::window` | `pub(crate) fn check_frame_len(len: usize, width: usize, height: usize)` | panic `pixel buffer has N pixels, the window needs M` |
| `crate` | `const WIDTH: usize = 320; const HEIGHT: usize = 200; const SCALE: usize = 3;` | sizes |
| `crate` | `fn fill_gradient(pixels: &mut [u32], green: u8)` | R0 demo picture (removed in R1) |

## R1: Square with WASD (`RUST-R1-square-with-wasd.md`)

| Path | Signature | Purpose |
|---|---|---|
| `crate` | `fn rgb(r: u8, g: u8, b: u8) -> u32` | pack `0x00RRGGBB` |
| `crate` | `fn clear(pixels: &mut [u32], color: u32)` | fill all |
| `crate` | `fn put_pixel(pixels: &mut [u32], x: i32, y: i32, color: u32)` | one pixel, ignores off-screen |
| `crate` | `fn clip_span(start: i32, len: i32, limit: usize) -> (usize, usize)` | visible `[begin, end)` of a span, overflow-free (`i64`) |
| `crate` | `fn fill_rect(pixels: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32)` | clipped rectangle |
| `crate` | `const SQUARE: i32 = 20;` · `fn step(pos: (i32, i32), dx: i32, dy: i32) -> (i32, i32)` | move the square, clamped (removed in R2) |
| `crate` | `fn next_pulse(p: u8) -> u8` | wrapping colour pulse (removed in R2) |
| `crate` | `fn describe(pos: (i32, i32)) -> String` | `"square at (x, y)"` (removed in R2) |

## R2: Walk and turn (`RUST-R2-walk-and-turn.md`)

| Path | Signature | Purpose |
|---|---|---|
| `crate` | `const TILE: usize = 16; const ROOM_W: f64 = 20.0; const ROOM_H: f64 = 12.5; const PLAYER_RADIUS: f64 = 0.2; const MOVE_SPEED: f64 = 3.0; const TURN_SPEED: f64 = 2.5; const SPRINT: f64 = 2.0; const MAX_DT: f64 = 0.1; const PLAYER_COLOR: u32 = 0xFFFF00; const DIR_COLOR: u32 = 0xFFFFFF;` | tuning (`ROOM_*` removed in R3) |
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq)] struct Input { forward: f64, strafe: f64, turn: f64, sprint: bool }` | one frame's intent |
| `crate` | `#[derive(Debug)] struct Player { x: f64, y: f64, angle: f64 }` | player state (fields → `pos: Vec2` in R4) |
| `crate` | `fn Player::new(x: f64, y: f64, angle: f64) -> Player` | constructor |
| `crate` | `fn Player::turn(&mut self, radians: f64)` | rotate, angle kept in `[0, TAU)` |
| `crate` | `fn Player::walk(&mut self, forward: f64, strafe: f64)` | move along facing / to the right (gains `map` in R3) |
| `crate` | `fn Player::clamp_to_room(&mut self)` | keep inside the room (removed in R3) |
| `crate` | `fn Player::update(&mut self, input: Input, dt: f64)` | per-frame movement (gains `map` in R3) |
| `crate` | `fn held_keys(window: &Window) -> Vec<Key>` | keys held this frame |
| `crate` | `fn input_from_keys(keys: &[Key]) -> Input` | keys → intent (`match`) |
| `crate` | `fn direction(angle: f64) -> (f64, f64)` | `(cos, sin)` (replaced by `Vec2::from_angle` in R4) |
| `crate` | `fn clamp_dt(elapsed: Duration) -> f64` | seconds, at most `MAX_DT` |
| `crate` | `fn draw_line(pixels: &mut [u32], x0: i32, y0: i32, x1: i32, y1: i32, color: u32)` | Bresenham |
| `crate` | `fn draw_player(pixels: &mut [u32], player: &Player)` | top-down player dot and direction line |

## R3: Top-down map (`RUST-R3-top-down-map.md`)

| Path | Signature | Purpose |
|---|---|---|
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] enum WallKind { Stone, Brick, Wood }` | wall material |
| `crate` | `fn WallKind::color(self) -> u32` | `0x808080` / `0xA0402A` / `0x8B5A2B` |
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] enum Tile { Floor, Wall(WallKind) }` | one map cell |
| `crate` | `fn tile_from_byte(b: u8) -> Tile` | `#` `%` `=` `.` `P`; panics on unknown (→ `tile_from_char` in R6) |
| `crate` | `const MAP_W: usize = 20; const MAP_H: usize = 12; const LEVEL1: [&[u8]; MAP_H]; const FLOOR_COLOR: u32 = 0x303030;` | built-in level (moved to a file in R6) |
| `crate` | `struct Map { width: usize, height: usize, tiles: Vec<Tile>, start: (f64, f64) }` | the level (`start: Vec2` from R4) |
| `crate` | `fn Map::from_rows(rows: &[&[u8]]) -> Map` | build + validate; panics (replaced by `parse_map` in R6) |
| `crate` | `fn Map::width(&self) -> usize`, `fn Map::height(&self) -> usize`, `fn Map::start(&self) -> (f64, f64)` | accessors |
| `crate` | `fn Map::at(&self, index: usize) -> Tile` | private indexed read |
| `crate` | `fn Map::tile(&self, x: i32, y: i32) -> Tile` | outside = `Wall(Stone)` |
| `crate` | `fn Map::is_wall_at(&self, x: f64, y: f64) -> bool` | world-space wall test (`floor` first) |
| `crate` | `fn count_walls(map: &Map) -> usize` | startup message; E0369 demo (removed in R5) |
| `crate` | `fn draw_map(pixels: &mut [u32], map: &Map)` | top-down tiles |
| `crate` | `fn blocked(map: &Map, x: f64, y: f64) -> bool` | any corner of the player box in a wall |
| `crate` | `fn Player::try_move(&mut self, dx: f64, dy: f64, map: &Map)` | per-axis move (sliding); `delta: Vec2` from R4 |
| `crate` | `fn Player::walk(&mut self, forward: f64, strafe: f64, map: &Map)`; `fn Player::update(&mut self, input: Input, dt: f64, map: &Map)` | changed |
| `crate` (tests) | `fn test_map(rows: &[&str]) -> Map` | test helper (→ `pub(crate)` in `map` from R5; uses `parse_map` from R6) |

## R4: 3D view (`RUST-R4-3d-view-dda.md`)

| Path | Signature | Purpose |
|---|---|---|
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq)] struct Vec2 { x: f64, y: f64 }` | 2D vector |
| `crate` | `const fn Vec2::new(x: f64, y: f64) -> Vec2`; `fn Vec2::from_angle(angle: f64) -> Vec2`; `fn Vec2::length(self) -> f64`; `fn Vec2::perp(self) -> Vec2` | construct / unit facing / length / 90° clockwise on screen |
| `crate` | `impl Add for Vec2`, `impl Sub for Vec2`, `impl Mul<f64> for Vec2`, `impl AddAssign for Vec2` | operators |
| `crate` | `const FOV_PLANE: f64 = 0.66; const MAX_RAY_DIST: f64 = 64.0; const CEILING_COLOR: u32 = 0x383850; const GROUND_COLOR: u32 = 0x505050; const Y_SIDE_SHADE: f64 = 0.7;` | render constants |
| `crate` | `struct Player { pos: Vec2, angle: f64 }`; `fn Player::new(pos: Vec2, angle: f64) -> Player` | changed |
| `crate` | `fn Player::dir(&self) -> Vec2`; `fn Player::plane(&self) -> Vec2` | camera vectors |
| `crate` | `fn Player::try_move(&mut self, delta: Vec2, map: &Map)` | changed (Vec2) |
| `crate` | `fn Map::get(&self, x: i32, y: i32) -> Option<Tile>` | `None` outside |
| `crate` | `fn Map::start(&self) -> Vec2` | changed |
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] enum Side { X, Y }` | which grid line the ray crossed |
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq)] struct Hit { dist: f64, side: Side, map_x: i32, map_y: i32, wall_x: f64, kind: WallKind }` | a ray hit |
| `crate` | `fn cast_ray(map: &Map, origin: Vec2, dir: Vec2) -> Option<Hit>` | DDA; `None` if it leaves the map or passes `MAX_RAY_DIST` |
| `crate` | `fn column_span(dist: f64) -> (usize, usize)` | wall rows `[top, bottom)` |
| `crate` | `fn shade(color: u32, factor: f64) -> u32` | scale the RGB channels |
| `crate` | `fn render_3d(pixels: &mut [u32], map: &Map, player: &Player)` | first-person view |
| `crate` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] enum ViewMode { TopDown, FirstPerson }` | M toggles |
| `crate` | `#[derive(Debug, Default)] struct KeyEdge { was_down: bool }`; `fn KeyEdge::pressed(&mut self, down: bool) -> bool` | press detector |

## R5: Modules (`RUST-R5-modules.md`): everything moves to the library; visibility as below

| Path | Signature | Purpose |
|---|---|---|
| `raycast` (`lessons/lib.rs`) | `pub mod draw; pub mod vec2; pub mod map; pub mod input; pub mod player; pub mod raycast; pub mod render; pub mod game; #[allow(unsafe_code)] pub mod window;` | crate root (`deny(unsafe_code, missing_docs)`) |
| `raycast::draw` | `pub const WIDTH`, `pub const HEIGHT`, `pub fn rgb`, `clear`, `put_pixel`, `fill_rect`, `draw_line`, `shade`; `pub(crate) fn clip_span` | drawing |
| `raycast::vec2` | `pub struct Vec2 { pub x: f64, pub y: f64 }` + methods/ops | maths |
| `raycast::map` | `pub const TILE`, `pub enum WallKind`, `pub enum Tile`, `pub struct Map` (private fields), `pub const LEVEL1`; `#[cfg(test)] pub(crate) fn test_map` | level |
| `raycast::input` | `pub struct Input { pub forward, pub strafe, pub turn, pub sprint }`, `pub fn input_from_keys`, `pub fn held_keys`, `pub struct KeyEdge`, `pub fn clamp_dt`, `pub const MAX_DT` | input |
| `raycast::player` | `pub struct Player` (private fields); `pub fn Player::pos(&self) -> Vec2`; `pub fn Player::angle(&self) -> f64`; constants `pub`; `pub(crate) fn blocked` | player |
| `raycast::raycast` | `pub enum Side`, `pub struct Hit` (pub fields), `pub fn cast_ray`, `pub const MAX_RAY_DIST` | ray casting |
| `raycast::render` | colours, `pub enum ViewMode`, `pub fn render_3d`, `pub fn draw_map`, `pub fn draw_player`; `pub(crate) fn column_span`; `pub mod minimap` | rendering |
| `raycast::render::minimap` | `pub const MINIMAP_TILE: usize = 4; MINIMAP_X: usize = 4; MINIMAP_Y: usize = 4; MINIMAP_W: usize = 96; MINIMAP_H: usize = 64; MINIMAP_PLAYER: u32 = 0xFF0000;` `pub fn draw_minimap(pixels: &mut [u32], map: &Map, player: &Player)` | Tab overlay |
| `raycast::game` | `pub struct Game { map, player, view, show_minimap, map_key, minimap_key }` (private) | game state |
| `raycast::game` | `pub fn Game::new(map: Map) -> Game`; `pub fn update(&mut self, keys: &[Key], dt: f64)`; `pub fn draw(&self, pixels: &mut [u32])`; `pub fn player(&self) -> &Player`; `pub fn map(&self) -> &Map`; `pub fn view(&self) -> ViewMode`; `pub fn minimap_shown(&self) -> bool` | game API |
| `lessons/main.rs` | `const SCALE: usize = 3; fn main()` | thin binary |

## R6: Map files and errors (`RUST-R6-map-files-and-errors.md`)

| Path | Signature | Purpose |
|---|---|---|
| `raycast::map` | `#[derive(Debug)] pub enum MapError { Io(io::Error), Empty, UnknownTile { line: usize, column: usize, found: char }, RaggedRow { line: usize, expected: usize, found: usize }, NoStart, TwoStarts { line: usize, column: usize }, OpenEdge { line: usize, column: usize } }` | map errors (+ `Display`, `Error`, `From<io::Error>`) |
| `raycast::map` | `fn tile_from_char(c: char) -> Option<Tile>` (private) | replaces `tile_from_byte` |
| `raycast::map` | `pub fn parse_map(text: &str) -> Result<Map, MapError>` | parse + validate |
| `raycast::map` | `pub fn load_map(path: &Path) -> Result<Map, MapError>` | read + parse |
| `raycast::map` | *removed:* `Map::from_rows`, `LEVEL1`, `MAP_W`, `MAP_H`, `tile_from_byte` | — |
| `raycast::error` | `#[derive(Debug)] pub enum GameError { Usage(String), Map { path: String, source: MapError }, Window(WindowError) }` | top-level error (+ `Display`, `Error`, `From<WindowError>`) |
| `raycast::cli` | `pub const DEFAULT_MAP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/lessons/assets/level1.txt"); pub const USAGE: &str = "usage: raycast [map.txt]";` | defaults |
| `raycast::cli` | `pub fn map_path_from_args(args: &[String]) -> Result<&str, GameError>` | borrowed path from args |
| `raycast::window` | `impl fmt::Display for WindowError` | messages |
| `lessons/main.rs` | `fn main() -> ExitCode`; `fn run() -> Result<(), GameError>` | map before window; exit 1 on error |

## R7: Textures (`RUST-R7-textures.md`)

| Path | Signature | Purpose |
|---|---|---|
| `raycast::texture` | `pub trait Texture { fn width(&self) -> usize; fn height(&self) -> usize; fn texel(&self, x: usize, y: usize) -> u32; }` | anything sampleable |
| `raycast::texture` | `#[derive(Debug, Clone, PartialEq)] pub struct Image { width, height, pixels: Vec<u32> }`; `pub fn Image::new(width: usize, height: usize, pixels: Vec<u32>) -> Image`; `pub fn pixels(&self) -> &[u32]`; `pub fn view(&self) -> TextureView<'_>`; `pub fn tile_view(&self, index: usize) -> Option<TextureView<'_>>` | owned image / atlas |
| `raycast::texture` | `#[derive(Debug, Clone, Copy)] pub struct TextureView<'a> { width, height, pixels: &'a [u32] }`; `pub fn new(width: usize, height: usize, pixels: &'a [u32]) -> TextureView<'a>`; `pub fn pixels(&self) -> &'a [u32]` | borrowed view, no copy |
| `raycast::texture` | `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Checker { pub size: usize, pub cell: usize, pub a: u32, pub b: u32 }` | procedural texture |
| `raycast::texture` | `impl Texture for Image`, `for TextureView<'_>`, `for Checker` | — |
| `raycast::texture` | `pub fn sample<T: Texture>(tex: &T, u: f64, v: f64) -> u32` | wrap + clamp lookup |
| `raycast::ppm` | `#[derive(Debug)] pub enum PpmError { Io(io::Error), NotP6, BadHeader, BadMaxval(usize), TooShort { expected: usize, found: usize } }` | PPM errors (+ `Display`, `Error`, `From<io::Error>`) |
| `raycast::ppm` | `fn read_header(bytes: &[u8]) -> Result<(usize, usize, usize), PpmError>` (private) | width, height, data offset |
| `raycast::ppm` | `pub fn parse_ppm(bytes: &[u8]) -> Result<Image, PpmError>`; `pub fn load_ppm(path: &Path) -> Result<Image, PpmError>`; `pub fn encode_ppm(pixels: &[u32], width: usize, height: usize) -> Vec<u8>` | P6 I/O |
| `raycast::resources` | `pub const ASSETS_DIR: &str`; `pub struct Resources { pub walls: Image }`; `pub fn Resources::load(dir: &Path) -> Result<Resources, GameError>`; `pub fn Resources::placeholder() -> Resources` | loaded assets |
| `raycast::raycast` | `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Step { pub map_x: i32, pub map_y: i32, pub side: Side, pub dist: f64 }` | one DDA step |
| `raycast::raycast` | `pub struct RaySteps<'a>`; `pub fn RaySteps::new(map: &'a Map, origin: Vec2, dir: Vec2) -> RaySteps<'a>`; `impl Iterator for RaySteps<'_> { type Item = Step; }` | ray stepper |
| `raycast::raycast` | `pub fn cast_ray(map: &Map, origin: Vec2, dir: Vec2) -> Option<Hit>` | same signature, now an iterator chain |
| `raycast::render` | `pub fn tex_u(hit: &Hit, ray_dir: Vec2) -> f64`; `pub fn draw_textured_column<T: Texture>(pixels: &mut [u32], x: usize, hit: &Hit, ray_dir: Vec2, tex: &T)`; `pub fn wall_count(map: &Map) -> usize` | texturing |
| `raycast::render` | `pub fn render_3d(pixels: &mut [u32], map: &Map, player: &Player, walls: &Image)` | changed |
| `raycast::map` | `pub fn Map::tiles(&self) -> &[Tile]`; `pub fn WallKind::atlas_index(self) -> usize` | new |
| `raycast::error` | `GameError::Texture { path: String, source: PpmError }` | new variant |
| `raycast::game` | `pub fn Game::new(map: Map, resources: Resources) -> Game` | changed |

## R8: Entities (`RUST-R8-entities.md`)

| Path | Signature | Purpose |
|---|---|---|
| `raycast::map` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SpawnKind { Barrel, Coin, Guard }`; `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Spawn { pub kind: SpawnKind, pub pos: Vec2 }`; `pub fn Map::spawns(&self) -> &[Spawn]` | `b` `c` `g` in map files |
| `raycast::entity` | `pub trait Entity { fn pos(&self) -> Vec2; fn sprite(&self) -> &str; fn kind_name(&self) -> &'static str; fn update(&mut self, world: &World<'_>, shared: &mut Shared, dt: f64) -> Action; }` | behaviour interface |
| `raycast::entity` | `pub struct World<'a> { pub map: &'a Map, pub player_pos: Vec2 }`; `#[derive(Debug, Default, Clone, PartialEq)] pub struct Shared { pub alarm: bool, pub coins: u32, pub caught: bool }`; `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Action { Keep, Remove }` | context passing |
| `raycast::entity` | `pub const PICKUP_RADIUS: f64 = 0.5; ALARM_RADIUS: f64 = 3.0; CATCH_RADIUS: f64 = 0.4; GUARD_PATROL_SPEED: f64 = 1.5; GUARD_CHASE_SPEED: f64 = 1.0;` | tuning |
| `raycast::entity` | `pub struct Barrel`, `pub struct Coin`, `pub struct Guard` + `pub fn new(pos: Vec2) -> Self` each; `impl Entity` for each | the three behaviours |
| `raycast::entity` | `pub fn spawn(s: &Spawn) -> Box<dyn Entity>`; `pub fn census(entities: &[Box<dyn Entity>]) -> HashMap<&'static str, usize>` | factory, counts |
| `raycast::resources` | `pub const SPRITE_NAMES: [&str; 3]`; `pub struct Resources { pub walls: Image, pub sprites: HashMap<String, Image> }`; `pub fn load_sprites(dir: &Path, names: &[&str]) -> Result<HashMap<String, Image>, GameError>` | sprites by name |
| `raycast::render` | `pub fn render_3d(pixels: &mut [u32], zbuf: &mut [f64], map: &Map, player: &Player, walls: &Image)` | changed (fills zbuf) |
| `raycast::render::sprites` | `pub const TRANSPARENT: u32 = 0xFF00FF; pub const MISSING: Checker;` | colour key, fallback |
| `raycast::render::sprites` | `#[derive(Debug, Clone, Copy, PartialEq)] pub struct SpriteDraw<'a> { pub pos: Vec2, pub dist_sq: f64, pub texture: &'a str }`; `pub fn sprite_draws<'a>(entities: &'a [Box<dyn Entity>], camera: Vec2) -> Vec<SpriteDraw<'a>>`; `pub fn sort_far_to_near(draws: &mut [SpriteDraw<'_>])` | draw list |
| `raycast::render::sprites` | `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Projected { pub screen_x: i32, pub size: i32, pub depth: f64 }`; `pub fn project(sprite_pos: Vec2, player: &Player) -> Option<Projected>` | camera projection |
| `raycast::render::sprites` | `pub fn draw_sprite<T: Texture>(pixels: &mut [u32], zbuf: &[f64], p: Projected, tex: &T)`; `pub fn draw_sprites(pixels: &mut [u32], zbuf: &[f64], draws: &[SpriteDraw<'_>], player: &Player, sprites: &HashMap<String, Image>)` | sprite drawing (column-range form in R9) |
| `raycast::game` | `pub fn Game::shared(&self) -> &Shared`; `pub fn Game::entity_count(&self) -> usize` | new accessors |

## R9: Parallel rendering (`RUST-R9-parallel-rendering.md`)

| Path | Signature | Purpose |
|---|---|---|
| `raycast::render` | `pub struct Scene<'a> { pub map: &'a Map, pub player: &'a Player, pub resources: &'a Resources, pub draws: Vec<SpriteDraw<'a>> }` | everything a render thread reads (`Sync`) |
| `raycast::render` | `pub fn render_columns(scene: &Scene<'_>, first_col: usize, out: &mut [u32], zbuf: &mut [f64]) -> u64` | render a column group into column-major `out`; returns wall hits (replaces `render_3d` + `draw_sprites` as entry points) |
| `raycast::render::parallel` | `pub fn default_threads() -> usize`; `pub fn cols_per_thread(width: usize, threads: usize) -> usize`; `pub fn transpose_into(columns: &[u32], pixels: &mut [u32])` | split + transpose |
| `raycast::render::parallel` | `pub struct Renderer { threads: usize, scratch: Vec<u32>, zbuf: Vec<f64> }`; `pub fn Renderer::new(threads: usize) -> Renderer`; `pub fn threads(&self) -> usize`; `pub fn render(&mut self, scene: &Scene<'_>, pixels: &mut [u32], stats: &Stats)` | scoped-thread renderer |
| `raycast::stats` | `#[derive(Debug, Default)] pub struct Stats { pub frames: AtomicU64, pub wall_hits: AtomicU64, pub render_times: Mutex<Vec<Duration>> }`; `pub fn record_frame(&self, render_time: Duration)`; `pub fn take_report(&self) -> Report` | shared stats |
| `raycast::stats` | `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Report { pub frames: u64, pub wall_hits: u64, pub avg_render: Duration }`; `pub fn spawn_reporter(stats: Arc<Stats>, stop: Arc<AtomicBool>, threads: usize) -> JoinHandle<()>` | 1 Hz reporter |
| `raycast::cli` | `pub fn threads_from_env(value: Option<&str>) -> usize` | `RAYCAST_THREADS` |
| `raycast::game` | `pub fn Game::scene(&self) -> Scene<'_>`; `pub fn Game::draw(&self, renderer: &mut Renderer, pixels: &mut [u32], stats: &Stats)` | changed |
| `lessons/r9_4_bench_render.rs` | `fn time_frames(threads: usize, frames: usize) -> Duration` | benchmark |

## R10: Rust window (`RUST-R10-rust-window.md`)

| Path | Signature | Purpose |
|---|---|---|
| `raycast` | `#[allow(unsafe_code)] pub mod platform; pub use platform as window;` | `window` path kept |
| `Cargo.toml` | `[features] c-window = []` | the old C backend, on request |
| `raycast::platform` | `Key`, `KEY_COUNT`, `WindowError`, `Claim`, `claim`, `check_args`, `check_frame_len` (moved unchanged); `pub use cocoa::Window` / `pub use c_window::Window` by feature; `pub mod asm` | shared types |
| `raycast::platform::objc` | `pub type Id = *mut c_void; pub type Sel = *const c_void; pub type Class = *mut c_void; pub type NSUInteger = usize; pub type NSInteger = isize;` | runtime types |
| `raycast::platform::objc` | `#[link(name = "objc")] unsafe extern "C" { fn objc_getClass(name: *const c_char) -> Class; fn sel_registerName(name: *const c_char) -> Sel; fn objc_msgSend(); fn objc_autoreleasePoolPush() -> *mut c_void; fn objc_autoreleasePoolPop(pool: *mut c_void); }` | runtime FFI |
| `raycast::platform::objc` | `pub fn class(name: &CStr) -> Option<Class>`; `pub fn sel(name: &CStr) -> Sel`; `pub fn nsstring(s: &str) -> Option<Id>` | safe helpers |
| `raycast::platform::objc` | `pub struct AutoreleasePool(*mut c_void)`; `pub fn AutoreleasePool::new() -> AutoreleasePool`; `impl Drop` | RAII pool |
| `raycast::platform::objc` | `macro_rules! msg_send { ($obj:expr, $sel:expr $(, $arg:ident : $ty:ty)* => $ret:ty) => { … } }`; `pub(crate) use msg_send;` | typed `objc_msgSend` call (no `unsafe` inside) |
| `raycast::platform::cg` | `#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] pub struct CGPoint { pub x: f64, pub y: f64 }`; `CGSize { pub width: f64, pub height: f64 }`; `CGRect { pub origin: CGPoint, pub size: CGSize }` | C layout structs |
| `raycast::platform::cg` | extern: `CGColorSpaceCreateWithName`, `CGColorSpaceRelease`, `static kCGColorSpaceSRGB`, `CFDataCreate`, `CGDataProviderCreateWithCFData`, `CGDataProviderRelease`, `CGImageCreate`, `CGImageRelease`, `CGImageGetWidth`, `CGImageGetHeight`, `CFRelease`; `pub const K_CG_IMAGE_ALPHA_NONE_SKIP_FIRST: u32 = 6; pub const K_CG_BITMAP_BYTE_ORDER_32_LITTLE: u32 = 2 << 12;` | CoreGraphics FFI |
| `raycast::platform::cg` | `pub struct ColorSpace(CGColorSpaceRef)`; `pub fn ColorSpace::srgb() -> Option<ColorSpace>`; `impl Drop` | RAII colour space |
| `raycast::platform::cg` | `pub struct CgImage(CGImageRef)`; `pub fn CgImage::from_pixels(pixels: &[u32], width: usize, height: usize, cs: &ColorSpace) -> Option<CgImage>`; `pub fn as_id(&self) -> Id`; `pub fn width(&self) -> usize`; `impl Drop` | RAII image |
| `raycast::platform::cocoa` | `pub struct Window { width, height, app: Id, window: Id, layer: Id, colorspace: ColorSpace, keys: [bool; KEY_COUNT], next_frame: Instant, _claim: Claim }`; same `open`/`frame`/`key_down`/`width`/`height` signatures as R0; `impl Drop` (close + release) | Rust backend |
| `raycast::platform::cocoa` | `const KEYCODES: [u16; KEY_COUNT]`; `fn key_for_code(code: u16) -> Option<Key>`; private `pump_events(&mut self)`, `show_pixels(&self, pixels: &[u32])`, `wait_for_next_frame(&mut self)` | internals |
| `raycast::platform::asm` | `pub fn counter_ticks() -> u64`; `pub fn counter_frequency() -> u64` | `asm!` glimpse (aarch64) |

## Lesson programs (`lessons/rN_k_<topic>.rs`, each an `[[example]]`)

R0: `r0_1_hello_cargo`, `r0_2_functions_and_types`, `r0_3_ffi_unsafe`, `r0_4_drop` · R1: `r1_1_variables`, `r1_2_numbers_and_tuples`, `r1_3_vec_and_slices` · R2: `r2_1_structs_and_methods`, `r2_2_ownership_and_borrowing`, `r2_3_loops_match_and_time` · R3: `r3_1_enums_and_match`, `r3_2_const_arrays_and_derive` · R4: `r4_1_floats`, `r4_2_traits_and_operators`, `r4_3_option_and_tests` · R5: `r5_1_modules_and_visibility`, `r5_2_docs_clippy_fmt` · R6: `r6_1_strings`, `r6_2_result_and_errors` · R7: `r7_1_closures_and_iterators`, `r7_2_iterator_trait_and_generics`, `r7_3_lifetimes` · R8: `r8_1_trait_objects`, `r8_2_hashmap_and_sorting`, `r8_3_rc_and_refcell` · R9: `r9_1_threads_and_scope`, `r9_2_send_and_sync`, `r9_3_arc_mutex_atomics`, `r9_4_bench_render` · R10: `r10_1_ffi_and_repr_c`, `r10_2_objc_and_transmute`, `r10_3_macro_rules`, `r10_4_asm_glimpse`. Plus `lessons/00_READ_ME_FIRST.rs` (comments only, not compiled).

## Topic checklist → plan → step

Each topic is practised by the student in a warm-up **and** a game TODO in the named step (see that plan's "Basics covered" table).

| Design topic | Plan | Where the student writes it |
|---|---|---|
| Cargo, crates, `build.rs` | R0 | `r0_1` W1–W3; TODO-1 build script |
| Variables, mutability, shadowing | R1 | `r1_1`; TODO-9 (`let mut pos`, shadowed `speed`), TODO-4 (`end` shadowed) |
| Scalar types, overflow behaviour | R1 | `r1_2` W1; TODO-7 `next_pulse` (sees the debug panic first) |
| `Vec`, slices, bounds checks | R1 | `r1_3`; TODO-2/3/5 + the on-purpose out-of-bounds panic |
| Ownership, move semantics | R2 | `r2_2` W1; Step 1 E0382 |
| Borrowing, `&` / `&mut` | R2 | `r2_2` W2–W3; Step 1 E0596/E0502/E0499; TODO-4 |
| Structs, `impl`, methods | R2 | `r2_1`; TODO-2 `impl Player` |
| Control flow, `loop`/`while`/`for` | R2 | `r2_3`; TODO-5 `loop`, TODO-2 `while`, TODO-1 `for` + `match` |
| Enums with data, `match`, `if let` | R3 | `r3_1`; TODO-1/2 (`match`), TODO-5 (`if let`) |
| `derive`, common traits | R3 | `r3_2` W2; Step 1 (E0369/E0507 → derives) |
| `Option` | R4 | `r4_3` W1; TODO-3 `Map::get`, TODO-4 `cast_ray`, TODO-6 |
| Traits, operator overloading | R4 | `r4_2`; TODO-1 `Vec2` ops |
| Testing (`cargo test`) | R4 | `r4_3` W2; TODO-7 (four DDA tests) |
| Modules, visibility, docs | R5 | `r5_1`, `r5_2` W1; TODO-1/2/5 |
| Clippy, rustfmt | R5 | `r5_2` W2–W3; TODO-6 |
| `String` vs `&str` | R6 | `r6_1`; TODO-4 + E0106/E0515 |
| `Result`, `?`, custom errors | R6 | `r6_2` W1–W3; TODO-1/2/3/5 |
| `panic!` vs recoverable errors | R6 | `r6_2`; TODO-6 (decide and document) |
| Iterators, closures | R7 | `r7_1`; TODO-3/4/5/6 |
| Generics, trait bounds | R7 | `r7_2` W2; TODO-2 `sample<T>`, TODO-5 |
| Lifetimes | R7 | `r7_3`; TODO-1 `TextureView<'a>` + E0106/E0597; `RaySteps<'a>` |
| Trait objects, `dyn` | R8 | `r8_1`; TODO-2/3 + E0308/E0038 |
| `HashMap`, sorting | R8 | `r8_2`; TODO-3/4/6/7 |
| `Box`, `Rc`, `RefCell` | R8 | `r8_1` W1, `r8_3` W1–W3; TODO-3 (`Box`), TODO-5 (context passing vs `Rc<RefCell>`, written comparison) |
| Threads, `Arc`, `Mutex`, `Send`/`Sync` | R9 | `r9_1`–`r9_3`; TODO-3/4/5 + E0277/E0373 |
| `unsafe`, raw pointers, FFI | R0, R10 | R0 `r0_3`, TODO-2/3/4; R10 `r10_1`/`r10_2`, TODO-2…6 |
| `macro_rules!` | R10 | `r10_3`; TODO-1 `msg_send!` |
| `Drop` and RAII | R0 (and R10) | `r0_4`; R0 TODO-5; R10 TODO-2/3/6 (`AutoreleasePool`, `CgImage`, `Window`) |
| Clippy, rustfmt (checked every step) | R5 | every plan's final check step |

**Step-specific design items also covered:** `std::time::Instant` (R2 TODO-3/5), `f64` methods (R4), `std::fs`/`lines()`/`chars()` (R6 TODO-2/3), `std::env::args` (R6 TODO-4/5), implementing `Iterator` (R7 TODO-4), `thread::scope` + `chunks_mut` (R9 TODO-3), atomics (R9 TODO-4/5), timing vs single-threaded (R9 TODO-6), `#[repr(C)]` (R10 TODO-3), `transmute` (R10 TODO-1), unsafe audit (R10 TODO-7), `asm!` (R10 TODO-8).

**Gaps:** none in the topic checklist. Notes on partial or early coverage:
- `const` is *used* from R0 (agent-written `WIDTH`/`HEIGHT`) but is first written by the student in R3 (TODO-3 `LEVEL1`), matching the design.
- `Option` and `Result` appear in agent code from R0 (`claim()`, `Window::open`) and in R3 hints (`let … else`), with one-paragraph previews; the student first *designs* with them in R4/R6, as the design assigns.
- `derive`, `pub(crate)`, `AtomicBool` and `PhantomData` appear in agent code before their step, each with a one-line comment naming the step that explains it.
- Unit tests are only possible in `#[cfg(test)]` modules until R5 creates the library; `tests/` is empty until then (a ruling forced by the folder layout).
