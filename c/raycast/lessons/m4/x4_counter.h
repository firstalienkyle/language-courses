// x4_counter.h: what x4_counter.c offers to other files (lesson m4_2).

#ifndef X4_COUNTER_H
#define X4_COUNTER_H

// The running total. "extern" = it exists, but it is DEFINED (created) in x4_counter.c.
extern int counter_total;

// Adds n to the total (never going over 100).
void counter_add(int n);

// TODO(you) warm-up 1: the prototype of counter_reset.
// TODO(you) warm-up 3: an extern declaration of counter_calls.

#endif
