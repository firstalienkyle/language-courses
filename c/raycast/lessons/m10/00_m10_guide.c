// =====================================================================================
//  M10 GUIDE: A DEBUG OVERLAY AND A KEY-BINDING TABLE
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    - O shows an overlay in the corner: FPS, your position, the active renderer's name
//    - N shows a minimap in the top-right corner
//    - TAB switches between renderer TABLES ("C" textured, "C flat"): the whole game draws
//      through a table of function pointers, so a set of functions can be swapped live
//      (the assembly course adds a table of assembly functions here)
//    - every key is a row in a table (name, key, function); lessons/keys.txt can rebind keys
//      without recompiling (e.g. turn with Q and E)
//    - F12 now saves numbered screenshots: lessons/shot_0.ppm, shot_1.ppm, ...
//
//  IN THIS ORDER
//    1. Lessons:  make m10_1_function_pointers   make m10_2_variadic
//                 make m10_3_snprintf            make m10_4_bitmap_font
//    2. STEP 1 ... STEP 10 below.
//
// =====================================================================================
//  PART 1: THE IDEAS
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. ONE GameState
//  ---------------------------------------------------------------------------------
//
//  An action like "toggle the map" or "quit" needs to change the game. Instead of globals,
//  everything the game knows goes in one struct, GameState (state.h, given), and every
//  action gets a pointer to it:   void action_quit(GameState *game) { game->running = false; }
//  main.c keeps ONE  static GameState game;  instead of separate map, player, textures.
//
//  ---------------------------------------------------------------------------------
//  B. KEYS AS A TABLE
//  ---------------------------------------------------------------------------------
//
//      Binding bindings[] = {                      each frame, for each key that was JUST
//          { "forward",    KEY_W, NULL },           pressed: call every on_press bound to it
//          ...                                     (bindings_dispatch). The NULL rows are
//          { "toggle_map", KEY_M, action_toggle_map },   held keys: main asks window_key_down(
//          { "quit", KEY_ESCAPE, action_quit },          binding_key(bindings, ..., "forward"))
//      };
//
//  Rebinding = changing a row's key. Nothing else in the game knows which physical key does
//  what, so keys.txt can change it all.
//
//  ---------------------------------------------------------------------------------
//  C. DRAWING THROUGH A TABLE
//  ---------------------------------------------------------------------------------
//
//      render.c, M9:   draw_wall_column(buf, x, h, c);
//      render.c, M10:  renderer->draw_wall_column(buf, x, h, c);
//                      ^ a pointer to the active Renderer table (renderer.h, given)
//
//  The C course has two tables that differ only in render_frame (textured or flat). The
//  test "render.c calls through the table" swaps in a spy function and counts the calls.
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the given files, the interface, stubs
//  ---------------------------------------------------------------------------------
//
//    Copy the given files into lessons/ (in the terminal, inside raycast/):
//        cp lessons/m10/provided/* lessons/
//    That gives you: font.h font.c (done), state.h (done), log.h (done) + log.c
//    (log_debug is yours), actions.h (done) + actions.c (key_name done, the rest stubs),
//    renderer.h (done), keys.txt. Read each header: they are the interface for this step.
//
//    Then add, exactly:
//      NEW text.h (guard TEXT_H; includes <stdint.h>):
//        void draw_char(uint32_t *buf, int x, int y, char c, uint32_t color);
//        int  draw_text(uint32_t *buf, int x, int y, const char *text, uint32_t color);
//        int  draw_textf(uint32_t *buf, int x, int y, uint32_t color, const char *fmt, ...);
//      input.h:  float fps_update(float dt);
//      render.h:
//        void render_frame_flat(uint32_t *buf, const Map *map, const Player *player);
//        void render_minimap(uint32_t *buf, const Map *map, const Player *player);
//    with stubs in text.c (new), input.c and render.c, and a NEW renderer.c with:
//        const Renderer renderer_c = { .name = "C" };       (only the name for now: the rest NULL)
//        const Renderer renderer_flat = { .name = "C flat" };
//        const Renderer *const renderers[] = { &renderer_c, &renderer_flat };
//        const int renderer_count = 2;
//        const Renderer *renderer = &renderer_c;
//        void renderer_select(int index) { (void)index; }
//
//    Check: make test -> "You're at M10". New checks fail; old ones still pass. make run:
//    plays as in M9.
//
//  ---------------------------------------------------------------------------------
//  STEP 2: draw_char, draw_text, draw_textf (text.c)
//  ---------------------------------------------------------------------------------
//
//    draw_char: lesson m10_4, with font_glyph(c) and real pixels: every set bit becomes
//      buf[(y + row) * WIDTH + (x + col)] = color, skipping pixels off the screen.
//    draw_text: draw_char for each character, 6 pixels apart. Returns 6 * length.
//    draw_textf: vsnprintf into char line[128] (lessons m10_2 and m10_3), then draw_text.
//
//    Check: the draw_char / draw_text / draw_textf checks of test_text.c (no sanitizer
//    report for the characters at (318, 0) and (-3, -3)).
//
//    HINT 1: if ((g[row] >> (4 - col)) & 1u) { ... }
//    HINT 2: for (const char *p = text; *p != '\0'; p++, n++) draw_char(buf, x + n * (FONT_W + 1), ...);
//    HINT 3: va_list args; va_start(args, fmt); vsnprintf(line, sizeof line, fmt, args); va_end(args);
//
//  ---------------------------------------------------------------------------------
//  STEP 3: log_debug (log.c) and fps_update (input.c)
//  ---------------------------------------------------------------------------------
//
//    log_debug: the TODO in log.c (lesson m10_2 section 2).
//    fps_update(dt): two static variables, a frame count and the time added up. Every call:
//      count + 1, time + dt. When the time reaches 0.5 s: fps = count / time, then reset
//      both to 0. Return the latest fps (0 until the first half second has passed).
//
//    Check: test_text.c's log_debug section and test_actions.c's fps_update section.
//
//    HINT: static int frames = 0; static float time = 0.0f, fps = 0.0f;   (M2's static locals)
//
//  ---------------------------------------------------------------------------------
//  STEP 4: key_from_name, binding_key, bindings_set, bindings_dispatch (actions.c)
//  ---------------------------------------------------------------------------------
//
//    key_from_name: compare name with key_name(k) for every k; KEY_COUNT if none matches.
//    binding_key / bindings_set: find the row whose name matches (strcmp == 0).
//    bindings_dispatch: for every row with that key AND a non-NULL on_press: call it, count it.
//
//    HINT 1: lesson m10_1 warm-up 3 (run_command) is the same search.
//    HINT 2: if (table[i].key == key && table[i].on_press != NULL) { table[i].on_press(game); n++; }
//    HINT 3: KEY_COUNT is the "not found" value because no real key has that number.
//
//  ---------------------------------------------------------------------------------
//  STEP 5: the bindings table and the six actions (actions.c)
//  ---------------------------------------------------------------------------------
//
//    The table: 12 rows in the order actions.h lists (its TODO shows two example rows).
//    The actions: the comments in actions.h say what each does. action_screenshot builds
//    "<screenshot_dir>/shot_<n>.ppm" with snprintf, n = screenshot_count; if ppm_save works,
//    print "saved <path>" and count + 1. action_next_renderer: index + 1, wrapping at
//    renderer_count, then renderer_select(index).
//
//    Check: test_actions.c up to "the actions" (the renderer wrap needs STEP 7).
//
//  ---------------------------------------------------------------------------------
//  STEP 6: bindings_load (actions.c) and keys.txt
//  ---------------------------------------------------------------------------------
//
//    What it must do: open the file (-1 if it can't); for each line: skip it if it starts
//    with '#'; read two words with sscanf(line, "%63s %63s", name, key) (skip it unless it
//    returns 2); key_from_name; skip unknown keys; bindings_set; count the lines applied.
//
//    Check: test_actions.c: all checks passed.
//
//    HINT 1: lesson m8_2's fgets loop.
//    HINT 2: %63s reads one word of at most 63 characters into a char[64]: never more.
//    HINT 3: a blank line gives sscanf nothing to read: it returns -1 (EOF), not 2. Skipped.
//
//  ---------------------------------------------------------------------------------
//  STEP 7: the renderer tables, and render.c draws through them
//  ---------------------------------------------------------------------------------
//
//    renderer.c: fill both tables completely, in the order of the struct in renderer.h:
//      renderer_c:    "C", clear, fill_rect, rgb, shade_color, draw_wall_column,
//                     draw_textured_column, cast_ray, render_frame
//      renderer_flat: the same, but "C flat" and render_frame_flat
//      renderer_select: renderer = renderers[index % renderer_count];
//    render.c: in the 3D code, call renderer->cast_ray, renderer->draw_wall_column,
//      renderer->draw_textured_column and renderer->shade_color instead of the functions
//      directly. render_frame_flat = the same 3D view, never textured. (Tip: move the body
//      of render_frame into  static void render_frame_with(..., bool textured)  and make
//      render_frame and render_frame_flat one-line calls to it.)
//
//    Check: test_renderer.c's table checks and "render.c calls through the table".
//
//    HINT 1: a function's name without () is its address (lesson m10_1).
//    HINT 2: const Renderer renderer_c = { "C", clear, fill_rect, ... };
//    HINT 3: renderer.c includes renderer.h, color.h, draw.h, ray.h and render.h.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: render_minimap (render.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: an 11 x 11 tile window of the map, centred on the player's tile, each
//    tile a 4 x 4 square (COLOR_WALL or COLOR_FLOOR; outside the map counts as wall), its
//    top-left corner at (272, 4). Then the player: a 2 x 2 0xFFFF00 square at (293, 25)
//    (1 pixel in from the centre cell's corner, which is at 272 + 5 * 4, 4 + 5 * 4).
//
//    Check: test_renderer.c: all checks passed.
//
//    HINT 1: cell (cx, cy) of the window shows map tile (player tile x - 5 + cx, ... - 5 + cy).
//    HINT 2: map_get already answers TILE_WALL outside the map.
//    HINT 3: the player's tile: (int)floorf(player->pos.x), the same for y.
//
//  ---------------------------------------------------------------------------------
//  STEP 9: main.c with GameState and the table
//  ---------------------------------------------------------------------------------
//
//    - static GameState game;  load the map into game.map (as before), game.player.pos =
//      game.map.start, game.running = true, game.screenshot_dir = "lessons";
//      bindings_load(bindings, BINDING_COUNT, "lessons/keys.txt");  textures into game.textures.
//    - loop while game.running && window_frame(pixels):
//        dt, game.fps = fps_update(dt)
//        for every key k: if key_pressed_edge(k, window_key_down(k)): bindings_dispatch
//        PlayerInput from the HELD keys, found by name: window_key_down(binding_key(
//            bindings, BINDING_COUNT, "forward")) and so on
//        player_update (and the M7 flash)
//        game.show_map ? the top-down view : renderer->render_frame(pixels, &game.map, &game.player)
//        game.show_minimap -> render_minimap;  game.show_overlay -> three draw_textf lines:
//            FPS 60  /  POS 2.5 3.5  /  RENDERER C       (at (4, 4), (4, 14), (4, 24), white)
//    - the SPACE colour cycling from M2 can go (its key is free now); F12 and M are actions.
//    - the old key handling for M, F12 and Escape is gone: the table does it all.
//
//  ---------------------------------------------------------------------------------
//  STEP 10: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make run:
//      - plays as in M9; O shows the overlay, its FPS near 60
//      - TAB: the overlay's renderer name changes, and the walls go flat / textured
//      - N: the minimap follows you; M: the top-down view; F12: "saved lessons/shot_0.ppm"
//      - in lessons/keys.txt remove the # in front of the turn_left and turn_right lines,
//        restart: Q and E turn, LEFT and RIGHT don't. Put the #s back.
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test          -> all checks passed
//    make run           -> the movement check of Step 10
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why are the movement bindings' on_press NULL instead of functions?
//    2. What does the spy test prove that calling render_frame_flat and looking at the
//       picture can't?
//    3. Why does log_debug need vfprintf and not fprintf?
// =====================================================================================
