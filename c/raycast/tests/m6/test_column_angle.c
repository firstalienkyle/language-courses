// tests/m6/test_column_angle.c: checks column_angle in ray.c (M6). Run with `make test`.

#include "draw.h"
#include "ray.h"
#include "test_util.h"

int main(void) {
    section("column_angle");
    check("the centre column (160) looks straight ahead: exactly 1.0", column_angle(1.0f, 160) == 1.0f);
    check("column 0 looks FOV/2 to the left", near(column_angle(0.0f, 0), -FOV / 2, 1e-5));
    check("column 319 looks right, a bit less than FOV/2", column_angle(0.0f, 319) > 0.0f && column_angle(0.0f, 319) < FOV / 2);
    check("symmetric: column 80 = -(column 240)", near(column_angle(0.0f, 80), -column_angle(0.0f, 240), 1e-6));
    check("not evenly spread: column 80 is a bit MORE than FOV/4 to the left", column_angle(0.0f, 80) < -FOV / 4);
    return finish();
}
