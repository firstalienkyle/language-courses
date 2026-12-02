// =====================================================================================
//  M5 GUIDE: RAYS ON THE TOP-DOWN MAP (DDA)
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    A fan of 32 yellow rays spreads out in front of your marker. Each ray stops exactly
//    where it meets a wall. The fan sweeps as you turn and follows you as you walk. These
//    are the rays that become the 3D view in M6: each one will be one column of the screen.
//
//        ##########################
//        ##.......\\\|///.......###        o = you
//        ##........\\|//........###        rays stop at the first wall
//        ##.........\o/.........###
//
//    On the way, the global variables map and player disappear: main owns them and passes
//    their ADDRESSES to the functions that need them.
//
//  IN THIS ORDER
//    1. Lessons:  make m5_1_pointers   make m5_2_struct_pointers
//                 make m5_3_trig_and_floats   make m5_4_dda_on_paper
//    2. STEP 1 ... STEP 9 below.
//    3. make test after each step; make run at the end.
//
// =====================================================================================
//  PART 1: THE NEW IDEAS (the lessons have the details)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. NO MORE GLOBALS: pass a pointer
//  ---------------------------------------------------------------------------------
//
//      M4 (global)                             M5 (main owns it, functions get a pointer)
//      ------------------------------------    ------------------------------------------
//      map.h:  extern Map map;                 (gone)
//      map.c:  Map map;                        (gone)
//      Tile map_get(int x, int y)              Tile map_get(const Map *map, int x, int y)
//          ... map.tiles[y][x] ...                 ... map->tiles[y][x] ...
//      main.c: map_get(3, 4)                   main.c: Map map;  ...  map_get(&map, 3, 4)
//
//  Why: with globals, ANY function can change the map or the player, and a test can only
//  ever have one of each. With pointers, the prototype says who may change what:
//      Player *player       "I change your player"
//      const Map *map       "I only read your map"
//  And a test can make two players and check that only one moved.
//
//  ---------------------------------------------------------------------------------
//  B. A RAY AND ITS ANSWER
//  ---------------------------------------------------------------------------------
//
//      bool cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);
//
//  Follows the ray  origin + dir * t  through the map with the DDA of lesson m5_4. Returns
//  true when it meets a wall, false when it leaves the map (an open edge). It fills in
//  *hit (an out-parameter, lesson m5_1) with WHERE: the distance t, the point, the tile,
//  and which kind of grid line it crossed last. The caller may pass NULL for hit when it
//  only wants the true/false.
//
//  ---------------------------------------------------------------------------------
//  C. THE FAN
//  ---------------------------------------------------------------------------------
//
//  The field of view FOV is 66 degrees. With ray_count rays, the first points FOV/2 to the
//  left of where you face, the last FOV/2 to the right, the others evenly between:
//
//      ray i (0 ... ray_count - 1):  angle = player angle - FOV/2 + FOV * i / (ray_count - 1)
//      one ray only:                 angle = player angle
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the new interface (headers), and stubs
//  ---------------------------------------------------------------------------------
//
//    Edit the headers to say exactly this (the tests use these names). Each new or changed
//    line gets a short comment in your own words.
//
//    map.h: DELETE  extern Map map;  and change three prototypes:
//        MapError map_load_text(Map *map, const char rows[MAP_H][MAP_W + 1]);
//        Tile     map_get(const Map *map, int x, int y);
//        bool     map_is_wall(const Map *map, float x, float y);
//
//    player.h: DELETE  extern Player player;  ADD #include "map.h", and change:
//        bool player_update(Player *player, const Map *map, PlayerInput input, float dt);
//
//    render.h: ADD #include "map.h" and #include "player.h", change one prototype, add one:
//        void draw_map_topdown(const Map *map, const Player *player, uint32_t marker_color);
//        void draw_rays_topdown(const Map *map, const Player *player, int ray_count, uint32_t color);
//
//    draw.h: ADD
//        void draw_line(int x0, int y0, int x1, int y1, uint32_t color);  // both ends included
//
//    vec2.h: ADD
//        Vec2  vec2(float x, float y);              // a Vec2 from two floats
//        Vec2  vec2_add(Vec2 a, Vec2 b);            // a + b
//        Vec2  vec2_scale(Vec2 v, float s);         // v * s
//        float vec2_length(Vec2 v);                 // sqrt(x*x + y*y)
//        Vec2  vec2_from_angle(float angle);        // (cos angle, sin angle), length 1
//
//    NEW ray.h (guard RAY_H; it includes <stdbool.h>, "map.h", "vec2.h"):
//        #define FOV DEG_TO_RAD(66.0f)              // field of view, in radians
//        typedef enum { SIDE_EW, SIDE_NS } Side;    // EW: crossed a vertical grid line last
//        typedef struct {
//            float distance;     // t where the ray met the wall: point = origin + dir * t
//            Vec2  point;        // that point, in tiles
//            int   map_x, map_y; // the wall tile (or the first tile outside the map)
//            Side  side;
//        } RayHit;
//        bool cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);
//
//    Stubs: NEW vec2.c and ray.c (each includes its own header first) with a stub body per
//    new function (return (Vec2){ 0, 0 }, 0.0f or false); a draw_line stub in draw.c and a
//    draw_rays_topdown stub in render.c (empty bodies).
//
//    Check: make test now says "You're at M5" and STOPS with errors like
//        lessons/map.c:...: error: conflicting types for 'map_get'
//    That's expected: the bodies still have the old shape. STEP 2 fixes them.
//    (The M4 test programs have retired; tests/m5/ has the same checks, through pointers.)
//
//    HINT 1: copy the lines above exactly, then add your comments.
//    HINT 2: a stub: Vec2 vec2_add(Vec2 a, Vec2 b) { (void)a; (void)b; return (Vec2){ 0, 0 }; }
//            ((void)a; tells the compiler "unused on purpose" and silences the warning.)
//    HINT 3: ray.c needs NULL later: #include <stddef.h> (or you get
//            error: use of undeclared identifier 'NULL').
//
//  ---------------------------------------------------------------------------------
//  STEP 2: the pointer refactor (map.c, player.c, render.c, main.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: every body matches its new prototype, and the program has NO global
//    Map or Player any more. main.c makes them as local variables and passes &map, &player.
//
//    How to approach it:
//      1. map.c: delete  Map map;  give each function its new first parameter, and inside
//         write  map->  where it said  map.  map_is_wall passes the pointer on:
//         map_get(map, ...). (map is ALREADY a pointer there: no & needed.)
//      2. player.c: the same with player-> and map. Delete  Player player;
//      3. render.c: the same for draw_map_topdown.
//      4. main.c: at the start of main:  Map map;  Player player;  then every call gets
//         &map and &player.
//      5. Build after each file. The errors guide you: every leftover "map." or a missing
//         & shows up as one of the messages of lesson m5_2 section 5.
//
//    Check: make test -> test_input, test_map, test_player (with "only the pointed-to player
//    moves") and the first parts of test_render pass. The new checks (vec2, ray, line) FAIL,
//    except a few that a stub gets right by luck (a stub cast_ray returns false, which is
//    the right answer for "a ray out through the gap").
//    MOVEMENT CHECK: make run plays exactly as in M4.
//
//    HINT 1: lesson m5_2's point_move: Point *p, then p->x.
//    HINT 2: Tile map_get(const Map *map, int x, int y) { ... return map->tiles[y][x]; }
//    HINT 3: in main.c: map_load_text(&map, level1);  player.pos = map.start;  (in main,
//            map and player are the structs themselves: dot. In functions they are
//            pointers: arrow.)
//
//  ---------------------------------------------------------------------------------
//  STEP 3: vec2.c
//  ---------------------------------------------------------------------------------
//
//    What it must do: the five functions of STEP 1, each a single return statement.
//
//    Check: make test -> test_vec2.c: all checks passed.
//
//    HINT 1: lesson m5_2's point_add.
//    HINT 2: return (Vec2){ a.x + b.x, a.y + b.y };
//    HINT 3: vec2_length: sqrtf(v.x * v.x + v.y * v.y);  vec2_from_angle: cosf and sinf.
//            vec2.c needs #include <math.h>.
//
//  ---------------------------------------------------------------------------------
//  STEP 4: cast_ray
//  ---------------------------------------------------------------------------------
//
//    What it must do: lesson m5_4 section 2, for any direction:
//
//        map_x = floor(origin.x)   map_y = floor(origin.y)        the start tile
//        delta_x = |1 / dir.x|, or 1e30 if dir.x is 0            (the same for y)
//        if dir.x < 0:  step_x = -1,  side_x = (origin.x - map_x) * delta_x
//        else:          step_x = +1,  side_x = (map_x + 1 - origin.x) * delta_x
//                                                                 (the same for y)
//        repeat:
//            if side_x < side_y:  t = side_x;  side_x += delta_x;  map_x += step_x;  side = SIDE_EW
//            else:                t = side_y;  side_y += delta_y;  map_y += step_y;  side = SIDE_NS
//            if (map_x, map_y) is outside the map:  the answer is false; stop
//            if that tile is a wall:                the answer is true; stop
//        if hit is not NULL: fill it in: distance t, point origin + dir * t, the tile, side
//        return the answer
//
//    How to approach it:
//      1. Do lesson m5_4's warm-ups first: they are the first rounds of this loop.
//      2. On paper, run the test "up: tile (2, 0), SIDE_NS, distance 2.5" from (2.5, 3.5)
//         with dir (0, -1). What are delta_x, side_x? (1e30: the x branch is never taken.)
//      3. Write it in the order of the pseudo-code. Use < (not <=): on a tie, y steps.
//      4. Why "outside the map" before "is a wall"? map_get already answers TILE_WALL
//         outside, so without that check a ray out through a gap would report a wall.
//
//    Check: make test -> test_ray.c: all checks passed, and no sanitizer report.
//
//    HINT 1: for (;;) { ... if (...) { ...; break; } }   is C's "while True: ... break".
//    HINT 2: outside = map_x < 0 || map_y < 0 || map_x >= map->width || map_y >= map->height
//    HINT 3: if (hit != NULL) { hit->distance = t; hit->point = vec2_add(origin,
//            vec2_scale(dir, t)); hit->map_x = map_x; ... }
//            fabsf and floorf come from <math.h>.
//
//  ---------------------------------------------------------------------------------
//  STEP 5: draw_line (in draw.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: set every pixel on the straight line from (x0, y0) to (x1, y1), both
//    ends included, one pixel per step along the LONGER direction. A zero-length line is one
//    pixel. Pixels off the screen are skipped (put_pixel already does that).
//
//    How to approach it:
//      1. steps = the larger of |x1 - x0| and |y1 - y0|. (0, 0)-(9, 3): 9 steps, 10 pixels.
//      2. For i = 0 ... steps: the point i/steps of the way along. Work in float, then round
//         to the nearest pixel.
//      3. steps == 0 would divide by zero: handle it first.
//
//    Check: make test -> test_draw_line.c: all checks passed.
//
//    HINT 1: abs() (from <stdlib.h>) is fine here: these are ints.
//    HINT 2: float x = x0 + (float)(x1 - x0) * i / steps;
//    HINT 3: put_pixel((int)floorf(x + 0.5f), (int)floorf(y + 0.5f), color);  (+0.5 then
//            round down = round to nearest; needs <math.h> in draw.c)
//
//  ---------------------------------------------------------------------------------
//  STEP 6: draw_rays_topdown (in render.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: cast ray_count rays from the player (Part 1 C) and draw each one as a
//    line from the player's pixel to the pixel of hit.point. Draw it even when cast_ray
//    returns false (then it ends where it left the map).
//
//    How to approach it:
//      1. The player's pixel: (int)(player->pos.x * TILE_PX), the same for y (as in M3).
//      2. In the loop: the angle, then vec2_from_angle, then cast_ray with &hit, then
//         draw_line to hit.point * TILE_PX.
//      3. Treat ray_count == 1 separately (the formula would divide by zero).
//
//    Check: make test -> test_render.c: all checks passed. "the ray is 121 pixels long":
//    from x 40 (the player) to x 160 (the wall at tile 10) on row 56.
//
//    HINT 1: render.c needs #include "ray.h".
//    HINT 2: float a = player->angle - FOV / 2 + FOV * i / (ray_count - 1);
//    HINT 3: RayHit hit;  cast_ray(map, player->pos, vec2_from_angle(a), &hit);
//            draw_line(px, py, (int)(hit.point.x * TILE_PX), (int)(hit.point.y * TILE_PX), color);
//
//  ---------------------------------------------------------------------------------
//  STEP 7: main.c
//  ---------------------------------------------------------------------------------
//
//    After draw_map_topdown in the loop:  draw_rays_topdown(&map, &player, 32, 0xFFD000);
//
//  ---------------------------------------------------------------------------------
//  STEP 8: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make run:
//      - a yellow fan of 32 rays in front of the marker, each ending exactly at a wall
//      - it turns with LEFT/RIGHT and follows you as you walk; walls still block
//      - walk into a corner and turn slowly: no ray ever goes through a wall
//
//  ---------------------------------------------------------------------------------
//  STEP 9: read your code once more
//  ---------------------------------------------------------------------------------
//
//    Look for: every pointer parameter that a function only READS: is it const? Every *hit
//    or hit->: is it inside the NULL check? Any float compared with ==?
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test           -> all checks passed (M1 and M5)
//    make check-modules  -> modules ok
//    make run            -> the movement check of Step 8
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why does player_update take Player * but draw_map_topdown take const Player *?
//    2. In cast_ray, what does side_x hold before the loop starts, in words?
//    3. In main, why is it map_get(&map, ...) but inside map_is_wall just map_get(map, ...)?
// =====================================================================================
