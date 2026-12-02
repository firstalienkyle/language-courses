// x_a4_3_csel_and_macros.c: the C side of lesson a4_3. Written for you.

#include <stdint.h>
#include <stdio.h>

uint32_t min3_limit(uint32_t a, uint32_t b, uint32_t c);
int clamp255(int v);
void pack_twice(uint32_t *out);

int main(void) {
    printf("min3_limit(500, 42, 77) = %u\n", min3_limit(500, 42, 77));
    printf("min3_limit(500, 420, 770) = %u   (LIMIT)\n", min3_limit(500, 420, 770));

    printf("\nwarm-up 1\n");
    printf("clamp255(300) = %d     expected 255\n", clamp255(300));
    printf("clamp255(-4) = %d      expected 0\n", clamp255(-4));
    printf("clamp255(77) = %d      expected 77\n", clamp255(77));

    printf("\nwarm-up 2\n");
    uint32_t out[2] = { 0, 0 };
    pack_twice(out);
    printf("pack_twice: 0x%06X 0x%06X    expected 0x102030 0x405060\n", out[0], out[1]);
    return 0;
}
