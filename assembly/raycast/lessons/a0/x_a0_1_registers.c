// x_a0_1_registers.c: the C driver for lesson a0_1_registers.s.
// It declares the assembly functions (so C knows their types) and prints what they return.

#include <stdio.h>

long add3(long a, long b, long c);
int wrap32(void);
long top_half_cleared(void);
long negate_sum(long a, long b);
long double_it(long v);
long diff(long a, long b);
int w_add(int a, int b);

int main(void) {
    printf("add3(10, 20, 30) = %ld\n", add3(10, 20, 30));
    printf("wrap32() = %d\n", wrap32());
    printf("top_half_cleared() = %ld\n", top_half_cleared());
    printf("negate_sum(3, 4) = %ld\n", negate_sum(3, 4));
    printf("double_it(21) = %ld\n", double_it(21));
    printf("diff(5, 8) = %ld\n", diff(5, 8));
    printf("w_add(2147483647, 1) = %d\n", w_add(2147483647, 1));
    return 0;
}
