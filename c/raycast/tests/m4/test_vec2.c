// tests/m4/test_vec2.c: checks vec2.h (M4). Run with `make test` (or `make test-m4`).
// needs: VEC2_H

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
    return finish();
}
