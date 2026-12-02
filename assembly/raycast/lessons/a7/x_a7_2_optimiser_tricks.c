// x_a7_2_optimiser_tricks.c: the C side of lesson a7_2. Written for you.

#include <stdint.h>
#include <stdio.h>

unsigned times320_ex(unsigned y);
unsigned times320_you(unsigned y);
long sum4(const long *p, long n);
long broken_sum4(const long *p, long n);
void fill32(uint32_t *p, long n, uint32_t v);
void broken_fill32(uint32_t *p, long n, uint32_t v);
void uses_v0(void);
void broken_uses_v8(void);
int d8_survives(void (*fn)(void));

#define CELLS 20
#define GUARD 0xF

static uint32_t grid[CELLS + 1];   // the last cell is a guard

static void reset(void) {
    for (int i = 0; i < CELLS; i++) {
        grid[i] = 0;
    }
    grid[CELLS] = GUARD;
}

static void show(const char *title) {
    printf("%s\n    ", title);
    for (int i = 0; i < CELLS; i++) {
        printf("%X", (unsigned)(grid[i] & 0xF));
    }
    printf("   guard %s\n\n", grid[CELLS] == GUARD ? "untouched" : "WRITTEN: past the end!");
}

int main(void) {
    printf("times320_ex(7) = %u   expected 2240\n\n", times320_ex(7));

    long data[8] = {1, 2, 3, 4, 5, 6, 7, 8};
    printf("sum4(data, 4) = %ld   expected 10\n", sum4(data, 4));
    printf("sum4(data, 6) = %ld   expected 21 (a tail of 2)\n", sum4(data, 6));
    printf("sum4(data, 0) = %ld   expected 0\n", sum4(data, 0));
    printf("broken_sum4(data, 6) = %ld   (the mistake: 10, the last two are missing)\n\n", broken_sum4(data, 6));

    reset();
    fill32(grid, 20, 7);
    show("fill32(grid, 20, 7)   expected: 20 sevens (two rounds of 8 and a tail of 4), guard untouched");
    reset();
    fill32(grid, 5, 7);
    show("fill32(grid, 5, 7)    expected: 5 sevens, tail only");
    reset();
    broken_fill32(grid, 16, 7);
    show("broken_fill32(grid, 16, 7): the mistake, only 12 of 16 are written");

    printf("d8_survives(uses_v0)        = %d   expected 1\n", d8_survives(uses_v0));
    printf("d8_survives(broken_uses_v8) = %d   expected 0: d8 was destroyed\n\n", d8_survives(broken_uses_v8));

    int bad = 0;
    for (int y = -1000; y <= 1000; y++) {
        unsigned want = (unsigned)y * 320u;
        if (times320_you((unsigned)y) != want) {
            printf("times320_you(%d) = %u, expected %u\n", y, times320_you((unsigned)y), want);
            bad++;
            break;
        }
    }
    printf("warm-up 2  times320_you(7) = %u   expected 2240\n", times320_you(7));
    printf("%s\n", bad ? "times320_you WRONG" : "times320_you ok");
    return 0;
}
