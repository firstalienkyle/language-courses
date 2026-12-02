// =====================================================================================
//  M3 GUIDE: A TOP-DOWN MAP YOU WALK AROUND IN
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    The square goes. In its place: a 20 x 12 tile map seen from above, which YOU design
//    as text ('#' wall, '.' floor, 'P' start), and a small marker with a line showing which
//    way you face. W/S walk forward/back the way the line points, A/D step sideways,
//    LEFT/RIGHT turn, walls block you. SPACE still changes the marker colour.
//
//    +--------------------------------+    each tile is 16 x 16 pixels:
//    |################################|    20 tiles * 16 = 320 wide,
//    |##..........................####|    12 tiles * 16 = 192 tall
//    |##...o--   .......##.........##|    (the last 8 rows stay black)
//    |##..........................####|
//    +--------------------------------+    o-- = you, facing right
//
//  IN THIS ORDER
//    1. Lessons:  make m3_1_chars_and_strings   make m3_2_grids_const_define
//                 make m3_3_structs_and_enums   make m3_4_operators_and_math
//    2. STEP 1 ... STEP 10 below, in lessons/game.h, game.c and main.c.
//    3. make test after each step; make run at the end.
//
// =====================================================================================
//  PART 1: THE NEW IDEAS
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. THE MAP: text in, tiles out
//  ---------------------------------------------------------------------------------
//
//  Your level is a 2D char array in main.c (lesson m3_2). map_load_text turns each char
//  into a Tile (an enum, lesson m3_3) stored in the global `map`:
//
//      const char level1[MAP_H][MAP_W + 1]          Map map;  map.tiles[y][x]
//      "####################"   ---- '#' -> TILE_WALL
//      "#..................#"   ---- '.' -> TILE_FLOOR
//      "#.P................#"   ---- 'P' -> TILE_FLOOR, and map.start = (2.5, 3.5)
//
//  Positions are in TILES, as floats: the player at (2.5, 3.5) stands in the middle of
//  tile (2, 3). Only when drawing do you multiply by TILE_PX (16) to get pixels.
//
//  ---------------------------------------------------------------------------------
//  B. ANGLES AND MOVING (lesson m3_4)
//  ---------------------------------------------------------------------------------
//
//      forward  = ( cos a,  sin a)      a = player.angle in radians, 0 = facing right,
//      right    = (-sin a,  cos a)      growing angle = turning clockwise on screen
//
//      new position = position + (forward * input.forward + right * input.strafe) * step
//      step = MOVE_SPEED * dt        (tiles per second * seconds)
//
//  The angle is kept between 0 and 2 PI: after turning, if it's >= 2 PI subtract 2 PI, if
//  it's < 0 add 2 PI.
//
//  ---------------------------------------------------------------------------------
//  C. COLLISION: look before you step
//  ---------------------------------------------------------------------------------
//
//  Work out the new position in two local variables first. Only if the tile there is NOT
//  a wall, copy it into player.pos. Otherwise stay where you are and report "blocked".
//
//      Python habit (move, then undo)          C here (check, then move)
//      ------------------------------          --------------------------------
//      p.x += dx                               float nx = player.pos.x + ...;
//      if wall(p.x, p.y): p.x -= dx            if (!map_is_wall(nx, ny)) { ...store... }
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: game.h: square out, map in
//  ---------------------------------------------------------------------------------
//
//  In lessons/game.h:
//    - DELETE: SQUARE_SIZE, SQUARE_SPEED, the extern square_x/square_y line, and the
//      square_update prototype. KEEP everything else from M2 (MAX_DT, PALETTE_SIZE,
//      seconds_between, delta_time, input_axis, key_pressed_edge, palette_color).
//    - ADD these #defines (exact names and values; a comment on each in your words):
//
//      #define MAP_W 20
//      #define MAP_H 12
//      #define TILE_PX 16              // top-down view: pixels per tile (20 x 16 = 320)
//      #define MOVE_SPEED 3.0f         // tiles per second
//      #define TURN_SPEED 2.5f         // radians per second
//      #define PI 3.14159265f
//      #define COLOR_WALL  0x5A5A8C
//      #define COLOR_FLOOR 0x202020
//
//    - ADD three types YOU write (lesson m3_3 has the shapes). Exact names; the tests use
//      them:
//        Tile     an enum with TILE_FLOOR and TILE_WALL, in that order (floor = 0)
//        Vec2     a struct with two floats x and y
//        Player   a struct with a Vec2 called pos and a float called angle
//      Tile must come before Map below (Map uses it), Vec2 before Player.
//
//    - ADD these exactly (written for you: they're the interface the tests expect):
//
//      typedef enum { MAP_OK, MAP_ERR_ROW_LENGTH, MAP_ERR_BAD_CHAR, MAP_ERR_NO_START,
//                     MAP_ERR_MANY_STARTS } MapError;
//      typedef struct { int width, height; Tile tiles[MAP_H][MAP_W]; Vec2 start; } Map;
//      typedef struct { int forward, strafe, turn; } PlayerInput;   // each -1, 0 or +1
//
//      extern Map map;
//      extern Player player;
//
//      int      text_length(const char text[], int max);
//      MapError map_load_text(const char rows[MAP_H][MAP_W + 1]);
//      Tile     map_get(int x, int y);
//      bool     map_is_wall(float x, float y);
//      bool     player_update(PlayerInput input, float dt);
//      void     draw_map_topdown(uint32_t marker_color);
//
//    HINT 1 (only read if stuck): copy the shape of Dir and Color3 from lesson m3_3.
//    HINT 2: typedef enum { ..., ... } Tile;      typedef struct { ...; } Vec2;
//    HINT 3: the field names are exactly x, y, pos, angle.
//
//  ---------------------------------------------------------------------------------
//  STEP 2: game.c and main.c compile again (stubs), tests fail first
//  ---------------------------------------------------------------------------------
//
//  In game.c: delete square_update and the square_x/square_y definitions. Add
//  #include <math.h>, the two globals  Map map;  and  Player player;  (the real
//  variables behind the externs), and one stub per new prototype (return 0, MAP_OK,
//  TILE_FLOOR, false, or nothing). In main.c: delete the square code from the loop (keep
//  the loop, Escape, the clock and window_frame). It should build with zero warnings.
//
//  Check: make test
//    "You're at M3". The M2 tests no longer run: they tested the square, which is gone.
//    tests/m3/test_game.c runs; most M3 checks FAIL. A few pass by accident (a stub that
//    says TILE_FLOOR is right for floor tiles). If the build stops with
//    "unknown type name 'Tile'", Step 1's typedefs are missing or in the wrong order.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: text_length
//  ---------------------------------------------------------------------------------
//
//    What it must do: count the chars before the '\0', but never look at more than `max`
//    chars. A row with NO '\0' at all must stop at max instead of reading past the array.
//
//    How to approach it:
//      1. Count up from 0. There are TWO reasons to stop: you found '\0', or you reached max.
//      2. The order of the two tests matters: which one must come first so that you never
//         read text[max]?
//
//    Check: the five text_length checks are ok, including "stops at max".
//
//    HINT 1: like my_length from lesson m3_1, warm-up 2, plus a limit.
//    HINT 2: int i = 0;  while (<still inside> && <not the end>) { i++; }
//    HINT 3: test i < max BEFORE reading text[i]. && stops at the first false, so the
//            other order would read one past the end.
//
//  ---------------------------------------------------------------------------------
//  STEP 4: map_load_text
//  ---------------------------------------------------------------------------------
//
//    What it must do: fill the global `map` from MAP_H rows of text.
//      '#' -> TILE_WALL;  '.' -> TILE_FLOOR;  'P' -> TILE_FLOOR + the start position
//      map.start = the CENTRE of the P tile: (x + 0.5, y + 0.5)
//      map.width = MAP_W;  map.height = MAP_H
//    Errors, as return values:
//      a row whose length (text_length with max MAP_W + 1) isn't MAP_W -> MAP_ERR_ROW_LENGTH
//      any other character                                              -> MAP_ERR_BAD_CHAR
//      no P -> MAP_ERR_NO_START;  more than one P -> MAP_ERR_MANY_STARTS;  else MAP_OK.
//    It does NOT touch `player` (main does that).
//
//    How to approach it:
//      1. A counter for the P's.
//      2. Outer loop over rows: check the row length FIRST.
//      3. Inner loop over the columns: decide each char.
//      4. After the loops: check the P count, set width and height, return.
//
//    Check: "T1 loads", the start, and all five error maps give their codes; no sanitizer
//           report on "unterminated row".
//
//    HINT 1: count_walls in lesson m3_2 is the same double loop.
//    HINT 2: char c = rows[y][x];
//            if (c == '#') { ... } else if (c == '.') { ... } else if (c == 'P') { ... }
//            else { return MAP_ERR_BAD_CHAR; }
//    HINT 3: map.start = (Vec2){ x + 0.5f, y + 0.5f };   (a "compound literal": a struct
//            value written in place)  ...  return starts == 0 ? MAP_ERR_NO_START : ...;
//
//  ---------------------------------------------------------------------------------
//  STEP 5: map_get
//  ---------------------------------------------------------------------------------
//
//    What it must do: the tile at (x, y), or TILE_WALL for ANY point outside the map,
//    without reading the array there.
//
//    How to approach it: list the four ways to be outside (too far left, right, up, down).
//
//    Check: the three "outside is wall" checks are ok.
//
//    HINT 1: answer "outside" first, then read.
//    HINT 2: if (x < 0 || ... ) { return TILE_WALL; }
//    HINT 3: map.tiles[y][x]: y first.
//
//  ---------------------------------------------------------------------------------
//  STEP 6: map_is_wall
//  ---------------------------------------------------------------------------------
//
//    What it must do: is the tile under the POINT (x, y) a wall? (2.5, 3.5) is in tile
//    (2, 3); (-0.5, 3.5) is in tile (-1, 3), outside, so a wall.
//
//    How to approach it: point -> tile numbers -> map_get -> compare.
//
//    Check: four map_is_wall checks, including "left of the map is wall".
//
//    HINT 1: floor_vs_cast in lesson m3_4.
//    HINT 2: int tx = (int)floorf(x);
//    HINT 3: return map_get(tx, ty) == TILE_WALL;
//
//  ---------------------------------------------------------------------------------
//  STEP 7: player_update
//  ---------------------------------------------------------------------------------
//
//    What it must do (Part 1 B and C):
//      1. turn: angle += input.turn * TURN_SPEED * dt, then wrap into 0 ... 2 PI
//      2. move: forward/back along (cos, sin), sideways along (-sin, cos), MOVE_SPEED * dt
//      3. if the new point is in a wall: don't move, return true; else move, return false.
//
//    How to approach it:
//      1. On paper: angle 6.2, turning right for 0.1 s: 6.2 + 0.25 = 6.45, minus 2 PI =
//         0.1668. And 0.1 turning left: 0.1 - 0.25 = -0.15, plus 2 PI = 6.1332.
//      2. Turn first. Two while loops (one for each direction) do the wrapping.
//      3. Work out the new position in local variables nx, ny.
//      4. Collision check, then store or not.
//
//    Check: all eight player_update checks, including the wraps and "wall blocks".
//
//    HINT 1: walk_demo in lesson m3_4.
//    HINT 2: const float step = MOVE_SPEED * dt;
//            float nx = player.pos.x + (cosf(player.angle) * input.forward
//                                       - sinf(player.angle) * input.strafe) * step;
//    HINT 3: if (map_is_wall(nx, ny)) return true;   otherwise store nx, ny; return false.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: draw_map_topdown
//  ---------------------------------------------------------------------------------
//
//    What it must do: draw the map seen from above, then the player on top:
//      - every tile: a TILE_PX x TILE_PX square, COLOR_WALL or COLOR_FLOOR
//      - the player: a PLAYER_DOT x PLAYER_DOT square in marker_color, centred on the
//        player's pixel position (pos * TILE_PX)
//      - the facing line: FACING_LENGTH + 1 pixels from the centre outwards along
//        (cos angle, sin angle), in marker_color
//    First add two #defines at the top of game.c (private to game.c, so not in game.h):
//        #define PLAYER_DOT 4
//        #define FACING_LENGTH 10
//
//    How to approach it:
//      1. Tiles: a double loop; tile (x, y) has its top-left pixel at (x * 16, y * 16).
//         Use your M1 fill_rect.
//      2. Centre pixel: cx = (int)(player.pos.x * TILE_PX), cy likewise.
//      3. The dot's top-left corner is half a dot up and left of the centre.
//      4. The line: put_pixel at (cx + cos * i, cy + sin * i) for i = 0 ... FACING_LENGTH.
//
//    Check: make test -> "all checks passed".
//
//    HINT 1: the pixel corner of tile (x, y) is (x * TILE_PX, y * TILE_PX).
//    HINT 2: uint32_t c = map.tiles[y][x] == TILE_WALL ? COLOR_WALL : COLOR_FLOOR;
//    HINT 3: fill_rect(cx - PLAYER_DOT / 2, cy - PLAYER_DOT / 2, PLAYER_DOT, PLAYER_DOT, marker_color);
//            for i = 0 ... FACING_LENGTH: put_pixel(cx + (int)(cosf(a) * i), cy + (int)(sinf(a) * i), marker_color)
//
//  ---------------------------------------------------------------------------------
//  STEP 9: your level and the loop in main.c
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      - At the top of main.c (outside main):
//            static const char level1[MAP_H][MAP_W + 1] = { ...12 rows of 20 chars... };
//        Design it on squared paper first: a border of '#', some inner walls and rooms,
//        exactly one 'P'. Every row exactly 20 chars.
//      - In main, before opening the window: load it; if the result isn't MAP_OK,
//        printf("map error %d\n", err); and return 1. Then player.pos = map.start;
//        player.angle = 0;
//      - In the loop: build a PlayerInput from the keys (W/S forward, A/D strafe,
//        LEFT/RIGHT turn), player_update, clear(0), draw_map_topdown in the palette colour.
//
//    Check (MOVEMENT CHECK): make run
//      - W walks the way the line points, S backs up, A/D step sideways.
//      - LEFT/RIGHT turn smoothly: about 2.5 radians (a bit under half a turn) per second.
//      - Walking into any wall stops you. You can reach every open area of your level.
//      - SPACE changes the marker colour; Escape quits; echo $? prints 0.
//      - Try breaking the level on purpose (a 19-char row, an 'X', two P's): the program
//        prints "map error 1" (or 2, 3, 4) and stops. Which number is which? (MapError
//        counts from 0.)
//
//    HINT 1: forward = input_axis(S down, W down)   (S is "minus", W is "plus")
//    HINT 2: PlayerInput in = { forward, strafe, turn };
//    HINT 3: draw_map_topdown(palette_color(color_index)) after clear(0).
//
//  ---------------------------------------------------------------------------------
//  STEP 10: read your code once more
//  ---------------------------------------------------------------------------------
//
//    Look for: tiles[y][x] (not [x][y]) everywhere; every float -> int conversion (is it
//    floorf where negatives can happen?); every comparison with a char (c == 'P', never
//    c == "P"); parentheses where you mixed && and ||.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test  -> all checks passed (M1 and M3)
//    make run   -> the movement check of Step 9
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why does text_length take a max, when Python's len doesn't need one?
//    2. If player is copied into a local  Player p = player;  and you change p.pos.x, what
//       happens to player, and why?
// =====================================================================================
