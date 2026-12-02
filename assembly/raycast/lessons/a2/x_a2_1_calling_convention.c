// x_a2_1_calling_convention.c: the C side of lesson a2_1. Written for you.

#include <stdio.h>

long weighted9(long a, long b, long c, long d, long e, long f, long g, long h, long i);
long twice_then_add(long v, long (*f)(long));
long square_via_c(long v);
long add5(long a, long b, long c, long d, long e);
long last_of_nine(long a, long b, long c, long d, long e, long f, long g, long h, long i);
long call_twice(long (*f)(long), long v);

// Called FROM assembly (square_via_c, and through pointers).
long c_square(long v) {
    return v * v;
}

int main(void) {
    printf("weighted9(1..9) = %ld\n", weighted9(1, 2, 3, 4, 5, 6, 7, 8, 9));
    printf("twice_then_add(5, c_square) = %ld\n", twice_then_add(5, c_square));
    printf("square_via_c(12) = %ld\n", square_via_c(12));
    printf("add5(1, 2, 3, 4, 5) = %ld\n", add5(1, 2, 3, 4, 5));
    printf("last_of_nine(1..9) = %ld\n", last_of_nine(1, 2, 3, 4, 5, 6, 7, 8, 9));
    printf("call_twice(c_square, 3) = %ld\n", call_twice(c_square, 3));
    return 0;
}
