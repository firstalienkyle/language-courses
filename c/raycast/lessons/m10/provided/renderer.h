// renderer.h: a TABLE of drawing functions. render.c calls the drawing functions THROUGH the
// active table (renderer->draw_wall_column(...)), so a whole set of functions can be swapped at
// run time with TAB. The assembly course adds a third table whose functions are written in
// assembly. (This header is written for you in M10; you fill the tables in renderer.c.)

#ifndef RENDERER_H
#define RENDERER_H

#include <stdbool.h>
#include <stdint.h>
#include "image.h"
#include "map.h"
#include "player.h"
#include "ray.h"

typedef struct Renderer {
    const char *name;
    void     (*clear)(uint32_t color);
    void     (*fill_rect)(int x, int y, int w, int h, uint32_t color);
    uint32_t (*rgb)(uint8_t r, uint8_t g, uint8_t b);
    uint32_t (*shade_color)(uint32_t color, uint32_t factor);
    void     (*draw_wall_column)(uint32_t *buf, int x, int line_height, uint32_t color);
    void     (*draw_textured_column)(uint32_t *buf, int x, int line_height, const Texture *tex,
                                     int tex_x, uint32_t factor);
    bool     (*cast_ray)(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);
    void     (*render_frame)(uint32_t *buf, const Map *map, const Player *player);
} Renderer;

extern const Renderer renderer_c;           // name "C": your C functions, textured render_frame
extern const Renderer renderer_flat;        // name "C flat": the same, but render_frame_flat
extern const Renderer *const renderers[];   // every table, in TAB order
extern const int renderer_count;            // how many tables renderers[] holds
extern const Renderer *renderer;            // the active table; starts as &renderer_c

// Makes renderers[index % renderer_count] the active table.
void renderer_select(int index);

#endif
