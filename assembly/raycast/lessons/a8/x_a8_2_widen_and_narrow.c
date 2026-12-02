// x_a8_2_widen_and_narrow.c: the C side of lesson a8_2. Written for you.

#include <stdint.h>
#include <stdio.h>

void scale_bytes8(uint8_t *dst, const uint8_t *src, uint16_t k);
void low_halves(uint16_t *dst, const uint32_t *a, const uint32_t *b);
void high_halves(uint16_t *dst, const uint32_t *a, const uint32_t *b);
void mul_bytes_wrong(uint8_t *dst, const uint8_t *src, uint8_t k);
unsigned widen_sum8(const uint8_t *p);
uint32_t scale_one_pixel(uint32_t c, uint16_t f);

static void show_bytes(const char *title, const uint8_t *v, int n) {
    printf("%s", title);
    for (int i = 0; i < n; i++) {
        printf(" %d", v[i]);
    }
    printf("\n");
}

static void show_halves(const char *title, const uint16_t *v) {
    printf("%s", title);
    for (int i = 0; i < 8; i++) {
        printf(" %d", v[i]);
    }
    printf("\n");
}

int main(void) {
    uint8_t src[16] = {0, 1, 100, 200, 255, 128, 64, 10, 200, 200, 200, 200, 200, 200, 200, 200};
    uint8_t dst[16] = {0};

    scale_bytes8(dst, src, 128);
    show_bytes("scale_bytes8  0 1 100 200 255 128 64 10  * 128 >> 8 =", dst, 8);
    printf("              (expected 0 0 50 100 127 64 32 5)\n");
    scale_bytes8(dst, src, 256);
    show_bytes("scale_bytes8  the same * 256 >> 8 (unchanged)         =", dst, 8);

    uint32_t a[4] = {0x00010002, 0x00030004, 0x00050006, 0x00070008};
    uint32_t b[4] = {0x0009000A, 0x000B000C, 0x000D000E, 0x000F0010};
    uint16_t h[8] = {0};
    low_halves(h, a, b);
    show_halves("low_halves   (uzp1: the low 16 bits of each word)  ", h);
    high_halves(h, a, b);
    show_halves("high_halves  (uzp2: the high 16 bits of each word) ", h);

    mul_bytes_wrong(dst, src, 2);
    show_bytes("mul_bytes_wrong  bytes 100 200 255 * 2, no widening:", dst + 2, 3);
    printf("              (real answers 200 400 510; they wrapped to 200 144 254)\n\n");

    uint8_t eight[8] = {255, 255, 255, 255, 255, 255, 255, 255};
    printf("warm-up 1  widen_sum8(eight 255s)            expected 2040       got %u\n", widen_sum8(eight));
    printf("warm-up 2  scale_one_pixel(0x808080, 128)    expected 0x404040   got 0x%X\n", scale_one_pixel(0x808080, 128));
    printf("warm-up 2  scale_one_pixel(0xFF808080, 256)  expected 0x808080   got 0x%X\n", scale_one_pixel(0xFF808080u, 256));
    return 0;
}
