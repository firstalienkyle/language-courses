// x_a7_3_lldb.c: the C side of lesson a7_3. Written for you.
// fill_n (assembly, with a planted bug) fills 8 cells. The struct puts a guard cell
// RIGHT AFTER the 8 cells, so a ninth write lands on it.

#include <stdint.h>
#include <stdio.h>

#define N 8
#define GUARD 0xABCDu

void fill_n(uint32_t *p, int n, uint32_t v);
int flags_nzcv(void);

struct Box {
    uint32_t cells[N];
    uint32_t guard;
};

int main(void) {
    struct Box box = {{0}, GUARD};
    fill_n(box.cells, N, 7);

    printf("cells: ");
    for (int i = 0; i < N; i++) {
        printf("%u ", (unsigned)box.cells[i]);
    }
    printf("\n");
    if (box.guard == GUARD) {
        printf("guard intact\n");
    } else {
        printf("guard is 0x%X, not 0x%X: fill_n wrote past the end\n", (unsigned)box.guard, GUARD);
    }
    printf("warm-up 1  expected: guard intact\n\n");

    printf("warm-up 2  flags_nzcv() = %d   expected 8 (binary 1000: N=1 Z=0 C=0 V=0)\n", flags_nzcv());
    return 0;
}
