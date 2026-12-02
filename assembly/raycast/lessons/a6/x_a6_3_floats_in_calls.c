// x_a6_3_floats_in_calls.c: the C side of lesson a6_3. Written for you.

#include <stddef.h>
#include <stdio.h>

typedef struct { float x, y; } Vec2;
typedef struct { Vec2 pos; float angle; } Player;
typedef struct { char kind; int count; double value; } Sample;
typedef struct { int id; float *data; float w, h; } Box;

float vec_len(Vec2 v);
Vec2 vec_scale(Vec2 v, float k);
long sample_count(const Sample *s);
double sample_value(const Sample *s);
void player_step(Player *p, float dt);
float dot(Vec2 a, Vec2 b);
Vec2 vec_add(Vec2 a, Vec2 b);
float box_h(const Box *b);
extern const int box_layout[5];

int main(void) {
    printf("vec_len((3, 4))        = %.3f          (worked example, 5.000)\n", (double)vec_len((Vec2){3.0f, 4.0f}));
    Vec2 s = vec_scale((Vec2){1.5f, -2.0f}, 2.0f);
    printf("vec_scale((1.5, -2), 2) = (%.3f, %.3f)  (worked example, (3.000, -4.000))\n", (double)s.x, (double)s.y);
    Sample sa = {'x', 42, 2.5};
    printf("sample: count %ld, value %.3f             (worked example, 42 and 2.500)\n", sample_count(&sa), sample_value(&sa));
    Player p = {{1.0f, 2.0f}, 0.0f};
    player_step(&p, 0.5f);
    printf("player_step: pos (%.3f, %.3f)           (worked example, angle 0: (1.500, 2.000))\n\n", (double)p.pos.x, (double)p.pos.y);

    printf("warm-up 1  dot((1,2),(3,4))     = %.3f   expected 11.000\n", (double)dot((Vec2){1.0f, 2.0f}, (Vec2){3.0f, 4.0f}));
    Vec2 sum = vec_add((Vec2){1.0f, 2.0f}, (Vec2){3.0f, 4.0f});
    printf("warm-up 2  vec_add((1,2),(3,4)) = (%.3f, %.3f)   expected (4.000, 6.000)\n", (double)sum.x, (double)sum.y);

    const int want[5] = {(int)offsetof(Box, id), (int)offsetof(Box, data), (int)offsetof(Box, w),
                         (int)offsetof(Box, h), (int)sizeof(Box)};
    const char *names[5] = {"id", "data", "w", "h", "size"};
    for (int i = 0; i < 5; i++) {
        printf("warm-up 3  Box %-5s offset  yours %2d   expected %2d   %s\n", names[i], box_layout[i], want[i],
               box_layout[i] == want[i] ? "ok" : "<- work it out again");
    }
    Box b = {7, NULL, 4.0f, 7.5f};
    printf("warm-up 3  box_h(&b)            = %.3f   expected 7.500\n", (double)box_h(&b));
    return 0;
}
