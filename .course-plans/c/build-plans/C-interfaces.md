# C Raycaster: Interface Reference (M1–M12)

*Companion to the build plans `C-M1-…` … `C-M12-…`. Spec: `course-plans/1-c-course.md`.*

This file lists, milestone by milestone, every public type, struct, enum, `#define`, global and function the C plans
introduce: the file it lives in, its exact signature, and one line on what it does. Later milestones that change an
item say so. **Section A** is the stable list the assembly course builds on. **Section C** cross-checks the design's
topic checklist against the plans.

Paths are relative to `~/Desktop/code/c/raycast/`. All code is in `lessons/`, tests in `tests/`, build output in
`.build/`. Every build uses `-std=c17 -Wall -Wextra -Wpedantic -g -O0 -fsanitize=address,undefined -fno-common`.

---

## A. Functions the assembly course re-implements (stable from the milestone shown)

The assembly course (`2-assembly-course.md`) swaps these in through the M10 `Renderer` table and tests each against
the C version. Their signatures do not change after the milestone listed. Pixels are `uint32_t` `0x00RRGGBB`; the
frame is `WIDTH` × `HEIGHT` = 320 × 200, row-major (`index = y * WIDTH + x`), row stride 1280 bytes.

| Assembly step | C function (file) | Signature | Stable since | Notes for assembly |
|---|---|---|---|---|
| A3 "clear_screen" | `clear` (`draw.c`) | `void clear(uint32_t color);` | M1 | Writes the **global** `uint32_t pixels[64000]` (symbol `_pixels`, reach it with `adrp`/`@PAGEOFF`). |
| A3 | `fill_rect` (`draw.c`) | `void fill_rect(int x, int y, int w, int h, uint32_t color);` | M1 | Global `pixels`; clipped; `w <= 0` or `h <= 0` draws nothing. |
| A4 "pack_rgb" | `rgb` (`draw.c`) | `uint32_t rgb(uint8_t r, uint8_t g, uint8_t b);` | M1 | `(r << 16) \| (g << 8) \| b`. |
| A4, A8 | `shade_color` (`color.c`) | `uint32_t shade_color(uint32_t color, uint32_t factor);` | M7 | Each channel `* factor >> 8`, factor 0…256 (256 = unchanged), result top byte 0. NEON-friendly (`umull`, `ushr`). |
| A5 | `draw_wall_column` (`draw.c`) | `void draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);` | M6 | Rows `top = (HEIGHT - line_height) / 2` … `top + line_height - 1` of column `x`, clamped to 0…199; nothing if `x` off-screen or `line_height <= 0`. Buffer passed in `x0`. |
| A9 (M9 textures) | `draw_textured_column` (`draw.c`) | `void draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex, int tex_x, uint32_t factor);` | M9 | Row y samples texel `((y - top) * tex->height / line_height, tex_x)` with the **unclipped** top; `tex_x` clamped; shaded with `shade_color`. |
| A6 | `cast_ray` (`ray.c`) | `bool cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);` | M5 (map storage changes in M8, signature doesn't) | DDA; `float` maths (`s0–s3` for origin/dir). Tie rule: step x only if `side_x < side_y`. Returns false when the ray leaves the map; `hit` may be `NULL`. `RayHit` (24 bytes) is written through `hit`. Reads tiles with `map_get` (callable from assembly) or `map->tiles[y * map->width + x]` after M8. |
| A9 | `render_frame` (`render.c`) | `void render_frame(uint32_t *buf, const Map *map, const Player *player);` | M6 (behaviour grows in M7, M9, M11) | Floor/ceiling (M7), one wall slice per column with fisheye fix and `wall_shade` (M7), textures if `render_set_textures` gave a set (M9), and — if M11 was done — fills `float depth_buffer[WIDTH]`. Calls its primitives through `renderer->`. |

**Runtime switching (M10):** `renderer.h` defines `Renderer`, a struct of function pointers to every function above
plus a `name`; `renderer_c` and `renderer_flat` are the C tables, `renderers[]`/`renderer_count` list them,
`const Renderer *renderer` is the active one, and Tab (`action_next_renderer` → `renderer_select`) cycles. The assembly
course appends `&renderer_asm` to `renderers[]` (and bumps `renderer_count`); entries it hasn't written yet point at the
C functions. Because `render.c` calls `renderer->cast_ray`, `renderer->draw_wall_column`, `renderer->draw_textured_column`
and `renderer->shade_color`, one swapped entry takes effect everywhere.

---

## B. Everything, milestone by milestone

### M1 — window and pixels

| File | Item | Purpose |
|---|---|---|
| `window.h` | `typedef enum { KEY_W, KEY_A, KEY_S, KEY_D, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_SPACE, KEY_TAB, KEY_M, KEY_ESCAPE, KEY_F12, KEY_COUNT } Key;` | Keys the game can ask about (extended in M10). |
| `window.h` | `bool window_open(const char *title, int width, int height, int scale);` | Open the window. |
| `window.h` | `bool window_frame(const uint32_t *pixels);` | Show the buffer, pump events, pace to ~60 fps; false once closed. |
| `window.h` | `bool window_key_down(Key key);` | Is the key held? |
| `draw.h` | `#define WIDTH 320`, `#define HEIGHT 200` | Frame size. |
| `draw.h` | `extern uint32_t pixels[WIDTH * HEIGHT];` | The global frame buffer (defined in `draw.c`). |
| `draw.h` | `uint32_t rgb(uint8_t r, uint8_t g, uint8_t b);` | Pack a colour. |
| `draw.h` | `void put_pixel(int x, int y, uint32_t color);` | One pixel, ignored off-screen. |
| `draw.h` | `void clear(uint32_t color);` | Fill the frame. |
| `draw.h` | `void fill_gradient(void);` | Red left→right, blue top→bottom. |
| `draw.h` | `void fill_rect(int x, int y, int w, int h, uint32_t color);` | Clipped rectangle. |

### M2 — moving square (`game.h`/`game.c`; split away in M4)

| File | Item | Purpose |
|---|---|---|
| `game.h` | `#define SQUARE_SIZE 20`, `#define SQUARE_SPEED 120.0f`, `#define PALETTE_SIZE 4` | Square size, speed (px/s), colour count. (Square removed in M3; `PALETTE_SIZE` moves to `render.h` in M4.) |
| `game.h` | `#define MAX_DT 0.1f` | Longest frame step (moves to `input.h` in M4). |
| `game.h` | `extern float square_x, square_y;` | Square position (removed in M3). |
| `game.h` | `double seconds_between(struct timespec start, struct timespec end);` | Elapsed seconds (→ `input.h`). |
| `game.h` | `float delta_time(struct timespec now);` | Seconds since previous call, 0 on first call, clamped 0…`MAX_DT` (→ `input.h`). |
| `game.h` | `int input_axis(bool minus, bool plus);` | −1/0/+1 from two keys (→ `input.h`). |
| `game.h` | `bool key_pressed_edge(Key key, bool down_now);` | True only on the frame a key goes down; static memory per key (→ `input.h`). |
| `game.h` | `void square_update(float dt, int dx, int dy);` | Move and clamp the square (removed in M3). |
| `game.h` | `uint32_t palette_color(int index);` | 0 white, 1 yellow, 2 cyan, 3 green, else magenta (→ `render.h`). |

### M3 — top-down map (still `game.h`; split in M4)

| File | Item | Purpose |
|---|---|---|
| `game.h` | `#define MAP_W 20`, `#define MAP_H 12` | Fixed map size (removed in M8). |
| `game.h` | `#define TILE_PX 16` | Top-down tile size (→ `render.h`; replaced by `topdown_tile_px` in M8). |
| `game.h` | `#define MOVE_SPEED 3.0f`, `#define TURN_SPEED 2.5f` | Tiles/s, radians/s (→ `player.h`). |
| `game.h` | `#define PI 3.14159265f` | π (→ `vec2.h`). |
| `game.h` | `#define COLOR_WALL 0x5A5A8C`, `#define COLOR_FLOOR 0x202020` | Top-down colours (→ `render.h`). |
| `game.h` | `typedef enum { TILE_FLOOR, TILE_WALL } Tile;` | Tile kinds; floor = 0 (student-written; → `map.h`). |
| `game.h` | `typedef struct { float x, y; } Vec2;` | 2D vector (student-written; → `vec2.h`). |
| `game.h` | `typedef struct { Vec2 pos; float angle; } Player;` | Position in tiles, angle in radians, 0 = +x, clockwise on screen (student-written; → `player.h`). |
| `game.h` | `typedef enum { MAP_OK, MAP_ERR_ROW_LENGTH, MAP_ERR_BAD_CHAR, MAP_ERR_NO_START, MAP_ERR_MANY_STARTS } MapError;` | Load results (extended in M8). |
| `game.h` | `typedef struct { int width, height; Tile tiles[MAP_H][MAP_W]; Vec2 start; } Map;` | The map; `tiles[y][x]` (storage changes in M8). |
| `game.h` | `typedef struct { int forward, strafe, turn; } PlayerInput;` | −1/0/+1 each (→ `player.h`). |
| `game.h` | `extern Map map; extern Player player;` | Globals (→ `map.h`/`player.h` in M4; removed in M5). |
| `game.h` | `int text_length(const char text[], int max);` | Characters before `'\0'`, at most `max` (→ `map.h`). |
| `game.h` | `MapError map_load_text(const char rows[MAP_H][MAP_W + 1]);` | Fill `map` from text (`#` `.` `P`) (pointer form in M5; removed in M8). |
| `game.h` | `Tile map_get(int x, int y);` | Tile or `TILE_WALL` outside (pointer form in M5). |
| `game.h` | `bool map_is_wall(float x, float y);` | Wall under a point, using `floorf` (pointer form in M5). |
| `game.h` | `bool player_update(PlayerInput input, float dt);` | Turn, move, true if a wall blocked (pointer form in M5; sliding in M7). |
| `game.h` | `void draw_map_topdown(uint32_t marker_color);` | Tiles + marker + facing line (pointer form in M5). |

### M4 — modules (same items, new homes; game.c/game.h deleted)

| File | Item | Purpose |
|---|---|---|
| `vec2.h` | `Vec2`, `PI`, `#define DEG_TO_RAD(deg) ((deg) * PI / 180.0f)` | Vector type and angle macro (student-written, fully parenthesised). |
| `input.h`/`.c` | `MAX_DT`, `seconds_between`, `delta_time`, `input_axis`, `key_pressed_edge` | Per-frame time and key helpers. |
| `map.h`/`.c` | `MAP_W`, `MAP_H`, `Tile`, `MapError`, `Map`, `extern Map map;`, `text_length`, `map_load_text`, `map_get`, `map_is_wall` | The map; `Map map;` defined in `map.c`. |
| `map.c` | `static int tile_from_char(char c);` | Private: `TILE_FLOOR`, `TILE_WALL` or −1 (checked by `make check-modules`). |
| `player.h`/`.c` | `MOVE_SPEED`, `TURN_SPEED`, `Player`, `PlayerInput`, `extern Player player;`, `player_update` | The player; `Player player;` defined in `player.c`. |
| `render.h`/`.c` | `TILE_PX`, `COLOR_WALL`, `COLOR_FLOOR`, `#define COLOR_GRID 0x303030`, `#ifndef SHOW_GRID` → `#define SHOW_GRID 0`, `PALETTE_SIZE`, `palette_color`, `draw_map_topdown` | Top-down drawing; `#if SHOW_GRID` grid lines. |

### M5 — pointers, vectors, DDA

| File | Item | Purpose |
|---|---|---|
| `map.h` | `MapError map_load_text(Map *map, const char rows[MAP_H][MAP_W + 1]);` | Pointer form (removed in M8). |
| `map.h` | `Tile map_get(const Map *map, int x, int y);` | **Final signature.** |
| `map.h` | `bool map_is_wall(const Map *map, float x, float y);` | **Final signature.** |
| `player.h` | `bool player_update(Player *player, const Map *map, PlayerInput input, float dt);` | **Final signature.** |
| `render.h` | `void draw_map_topdown(const Map *map, const Player *player, uint32_t marker_color);` | **Final signature.** |
| `render.h` | `void draw_rays_topdown(const Map *map, const Player *player, int ray_count, uint32_t color);` | Fan of rays over the top-down map. |
| `vec2.h` | `Vec2 vec2(float x, float y);` `Vec2 vec2_add(Vec2 a, Vec2 b);` `Vec2 vec2_scale(Vec2 v, float s);` `float vec2_length(Vec2 v);` `Vec2 vec2_from_angle(float angle);` | Small vector maths (functions returning structs). |
| `ray.h` | `#define FOV DEG_TO_RAD(66.0f)` | Field of view. |
| `ray.h` | `typedef enum { SIDE_EW, SIDE_NS } Side;` | Which face was hit (EW: crossed a vertical grid line). |
| `ray.h` | `typedef struct { float distance; Vec2 point; int map_x, map_y; Side side; } RayHit;` | `point = origin + dir * distance`. |
| `ray.h` | `bool cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);` | DDA (see Section A). |
| `draw.h` | `void draw_line(int x0, int y0, int x1, int y1, uint32_t color);` | Both ends included, clipped. |
| `tests/test_util.h` | `check`, `near`, `at`, `count_color`, `finish`, `MapError load_test_map(Map *map, const char *const rows[], int count);` | Shared test helpers (`load_test_map` rewritten in M8). |

### M6 — first 3D view

| File | Item | Purpose |
|---|---|---|
| `draw.h` | `void draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);` | See Section A. |
| `ray.h` | `float column_angle(float player_angle, int x);` | `player_angle + atanf((2x/WIDTH − 1)·tanf(FOV/2))`. |
| `render.h` | `#define WALL_SCALE 240.0f`, `#define MAX_LINE_HEIGHT (HEIGHT * 8)` | Projection scale and cap. |
| `render.h` | `#define COLOR_CEILING 0x383848`, `#define COLOR_GROUND 0x585040`, `#define COLOR_WALL_3D 0xB0B0C0` | 3D colours. |
| `render.h` | `int wall_line_height(float perp_distance);` | `(int)(WALL_SCALE / d)`, `MAX_LINE_HEIGHT` for `d <= 0.15`. |
| `render.h` | `void render_frame(uint32_t *buf, const Map *map, const Player *player);` | See Section A. |

### M7 — solid walls

| File | Item | Purpose |
|---|---|---|
| `color.h` | `uint8_t color_r(uint32_t c);` `uint8_t color_g(uint32_t c);` `uint8_t color_b(uint32_t c);` | Unpack channels. |
| `color.h` | `uint32_t shade_color(uint32_t color, uint32_t factor);` | See Section A. |
| `color.h` | `uint32_t invert_color(uint32_t color);` | 255 − each channel, top byte 0. |
| `color.h` | `uint32_t add_color_sat(uint32_t a, uint32_t b);` | Per-channel add clamped at 255. |
| `color.h` | `typedef union { uint32_t value; uint8_t bytes[4]; } ColorBytes;` | Look at a colour's bytes. |
| `color.h` | `uint8_t color_byte(uint32_t color, int index);` | Byte at memory index 0…3 (0 = blue on little-endian). |
| `render.h` | `#define SHADE_MIN 32` | Darkest wall factor. |
| `render.h` | `uint32_t wall_shade(float distance, Side side);` | `clamp((int)(256/d), 32, 256)`, ×3/4 for `SIDE_NS`. |
| `render.h` | `void draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);` | Rows fade towards the horizon. |
| `render.h` | `void draw_crosshair(uint32_t *buf);` | 9 inverted pixels at the centre. |
| `render.h` | `void tint_screen(uint32_t *buf, uint32_t add);` | Saturating add to every pixel (bump flash). |
| `player.h` | `#define PLAYER_RADIUS 0.2f` | Collision radius; `player_update` slides x then y. |

### M8 — maps from files (map storage on the heap)

| File | Item | Purpose |
|---|---|---|
| `map.h` | `#define MAP_MAX_SIZE 64`, `#define MAP_LINE_MAX 256` | Size limit; `fgets` buffer. |
| `map.h` | `MapError` adds `MAP_ERR_OPEN, MAP_ERR_EMPTY, MAP_ERR_TOO_BIG, MAP_ERR_NOT_CLOSED, MAP_ERR_NO_MEMORY` | Appended after the M3 values. |
| `map.h` | `typedef struct { int width, height; Tile *tiles; Vec2 start; int start_count; } Map;` | `tiles[y * width + x]` on the heap (M11 adds object fields). |
| `map.h` | `void map_init(Map *map);` | Empty map (agent-written). |
| `map.h` | `MapError map_add_row(Map *map, const char *line);` | Append a row, `realloc`. |
| `map.h` | `MapError map_finish(Map *map);` | Empty/start/closed checks. |
| `map.h` | `bool map_is_closed(const Map *map);` | Recursive flood fill (`static bool flood_escapes(const Map *map, int x, int y, uint8_t *visited)` in `map.c`). |
| `map.h` | `MapError map_load_file(Map *map, const char *path);` | `fopen`/`fgets`/`fclose`; frees on error; keeps `errno`. |
| `map.h` | `void map_free(Map *map);` | Free and reset; safe twice. |
| `map.h` | `const char *map_error_text(MapError err);` | One line of English per code. |
| `map.h` | removed: `MAP_W`, `MAP_H`, `map_load_text` | — |
| `render.h` | `int topdown_tile_px(const Map *map);` (`TILE_PX` removed) | Tile size that fits the window. |
| `main.c` | `int main(int argc, char *argv[]);` | `[map.txt]`, default `lessons/level1.txt`; exit 0/1/2. |
| assets | `lessons/level1.txt`, `lessons/level2.txt` | Student's maps. |

### M9 — screenshots and textures

| File | Item | Purpose |
|---|---|---|
| `image.h` | `#define TEXTURE_NAME_MAX 16`, `#define TEXTURE_MAX_SIZE 1024` | Name buffer; largest texture side. |
| `image.h` | `typedef struct { char name[TEXTURE_NAME_MAX]; int width, height; uint32_t *pixels; } Texture;` | Heap pixels, `0x00RRGGBB`. |
| `image.h` | `typedef struct { Texture *items; int count; } TextureSet;` | Heap array of textures. |
| `image.h` | `bool ppm_save(const char *path, const uint32_t *pixels, int width, int height);` | Binary P6. |
| `image.h` | `bool texture_load_ppm(Texture *tex, const char *path);` | P6, maxval 255, 1…1024; `pixels` NULL on failure. |
| `image.h` | `void texture_free(Texture *tex);` | — |
| `image.h` | `void texture_set_name(Texture *tex, const char *name);` | `strncpy` + terminator. |
| `image.h` | `bool textures_load(TextureSet *set, const char *dir, const char *const names[], int count);` | `dir/<name>.ppm`, all or nothing. |
| `image.h` | `const Texture *textures_find(const TextureSet *set, const char *name);` | `strcmp` lookup or NULL. |
| `image.h` | `void textures_free(TextureSet *set);` | — |
| `draw.h` | `void draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex, int tex_x, uint32_t factor);` | See Section A. |
| `render.h` | `int texture_column(const RayHit *hit, Vec2 dir, int tex_width);` | Texture x with mirroring. |
| `render.h` | `void render_set_textures(const TextureSet *set);` | Static pointer in `render.c`; NULL = flat. |
| tool | `lessons/make_textures.c` (`make textures`) | Writes `brick.ppm`, `stone.ppm` (+ `barrel.ppm` in M11). |

### M10 — overlay, bindings, renderer table

| File | Item | Purpose |
|---|---|---|
| `window.h` | `Key` gains `KEY_O, KEY_N, KEY_Q, KEY_E` (before `KEY_COUNT`) | keycodes 31, 45, 12, 14. **Final `window.h`** (kept unchanged in M12). |
| `font.h` | `#define FONT_W 5`, `#define FONT_H 7`, `const uint8_t *font_glyph(char c);` | Agent-drawn 5×7 glyphs; bit 4 = left column. |
| `text.h` | `void draw_char(uint32_t *buf, int x, int y, char c, uint32_t color);` | Clipped glyph. |
| `text.h` | `int draw_text(uint32_t *buf, int x, int y, const char *text, uint32_t color);` | Returns width (6 px per char). |
| `text.h` | `int draw_textf(uint32_t *buf, int x, int y, uint32_t color, const char *fmt, ...);` | `vsnprintf` into 128 bytes, then `draw_text`. |
| `log.h` | `void log_set_output(FILE *f);` `void log_debug(const char *fmt, ...);` | `[debug] …\n` to `stderr` or a set file. |
| `input.h` | `float fps_update(float dt);` | Average over ≥ 0.5 s, static state. |
| `state.h` | `typedef struct GameState { Map map; Player player; TextureSet textures; bool running, show_map, show_overlay, show_minimap; int renderer_index; float fps; int screenshot_count; const char *screenshot_dir; } GameState;` | All game state. |
| `actions.h` | `typedef void (*ActionFn)(GameState *game);` | A one-press action. |
| `actions.h` | `typedef struct { const char *name; Key key; ActionFn on_press; } Binding;` | `on_press` NULL = held movement key. |
| `actions.h` | `#define BINDING_COUNT 12`, `extern Binding bindings[BINDING_COUNT];` | forward W, back S, strafe_left A, strafe_right D, turn_left LEFT, turn_right RIGHT, toggle_map M, overlay O, minimap N, renderer TAB, screenshot F12, quit ESCAPE. |
| `actions.h` | `void action_toggle_map(GameState *game);` `void action_toggle_overlay(GameState *game);` `void action_toggle_minimap(GameState *game);` `void action_next_renderer(GameState *game);` `void action_screenshot(GameState *game);` `void action_quit(GameState *game);` | The callbacks. Screenshots are `<dir>/screenshot-%03d.ppm`. |
| `actions.h` | `int bindings_dispatch(const Binding *table, int count, GameState *game, Key key);` | Call every non-NULL action bound to `key`. |
| `actions.h` | `Key binding_key(const Binding *table, int count, const char *name);` | `KEY_COUNT` if absent. |
| `actions.h` | `bool bindings_set(Binding *table, int count, const char *name, Key key);` | Rebind. |
| `actions.h` | `const char *key_name(Key key);` `Key key_from_name(const char *name);` | `"W"`, `"LEFT"`, `"F12"` … (case-sensitive). |
| `actions.h` | `int bindings_load(Binding *table, int count, const char *path);` | `name KEY` lines from `lessons/keys.txt`; −1 if unopenable. |
| `actions.h` (only if M11 skipped) | `int compare_names(const void *a, const void *b);` `void bindings_sorted_names(const Binding *table, int count, const char *out[]);` | `qsort` practice. |
| `renderer.h` | `typedef struct Renderer { const char *name; void (*clear)(uint32_t); void (*fill_rect)(int, int, int, int, uint32_t); uint32_t (*rgb)(uint8_t, uint8_t, uint8_t); uint32_t (*shade_color)(uint32_t, uint32_t); void (*draw_wall_column)(uint32_t *, int, int, uint32_t); void (*draw_textured_column)(uint32_t *, int, int, const Texture *, int, uint32_t); bool (*cast_ray)(const Map *, Vec2, Vec2, RayHit *); void (*render_frame)(uint32_t *, const Map *, const Player *); } Renderer;` | The swappable implementation table (Section A). |
| `renderer.h` | `extern const Renderer renderer_c;` `extern const Renderer renderer_flat;` `extern const Renderer *const renderers[];` `extern const int renderer_count;` `extern const Renderer *renderer;` `void renderer_select(int index);` | Tables, list, active pointer (starts `&renderer_c`), Tab cycling. |
| `render.h` | `void render_frame_flat(uint32_t *buf, const Map *map, const Player *player);` | `render_frame` without textures. |
| `render.h` | `void render_minimap(uint32_t *buf, const Map *map, const Player *player);` | 11×11 tiles, 4 px, top-left at (272, 4). |

### M11 (optional) — sprites

| File | Item | Purpose |
|---|---|---|
| `array.h` | `void *array_grow(void *items, int *capacity, size_t item_size);` | Double (min 8) with `realloc`; NULL and untouched on failure. |
| `map.h` | `Map` gains `Vec2 *objects; int object_count; int object_capacity;`; `'o'` = floor + object | Barrel positions. |
| `render.h` | `extern float depth_buffer[WIDTH];` | Per-column perpendicular wall distance (`1e30f` if none), filled by `render_frame`/`render_frame_flat`. |
| `sprite.h` | `#define MAX_SPRITES 64`, `#define TRANSPARENT_COLOR 0xFF00FF` | — |
| `sprite.h` | `typedef struct { Vec2 pos; float distance; const Texture *texture; } Sprite;` | A sprite. |
| `sprite.h` | `void sprites_update_distances(Sprite *sprites, int count, Vec2 viewer);` | — |
| `sprite.h` | `int compare_sprites_far_first(const void *a, const void *b);` | Elements are `Sprite *`. |
| `sprite.h` | `void sprites_sort(Sprite *order[], int count);` | `qsort`, farthest first. |
| `sprite.h` | `void draw_sprite(uint32_t *buf, const float depth[WIDTH], const Sprite *sprite, const Player *player);` | Projected, depth-tested, transparent key. |

### M12 — capstone

No new public interface: the student rewrites `lessons/window.c` behind the unchanged M10 `window.h`. Its private
helpers (all `static`): `sel`, `cls`, `send`, `send_id`, `send_bool`, `send_long`, `get_bool`, `get_uint`, `nsstring`,
`show_pixels`, `set_key`, `pump_events`, `wait_for_next_frame`. `make check-window` verifies only `_window_open`,
`_window_frame`, `_window_key_down` are exported.

### Makefile targets added along the way

`make test` runs every program in `TESTS` (M2) · `EXTRA_CFLAGS=…`, `make check-modules` (M4) · `make leaks-<test or lesson>`, `ARGS=…` for `run` and lessons (M8) · `make textures` (M9) · `make check-window`, `make smoke-plain` (M12). Lesson programs: `make mN_k_<topic>`; extra sources/flags per lesson via `LESSON_EXTRA_<name>` (M4, M12).

---

## C. Topic checklist cross-check (design → plan → step where the student types it)

"Step" means the student task of that plan; "mN_k wu" means a warm-up in lesson program `mN_k`.

| Topic (design checklist) | Design M | Plan → step(s) |
|---|---|---|
| Compiling, linking, Makefiles | 1, 4 | M1 Task 3 (build/run); M4 m4_2 wu 1–2, m4_4 wu 1–3, Task 4 Steps 3–8 (Makefile link lines, linker experiments) |
| Types, sizes, `sizeof` | 1 | M1 Task 3 (lesson m1_1, `uint8_t`/`uint32_t` in `fill_gradient`); M6 m6_2 wu 1 |
| Signed/unsigned, overflow | 1, 7 | M1 Task 3 Step 2 (`fill_gradient` to `uint8_t`); M7 m7_2 wu 1–2, Task 4 Step 5 (`add_color_sat`) |
| Casts, integer division, float | 2 | M2 m2_1 wu 1–3, Task 4 Steps 2, 6, 8 |
| Control flow, `switch` | 2 | M2 m2_2 wu 1, Task 4 Step 7 (`palette_color`); M8 Step 5 (`map_error_text`) |
| Functions, prototypes | 1 | M1 Task 3; M4 Task 4 Steps 2–6 (prototypes in headers) |
| Scope, `static` locals | 2 | M2 m2_3 wu 1, 3, Task 4 Steps 3, 5; M10 Step 5 (`fps_update`) |
| Arrays (1D, 2D) | 1, 3 | M1 Task 3 (`pixels`); M3 m3_2 wu 1–2, Task 4 Steps 4, 8, 9 |
| Strings, `char`, `'\0'` | 3, 9 | M3 m3_1 wu 1–3, Task 4 Steps 3–4; M9 m9_2 wu 3, Task 4 Step 4 |
| `const` | 3, 9 | M3 m3_2 wu 3, Task 4 Steps 7, 9; M9 m9_3 wu 1–3, Task 4 Steps 5, 6, 8 |
| `struct`, `typedef`, `enum` | 3 | M3 m3_3 wu 1–3, Task 4 Step 2 (writes `Tile`, `Vec2`, `Player`), Steps 4, 9 |
| Operators and precedence | 3 | M3 m3_4 wu 3, Task 4 Steps 4–5; M4 m4_3 wu 1 (macro parentheses) |
| Headers, include guards | 4 | M4 m4_1 wu 1–2, Task 4 Steps 2–6 |
| `extern`, `static` linkage | 4 | M4 m4_2 wu 2–3, Task 4 Steps 3–4, 8; M9 `render_set_textures` static pointer |
| Preprocessor, macros | 4 | M4 m4_3 wu 1–3, Task 4 Steps 2, 6–7 |
| `math.h` | 5 (first use 3) | M3 m3_4 wu 1–2, Task 4 Steps 6–8; M5 m5_3 wu 1–2, Task 4 Steps 5, 8 |
| `time.h` | 2 | M2 m2_4 wu 1, Task 4 Steps 2–3, 8 |
| `do`/`while`, ternary `?:` | 2 | M2 m2_3 wu 2, m2_2 wu 2, Task 4 Steps 6, 8 |
| Pointers, `&`, `*`, `NULL` | 5 | M5 m5_1 wu 1–3, m5_2 wu 1–3, Task 4 Steps 2–4, 6 |
| Pointer arithmetic | 6 | M6 m6_1 wu 1–3, Task 4 Steps 2, 5 |
| Arrays ↔ pointers | 6 | M6 m6_2 wu 1–2, Task 4 Step 6 |
| Undefined behaviour, sanitizers | 6, 8 | M6 m6_3 wu 1–3, Task 4 Steps 3, 7; M8 m8_3 (demos), Task 4 Steps 3, 6, 9 |
| Debugging with `lldb` | 6 | M6 m6_4 wu, Task 4 Step 8; M12 Task 4 Step 9 |
| Bitwise operations | 7 | M7 m7_1 wu 1–3, Task 4 Steps 2–4 |
| `union`, endianness | 7 | M7 m7_3 wu 1–2, Task 4 Step 6 |
| Command-line arguments | 8 | M8 m8_1 wu 1–3, Task 4 Steps 7–8 |
| File I/O (text and binary) | 8, 9 | M8 m8_2 wu 1–2, Task 4 Step 6; M9 m9_1 wu 1–3, Task 4 Steps 2–3 |
| Error handling, `errno` | 8 | M8 m8_2 wu 2, Task 4 Steps 6, 8 |
| Heap memory, leaks | 8 | M8 m8_3 wu 1–3, Task 4 Steps 2–4, 9; M9 m9_4 wu, Task 4 Step 6 |
| Recursion | 8 | M8 m8_4 wu 1–2, Task 4 Step 4 |
| `assert` | 8 | M8 m8_4 wu 3, Task 4 Steps 2, 4 |
| Function pointers, callbacks | 10 | M10 m10_1 wu 1–3, Task 5 Steps 6–7, 9 |
| Variadic functions | 10 | M10 m10_2 wu 1–2, Task 5 Steps 3–4 |
| `qsort` | 11 (or 10) | M11 m11_2 wu 1–2, Task 4 Steps 4–5; if M11 is skipped: M10 m10_5 wu, Task 5 Step 12 |
| Reading OS headers, `objc_msgSend` | 12 | M12 m12_1 wu 1–2, m12_2 wu 1–2, Task 4 Steps 2–7 |
| `void *` generic pointers | 11 (or 10) | M11 m11_1 wu 1–2, Task 4 Steps 2, 4; if M11 is skipped: M10 m10_5 wu, Task 5 Step 12 (`const void *` comparator) |

Milestone-table basics that are not separate checklist rows are covered in each plan's "Basics covered" table:
the game loop, `bool`, `printf` formats (M2); collision (M3); Makefile dependencies, how the linker joins `.o` files
(M4); float precision, functions returning structs (M5); bounds checking (M6); `uint8_t` wrap-around (M7);
`fopen`/`fgets`/`fclose`, `perror`, double free (M8); heap arrays of structs, `string.h` (M9); `snprintf`, bitmap
font (M10); depth buffer, arrays of pointers (M11); casting function pointers, linking frameworks (M12).

**Result: no gaps.** Every checklist topic is typed by the student in at least one plan step. Two topics depend on a
choice: `qsort` and `void *` are in M11, and move to M10 (lesson `m10_5_qsort_and_void.c` + Task 5 Step 12) if M11 is
skipped; the M10 plan carries that conditional work explicitly.
