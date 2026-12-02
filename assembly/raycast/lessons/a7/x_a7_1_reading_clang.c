// x_a7_1_reading_clang.c: the C side of lesson a7_1. Written for you.
// It tests your assembly twins against the C functions of a7_1_tiny.c (the ones you list
// with make listing).

#include <stdint.h>
#include <stdio.h>

#include "a7_1_tiny.c"   // clamp255_c, scale_c, len_c (the same file you list with clang -S)

int clamp255_asm(int v);
int scale_asm(int v);
long len_asm(const char *s);

int main(void) {
    int bad = 0;
    for (int v = -500; v <= 500; v++) {
        if (scale_asm(v) != scale_c(v)) {
            printf("scale_asm(%d) = %d, expected %d\n", v, scale_asm(v), scale_c(v));
            bad++;
            break;
        }
    }
    printf("%s\n", bad ? "scale_asm WRONG" : "scale_asm ok");

    bad = 0;
    const char *words[] = {"", "a", "ab", "hello", "a longer string with spaces", "0123456789012345678901234567890123"};
    for (int i = 0; i < 6; i++) {
        if (len_asm(words[i]) != len_c(words[i])) {
            printf("len_asm(\"%s\") = %ld, expected %ld\n", words[i], len_asm(words[i]), len_c(words[i]));
            bad++;
        }
    }
    printf("%s\n\n", bad ? "len_asm WRONG" : "len_asm ok");

    // warm-up 2: 1000 inputs, from far below 0 to far above 255, plus the edges
    bad = 0;
    int edges[] = {-2147483647 - 1, 2147483647, -1, 0, 1, 254, 255, 256};
    for (int i = -400; i < 600 && bad < 3; i++) {
        if (clamp255_asm(i) != clamp255_c(i)) {
            printf("clamp255_asm(%d) = %d, expected %d\n", i, clamp255_asm(i), clamp255_c(i));
            bad++;
        }
    }
    for (int i = 0; i < 8 && bad < 3; i++) {
        if (clamp255_asm(edges[i]) != clamp255_c(edges[i])) {
            printf("clamp255_asm(%d) = %d, expected %d\n", edges[i], clamp255_asm(edges[i]), clamp255_c(edges[i]));
            bad++;
        }
    }
    printf("warm-up 2  expected: clamp255_asm ok\n");
    printf("%s\n", bad ? "clamp255_asm WRONG (the lines above show the first inputs)" : "clamp255_asm ok");
    return 0;
}
