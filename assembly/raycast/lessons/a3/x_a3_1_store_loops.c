// x_a3_1_store_loops.c: the C side of lesson a3_1. Written for you.
// A small 6 x 4 "picture" of cells, printed one hex digit per cell, plus a GUARD cell right
// after it: if a loop writes past the end, the guard changes.

#include <stdint.h>
#include <stdio.h>

#define W 6
#define H 4
#define GUARD 0xF

void fill_pairs(uint32_t *p, long n, uint32_t v);
void set_cell(uint32_t *grid, int width, int x, int y, uint32_t v);
void fill_count(uint32_t *p, long n, uint32_t v);
void fill_row(uint32_t *grid, int width, int y, uint32_t v);

static uint32_t grid[W * H + 1];   // the last cell is the guard

static void reset(void) {
    for (int i = 0; i < W * H; i++) {
        grid[i] = 0;
    }
    grid[W * H] = GUARD;
}

static void show(const char *title) {
    printf("%s\n", title);
    for (int y = 0; y < H; y++) {
        printf("    ");
        for (int x = 0; x < W; x++) {
            printf("%X", (unsigned)(grid[y * W + x] & 0xF));
        }
        printf("\n");
    }
    printf("    guard %s\n\n", grid[W * H] == GUARD ? "untouched" : "WRITTEN: a loop ran past the end!");
}

int main(void) {
    reset();
    fill_pairs(grid, W * H, 7);
    show("fill_pairs(grid, 24, 7):");

    reset();
    fill_pairs(grid, 23, 7);
    show("fill_pairs(grid, 23, 7): an odd count, so the last cell is written too (should be 0):");

    reset();
    set_cell(grid, W, 0, 0, 1);
    set_cell(grid, W, 3, 2, 0xA);
    set_cell(grid, W, 5, 3, 2);
    show("set_cell (0,0)=1, (3,2)=A, (5,3)=2:");

    reset();
    fill_count(grid, W * H, 3);
    show("warm-up 1  fill_count(grid, 24, 3)        expected: all 3, guard untouched");

    reset();
    fill_count(grid, 0, 3);
    show("warm-up 1  fill_count(grid, 0, 3)         expected: all 0, guard untouched");

    reset();
    fill_row(grid, W, 2, 9);
    show("warm-up 2  fill_row(grid, 6, 2, 9)        expected: the third row 999999, the rest 0");
    return 0;
}
