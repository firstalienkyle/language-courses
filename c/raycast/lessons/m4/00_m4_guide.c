// =====================================================================================
//  M4 GUIDE: THE CODE SPLIT INTO MODULES
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    Nothing new on screen (one small extra: a grid you can switch on). Instead, game.c,
//    which by now does five different jobs, is split into one file pair per job:
//
//      game.h + game.c                         vec2.h               a 2D vector, PI, DEG_TO_RAD
//      (time, keys, map, player,      ---->    input.h  input.c     the clock and the keys
//       drawing, all in one)                   map.h    map.c       the tiles
//                                              player.h player.c    the player and moving
//                                              render.h render.c    drawing the map
//
//    At the end game.c and game.h are gone, and the game plays EXACTLY as in M3.
//
//    Why bother? In M5-M12 the game grows to about 2,000 lines. In one file you'd scroll
//    forever, every edit would recompile everything, and any function could change any
//    variable. Modules give each job one place, and the header of each module is the list
//    of what the rest of the game is ALLOWED to use.
//
//  IN THIS ORDER
//    1. Lessons:  make m4_1_headers   make m4_2_linking   make m4_3_preprocessor
//                 make m4_4_makefiles  (and their warm-ups; m4_4 also has lessons/m4/x4_Makefile)
//    2. STEP 1 ... STEP 9 below. All new files go in lessons/ (next to game.c), NOT in m4/.
//    3. Build after EVERY step: the game must compile and play after each one.
//
// =====================================================================================
//  PART 1: THE IDEAS (the lessons have the details)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. ONE MODULE = a header (the promise) + a .c file (the bodies)
//  ---------------------------------------------------------------------------------
//
//      map.h   (included by anyone who uses the map)       map.c   (compiled once)
//      -----------------------------------------------      ------------------------------
//      // map.h: the tile map: loading it, asking it.      #include "map.h"   <- FIRST
//      #ifndef MAP_MODULE_H                                 #include <math.h>
//      #define MAP_MODULE_H
//      #include <stdbool.h>                                 Map map;        <- the real one
//      #include "vec2.h"
//      #define MAP_W 20                                     static int tile_from_char(...)
//      typedef ... Tile; ... Map;                           { ... }         <- private
//      extern Map map;                  <- the promise
//      Tile map_get(int x, int y);                          Tile map_get(int x, int y)
//      ...                                                  { ... }
//      #endif
//
//  Three rules you'll use in every step:
//    1. A header includes what IT needs (stdbool.h for bool, vec2.h for Vec2, ...), so
//       that it works no matter what was included before it. The tests include each
//       header ON ITS OWN, so a header that forgot one fails to compile there.
//    2. A .c file includes its OWN header first. Then the compiler checks every body
//       against its promise ("conflicting types" in m4_1 if they differ).
//    3. A global variable: DEFINED in one .c file, declared extern in the header (m4_2).
//
//  ---------------------------------------------------------------------------------
//  B. MOVE, DON'T COPY: game.h shrinks step by step
//  ---------------------------------------------------------------------------------
//
//  If a function body is in game.c AND in input.c, the linker stops with
//  "duplicate symbol" (m4_2). So each step CUTS code out of game.c / game.h and PASTES it
//  into the new module. While the split is going on, game.h includes the new headers, so
//  main.c (which includes game.h) still sees everything:
//
//      after STEP 2:   game.h = guard + #include "vec2.h" + #include "input.h" + the rest
//      after STEP 4:   game.h = guard + 4 #includes + the render things
//      STEP 5:         game.h and game.c are empty -> delete them
//
//  ---------------------------------------------------------------------------------
//  C. THE GUARD NAMES (exact: the tests look for them)
//  ---------------------------------------------------------------------------------
//
//      vec2.h   VEC2_H       input.h   INPUT_H       player.h   PLAYER_H
//      render.h RENDER_H     map.h     MAP_MODULE_H  <- not MAP_H!
//
//  map.h would normally get the guard MAP_H, but you already have  #define MAP_H 12,
//  the map height. The preprocessor has ONE set of names: with the guard MAP_H, the line
//  #define MAP_H 12 would clash with it. (Try it in STEP 3 if you're curious: the message
//  is  warning: 'MAP_H' macro redefined.) Hence MAP_MODULE_H.
//
//  A test program in tests/m4/ is SKIPPED until a header defines its guard name
//  ("skipped (it needs INPUT_H ...)"), so you can run make test after every step.
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: vec2.h (a header with no .c file)
//  ---------------------------------------------------------------------------------
//
//    What it must contain:
//      - a one-line comment saying what the file is for, then the guard VEC2_H
//      - the Vec2 typedef, MOVED here from game.h (exactly as it was: two floats x, y)
//      - #define PI 3.14159265f, MOVED here from game.h
//      - a NEW macro  DEG_TO_RAD(deg): degrees -> radians  (180 degrees = PI radians).
//        Nothing uses it yet; the 3D view in M6 will (field of view: 60 degrees).
//    Then in game.h: delete Vec2 and PI there, and add  #include "vec2.h"  just below the
//    other #includes.
//
//    How to approach it:
//      1. On paper: 90 degrees = ? radians. Write the formula with deg in it.
//      2. Lesson m4_3 section 2: which two kinds of parentheses does every macro need?
//         The tests try DEG_TO_RAD(90.0f + 90.0f) and 1.0f / DEG_TO_RAD(180.0f).
//
//    Check: make test
//      "You're at M4. Running the tests of: M1 M4". tests/m4/test_vec2.c passes; the others
//      say "skipped". (The M3 test program no longer runs: it includes game.h, which is
//      about to disappear. Its checks were copied into the M4 test programs.)
//      make run: the game plays as before.
//
//    HINT 1: lesson m4_3 warm-up 1 (CUBE) has the same shape.
//    HINT 2: #define DEG_TO_RAD(deg) ( ... (deg) ... )
//    HINT 3: ((deg) * PI / 180.0f)
//
//  ---------------------------------------------------------------------------------
//  STEP 2: the input module
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      input.h (guard INPUT_H): MAX_DT and the prototypes of seconds_between, delta_time,
//              input_axis, key_pressed_edge, plus the #includes THEY need (which types
//              appear in those four lines?).
//      input.c: #include "input.h", then the four bodies, cut from game.c. Their static
//              local variables (last time, keys held) come along inside the bodies.
//      game.h: delete what moved, add #include "input.h".
//
//    How to approach it:
//      1. Look at each of the four prototypes and list the types in them: bool, struct
//         timespec, Key. Which header gives each one? (game.h's includes tell you.)
//      2. Create input.h, then input.c, then delete the moved lines from game.h/game.c.
//      3. Build. "duplicate symbol '_input_axis'" means it's still in game.c too.
//
//    Check: make test -> test_input.c: all checks passed.  make run -> plays as before.
//
//    HINT 1: input.h needs <stdbool.h>, <time.h> and "window.h".
//    HINT 2: input.c needs nothing but its own header (input.h already includes the rest).
//    HINT 3: the shape of input.h, in order: comment, #ifndef INPUT_H, #define INPUT_H,
//            three #includes, #define MAX_DT ..., four prototypes, #endif.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: the map module, with a private helper
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      map.h (guard MAP_MODULE_H): MAP_W, MAP_H, Tile, MapError, Map, the extern for map,
//            and the prototypes of text_length, map_load_text, map_get, map_is_wall.
//      map.c: the global  Map map;  (moved from game.c) and those four bodies.
//      NEW in map.c: a private helper
//
//            static int tile_from_char(char c)
//
//        returns TILE_WALL for '#', TILE_FLOOR for '.', and -1 for any other character.
//        map_load_text uses it instead of its own '#' / '.' tests. 'P' is still handled
//        in map_load_text itself (it also sets the start). No prototype in map.h: that
//        is the point. Nobody outside map.c needs it.
//
//    How to approach it:
//      1. Move first, change second: create map.h/map.c with the code as it is, build,
//         run make test. Only then pull tile_from_char out of map_load_text.
//      2. In map_load_text the char tests become: is it 'P'? (start). Otherwise ask
//         tile_from_char; -1 means MAP_ERR_BAD_CHAR.
//      3. tile_from_char must be written ABOVE map_load_text (C reads top to bottom, and
//         there's no prototype for it in a header).
//
//    Check: make test -> test_map.c: all checks passed.
//           nm .build/map.o | grep tile_from_char   ->   ... t _tile_from_char   (small t)
//
//    HINT 1: lesson m4_2 warm-up 2 (static clamp_add) and section 3.
//    HINT 2: static int tile_from_char(char c) {  if (c == '#') return TILE_WALL;  ... }
//    HINT 3: in map_load_text:
//              if (c == 'P') { ...floor, start, count... }
//              else { int t = tile_from_char(c);  if (t < 0) return MAP_ERR_BAD_CHAR;
//                     map.tiles[y][x] = (Tile)t; }
//
//  ---------------------------------------------------------------------------------
//  STEP 4: the player module
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      player.h (guard PLAYER_H): MOVE_SPEED, TURN_SPEED, Player, PlayerInput, the extern
//               for player, the prototype of player_update.
//      player.c: the global  Player player;  and player_update.
//
//    How to approach it:
//      1. player.h: which header gives Vec2? which gives bool? Does player.h itself need
//         anything from map.h? (Look only at what's IN player.h.)
//      2. player.c: player_update calls map_is_wall and cosf. Which headers does the .c
//         file need for those? A .c file may include more than its header does.
//
//    Check: make test -> test_player.c: all checks passed.  make run -> walls still block.
//
//    HINT 1: player.h needs <stdbool.h> and "vec2.h". NOT map.h.
//    HINT 2: player.c:  #include "player.h"  then  <math.h>  and  "map.h".
//    HINT 3: if the compiler says  error: call to undeclared function 'map_is_wall';
//            ISO C99 and later do not support implicit function declarations
//            then player.c is missing #include "map.h".
//
//  ---------------------------------------------------------------------------------
//  STEP 5: the render module; game.c and game.h go
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      render.h (guard RENDER_H): TILE_PX, COLOR_WALL, COLOR_FLOOR, PALETTE_SIZE, the
//               prototypes of palette_color and draw_map_topdown, and these new lines
//               (exactly; the tests use them):
//
//                   #ifndef SHOW_GRID
//                   #define SHOW_GRID 0      // 1 = draw tile edges (build with -DSHOW_GRID=1)
//                   #endif
//                   #define COLOR_GRID 0x303030
//
//      render.c: palette_color and draw_map_topdown, and the private PLAYER_DOT and
//                FACING_LENGTH #defines (they were only ever used here).
//      CHANGE in draw_map_topdown: read tiles with map_get(x, y), not map.tiles[y][x].
//                Only map.c touches the tiles array from now on (in M8 the tiles move to
//                heap memory, and then only map.c will have to change).
//      game.c and game.h should now be empty except for includes: DELETE both files.
//      main.c: replace #include "game.h" with the headers main actually uses.
//
//    How to approach it:
//      1. Same as before: create, move, build.
//      2. Before deleting game.h: which of its #includes does main.c need? Go through
//         main.c line by line: PlayerInput (player.h), map_load_text (map.h), ...
//      3. After deleting: make clean, then make run. An "undeclared identifier" or
//         "unknown type name" in main.c means one #include is missing there.
//
//    Check: make test -> every M4 test program passes, including test_headers.c
//           ("headers ok": each header included twice compiles).
//           make check-modules -> "modules ok"
//           (it checks that tile_from_char is static, and that no file but map.c
//            writes tiles[ ... ]).
//
//    HINT 1: render.c includes render.h, then <math.h>, "draw.h", "map.h", "player.h".
//    HINT 2: map_get(x, y) == TILE_WALL ? COLOR_WALL : COLOR_FLOOR
//    HINT 3: main.c needs window.h, draw.h, input.h, map.h, player.h, render.h (and
//            stdio.h for its printf).
//
//  ---------------------------------------------------------------------------------
//  STEP 6: the grid, switched on from outside
//  ---------------------------------------------------------------------------------
//
//    What it must do: in draw_map_topdown, AFTER the tiles and BEFORE the player, and only
//    when SHOW_GRID is 1: a 1-pixel COLOR_GRID line along the LEFT edge of every tile
//    column (x = 0, 16, 32, ...) and the TOP edge of every tile row (y = 0, 16, 32, ...),
//    as long as the map is (MAP_W * TILE_PX wide, MAP_H * TILE_PX tall).
//
//    How to approach it:
//      1. Lesson m4_3 section 3: an #if block, not an if.
//      2. A vertical line 1 pixel wide is just a very thin rectangle: fill_rect with w = 1.
//      3. One loop over the columns, one over the rows.
//
//    Check:
//      make clean && make test-m4 EXTRA_CFLAGS=-DSHOW_GRID=1
//          -> test_render.c: "SHOW_GRID is 1: grid lines on every tile edge", all ok
//      make clean && make run EXTRA_CFLAGS=-DSHOW_GRID=1     -> a grid over the map
//      make clean && make run                                -> no grid
//      (make clean each time: make doesn't notice that FLAGS changed, only files.)
//
//    HINT 1: #if SHOW_GRID ... #endif inside the function.
//    HINT 2: for (int x = 0; x < MAP_W; x++) fill_rect(x * TILE_PX, 0, 1, <height>, COLOR_GRID);
//    HINT 3: the height is MAP_H * TILE_PX; the row loop uses fill_rect(0, y * TILE_PX,
//            MAP_W * TILE_PX, 1, COLOR_GRID).
//
//  ---------------------------------------------------------------------------------
//  STEP 7: break it on purpose (undo each one!)
//  ---------------------------------------------------------------------------------
//
//    a) In map.h change  extern Map map;  to  Map map;  -> make test. Read:
//           duplicate symbol '_map' in:   followed by a list of .o files.
//       Which files are in the list, and what do they have in common? (Look at their
//       #include lines.) Why doesn't the include guard prevent this?
//    b) In map.c, remove  static  from tile_from_char -> make check-modules. Read.
//    c) Run  nm .build/map.o | grep -v l_  and find: the T lines (which functions can
//       other files call?), the small t line, and the S line (the global map).
//       Then  nm .build/player.o | grep " U "  : the U lines are what player.c NEEDS from
//       other files. You should spot _map_is_wall (from map.o) and _cosf, _sinf (from the
//       C maths library). The ___ubsan / ___asan lines belong to the sanitizer.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make clean && make run: everything as in M3. W/S walk, A/D strafe, LEFT/RIGHT turn,
//    walls block, SPACE recolours, Escape quits.
//
//  ---------------------------------------------------------------------------------
//  STEP 9: read your headers once more
//  ---------------------------------------------------------------------------------
//
//    For each header ask: is everything in here needed by ANOTHER file? (If only its own
//    .c file uses something, move it into the .c file and make it static.) Is anything
//    a definition (a body, or a variable without extern)? Does it start with a comment
//    saying what the module is for?
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test           -> all checks passed (M1 and M4), headers ok
//    make check-modules  -> modules ok
//    make run            -> the movement check of Step 8
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. test_player.c never calls a map function. Why would it fail to link without map.o?
//    2. What is the difference between #include in C and import in Python?
//    3. The include guard doesn't prevent "duplicate symbol '_map'". Why not?
// =====================================================================================
