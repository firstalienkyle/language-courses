// x_a0_2_memory.c: the C driver for lesson a0_2_memory.s.

#include <stdio.h>

long second(const long *a);
void swap_first_two(long *a);
long first_plus_third(const long *a);
int int_third(const int *b);
long second_wrong(const long *a);
long third(const long *a);
long sum_first_two(const long *a);
void store_pair(long *out, long a, long b);

int main(void) {
    long a[] = {10, 20, 30};
    printf("second({10, 20, 30}) = %ld\n", second(a));
    swap_first_two(a);
    printf("after swap_first_two: {%ld, %ld, %ld}\n", a[0], a[1], a[2]);
    printf("first_plus_third({20, 10, 30}) = %ld\n", first_plus_third(a));
    int b[] = {7, 8, 9};
    printf("int_third({7, 8, 9}) = %d\n", int_third(b));
    long z[] = {0, 1};
    printf("second_wrong({0, 1}) = %ld\n", second_wrong(z));

    long c[] = {5, 6, 7};
    printf("third({5, 6, 7}) = %ld\n", third(c));
    printf("sum_first_two({5, 6, 7}) = %ld\n", sum_first_two(c));
    long out[2] = {0, 0};
    store_pair(out, 3, 4);
    printf("out = {%ld, %ld}\n", out[0], out[1]);
    return 0;
}
