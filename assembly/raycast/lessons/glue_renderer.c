// glue_renderer.c: the "ASM" renderer table, and the TAB list that holds it.
// Written for you. In each game step you change the line(s) marked with that step: point the
// entry at your asm_* function. Until then it points at your C function, so the game always runs.
//
// How it fits in: your C course's render.c draws everything THROUGH the active table
// (renderer->draw_wall_column(...)), and TAB calls renderer_select(). The Makefile compiles
// your C course's renderer.c with renderers / renderer_count / renderer_select renamed, so the
// three definitions below are the ones the game uses: C -> C flat -> ASM -> C ...
//
// Quick visual test: point an entry at a function that is still a stub, and only ASM changes
// (e.g. .rgb = asm_rgb with the stub that returns 0: the HUD boxes turn black under ASM).
//
// ASM uses render_frame_flat until A9: the textured C render_frame never calls
// draw_wall_column, so A5's work would not be on screen. So in A3-A8 compare ASM with "C flat".

#include <stddef.h>

#include "asm.h"
#include "color.h"
#include "draw.h"
#include "ray.h"
#include "render.h"
#include "renderer.h"

// A8: the C answer key for asm_shade_pixels (tests and the DIM=n timing use it).
void shade_pixels_c(uint32_t *dst, const uint32_t *src, int count, uint32_t factor) {
    for (int i = 0; i < count; i++) {
        dst[i] = shade_color(src[i], factor);
    }
}

const Renderer renderer_asm = {
    .name                 = "ASM",
    .clear                = clear,                  // A3: switch to asm_clear
    .fill_rect            = fill_rect,              // A3: switch to asm_fill_rect
    .rgb                  = rgb,                    // A4: switch to asm_rgb
    .shade_color          = shade_color,            // A4: switch to asm_shade_color
    .draw_wall_column     = draw_wall_column,       // A5: switch to asm_draw_wall_column
    .cast_ray             = cast_ray,               // A6: switch to asm_cast_ray
    .draw_textured_column = draw_textured_column,   // A9: switch to asm_draw_textured_column
    .render_frame         = render_frame_flat,      // A9: switch to asm_render_frame
};

const Renderer *const renderers[] = { &renderer_c, &renderer_flat, &renderer_asm };
const int renderer_count = 3;

void renderer_select(int index) {
    // ((i % n) + n) % n: also right for a negative index (C's % keeps the sign).
    renderer = renderers[((index % renderer_count) + renderer_count) % renderer_count];
}

// The game hands its textures to render_set_textures once; we remember them for A9, then
// pass them on to your C version.
const TextureSet *asm_textures = NULL;

void render_set_textures(const TextureSet *set) {
    asm_textures = set;
    render_set_textures_c(set);
}

// A9: where asm_render_frame stores the per-column wall distance (C milestone M11), or NULL.
#if HAS_SPRITES
float *const asm_depth_buffer = depth_buffer;
#else
float *const asm_depth_buffer = NULL;
#endif
