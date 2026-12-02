// x_a4_1_bits.c: the C side of lesson a4_1. Written for you.

#include <stdint.h>
#include <stdio.h>

uint32_t swap_red_blue(uint32_t c);
uint32_t shift_unsigned(uint32_t v);
int32_t shift_signed(int32_t v);
uint32_t green_of(uint32_t c);
uint32_t set_blue(uint32_t c, uint32_t v);

int main(void) {
    printf("swap_red_blue(0x112233) = 0x%06X\n", swap_red_blue(0x112233));
    printf("swap_red_blue(0xFF112233) = 0x%08X   (top byte cleared)\n", swap_red_blue(0xFF112233));
    printf("-16 with lsr #1 = 0x%08X,  with asr #1 = %d\n",
           shift_unsigned((uint32_t)-16), shift_signed(-16));

    printf("\nwarm-up 1\n");
    printf("green_of(0x123456) = 0x%02X          expected 0x34\n", green_of(0x123456));
    printf("\nwarm-up 2\n");
    printf("set_blue(0x123456, 0xAB) = 0x%06X    expected 0x1234AB\n", set_blue(0x123456, 0xAB));
    printf("set_blue(0x123456, 0x1FF) = 0x%06X   expected 0x1234FF\n", set_blue(0x123456, 0x1FF));
    return 0;
}
