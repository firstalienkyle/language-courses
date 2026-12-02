// tests/m5/test_headers.c: includes every header TWICE. It only compiles if each header has
// an include guard (lesson m4_1). Run with `make test` (or `make test-m4`).

#include "vec2.h"
#include "vec2.h"
#include "input.h"
#include "input.h"
#include "map.h"
#include "map.h"
#include "player.h"
#include "player.h"
#include "render.h"
#include "render.h"
#include "ray.h"
#include "ray.h"
#include "draw.h"
#include "draw.h"
#include "window.h"
#include "window.h"
#include <stdio.h>

int main(void) {
    printf("  ok    every header can be included twice\n");
    printf("\nheaders ok\n");
    return 0;
}
