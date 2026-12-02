// glue_hud.c: a strip along the bottom of the picture, drawn with the ACTIVE renderer's
// fill_rect, so you can see your assembly at work in the game. Written for you.
//
// The Makefile compiles your C course's window.c with window_frame renamed to window_frame_os.
// So when main.c shows a frame with window_frame(pixels), it lands HERE first: we draw the
// strip, then pass the frame on to the real window_frame_os.
//
//   make run              the strip: a dark bar, coloured boxes, the renderer's name.
//                         Some boxes stick out of the picture (must be cut off cleanly) and two
//                         have width 0 / height -3 (must draw nothing).
//                         The colours come from renderer->rgb (A4): with a broken asm_rgb the
//                         boxes change colour under ASM only.
//   make run SHOW=clear   first the whole picture is cleared to dark blue with renderer->clear:
//                         any pixel your clear misses still shows the 3D view.
//   make run DIM=128      (A8) every frame is darkened to 128/256 with a pixel shader: your
//                         asm_shade_pixels under ASM (once it exists), shade_pixels_c otherwise.
//                         The strip shows the average time it takes, in ms over 30 frames.

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "asm.h"
#include "draw.h"
#include "renderer.h"
#include "text.h"
#include "window.h"

// A8: NULL until lessons/shade_neon.s exists (the Makefile links with -U _asm_shade_pixels).
#pragma weak asm_shade_pixels

bool window_frame(const uint32_t *frame) {
    const char *show = getenv("SHOW");
    if (show != NULL && strcmp(show, "clear") == 0) {
        renderer->clear(0x203040);
    }

    // DIM=n (A8): darken the whole picture, and time it.
    static char dim_text[32] = "";
    const char *dim_env = getenv("DIM");
    if (dim_env != NULL && dim_env[0] != '\0') {
        int dim = atoi(dim_env);
        if (dim < 0) dim = 0;
        if (dim > 256) dim = 256;
        bool use_asm = renderer == &renderer_asm && asm_shade_pixels != NULL;
        struct timespec t0, t1;
        timespec_get(&t0, TIME_UTC);
        if (use_asm) {
            asm_shade_pixels(pixels, pixels, WIDTH * HEIGHT, (uint32_t)dim);
        } else {
            shade_pixels_c(pixels, pixels, WIDTH * HEIGHT, (uint32_t)dim);
        }
        timespec_get(&t1, TIME_UTC);
        static double sum;
        static int frames;
        sum += (double)(t1.tv_sec - t0.tv_sec) * 1000.0 + (double)(t1.tv_nsec - t0.tv_nsec) / 1e6;
        if (++frames == 30) {
            snprintf(dim_text, sizeof dim_text, "dim %.3f ms", sum / 30.0);
            sum = 0;
            frames = 0;
        }
    }

    renderer->fill_rect(0, 188, 320, 12, renderer->rgb(0x10, 0x10, 0x10));     // the bar: rows 188-199
    renderer->fill_rect(-6, 190, 16, 8, renderer->rgb(0xE0, 0x40, 0x40));      // sticks out on the LEFT: 10 px visible
    renderer->fill_rect(60, 190, 24, 8, renderer->rgb(0x40, 0xC0, 0x40));      // fully inside
    renderer->fill_rect(312, 190, 16, 8, renderer->rgb(0x40, 0x60, 0xE0));     // sticks out on the RIGHT: 8 px visible
    renderer->fill_rect(150, 196, 10, 10, renderer->rgb(0xE0, 0xC0, 0x40));    // sticks out at the BOTTOM: 4 rows visible
    renderer->fill_rect(200, 190, 0, 8, 0xFF00FF);      // width 0: nothing
    renderer->fill_rect(210, 190, 8, -3, 0xFF00FF);     // height -3: nothing

    draw_text(pixels, 100, 190, renderer->name, 0xFFFFFF);
    if (dim_text[0] != '\0') {
        draw_text(pixels, 222, 190, dim_text, 0xFFFFFF);
    }
    return window_frame_os(frame);
}
