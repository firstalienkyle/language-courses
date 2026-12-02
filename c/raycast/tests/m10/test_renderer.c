// tests/m10/test_renderer.c: checks renderer.c (the tables of function pointers), that render.c
// draws THROUGH the active table, and render_minimap (M10). Run with `make test`.

#include <string.h>
#include "color.h"
#include "draw.h"
#include "map.h"
#include "player.h"
#include "ray.h"
#include "render.h"
#include "renderer.h"
#include "test_util.h"
#include "../m8/map_fixture.h"

static const char *const R1[] = {
    "####################",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.........#........#",
    "#.....P...#........#",
    "####################",
};
static const char *const T1[] = {
    "####################",
    "#..................#",
    "#..................#",
    "#.P................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "#..................#",
    "####################",
};

static Map map;
static uint32_t buf[WIDTH * HEIGHT];
static int spy_calls = 0;

static void spy_column(uint32_t *b, int x, int line_height, uint32_t color) {
    spy_calls++;
    draw_wall_column(b, x, line_height, color);
}

static bool table_complete(const Renderer *r) {
    return r->name != NULL && r->clear != NULL && r->fill_rect != NULL && r->rgb != NULL &&
           r->shade_color != NULL && r->draw_wall_column != NULL && r->draw_textured_column != NULL &&
           r->cast_ray != NULL && r->render_frame != NULL;
}

int main(void) {
    section("the tables");
    check("renderer starts as &renderer_c", renderer == &renderer_c);
    check("names \"C\" and \"C flat\"", strcmp(renderer_c.name, "C") == 0 && strcmp(renderer_flat.name, "C flat") == 0);
    check("renderer_c.draw_wall_column is your draw_wall_column", renderer_c.draw_wall_column == draw_wall_column);
    check("renderer_c.render_frame is render_frame", renderer_c.render_frame == render_frame);
    check("renderer_flat.render_frame is render_frame_flat", renderer_flat.render_frame == render_frame_flat);
    check("no NULL in either table", table_complete(&renderer_c) && table_complete(&renderer_flat));
    check("renderer_count is 2, renderers[] holds both", renderer_count == 2 &&
          renderers[0] == &renderer_c && renderers[1] == &renderer_flat);
    renderer_select(1);
    check("renderer_select(1) -> &renderer_flat", renderer == &renderer_flat);
    renderer_select(2);
    check("renderer_select(2) wraps -> &renderer_c", renderer == &renderer_c);

    section("render.c draws through the table");
    load_test_map(&map, R1, 12);
    Player p = { { 2.5f, 5.5f }, 0.0f };
    Renderer spy = renderer_c;
    spy.draw_wall_column = spy_column;
    renderer = &spy;
    spy_calls = 0;
    render_frame_flat(buf, &map, &p);
    renderer = &renderer_c;
    check("render_frame_flat called renderer->draw_wall_column 320 times", spy_calls == 320);

    section("render_minimap (map T1, player at (2.5, 3.5))");
    load_test_map(&map, T1, 12);
    p = (Player){ { 2.5f, 3.5f }, 0.0f };
    fill_buffer(buf, 0);
    render_minimap(buf, &map, &p);
    check("(294, 26): the yellow player dot", at(buf, 294, 26) == 0xFFFF00);
    check("(273, 5): map tile (-3, -2), outside the map: wall", at(buf, 273, 5) == COLOR_WALL);
    check("(305, 33): map tile (5, 5): floor", at(buf, 305, 33) == COLOR_FLOOR);
    check("(271, 26): left of the minimap, untouched", at(buf, 271, 26) == 0);
    map_free(&map);
    return finish();
}
