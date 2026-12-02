// x_a6_1_float_registers.c: the C side of lesson a6_1. Written for you.

#include <stdio.h>

float hypot2(float a, float b);
float tenth(void);
float big(void);
float half(float v);
float dist2(float x0, float y0, float x1, float y1);
float inv_abs(float v);

int main(void) {
    printf("hypot2(3, 4)          = %.3f          (worked example, 5.000)\n", (double)hypot2(3.0f, 4.0f));
    printf("tenth()               = %.9f    (worked example; a float is not exactly 0.1)\n", (double)tenth());
    printf("big()                 = %g        (worked example, 1e+30)\n\n", (double)big());

    printf("warm-up 1  half(3.0)            = %.3f   expected 1.500\n", (double)half(3.0f));
    printf("warm-up 2  dist2(0, 0, 3, 4)    = %.3f   expected 5.000\n", (double)dist2(0.0f, 0.0f, 3.0f, 4.0f));
    printf("warm-up 3  inv_abs(-0.25)       = %.3f   expected 4.000\n", (double)inv_abs(-0.25f));
    printf("warm-up 3  inv_abs(0)           = %g   expected inf\n", (double)inv_abs(0.0f));
    return 0;
}
