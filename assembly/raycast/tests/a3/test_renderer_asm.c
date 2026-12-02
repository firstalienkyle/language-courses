// test_renderer_asm.c (A3-A9): is the ASM table in lessons/glue_renderer.c set up for the step
// you're at?   Run as:  test_renderer_asm <step>   (make test-a3 runs it with 3, test-a4 with 4, ...)
//
// Every entry of a step you've reached must point at your asm_* function; every later entry
// must still point at the C function. Functions of later steps don't exist yet: the Makefile
// lets them stay missing (-U), and here they are NULL.

#include <stdlib.h>

#include "asm.h"
#include "asm_test.h"
#include "color.h"
#include "draw.h"
#include "ray.h"
#include "render.h"
#include "renderer.h"

// "weak": a missing function is NULL instead of a link error.
#pragma weak asm_clear
#pragma weak asm_fill_rect
#pragma weak asm_rgb
#pragma weak asm_shade_color
#pragma weak asm_draw_wall_column
#pragma weak asm_cast_ray
#pragma weak asm_draw_textured_column
#pragma weak asm_render_frame

typedef void (*AnyFn)(void);   // any function pointer can be stored in this type and compared

typedef struct {
    const char *name;
    AnyFn in_table;   // what renderer_asm holds now
    AnyFn c_fn;       // your C course's function
    AnyFn asm_fn;     // your assembly function (NULL if its file doesn't exist yet)
    int step;         // the step that switches it
} Entry;

int main(int argc, char **argv) {
    int step = argc > 1 ? atoi(argv[1]) : 3;
    printf("renderer table (step A%d)\n", step);

    const Entry entries[] = {
        { "clear",                (AnyFn)renderer_asm.clear,                (AnyFn)clear,                (AnyFn)asm_clear,                3 },
        { "fill_rect",            (AnyFn)renderer_asm.fill_rect,            (AnyFn)fill_rect,            (AnyFn)asm_fill_rect,            3 },
        { "rgb",                  (AnyFn)renderer_asm.rgb,                  (AnyFn)rgb,                  (AnyFn)asm_rgb,                  4 },
        { "shade_color",          (AnyFn)renderer_asm.shade_color,          (AnyFn)shade_color,          (AnyFn)asm_shade_color,          4 },
        { "draw_wall_column",     (AnyFn)renderer_asm.draw_wall_column,     (AnyFn)draw_wall_column,     (AnyFn)asm_draw_wall_column,     5 },
        { "cast_ray",             (AnyFn)renderer_asm.cast_ray,             (AnyFn)cast_ray,             (AnyFn)asm_cast_ray,             6 },
        { "draw_textured_column", (AnyFn)renderer_asm.draw_textured_column, (AnyFn)draw_textured_column, (AnyFn)asm_draw_textured_column, 9 },
        { "render_frame",         (AnyFn)renderer_asm.render_frame,         (AnyFn)render_frame_flat,    (AnyFn)asm_render_frame,         9 },
    };

    check_long("renderer_count is 3", 3, renderer_count);
    check("renderers[0] is renderer_c", renderers[0] == &renderer_c);
    check("renderers[1] is renderer_flat", renderers[1] == &renderer_flat);
    check("renderers[2] is renderer_asm", renderers[2] == &renderer_asm);
    check_str("renderer_asm.name", "ASM", renderer_asm.name);

    char label[96];
    for (size_t i = 0; i < sizeof entries / sizeof entries[0]; i++) {
        const Entry *e = &entries[i];
        if (e->step <= step) {
            snprintf(label, sizeof label, ".%s = asm_%s   (A%d: change it in lessons/glue_renderer.c)",
                     e->name, e->name, e->step);
            check(label, e->asm_fn != NULL && e->in_table == e->asm_fn);
        } else {
            snprintf(label, sizeof label, ".%s is still the C function (until A%d)", e->name, e->step);
            check(label, e->in_table == e->c_fn);
        }
    }

    renderer_select(2);
    check("renderer_select(2) picks ASM", renderer == &renderer_asm);
    renderer_select(4);
    check("renderer_select(4) wraps to C flat", renderer == &renderer_flat);
    renderer_select(-1);
    check("renderer_select(-1) wraps to ASM", renderer == &renderer_asm);
    return finish();
}
