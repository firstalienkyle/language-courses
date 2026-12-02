// test_callconv.c (A2): checks your lessons/callconv.s: arguments in registers and on the stack,
// callee-saved registers, calling through a function pointer, and printf from assembly.
//
// Run it:   make test-a2     (it also runs make check-symbols)

#define _DARWIN_C_SOURCE   // pipe, dup, dup2, read, close (POSIX, not plain C17)

#include <unistd.h>

#include "asm_test.h"

// Defined in YOUR lessons/callconv.s.
long sum10(long a, long b, long c, long d, long e, long f, long g, long h, long i, long j);
long apply_sum(const long *arr, long n, long (*fn)(long));
void report(const char *label, long value);

// Defined in tests/callee_check.s.
long call_checked(void *fn, long a, long b, long c);
extern int callee_check_failed;

// ---- capturing file descriptor 1 (the test may use the C library; your print.s may not) ----
static int saved_fd = -1;
static int pipe_fds[2];

static void capture_begin(void) {
    fflush(stdout);
    if (pipe(pipe_fds) != 0) {
        perror("pipe");
        return;
    }
    saved_fd = dup(1);
    dup2(pipe_fds[1], 1);   // from now on, fd 1 is the pipe's writing end
}

// Restores fd 1 and returns how many bytes were written meanwhile (copied into out, + '\0').
static size_t capture_end(char *out, size_t cap) {
    fflush(stdout);              // report uses printf: push its buffered text into the pipe first
    dup2(saved_fd, 1);
    close(saved_fd);
    close(pipe_fds[1]);
    size_t used = 0;
    ssize_t got;
    while (used + 1 < cap && (got = read(pipe_fds[0], out + used, cap - 1 - used)) > 0) {
        used += (size_t)got;
    }
    close(pipe_fds[0]);
    out[used] = '\0';
    return used;
}

static long square(long v) { return v * v; }
static long negate(long v) { return -v; }
static int counted = 0;
static long counting(long v) { counted++; return v; }

static void check_report(const char *label, long value) {
    char want[128], got[128], name[160];
    snprintf(want, sizeof want, "%-12s%8ld\n", label, value);
    capture_begin();
    report(label, value);
    capture_end(got, sizeof got);
    snprintf(name, sizeof name, "report(\"%s\", %ld)", label, value);
    check_str(name, want, got);
}

int main(void) {
    printf("test_callconv: lessons/callconv.s\n");
    check_long("sum10(1, ..., 10)", 55, sum10(1, 2, 3, 4, 5, 6, 7, 8, 9, 10));
    check_long("sum10 with only the 9th and 10th set (stack args)", 1100, sum10(0, 0, 0, 0, 0, 0, 0, 0, 100, 1000));
    check_long("sum10(-1 x 10)", -10, sum10(-1, -1, -1, -1, -1, -1, -1, -1, -1, -1));

    const long three[3] = { 1, 2, 3 };
    check_long("apply_sum({1,2,3}, square)", 14, apply_sum(three, 3, square));
    check_long("apply_sum({1,2,3}, negate)", -6, apply_sum(three, 3, negate));
    counted = 0;
    check_long("apply_sum(n = 0)", 0, apply_sum(three, 0, counting));
    check("n = 0: fn is never called", counted == 0);
    const long five[5] = { 10, 20, 30, 40, 50 };
    counted = 0;
    check_long("apply_sum(5 elements, counting)", 150, apply_sum(five, 5, counting));
    check("... fn called exactly 5 times", counted == 5);

    callee_check_failed = 0;
    long r = call_checked((void *)apply_sum, (long)three, 3, (long)square);
    check_long("apply_sum through call_checked", 14, r);
    check("apply_sum: x19-x28 and sp preserved", callee_check_failed == 0);

    check_report("walls", 42);
    check_report("", -7);
    check_report("a-very-long-label", 123456789);

    callee_check_failed = 0;
    char sink[64];
    capture_begin();
    call_checked((void *)report, (long)"x", 1, 0);
    capture_end(sink, sizeof sink);
    check("report: x19-x28 and sp preserved", callee_check_failed == 0);
    return finish();
}
