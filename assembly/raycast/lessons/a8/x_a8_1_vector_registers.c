// x_a8_1_vector_registers.c: the C side of lesson a8_1. Written for you.

#include <stdint.h>
#include <stdio.h>

void add4(int *dst, const int *a, const int *b);
void add_bytes(uint8_t *dst, const uint8_t *a, const uint8_t *b);
void fill4(uint32_t *p, uint32_t v, int n4);
int lane2(const int *p);
void max4(int *dst, const int *a, const int *b);
int sum_lanes(const int *p);

static void show4(const char *title, const int *v) {
    printf("%s %d %d %d %d\n", title, v[0], v[1], v[2], v[3]);
}

int main(void) {
    int a[4] = {1, 2, 3, 4};
    int b[4] = {10, 20, 30, 40};
    int sums[4] = {0, 0, 0, 0};
    add4(sums, a, b);
    show4("add4              1 2 3 4 + 10 20 30 40  =", sums);

    // The same 16 bytes read as 4 numbers, or as 16 bytes: the carry difference.
    uint32_t pa[4] = {0x00FF00FF, 0, 0, 0};
    uint32_t pb[4] = {0x00010001, 0, 0, 0};
    uint32_t pc[4] = {0, 0, 0, 0};
    uint32_t pd[4] = {0, 0, 0, 0};
    add4((int *)pc, (const int *)pa, (const int *)pb);
    add_bytes((uint8_t *)pd, (const uint8_t *)pa, (const uint8_t *)pb);
    printf("add .4s   0x00FF00FF + 0x00010001 = 0x%08X   (one 32-bit number: the carry moved up)\n", pc[0]);
    printf("add .16b  0x00FF00FF + 0x00010001 = 0x%08X   (16 byte lanes: 0xFF + 1 wraps to 0)\n", pd[0]);

    uint32_t cells[9] = {0, 0, 0, 0, 0, 0, 0, 0, 0xF};   // the last cell is a guard
    fill4(cells, 5, 2);
    printf("fill4(cells, 5, 2)  ");
    for (int i = 0; i < 9; i++) {
        printf("%X ", (unsigned)cells[i]);
    }
    printf("   (8 fives, then the guard F)\n");

    int c[4] = {7, 8, 9, 10};
    printf("lane2(7 8 9 10) = %d   (9)\n\n", lane2(c));

    int m1[4] = {1, 9, -3, 4};
    int m2[4] = {2, 0, -5, 8};
    int mx[4] = {0, 0, 0, 0};
    max4(mx, m1, m2);
    show4("warm-up 1  max4(...)       expected 2 9 -3 8     got", mx);

    int s[4] = {1, 2, 3, 4};
    printf("warm-up 2  sum_lanes(1 2 3 4)  expected 10      got %d\n", sum_lanes(s));
    return 0;
}
