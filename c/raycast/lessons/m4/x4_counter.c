// x4_counter.c: a tiny module for lesson m4_2. It is compiled to its own .o file and
// linked together with m4_2_linking.c (see LESSON_EXTRA_m4_2_linking in the Makefile).

#include "x4_counter.h"   // a module includes its own header first

int counter_total = 0;    // the DEFINITION: the one real counter_total

// A helper only this file needs. TODO(you) warm-up 2: make it private with `static`.
int clamp_add(int a, int b) {
    int sum = a + b;
    return sum > 100 ? 100 : sum;
}

void counter_add(int n) {
    counter_total = clamp_add(counter_total, n);
}

// TODO(you) warm-up 1: the body of counter_reset (sets the total back to 0).
// TODO(you) warm-up 3: the definition of counter_calls, and count the calls in counter_add.
