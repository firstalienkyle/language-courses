// x_a4_2_byte_order.c: the C side of lesson a4_2. Written for you.

#include <stdint.h>
#include <stdio.h>

uint32_t third_byte(uint32_t v);
uint32_t swap_bytes(uint32_t v);
uint32_t byte_at(uint32_t v, int i);
uint32_t word_from_bytes(const uint8_t *p);

int main(void) {
    printf("third_byte(0x00112233) = 0x%02X   (memory: 33 22 11 00)\n", third_byte(0x00112233));
    printf("swap_bytes(0x11223344) = 0x%08X\n", swap_bytes(0x11223344));

    printf("\nwarm-up 1\n");
    printf("byte_at(0xA1B2C3D4, 0) = 0x%02X     expected 0xD4\n", byte_at(0xA1B2C3D4, 0));
    printf("byte_at(0xA1B2C3D4, 3) = 0x%02X     expected 0xA1\n", byte_at(0xA1B2C3D4, 3));

    printf("\nwarm-up 2\n");
    const uint8_t bytes[4] = { 0x44, 0x33, 0x22, 0x11 };
    printf("word_from_bytes(44 33 22 11) = 0x%08X   expected 0x11223344\n", word_from_bytes(bytes));
    return 0;
}
