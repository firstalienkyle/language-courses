// =====================================================================================
//  M9 GUIDE: SCREENSHOTS AND TEXTURED WALLS
// =====================================================================================
//
//  This file is only comments. It is never compiled. Read it top to bottom.
//
//  WHAT YOU'LL BUILD
//    - F12 saves what you see as lessons/screenshot.ppm (open it in Preview)
//    - walls get real textures: bricks on east/west faces, stone blocks on north/south,
//      still shaded by distance
//    - textures are loaded from image files at start-up; if they're missing the game
//      says so and keeps the flat M7 walls
//
//  IN THIS ORDER
//    1. make textures     (a ready-made tool, lessons/m9/make_textures.c, writes
//                          lessons/brick.ppm, stone.ppm and barrel.ppm; barrel is for M11)
//    2. Lessons:  make m9_1_binary_files   make m9_2_string_functions
//                 make m9_3_const_pointers make m9_4_heap_structs
//    3. STEP 1 ... STEP 10 below.
//
// =====================================================================================
//  PART 1: THE IDEAS
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  A. A TEXTURE = a small image, and a column of it per wall slice
//  ---------------------------------------------------------------------------------
//
//  A texture is width x height pixels (like your screen, row by row, 0x00RRGGBB). Each
//  wall tile shows the whole texture once. For one screen column you need:
//
//      tex_x: WHICH column of the texture. Where along the wall face did the ray hit?
//             The fractional part of hit.point.y (east/west faces) or hit.point.x
//             (north/south faces): 0.0 ... 0.999, times the texture width.
//      tex_y: for each screen row of the slice, which texture row. Row y of a slice that
//             starts at top and is line_height tall shows texture row
//                 (y - top) * tex->height / line_height
//
//          texture (8 wide)              wall slice on screen
//          +-+-+-+-+-+-+-+-+                  top ->  +-+
//          | | | |X| | | | |    column 3 of           |X|   each texture row is
//          | | | |X| | | | |    the texture ---->     |X|   stretched over
//          | | | |X| | | | |    stretched to          |X|   line_height / height
//          +-+-+-+-+-+-+-+-+    the slice             |X|   screen rows
//                                                     +-+
//
//  Mirroring: seen from the east, a texture would be drawn left-to-right; seen from the
//  west the same face's u runs the other way. So for EW faces seen with dir.x > 0, and NS
//  faces seen with dir.y < 0, use (width - 1 - tex_x). Otherwise text on a wall would be
//  backwards on some faces.
//
//  ---------------------------------------------------------------------------------
//  B. THE IMAGE MODULE (image.h / image.c, new)
//  ---------------------------------------------------------------------------------
//
//      ppm_save            pixels -> a P6 file (screenshots)
//      texture_load_ppm    a P6 file -> a Texture on the heap (refusing anything odd)
//      textures_load       several textures by name: "lessons" + "/" + "brick" + ".ppm" ...
//      textures_find       a texture by name
//      *_free              give it all back
//
//  Who owns what: a Texture owns its pixels; a TextureSet owns its items array AND each
//  item's pixels (lesson m9_4). main owns the set and frees it at the end.
//
// =====================================================================================
//  PART 2: STEP BY STEP
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  STEP 1: the interface, and stubs
//  ---------------------------------------------------------------------------------
//
//    NEW image.h (guard IMAGE_H; includes <stdbool.h>, <stdint.h>), exactly:
//        #define TEXTURE_NAME_MAX 16
//        #define TEXTURE_MAX_SIZE 1024
//        typedef struct {
//            char      name[TEXTURE_NAME_MAX];   // always '\0'-terminated
//            int       width, height;
//            uint32_t *pixels;                   // width * height, heap; NULL when empty
//        } Texture;
//        typedef struct { Texture *items; int count; } TextureSet;
//        bool ppm_save(const char *path, const uint32_t *pixels, int width, int height);
//        bool texture_load_ppm(Texture *tex, const char *path);
//        void texture_free(Texture *tex);
//        void texture_set_name(Texture *tex, const char *name);
//        bool textures_load(TextureSet *set, const char *dir, const char *const names[], int count);
//        const Texture *textures_find(const TextureSet *set, const char *name);
//        void textures_free(TextureSet *set);
//
//    draw.h: ADD #include "image.h" and
//        void draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex,
//                                  int tex_x, uint32_t factor);
//    render.h: ADD #include "image.h" and
//        int  texture_column(const RayHit *hit, Vec2 dir, int tex_width);
//        void render_set_textures(const TextureSet *set);   // NULL = flat walls
//
//    NEW image.c with stubs (false / NULL / nothing); stubs in draw.c and render.c.
//    (texture_load_ppm's stub must set tex->pixels = NULL: a test checks that.)
//
//    Check: make test -> "You're at M9". The new checks fail except the ones a stub gets
//    right (refusing bad files, "nope" not found). make run plays as in M8.
//
//  ---------------------------------------------------------------------------------
//  STEP 2: ppm_save
//  ---------------------------------------------------------------------------------
//
//    What it must do: a binary P6 file (lesson m9_1 section 2): "P6\n<w> <h>\n255\n", then
//    3 bytes per pixel, red, green, blue. False if anything fails (open, write, close).
//
//    How to approach it: fprintf the header. For each row, fill a uint8_t buffer of
//    3 * width bytes using color_r / color_g / color_b (M7), then ONE fwrite per row, and
//    check it moved all the bytes.
//
//    Check: the ppm_save checks ("exactly 17 bytes ...", "top byte is not written").
//
//    HINT 1: lesson m9_1 warm-up 1.
//    HINT 2: uint8_t row[3 * TEXTURE_MAX_SIZE];   row[3 * x] = color_r(c); ...
//    HINT 3: if (fwrite(row, 1, (size_t)(3 * width), f) != (size_t)(3 * width)) ok = false;
//            and still fclose(f) before returning.
//
//  ---------------------------------------------------------------------------------
//  STEP 3: texture_load_ppm and texture_free
//  ---------------------------------------------------------------------------------
//
//    What it must do: tex->pixels = NULL first (and 0 x 0). Open "rb". The magic must be
//    exactly P6. fscanf "%d %d %d" must read 3 numbers: width and height 1 ... TEXTURE_MAX_SIZE,
//    maxval exactly 255. Then ONE whitespace byte (fgetc). CHECK ALL OF THAT BEFORE malloc
//    (a 5000 x 5000 header must be refused without allocating 75 MB). Then malloc, read row by
//    row with fread (a short read = refuse, free, NULL), pack each r, g, b into 0x00RRGGBB.
//    texture_free: free, pixels NULL, 0 x 0.
//
//    How to approach it: open each file in tests/images/ with hexdump -C and say, for each,
//    which of your checks refuses it. (comment.ppm: fscanf sees '#' where a number should be.)
//
//    Check: the round-trip and "bad files are refused" checks; make leaks-test_image later.
//
//    HINT 1: lesson m9_1's gray_load has the same shape.
//    HINT 2: char magic[3] = { 0 };  fread(magic, 1, 2, f) == 2 && strcmp(magic, "P6") == 0
//    HINT 3: one error path: if anything fails after malloc: free(px); fclose(f); return false;
//
//  ---------------------------------------------------------------------------------
//  STEP 4: texture_set_name and textures_find
//  ---------------------------------------------------------------------------------
//
//    texture_set_name: at most TEXTURE_NAME_MAX - 1 characters, always '\0'-terminated.
//    textures_find: a loop over the set; strcmp(...) == 0 -> return &set->items[i]; else NULL.
//
//    HINT 1: lesson m9_2 section 2 (the strncpy trap) and warm-up 3.
//    HINT 2: strncpy(tex->name, name, TEXTURE_NAME_MAX - 1);
//    HINT 3: tex->name[TEXTURE_NAME_MAX - 1] = '\0';
//
//  ---------------------------------------------------------------------------------
//  STEP 5: textures_load and textures_free
//  ---------------------------------------------------------------------------------
//
//    textures_load(set, dir, names, count): calloc count Textures. For each name: build
//      "<dir>/<name>.ppm" in char path[256] (refuse if it doesn't fit), texture_load_ppm,
//      texture_set_name. ALL OR NOTHING: if any fails, free the ones already loaded, free
//      the array, leave the set empty (items NULL, count 0), return false.
//    textures_free: each texture, then the array, then empty the set.
//
//    Check: make test -> test_image.c: all checks passed.
//           make leaks-test_image -> 0 leaks for 0 total leaked bytes.
//
//    HINT 1: lesson m9_4 and lesson m9_2 warm-up 1 (the path).
//    HINT 2: size_t need = strlen(dir) + 1 + strlen(names[i]) + 4 + 1;  (/ .ppm '\0')
//    HINT 3: on failure: for (int j = 0; j < i; j++) texture_free(&set->items[j]);
//
//  ---------------------------------------------------------------------------------
//  STEP 6: draw_textured_column (draw.c)
//  ---------------------------------------------------------------------------------
//
//    What it must do: like draw_wall_column, but each row y gets the texel
//    (tex_x, (y - top) * tex->height / line_height), shaded with shade_color(texel, factor).
//    top = (HEIGHT - line_height) / 2 BEFORE clipping (it may be negative). tex_x is clamped
//    to 0 ... width - 1 first. Nothing for an off-screen x or line_height <= 0.
//
//    How to approach it: on paper, a 1 x 4 texture and line_height 400: top = -100. Screen
//    row 0 is slice row 100, texture row 100 * 4 / 400 = 1. That's the test "taller than
//    the screen": rows 0-99 show texture row 1, not row 0.
//
//    HINT 1: keep two variables: top (unclipped, for the texture maths) and first (clipped,
//            where drawing starts).
//    HINT 2: int tex_y = (y - top) * tex->height / line_height;
//    HINT 3: *p = shade_color(tex->pixels[tex_y * tex->width + tex_x], factor);  p += WIDTH;
//
//  ---------------------------------------------------------------------------------
//  STEP 7: texture_column, render_set_textures, render_frame (render.c)
//  ---------------------------------------------------------------------------------
//
//    texture_column: Part 1 A. u = the fractional part (w - floorf(w)) of point.y for EW,
//      point.x for NS; tex_x = (int)(u * tex_width); mirror when (EW and dir.x > 0) or
//      (NS and dir.y < 0); clamp to 0 ... tex_width - 1.
//    render_set_textures: remember the pointer in a private global at the top of render.c:
//      static const TextureSet *textures = NULL;
//    render_frame: if textures is set (and not empty), pick "brick" for SIDE_EW and "stone"
//      for SIDE_NS with textures_find (fall back to items[0] if a name is missing) and call
//      draw_textured_column with texture_column(&hit, dir, tex->width) and
//      wall_shade(perp, hit.side) as the factor. Otherwise the M7 flat slice.
//
//    Check: make test -> test_textured.c: all checks passed (and the M7/M8 shading checks
//    still pass: they never call render_set_textures, so walls stay flat there).
//
//    HINT 1: the four texture_column checks are worked out in the test's comments: redo them.
//    HINT 2: float w = hit->side == SIDE_EW ? hit->point.y : hit->point.x;
//    HINT 3: a static global is private to render.c (M4): only render_set_textures changes it.
//
//  ---------------------------------------------------------------------------------
//  STEP 8: main.c
//  ---------------------------------------------------------------------------------
//
//    - before the loop:
//          static const char *const texture_names[] = { "brick", "stone" };
//          TextureSet textures = { NULL, 0 };
//      load them from "lessons". On success render_set_textures(&textures); on failure print
//      raycaster: textures missing, run "make textures"   to stderr and carry on.
//    - F12 (an edge, like M): ppm_save("lessons/screenshot.ppm", pixels, WIDTH, HEIGHT) and
//      print   saved lessons/screenshot.ppm
//    - textures_free(&textures) before map_free at the end.
//
//  ---------------------------------------------------------------------------------
//  STEP 9: MOVEMENT CHECK
//  ---------------------------------------------------------------------------------
//
//    make run: bricks on east/west faces, stone on north/south, darker with distance; no
//    texture looks mirrored when you walk around a pillar; F12 then  open lessons/screenshot.ppm
//    shows exactly what was on screen. Move lessons/brick.ppm away for a moment: the game
//    prints the "textures missing" line and plays with flat walls. Put it back.
//
//  ---------------------------------------------------------------------------------
//  STEP 10: read your code once more
//  ---------------------------------------------------------------------------------
//
//    Every fread/fwrite/fscanf: is its return value checked? Every error path after a
//    malloc: is the memory freed? Every strncpy: is the result terminated?
//
// =====================================================================================
//  DONE?
// =====================================================================================
//
//    make test             -> all checks passed
//    make leaks-test_image -> 0 leaks for 0 total leaked bytes.
//    make run              -> the movement check of Step 9
//    Then tell Claude in the chat for the review.
//
//  CHECK YOURSELF
//    1. Why must texture_load_ppm check the size before calling malloc?
//    2. Why does ppm_save write r, g, b one by one instead of fwrite-ing the uint32_t pixels?
//    3. What is the difference between const char *names[] and const char *const names[]?
// =====================================================================================
