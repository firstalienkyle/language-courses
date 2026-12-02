// x_a9_1_big_functions.c: the C side of lesson a9_1. Written for you.

#include <stdio.h>

// The same shape as your C course's RayHit: distance 0, point.x 4, point.y 8, map_x 12, map_y 16,
// side 20, 24 bytes in all. (The lesson uses its own copy so it needs none of your C files.)
typedef struct {
    float distance;
    float px, py;
    int map_x, map_y;
    int side;
} Hit;

_Static_assert(sizeof(Hit) == 24, "Hit must be 24 bytes");

float sum_cos(const float *a, int n);
int hit_sum(void (*make)(Hit *));
float sum_sin_cos(const float *a, int n);
int hit_tiles(void (*make)(Hit *));

static void make_2_5(Hit *h) {
    h->distance = 1.0f;
    h->map_x = 2;
    h->map_y = 5;
    h->side = 0;
}

static void make_3_4(Hit *h) {
    h->distance = 1.0f;
    h->map_x = 3;
    h->map_y = 4;
    h->side = 1;
}

int main(void) {
    const float a[3] = {0.0f, 1.0f, 2.0f};
    printf("sum_cos({0, 1, 2}, 3) = %.3f                  (should be 1.124)\n", (double)sum_cos(a, 3));
    printf("sum_cos(a, 0)         = %.3f                  (should be 0.000)\n", (double)sum_cos(a, 0));
    printf("hit_sum(make 2,5)     = %d                      (should be 7)\n\n", hit_sum(make_2_5));

    const float zeros[2] = {0.0f, 0.0f};
    const float b[2] = {1.0f, 2.0f};
    printf("warm-up 1  sum_sin_cos({0, 0}, 2) = %.3f      expected 2.000\n", (double)sum_sin_cos(zeros, 2));
    printf("warm-up 1  sum_sin_cos({1, 2}, 2) = %.3f      expected 1.875\n", (double)sum_sin_cos(b, 2));
    printf("warm-up 1  sum_sin_cos(a, 0)      = %.3f      expected 0.000\n", (double)sum_sin_cos(a, 0));
    printf("warm-up 2  hit_tiles(make 3,4)    = %d         expected 34\n", hit_tiles(make_3_4));
    return 0;
}
