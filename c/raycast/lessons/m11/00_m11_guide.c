// =====================================================================================
//  M11 GUIDE (optional): SPRITES
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    Barrels stand in the world: put an 'o' in a map file and a barrel appears there, always
//    facing you, partly hidden when a wall is in front of it, the near ones drawn over the
//    far ones. You can walk through and around them (they're decoration).
//
//    M11 is optional: it adds qsort, void * and a depth buffer. If you skip it, M12 still
//    works (ask Claude for the short qsort / void * lesson instead).
//
//  IN THIS ORDER
//    1. make textures (barrel.ppm is already there since M9; this just makes sure)
//    2. Lessons:  make m11_1_void_pointers   make m11_2_qsort   make m11_3_depth_buffer
//    3. STEP 1 ... STEP 9 below.
//
// =====================================================================================
//  PART 1: THE IDEAS (lesson m11_3 has the pictures)
// =====================================================================================
//
//    1. While drawing walls, render_frame remembers each column's wall distance in
//       depth_buffer[x] (1e30f where the ray left the map).
//    2. Each frame: every sprite's distance to you, then sort pointers to them far -> near.
//    3. Draw each sprite: project it to a screen column and size; draw each of its columns
//       only where it is nearer than depth_buffer says; skip TRANSPARENT_COLOR texels.
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the interface, and stubs
//  ---------------------------------------------------------------------------------
//
//    NEW array.h (guard ARRAY_H; includes <stddef.h>):
//        void *array_grow(void *items, int *capacity, size_t item_size);
//    map.h: Map gains, after start_count:
//        Vec2 *objects;                        // the 'o' positions, on the heap
//        int   object_count, object_capacity;
//      and map_init sets them to NULL, 0, 0.
//    render.h:   extern float depth_buffer[WIDTH];     (define it in render.c)
//    NEW sprite.h (guard SPRITE_H; includes <stdint.h>, "draw.h", "image.h", "player.h",
//    "vec2.h"), exactly:
//        #define MAX_SPRITES 64
//        #define TRANSPARENT_COLOR 0xFF00FF    // texels of this colour are not drawn
//        typedef struct { Vec2 pos; float distance; const Texture *texture; } Sprite;
//        void sprites_update_distances(Sprite *sprites, int count, Vec2 viewer);
//        int  compare_sprites_far_first(const void *a, const void *b);
//        void sprites_sort(Sprite *order[], int count);
//        void draw_sprite(uint32_t *buf, const float depth[WIDTH], const Sprite *sprite,
//                         const Player *player);
//    Stubs in array.c and sprite.c (new).
//
//    Check: make test -> "You're at M11"; the new checks fail except those a do-nothing
//    draw_sprite gets right ("hidden", "behind", "transparent", "too close").
//
//  ---------------------------------------------------------------------------------
//  STEP 2: array_grow (array.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: new capacity = *capacity * 2 (8 if it was 0); realloc items to
//    new capacity * item_size; on success set *capacity and return the new block; on failure
//    return NULL and change nothing (the old block is still valid).
//
//    HINT 1: lesson m11_1 warm-up 2 (tripling instead of doubling).
//    HINT 2: void *grown = realloc(items, (size_t)new_cap * item_size);
//    HINT 3: *capacity = new_cap; only after the NULL check.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: 'o' in the map (map.c)
//  ---------------------------------------------------------------------------------
//
//    map_add_row: 'o' is a valid character: a floor tile, plus an object at the tile's
//    centre (x + 0.5, y + 0.5) appended to objects (grow it with array_grow when
//    object_count == object_capacity; MAP_ERR_NO_MEMORY if that fails).
//    map_free: free objects too. map_error_text: "unknown character (use # . P o)".
//
//    Check: test_objects.c's first section; make leaks-test_objects -> 0 leaks.
//
//  ---------------------------------------------------------------------------------
//  STEP 4: depth_buffer (render.c)
//  ---------------------------------------------------------------------------------
//
//    In the column loop of the 3D view: depth_buffer[x] = 1e30f before casting; = perp when
//    the ray hits a wall.
//
//    Check: test_objects.c: all checks passed.
//
//  ---------------------------------------------------------------------------------
//  STEP 5: distances, comparator, sort (sprite.c)
//  ---------------------------------------------------------------------------------
//
//    sprites_update_distances: each sprite's distance = vec2_length of (pos - viewer).
//    compare_sprites_far_first: a and b point at elements of a Sprite * array (pointers to
//      pointers). Farther first: -1 if a's sprite is farther, 1 if nearer, 0 if equal.
//      COMPARE, don't subtract (lesson m11_2 section 2).
//    sprites_sort: one qsort call.
//
//    HINT 1: lesson m11_2 warm-up 2.
//    HINT 2: const Sprite *sa = *(const Sprite *const *)a;
//    HINT 3: qsort(order, (size_t)count, sizeof order[0], compare_sprites_far_first);
//
//  ---------------------------------------------------------------------------------
//  STEP 6: draw_sprite (sprite.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do (lesson m11_3 section 2):
//        rel = sprite->pos - player->pos;  f = (cos a, sin a);  r = (-sin a, cos a)
//        depth = rel . f;   if depth <= 0.2: draw nothing (behind you, or too close)
//        lateral = rel . r
//        screen_x = (int)(WIDTH / 2 * (1 + lateral / (depth * tanf(FOV / 2))))
//        size = wall_line_height(depth);  left = screen_x - size / 2;  top = (HEIGHT - size) / 2
//        for each column sx from left to left + size - 1, on screen, with depth < depth[sx]:
//            tex_x = (sx - left) * texture width / size
//            for each on-screen row y from top to top + size - 1:
//                c = the texel (tex_x, (y - top) * texture height / size)
//                if c is not TRANSPARENT_COLOR: pixel = shade_color(c, wall_shade(depth, SIDE_EW))
//
//    How to approach it: on paper, the test's case: player (2.5, 5.5) facing east, sprite
//    at (4.5, 5.5): depth 2, lateral 0, screen_x 160, size 120, left 100, top 40.
//
//    Check: make test -> test_sprite.c: all checks passed, no sanitizer report.
//
//    HINT 1: the dot product a . b is a.x * b.x + a.y * b.y.
//    HINT 2: continue; skips to the next column (for an off-screen or hidden column).
//    HINT 3: the pseudo-code above, line by line.
//
//  ---------------------------------------------------------------------------------
//  STEP 7: main.c
//  ---------------------------------------------------------------------------------
//
//    - add "barrel" to the texture names (3 textures now)
//    - after loading: static Sprite sprites[MAX_SPRITES]; one per map object (at most
//      MAX_SPRITES), texture textures_find(&game.textures, "barrel"); no sprites if that's NULL
//    - in the 3D branch, after render_frame: update the distances, fill
//      Sprite *order[MAX_SPRITES] with &sprites[i], sprites_sort, then draw_sprite each one
//      with depth_buffer
//
//  ---------------------------------------------------------------------------------
//  STEP 8: a level with barrels
//  ---------------------------------------------------------------------------------
//
//    Put a few 'o' into lessons/level2.txt: some in the open, one behind a pillar.
//
//  ---------------------------------------------------------------------------------
//  STEP 9: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make run ARGS=lessons/level2.txt:
//      - barrels stand where the o's are, keep their size as you circle them, get darker
//        with distance, and the magenta background never shows
//      - walk so that a pillar is half in front of a barrel: only the visible half shows
//      - two barrels in a line: the near one covers the far one
//      - walk through a barrel and turn round: no glitches, no sanitizer report
//      - TAB, O, N, M, F12 all still work
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test                  -> all checks passed
//    make leaks-test_objects    -> 0 leaks for 0 total leaked bytes.
//    make run ARGS=lessons/level2.txt   -> the movement check of Step 9
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why must the comparator compare instead of returning (int)(a - b)?
//    2. Why sort Sprite * pointers instead of the Sprite array?
//    3. Why is a barrel right behind you (depth <= 0.2) skipped instead of drawn huge?
// =====================================================================================
