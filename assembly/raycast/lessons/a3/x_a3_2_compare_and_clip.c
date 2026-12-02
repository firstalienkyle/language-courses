// x_a3_2_compare_and_clip.c: the C side of lesson a3_2. Written for you.

#include <stdio.h>

int clamp(int v, int lo, int hi);
int is_on_screen(int x, int y);
int max_int(int a, int b);
int span_length(int x, int w, int limit);

int main(void) {
    printf("clamp(-5, 0, 319) = %d\n", clamp(-5, 0, 319));
    printf("clamp(400, 0, 319) = %d\n", clamp(400, 0, 319));
    printf("clamp(17, 0, 319) = %d\n", clamp(17, 0, 319));
    printf("is_on_screen(-3, 10) = %d\n", is_on_screen(-3, 10));
    printf("is_on_screen(319, 199) = %d\n", is_on_screen(319, 199));
    printf("is_on_screen(320, 0) = %d\n", is_on_screen(320, 0));

    printf("\nwarm-up 1\n");
    printf("max_int(-3, 2) = %d        expected 2\n", max_int(-3, 2));
    printf("max_int(7, -1) = %d        expected 7\n", max_int(7, -1));
    printf("max_int(-8, -2) = %d       expected -2\n", max_int(-8, -2));

    printf("\nwarm-up 2\n");
    printf("span_length(-10, 30, 320) = %d    expected 20\n", span_length(-10, 30, 320));
    printf("span_length(310, 30, 320) = %d    expected 10\n", span_length(310, 30, 320));
    printf("span_length(400, 5, 320) = %d     expected 0\n", span_length(400, 5, 320));
    printf("span_length(5, -5, 320) = %d      expected 0\n", span_length(5, -5, 320));
    printf("span_length(100, 20, 320) = %d    expected 20\n", span_length(100, 20, 320));
    return 0;
}
