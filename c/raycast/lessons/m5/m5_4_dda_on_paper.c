// =====================================================================================
//  LESSON M5.4: DDA on paper: how a ray finds the first wall, grid line by grid line
//  Run it:  make m5_4_dda_on_paper          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  Have squared paper and a pencil ready. This lesson is the algorithm behind cast_ray;
//  the C is easy, the idea is what matters.
//
//  ---------------------------------------------------------------------------------
//  1. THE QUESTION
//  ---------------------------------------------------------------------------------
//
//  From a point (the player) in a direction, which wall tile does the ray hit first, and
//  how far away is it? A ray is  point(t) = origin + dir * t  (lesson m5_3), t >= 0.
//
//  The slow way (the worked example below does it): walk along the ray in tiny steps,
//  t = 0.01, 0.02, 0.03, ..., and look at the tile under each point. Hundreds of steps per
//  ray, and a step can jump over the corner of a wall tile. With 320 rays per frame in M6,
//  60 times a second, that's too slow and not even exact.
//
//  ---------------------------------------------------------------------------------
//  2. THE DDA IDEA: only stop where the ray crosses a grid line
//  ---------------------------------------------------------------------------------
//
//  The tile under the ray can only CHANGE where the ray crosses a grid line. So jump from
//  crossing to crossing: each jump enters exactly one new tile, and you check that tile.
//
//      y=0 +-------+-------+-------+-------+
//          |#######|#######|#######|#######|       row 0: the wall border
//      y=1 +-------+-------+-------*5------+
//          |       |       |       *4      |       ray from O = (2.5, 3.5)
//          |       |       |      /|       |       along dir = (0.6, -0.8)
//      y=2 +-------+-------*3------+-------+       (up and to the right)
//          |       |      /|       |       |
//          |       |     / |       |       |       * = a crossing, numbered in order:
//      y=3 +-------+----*1-*2------+-------+       1 crosses y=3, 2 crosses x=3,
//          |       |   O   |       |       |       3 crosses y=2, 4 crosses x=4, ...
//          |       |       |       |       |
//      y=4 +-------+-------+-------+-------+
//         x=1     x=2     x=3     x=4     x=5
//
//  Two numbers per axis:
//
//    delta_x = how far along the ray (in t) from one VERTICAL grid line to the next
//            = |1 / dir.x|            (dir.x = 0.6: 1.667. Moving 1 in x takes t = 1.667)
//    delta_y = |1 / dir.y|            (dir.y = -0.8: 1.25)
//
//    side_x  = t at the NEXT vertical line the ray will cross    (starts as the distance to
//    side_y  = t at the NEXT horizontal line                      the first line, see below)
//
//  First side_x: going right (dir.x > 0), the next vertical line is at x = 3, which is
//  0.5 away in x: side_x = 0.5 * delta_x = 0.833. (Going left it would be the line at x = 2.)
//  First side_y: going up (dir.y < 0), the next horizontal line is y = 3, 0.5 away:
//  side_y = 0.5 * delta_y = 0.625.
//
//  The loop, every round:
//    - whichever of side_x, side_y is SMALLER is the crossing that comes first
//    - step into the next tile on that axis (map_x += +-1 or map_y += +-1)
//    - that side grows by its delta (the following line of that kind is delta further)
//    - if the new tile is a wall: stop. The distance is the t of this crossing.
//
//  The hand trace of the picture (this is what warm-ups 2 and 3 print):
//
//      round  side_x  side_y  smaller  t      step      tile    then
//      -----  ------  ------  -------  -----  --------  ------  ------------------
//      start  0.833   0.625                             (2, 3)
//        1    0.833   0.625   y        0.625  map_y -1  (2, 2)  side_y = 1.875
//        2    0.833   1.875   x        0.833  map_x +1  (3, 2)  side_x = 2.500
//        3    2.500   1.875   y        1.875  map_y -1  (3, 1)  side_y = 3.125
//        4    2.500   3.125   x        2.500  map_x +1  (4, 1)  side_x = 4.167
//        5    4.167   3.125   y        3.125  map_y -1  (4, 0)  a wall: stop, t = 3.125
//
//  Which kind of line was crossed last also tells you WHICH FACE of the wall you hit:
//  crossing a vertical line (x) = an east or west face (SIDE_EW); a horizontal line (y) =
//  a north or south face (SIDE_NS). M7 shades the two kinds differently.
//
//  Two details cast_ray must get right:
//    - dir.x == 0 (straight up or down): delta_x would be 1/0. Use a huge number (1e30f)
//      instead: "the ray never reaches a vertical line".
//    - a TIE (side_x == side_y, the ray goes exactly through a corner): the rule is "step x
//      only if side_x < side_y", so a tie steps y. Any fixed rule works; the tests pin this one.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <math.h>
#include <stdio.h>

#define GRID 6

static const char grid[GRID][GRID + 1] = {
    "######",
    "#....#",
    "#....#",
    "#....#",
    "#....#",
    "######",
};

// The SLOW way, for comparison: tiny steps along the ray. NOT what cast_ray does.
static void march_ray(float ox, float oy, float dx, float dy) {
    int steps = 0;
    for (float t = 0.0f; t < 100.0f; t += 0.01f) {
        steps++;
        int tx = (int)floorf(ox + dx * t);
        int ty = (int)floorf(oy + dy * t);
        if (grid[ty][tx] == '#') {
            printf("march: hit tile (%d, %d) at t about %.2f after %d steps\n", tx, ty, t, steps);
            return;
        }
    }
}

int main(void) {
    // ---- Worked example ----
    march_ray(2.5f, 3.5f, 0.6f, -0.8f);

    // ---- Your turn ----
    // Use the ray of the picture: origin (2.5, 3.5), dir (0.6, -0.8). Work each answer out on
    // paper FIRST, then let the program print it.

    // TODO(you) warm-up 1: delta_x and delta_y with fabsf, printed with %.3f:
    //                      delta x 1.667  delta y 1.250

    // TODO(you) warm-up 2: the first side_x and side_y (section 2), and which crossing comes
    //                      first (the ternary ? : picks the letter):
    //                      side x 0.833  side y 0.625  first crossing: y
    //   Hint: the start tile is map_x = 2, map_y = 3. Going right, the next vertical line is
    //   map_x + 1; going up, the next horizontal line is map_y itself.

    // TODO(you) warm-up 3: a loop of THREE rounds of the DDA, printing each step like this:
    //                      cross y -> tile (2, 2)
    //                      cross x -> tile (3, 2)
    //                      cross y -> tile (3, 1)
    //   Keep map_x, map_y, side_x, side_y in variables and update them as in section 2.
    //   (For this ray you know step x is +1 and step y is -1; cast_ray will work them out.)

    return 0;
}

// Expected output when you're done:
//   march: hit tile (4, 0) at t about 3.13 after 314 steps
//   delta x 1.667  delta y 1.250
//   side x 0.833  side y 0.625  first crossing: y
//   cross y -> tile (2, 2)
//   cross x -> tile (3, 2)
//   cross y -> tile (3, 1)
