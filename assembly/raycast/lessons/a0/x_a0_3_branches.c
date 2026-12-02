// x_a0_3_branches.c: the C driver for lesson a0_3_branches.s.

#include <stdio.h>

long count_up_sum(long n);
long max2(long a, long b);
long count_set_values(const long *a, long n);
long countdown_steps(long n);
long abs_val(long v);
long find_index(const long *a, long n, long v);

int main(void) {
    printf("count_up_sum(4) = %ld\n", count_up_sum(4));
    printf("count_up_sum(-3) = %ld\n", count_up_sum(-3));
    printf("max2(3, 9) = %ld\n", max2(3, 9));
    printf("max2(-2, -8) = %ld\n", max2(-2, -8));
    long s[] = {3, 0, 7, 0, 1};
    printf("count_set_values({3, 0, 7, 0, 1}) = %ld\n", count_set_values(s, 5));
    printf("count_set_values(s, 0) = %ld\n", count_set_values(s, 0));

    printf("countdown_steps(7) = %ld\n", countdown_steps(7));
    printf("abs_val(-5) = %ld\n", abs_val(-5));
    printf("abs_val(5) = %ld\n", abs_val(5));
    long f[] = {4, 8, 15};
    printf("find_index({4, 8, 15}, 15) = %ld\n", find_index(f, 3, 15));
    printf("find_index({4, 8, 15}, 9) = %ld\n", find_index(f, 3, 9));
    return 0;
}
