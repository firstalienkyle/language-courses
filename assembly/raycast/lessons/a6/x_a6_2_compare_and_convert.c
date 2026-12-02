// x_a6_2_compare_and_convert.c: the C side of lesson a6_2. Written for you.

#include <stdio.h>

int floor_int(float v);
int trunc_int(float v);
float sign_or_zero(float v);
float min_f(float a, float b);
int less_bits(float a, float b);
float maxf(float a, float b);
float safe_inv(float v);
int floor_and_frac(float v, float *frac);

int main(void) {
    printf("v        trunc_int  floor_int   (worked example: they differ for negatives)\n");
    const float vs[] = {-2.5f, -0.5f, 2.5f, 3.0f};
    for (int i = 0; i < 4; i++) {
        printf("%5.1f    %5d      %5d\n", (double)vs[i], trunc_int(vs[i]), floor_int(vs[i]));
    }
    printf("\nsign_or_zero(-3) = %.0f   sign_or_zero(0) = %.0f   sign_or_zero(8) = %.0f   (-1 0 1)\n",
           (double)sign_or_zero(-3.0f), (double)sign_or_zero(0.0f), (double)sign_or_zero(8.0f));
    printf("min_f(2, 1.5) = %.3f   (1.500)\n", (double)min_f(2.0f, 1.5f));
    printf("less_bits(1.0, 2.0) = %d  (right: 1)    less_bits(-1.0, -2.0) = %d  (WRONG: -1 is not less than -2, so 0)\n\n",
           less_bits(1.0f, 2.0f), less_bits(-1.0f, -2.0f));

    printf("warm-up 1  maxf(-1, -2)         = %.3f   expected -1.000\n", (double)maxf(-1.0f, -2.0f));
    printf("warm-up 1  maxf(3, 7)           = %.3f   expected 7.000\n", (double)maxf(3.0f, 7.0f));
    printf("warm-up 2  safe_inv(0)          = %g   expected 1e+30\n", (double)safe_inv(0.0f));
    printf("warm-up 2  safe_inv(4)          = %.3f   expected 0.250\n", (double)safe_inv(4.0f));
    float frac = 99.0f;
    int fl = floor_and_frac(-1.25f, &frac);
    printf("warm-up 3  floor_and_frac(-1.25) = %d  %.3f   expected -2  0.750\n", fl, (double)frac);
    return 0;
}
