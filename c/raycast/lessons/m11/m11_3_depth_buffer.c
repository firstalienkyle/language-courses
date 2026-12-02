// =====================================================================================
//  LESSON M11.3: a depth buffer: what is in front of what?
//  Run it:  make m11_3_depth_buffer          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE PROBLEM
//  ---------------------------------------------------------------------------------
//
//  The walls are drawn first. A barrel is drawn after them. But if a wall stands between you
//  and the barrel, the barrel must NOT appear. The walls are already pixels; how do you know
//  how far away the wall in column 170 was?
//
//  Answer: while drawing the walls, remember each column's distance in an array:
//      float depth_buffer[WIDTH];     depth_buffer[x] = the wall's distance in column x
//                                     (a huge number if there was no wall)
//  Then, for each column of the barrel: draw it only if barrel_distance < depth_buffer[x].
//
//      column:      0         10        20        30
//      depth:       ......... 5 5 5 5 5 5 5 5 ......    a wall at distance 5 (cols 10-29)
//      barrel B at distance 3 over cols 25-34: in front of the wall -> drawn everywhere
//      barrel F at distance 8 over cols 0-14: behind the wall in cols 10-14 -> hidden there
//
//  Two barrels overlapping each other? Draw the FARTHER one first and the nearer one over it
//  ("painter's algorithm"): that's why M11 sorts the sprites far-to-near with qsort.
//
//  ---------------------------------------------------------------------------------
//  2. THE BARREL'S POSITION ON SCREEN (the projection in draw_sprite)
//  ---------------------------------------------------------------------------------
//
//      rel     = barrel.pos - player.pos
//      depth   = rel . forward        (how far IN FRONT; <= 0 means behind you)
//      lateral = rel . right          (how far to the side; negative = left)
//      screen_x = WIDTH/2 * (1 + lateral / (depth * tan(FOV/2)))
//      size     = the height a wall at that depth would have (wall_line_height(depth))
//
//  (a . b is the "dot product" a.x * b.x + a.y * b.y. forward = (cos a, sin a), right =
//   (-sin a, cos a), as in M3.)
//
// =====================================================================================
//  THE CODE (a one-line "screen" of 40 characters in the terminal)
// =====================================================================================

#include <stdio.h>

#define W 40
#define NO_WALL 1e30f

static char screen[W + 1];
static float depth[W];

// Draws a run of the same character over columns from..to, at distance d, but only where
// nothing nearer was drawn.
static void draw_run(int from, int to, float d, char c) {
    for (int x = from; x <= to; x++) {
        if (x >= 0 && x < W && d < depth[x]) {
            screen[x] = c;
        }
    }
}

int main(void) {
    // ---- Worked example ----
    for (int x = 0; x < W; x++) {
        screen[x] = '.';
        depth[x] = NO_WALL;
    }
    screen[W] = '\0';
    // the "walls" pass: a wall at distance 5 over columns 10-29, remembered in depth[]
    for (int x = 10; x <= 29; x++) {
        screen[x] = '#';
        depth[x] = 5.0f;
    }
    printf("%s\n", screen);
    draw_run(25, 34, 3.0f, 'B');    // in front of the wall
    draw_run(0, 14, 8.0f, 'F');     // behind the wall where they overlap
    printf("%s\n", screen);

    // ---- Your turn ----
    // TODO(you) warm-up: draw a third object 'N' at distance 4 over columns 20-27 BEFORE B
    //   (after the walls), and print the screen again. Where do N and B overlap, and which
    //   one wins? Then swap the order (B before N) and look again: now the FARTHER N covers
    //   the nearer B. Why? (draw_run only knows the WALL depths, not other objects'. That's
    //   why M11 sorts the sprites far-to-near: then the nearest is always drawn last.)
    //   Expected with N drawn first:
    //   FFFFFFFFFF##########NNNNNBBBBBBBBBB.....
    //   and with B drawn first:
    //   FFFFFFFFFF##########NNNNNNNNBBBBBBB.....   <- N painted OVER the nearer B: wrong!

    return 0;
}

// Expected output (the worked example):
//   ..........####################..........
//   FFFFFFFFFF###############BBBBBBBBBB.....
