// asm.h: the C prototypes of every assembly function the game steps (A3-A9) create, plus the
// glue in glue_renderer.c / glue_hud.c. Written for you. C files (the glue, the tests) include
// it so the compiler knows how to call your assembly; the assembler never reads it.
//
// Each asm_* function does exactly what the C function of the same name (without asm_) does in
// your C course, so the tests can compare the two.

#ifndef ASM_H
#define ASM_H

#include <stdbool.h>
#include <stdint.h>

#include "renderer.h"   // Renderer, Map, Player, Vec2, RayHit, Texture, TextureSet (C course M10)

// ---- A3: lessons/clear.s, lessons/fill_rect.s (write into the global pixels[] of draw.c)
void asm_clear(uint32_t color);
void asm_fill_rect(int x, int y, int w, int h, uint32_t color);

// ---- A4: lessons/color.s
uint32_t asm_rgb(uint8_t r, uint8_t g, uint8_t b);
uint32_t asm_shade_color(uint32_t color, uint32_t factor);
uint8_t  asm_color_byte(uint32_t color, int index);
uint32_t asm_add_color_sat(uint32_t a, uint32_t b);

// ---- A5: lessons/wall_column.s
void asm_draw_wall_column(uint32_t *buf, int x, int line_height, uint32_t color);

// ---- A6: lessons/cast_ray.s
bool asm_cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);

// ---- A8: lessons/shade_neon.s
void asm_shade_pixels(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);
void shade_pixels_c(uint32_t *dst, const uint32_t *src, int count, uint32_t factor);   // glue_renderer.c: the C answer key

// ---- A9: lessons/render_frame.s, lessons/textured_column.s
void asm_draw_floor_ceiling(uint32_t *buf, uint32_t ceiling, uint32_t ground);
void asm_draw_crosshair(uint32_t *buf);
void asm_draw_textured_column(uint32_t *buf, int x, int line_height, const Texture *tex,
                              int tex_x, uint32_t factor);
void asm_render_frame(uint32_t *buf, const Map *map, const Player *player);

// ---- the glue (glue_renderer.c, glue_hud.c)
extern const Renderer renderer_asm;          // name "ASM": the third table TAB reaches
extern const TextureSet *asm_textures;       // the textures the game loaded (A9 reads them)
extern float *const asm_depth_buffer;         // &depth_buffer with C milestone M11, else NULL

// Your C course's versions, renamed by the Makefile while compiling (-D...=..._c / _os), so the
// glue can put its own in between without editing the C course.
void render_set_textures_c(const TextureSet *set);
bool window_frame_os(const uint32_t *frame);

#endif
