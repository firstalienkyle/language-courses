// x_a5_1_strides.c: the C side of lesson a5_1. Written for you.
// An 8 x 6 "picture" of cells, printed one hex digit per cell, plus a GUARD cell after it:
// if a loop writes past the end, the guard changes.

#include <stdint.h>
#include <stdio.h>

#define W 8
#define H 6
#define GUARD 0xF

void draw_column8(uint32_t *grid, int x, int y0, int y1, uint32_t v);
void draw_column8_cells(uint32_t *grid, int x, int y0, int y1, uint32_t v);
void draw_diagonal8(uint32_t *grid, uint32_t v);
int half_toward_zero(int v);
int half_down(int v);
void draw_row_span8(uint32_t *grid, int y, int x0, int x1, uint32_t v);
int in_range(int x, int limit);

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
    draw_column8(grid, 3, 1, 4, 7);
    show("draw_column8(grid, 3, 1, 4, 7): column 3, rows 1 to 4:");

    reset();
    draw_column8_cells(grid, 3, 1, 4, 7);
    show("draw_column8_cells(grid, 3, 1, 4, 7): the stride is 8 BYTES, not a row (every second cell, along the rows):");

    reset();
    draw_diagonal8(grid, 5);
    show("draw_diagonal8(grid, 5): a step of 9 cells:");

    printf("v / 2 and v >> 1:\n");
    const int values[] = {-3, -2, 3, -201};
    for (int i = 0; i < 4; i++) {
        printf("    v = %4d   C: %4d   sdiv: %4d   asr: %4d\n", values[i], values[i] / 2,
               half_toward_zero(values[i]), half_down(values[i]));
    }
    printf("\n");

    reset();
    draw_row_span8(grid, 3, 2, 5, 9);
    show("warm-up 1  draw_row_span8(grid, 3, 2, 5, 9)   expected: row 3 (the fourth) = 00999900, the rest 0");

    printf("warm-up 2\n");
    printf("    in_range(-1, 8) = %d      expected 0\n", in_range(-1, 8));
    printf("    in_range(0, 8)  = %d      expected 1\n", in_range(0, 8));
    printf("    in_range(7, 8)  = %d      expected 1\n", in_range(7, 8));
    printf("    in_range(8, 8)  = %d      expected 0\n", in_range(8, 8));
    return 0;
}
