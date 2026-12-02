// tests/m5/test_vec2.c: checks vec2.h and vec2.c (M5). Run with `make test` (or `make test-m4`).

#include "vec2.h"
#include "test_util.h"

int main(void) {
    section("vec2.h");
    check("sizeof(Vec2) is 8 (two floats)", sizeof(Vec2) == 8);
    check("PI is about 3.14159", near(PI, 3.14159265, 1e-6));
    check("DEG_TO_RAD(180.0f) is PI", near(DEG_TO_RAD(180.0f), PI, 1e-5));
    check("DEG_TO_RAD(90.0f) is PI / 2", near(DEG_TO_RAD(90.0f), PI / 2, 1e-5));
    check("DEG_TO_RAD(90.0f + 90.0f) is PI (the argument needs parentheses)",
          near(DEG_TO_RAD(90.0f + 90.0f), PI, 1e-5));
    check("1.0f / DEG_TO_RAD(180.0f) is 1 / PI (the whole macro needs parentheses)",
          near(1.0f / DEG_TO_RAD(180.0f), 1.0f / PI, 1e-5));

    section("vec2.c: functions that return a Vec2");
    Vec2 v = vec2(1.0f, 2.0f);
    check("vec2(1, 2) -> (1, 2)", v.x == 1.0f && v.y == 2.0f);
    v = vec2_add(vec2(1.0f, 2.0f), vec2(3.0f, 4.0f));
    check("vec2_add((1, 2), (3, 4)) -> (4, 6)", near(v.x, 4, 1e-6) && near(v.y, 6, 1e-6));
    v = vec2_scale(vec2(1.0f, -2.0f), 3.0f);
    check("vec2_scale((1, -2), 3) -> (3, -6)", near(v.x, 3, 1e-6) && near(v.y, -6, 1e-6));
    check("vec2_length((3, 4)) -> 5", near(vec2_length(vec2(3.0f, 4.0f)), 5, 1e-6));
    check("vec2_length((0, 0)) -> 0", vec2_length(vec2(0.0f, 0.0f)) == 0.0f);
    v = vec2_from_angle(0.0f);
    check("vec2_from_angle(0) -> (1, 0)", near(v.x, 1, 1e-6) && near(v.y, 0, 1e-6));
    v = vec2_from_angle(PI / 2);
    check("vec2_from_angle(PI / 2) -> (0, 1)", near(v.x, 0, 1e-6) && near(v.y, 1, 1e-6));
    v = vec2_from_angle(DEG_TO_RAD(30.0f));
    check("vec2_from_angle(30 degrees) -> (0.8660, 0.5)", near(v.x, 0.8660, 1e-4) && near(v.y, 0.5, 1e-4));
    check("vec2_from_angle(2.0) has length 1", near(vec2_length(vec2_from_angle(2.0f)), 1, 1e-6));
    return finish();
}
