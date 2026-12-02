// =====================================================================================
//  M8 GUIDE: MAPS LOADED FROM TEXT FILES
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    Your level moves out of main.c into a text file, and the game loads any map file you
//    name:   make run                               (lessons/level1.txt)
//            make run ARGS=lessons/level2.txt       (a level you design, any size up to 64x64)
//    A broken file gets a clear message instead of a crash:
//            raycaster: lessons/bad.txt: the map is not closed: the player could walk off the edge
//            lessons/nope.txt: No such file or directory
//    Underneath: the map's tiles move to the HEAP (any size), a recursive flood fill checks
//    that the player can't walk off the edge, and no path through the loader leaks memory.
//
//  IN THIS ORDER
//    1. Lessons:  make m8_1_command_line ARGS="3 4 5"   make m8_2_text_files
//                 make m8_3_heap   make m8_4_recursion_and_assert
//    2. STEP 1 ... STEP 10 below.
//    3. make test after each step; make run at the end.
//
// =====================================================================================
//  PART 1: THE IDEAS
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. THE NEW Map
//  ---------------------------------------------------------------------------------
//
//      M3-M7                                   M8
//      ------------------------------------    ------------------------------------
//      Tile tiles[MAP_H][MAP_W];               Tile *tiles;   width * height tiles, row
//      (always 20 x 12, inside the struct)     by row, on the heap (NULL when empty)
//      map->tiles[y][x]                        map->tiles[y * map->width + x]   (like pixels)
//
//  Loading builds the map ONE ROW AT A TIME: map_add_row checks a row and appends it,
//  growing tiles with realloc (lesson m8_3). map_finish checks the whole map at the end.
//  map_load_file is just: open, read lines, map_add_row each, close, map_finish.
//
//  ---------------------------------------------------------------------------------
//  B. WHO FREES WHAT
//  ---------------------------------------------------------------------------------
//
//      map_load_file succeeds  -> the CALLER owns the map, and calls map_free when done
//      map_load_file fails     -> it has already freed everything; the map is empty again
//
//  So main frees the map before returning, and the loader frees on EVERY error path. A test
//  checks each error leaves  tiles == NULL, width 0  and  make leaks-test_map_file  checks
//  nothing leaks.
//
//  ---------------------------------------------------------------------------------
//  C. "CLOSED"
//  ---------------------------------------------------------------------------------
//
//  A map is closed when the player can't reach a floor tile on the border (from there they
//  could walk off the map). A gap in the border is fine if it's in a room the player can't
//  get to (tests/maps/sealed_gap.txt). Lesson m8_4's flood fill, asking "can I reach the
//  border?" instead of "how many cells?".
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the new interface, stubs, and your level as a file
//  ---------------------------------------------------------------------------------
//
//    map.h: DELETE MAP_W, MAP_H and map_load_text. Replace MapError and Map, and add the new
//    prototypes, exactly (comments in your own words):
//
//        #define MAP_MAX_SIZE 64        // the widest and tallest map
//        #define MAP_LINE_MAX 256       // the line buffer for fgets
//        typedef enum {
//            MAP_OK, MAP_ERR_ROW_LENGTH, MAP_ERR_BAD_CHAR, MAP_ERR_NO_START, MAP_ERR_MANY_STARTS,
//            MAP_ERR_OPEN, MAP_ERR_EMPTY, MAP_ERR_TOO_BIG, MAP_ERR_NOT_CLOSED, MAP_ERR_NO_MEMORY
//        } MapError;
//        typedef struct {
//            int   width, height;   // in tiles; 0 x 0 when empty
//            Tile *tiles;           // width * height tiles, row by row, on the heap
//            Vec2  start;           // the centre of the P tile
//            int   start_count;     // how many P were seen
//        } Map;
//        void        map_init(Map *map);
//        MapError    map_add_row(Map *map, const char *line);
//        MapError    map_finish(Map *map);
//        bool        map_is_closed(const Map *map);
//        MapError    map_load_file(Map *map, const char *path);
//        void        map_free(Map *map);
//        const char *map_error_text(MapError err);
//    (text_length, map_get and map_is_wall stay as they are.)
//
//    render.h: DELETE  #define TILE_PX 16;  ADD  int topdown_tile_px(const Map *map);
//
//    map.c: map_init is small, write it now: width, height and start_count 0, tiles NULL,
//    start (0, 0). Stubs for the others (map_error_text returns "?"). Delete map_load_text
//    and the global-size loops. render.c: topdown_tile_px stub returns 16, and replace each
//    TILE_PX with a local  int px = topdown_tile_px(map);  and each MAP_W / MAP_H with
//    map->width / map->height.
//
//    YOUR LEVEL: create lessons/level1.txt and copy your 12 level1 rows into it, one per
//    line, without quotes or commas. Delete the level1 array from main.c, and for now load
//    with  map_load_file(&map, "lessons/level1.txt").
//
//    Check: it compiles. make test -> "You're at M8": the M5/M7 map tests are retired and
//    tests/m8 takes over; nearly everything that loads a map FAILS (the stub map_add_row adds
//    nothing). That's why map_add_row is next.
//
//    HINT 1: (void)map; in a stub that doesn't use its parameter.
//    HINT 2: map_init: map->tiles = NULL; ... one line per field.
//    HINT 3: in render.c:  for (int y = 0; y < map->height; y++)
//
//  ---------------------------------------------------------------------------------
//  STEP 2: map_get, the new way
//  ---------------------------------------------------------------------------------
//
//    What it must do: as before (outside = TILE_WALL), but read tiles[y * width + x]; and
//    assert(map != NULL) as its first line (#include <assert.h>).
//
//    HINT 1: M1's pixel index: y * WIDTH + x.
//    HINT 2: return map->tiles[y * map->width + x];
//    HINT 3: the bounds test comes first, so an empty map (width 0) never reads tiles.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: map_add_row
//  ---------------------------------------------------------------------------------
//
//    What it must do: append one row of text (no '\n' in it) to the map.
//      - empty line                                   -> MAP_ERR_ROW_LENGTH
//      - longer than MAP_MAX_SIZE, or the map already
//        has MAP_MAX_SIZE rows                         -> MAP_ERR_TOO_BIG
//      - not the first row, and a different length    -> MAP_ERR_ROW_LENGTH
//      - any character other than # . P               -> MAP_ERR_BAD_CHAR
//      - realloc fails                                -> MAP_ERR_NO_MEMORY
//      A rejected row must leave the map EXACTLY as it was.
//      Otherwise: grow tiles by one row, fill it (P is floor + start + start_count++; the
//      start of a P in column x of row y is (x + 0.5, y + 0.5)), width = the length,
//      height++, MAP_OK.
//
//    How to approach it:
//      1. Measure the line (your text_length with max MAP_LINE_MAX, or strlen).
//      2. All the checks, in the order above, BEFORE touching the map. The character check
//         is a loop over the line using your static tile_from_char.
//      3. The safe realloc of lesson m8_3, for (height + 1) * length tiles.
//      4. The new row starts at tiles + height * length.
//
//    Check: the "map_init and map_add_row" and "map_get" sections of test_map_file.c, and
//    the M8 ray/player/render tests (they build maps with map_add_row).
//
//    HINT 1: lesson m8_3 warm-up 2.
//    HINT 2: Tile *grown = realloc(map->tiles, (size_t)(map->height + 1) * (size_t)len * sizeof *grown);
//            if (grown == NULL) return MAP_ERR_NO_MEMORY;
//            map->tiles = grown;
//    HINT 3: Tile *row = map->tiles + map->height * len;   then row[x] = ... for each x.
//
//  ---------------------------------------------------------------------------------
//  STEP 4: map_free and map_error_text
//  ---------------------------------------------------------------------------------
//
//    map_free: free the tiles, then put the map back in its map_init state (so a second
//      map_free is free(NULL): harmless).
//    map_error_text: a switch with one line of plain English per MapError, e.g.
//      "rows have different lengths", "unknown character (use # . P)", "no player start (P)",
//      "more than one player start (P)", "could not open the file", "the file has no rows",
//      "the map is bigger than 64 x 64", "the map is not closed: the player could walk off
//      the edge", "out of memory", "ok". After the switch: return "unknown map error".
//
//    Check: "double map_free is safe" and "every MapError has its own text".
//
//  ---------------------------------------------------------------------------------
//  STEP 5: the flood fill: map_is_closed and map_finish
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      static bool flood_escapes(const Map *map, int x, int y, uint8_t *visited)
//          a wall, or visited already    -> false
//          mark (x, y) visited
//          (x, y) is on the border       -> true  (a reachable floor tile on the edge)
//          otherwise: true if ANY of the four neighbours escapes
//      map_is_closed: calloc one uint8_t per tile (all 0 = "not visited"), flood from the
//          start tile, free the array, return "did NOT escape".
//      map_finish: in this order: height 0 -> MAP_ERR_EMPTY; start_count 0 -> NO_START;
//          more than 1 -> MANY_STARTS; not closed -> NOT_CLOSED; else MAP_OK.
//
//    How to approach it:
//      1. On paper, run it on tests/maps/open.txt and sealed_gap.txt.
//      2. Why can't flood_escapes go off the map? (A border tile returns before recursing.)
//         Put that in an assert at the top: assert(x >= 0 && y >= 0 && x < map->width && ...)
//      3. The start tile is ((int)map->start.x, (int)map->start.y).
//
//    Check: the "64 x 64" section of test_map_file.c (no stack overflow).
//
//    HINT 1: lesson m8_4's fill_room.
//    HINT 2: if (map_get(map, x, y) == TILE_WALL || visited[y * map->width + x]) return false;
//    HINT 3: return flood_escapes(map, x + 1, y, visited) || flood_escapes(map, x - 1, y, visited)
//                || ... (the other two);       (|| stops at the first true)
//
//  ---------------------------------------------------------------------------------
//  STEP 6: map_load_file
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      map_init; fopen. On NULL: return MAP_ERR_OPEN AT ONCE (don't call anything else
//      first: it could change errno, and main's perror needs it).
//      Read with fgets into char line[MAP_LINE_MAX]. For each line:
//        - no '\n' at the end and NOT at the end of the file -> the line was too long:
//          MAP_ERR_TOO_BIG (feof(f) tells you whether the file has ended)
//        - strip '\n' and '\r'; skip it if it's now empty
//        - map_add_row; stop at the first error
//      fclose. If all went well, the answer is map_finish. If the answer isn't MAP_OK,
//      map_free before returning it.
//
//    Check: make test -> test_map_file.c: all checks passed. Then
//           make leaks-test_map_file   ->   0 leaks for 0 total leaked bytes.
//
//    HINT 1: lesson m8_2 warm-up 1 is the reading loop.
//    HINT 2: size_t n = strlen(line);  bool had_newline = n > 0 && line[n - 1] == '\n';
//            if (!had_newline && !feof(f)) { err = MAP_ERR_TOO_BIG; break; }
//    HINT 3: one exit at the bottom:  fclose(f);  if (err == MAP_OK) err = map_finish(map);
//            if (err != MAP_OK) map_free(map);  return err;
//
//  ---------------------------------------------------------------------------------
//  STEP 7: topdown_tile_px
//  ---------------------------------------------------------------------------------
//
//    What it must do: the biggest whole number of pixels per tile so the whole map fits:
//    the smaller of WIDTH / width and HEIGHT / height, but at least 1.
//    (20 x 12 -> 16, 8 x 5 -> 40, 64 x 64 -> 3.)
//
//    Check: make test -> test_render.c: all checks passed.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: main takes a map file
//  ---------------------------------------------------------------------------------
//
//    What it must do:
//      int main(int argc, char *argv[])
//      - more than one argument: print  usage: <argv[0]> [map file]  to stderr, return 2
//      - the path: argv[1] if given, else "lessons/level1.txt"
//      - load; MAP_ERR_OPEN -> perror(path); any other error ->
//            fprintf(stderr, "raycaster: %s: %s\n", path, map_error_text(err));
//        return 1 in both cases
//      - map_free(&map) before the final return 0
//
//    Check:
//      ./.build/raycaster lessons/nope.txt ; echo $?   -> lessons/nope.txt: No such file
//                                                        or directory, then 1
//      ./.build/raycaster a b ; echo $?                -> the usage line, then 2
//      ./.build/raycaster tests/maps/open.txt          -> "... the map is not closed ..."
//
//    HINT 1: lesson m8_1 warm-ups 2 and 3.
//    HINT 2: const char *path = argc == 2 ? argv[1] : "lessons/level1.txt";
//    HINT 3: if (err == MAP_ERR_OPEN) { perror(path); return 1; }
//
//  ---------------------------------------------------------------------------------
//  STEP 9: a second level, and break things on purpose (undo each one)
//  ---------------------------------------------------------------------------------
//
//    - Design lessons/level2.txt: a different size (e.g. 30 x 16), closed, one P.
//      make run ARGS=lessons/level2.txt
//    - In map_free, delete the line that resets the map (keep the free). make test: read
//      "attempting double-free". Undo.
//    - In map_load_file, return without map_free on one error path. make leaks-test_map_file:
//      read the leak report. Undo.
//
//  ---------------------------------------------------------------------------------
//  STEP 10: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make run, and make run ARGS=lessons/level2.txt: both levels play in 3D, M shows the
//    whole map on screen (smaller tiles for a bigger map), walls block, nothing in the
//    terminal except the little-endian line from M7.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test                     -> all checks passed
//    make leaks-test_map_file      -> 0 leaks for 0 total leaked bytes.
//    make check-modules            -> modules ok
//    make run (both levels)        -> the movement check of Step 10
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why must map_load_file return MAP_ERR_OPEN straight after fopen fails?
//    2. In map_add_row, why check every character BEFORE the realloc?
//    3. What would happen in flood_escapes if you marked a tile visited AFTER the four calls?
// =====================================================================================
