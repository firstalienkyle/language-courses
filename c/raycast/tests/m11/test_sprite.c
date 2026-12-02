// tests/m11/test_sprite.c: checks array.c and sprite.c (M11: void *, qsort, the depth buffer).
// Run with `make test` (or `make test-m11`).

#include <stdlib.h>
#include "array.h"
#include "color.h"
#include "draw.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "sprite.h"
#include "test_util.h"

static uint32_t buf[WIDTH * HEIGHT];
static float depth[WIDTH];

static void fill_depth(float near_left, float rest) {
    for (int x = 0; x < WIDTH; x++) depth[x] = x < 160 ? near_left : rest;
}

int main(void) {
    section("array_grow");
    int *a = NULL;
    int cap = 0;
    a = array_grow(a, &cap, sizeof *a);
    check("from capacity 0: capacity 8, not NULL", a != NULL && cap == 8);
    for (int i = 0; i < 8; i++) a[i] = i;
    int *b = array_grow(a, &cap, sizeof *a);
    check("again: capacity 16", b != NULL && cap == 16);
    bool kept = b != NULL;
    for (int i = 0; kept && i < 8; i++) {
        if (b[i] != i) kept = false;
    }
    check("... the 8 old values are kept", kept);
    free(b);
    Sprite *ss = NULL;
    int scap = 0;
    ss = array_grow(ss, &scap, sizeof *ss);
    check("works for any item size: 8 Sprites", ss != NULL && scap == 8);
    free(ss);

    section("compare_sprites_far_first, sprites_sort, sprites_update_distances");
    Sprite s1 = { .distance = 1.7f }, s2 = { .distance = 1.2f };
    Sprite *p1 = &s1, *p2 = &s2;
    check("1.7 before 1.2 (farther first): < 0", compare_sprites_far_first(&p1, &p2) < 0);
    check("0.5 apart is not equal: (1.2, 1.7) > 0", compare_sprites_far_first(&p2, &p1) > 0);
    check("a sprite equals itself: 0", compare_sprites_far_first(&p1, &p1) == 0);
    Sprite four[4] = { { .distance = 2.0f }, { .distance = 5.0f }, { .distance = 1.0f }, { .distance = 3.5f } };
    Sprite *order[4] = { &four[0], &four[1], &four[2], &four[3] };
    sprites_sort(order, 4);
    check("sorted: 5.0, 3.5, 2.0, 1.0", order[0]->distance == 5.0f && order[1]->distance == 3.5f &&
          order[2]->distance == 2.0f && order[3]->distance == 1.0f);
    check("sorts the pointers, not the sprites: four[0] is still 2.0", four[0].distance == 2.0f && four[1].distance == 5.0f);
    Sprite far = { .pos = { 3.0f, 4.0f } };
    sprites_update_distances(&far, 1, vec2(0.0f, 0.0f));
    check("distance from (0, 0) to (3, 4): 5", near(far.distance, 5.0, 1e-5));

    section("draw_sprite (a solid red 4 x 4 texture, player at (2.5, 5.5) facing east)");
    static uint32_t red_px[16], magenta_px[16];
    for (int i = 0; i < 16; i++) {
        red_px[i] = 0xFF0000;
        magenta_px[i] = TRANSPARENT_COLOR;
    }
    Texture red = { "red", 4, 4, red_px }, magenta = { "magenta", 4, 4, magenta_px };
    Player pl = { { 2.5f, 5.5f }, 0.0f };
    Sprite sp = { { 4.5f, 5.5f }, 2.0f, &red };
    const uint32_t shaded = shade_color(0xFF0000, wall_shade(2.0f, SIDE_EW));

    fill_buffer(buf, 0);
    fill_depth(10.0f, 10.0f);
    draw_sprite(buf, depth, &sp, &pl);
    check("in front of a far wall: (160, 100) is the shaded red", at(buf, 160, 100) == shaded);
    check("2 tiles away it is 120 pixels: (101, 41) drawn, (99, 100) not", at(buf, 101, 41) == shaded && at(buf, 99, 100) == 0);

    fill_buffer(buf, 0);
    fill_depth(1.0f, 1.0f);
    draw_sprite(buf, depth, &sp, &pl);
    check("hidden behind a nearer wall: nothing drawn", count_color(buf, shaded) == 0);

    fill_buffer(buf, 0);
    fill_depth(1.0f, 10.0f);
    draw_sprite(buf, depth, &sp, &pl);
    check("partly hidden: (150, 100) not drawn, (170, 100) drawn", at(buf, 150, 100) == 0 && at(buf, 170, 100) == shaded);

    fill_buffer(buf, 0);
    fill_depth(10.0f, 10.0f);
    Sprite behind = { { 0.5f, 5.5f }, 2.0f, &red };
    draw_sprite(buf, depth, &behind, &pl);
    check("behind the player: nothing drawn", count_color(buf, 0) == WIDTH * HEIGHT);
    Sprite clear_one = { { 4.5f, 5.5f }, 2.0f, &magenta };
    draw_sprite(buf, depth, &clear_one, &pl);
    check("an all-transparent texture: nothing drawn", count_color(buf, 0) == WIDTH * HEIGHT);
    Sprite close = { { 2.6f, 5.5f }, 0.1f, &red };
    draw_sprite(buf, depth, &close, &pl);
    check("too close (depth 0.1): nothing drawn, no sanitizer report", count_color(buf, 0) == WIDTH * HEIGHT);
    return finish();
}
