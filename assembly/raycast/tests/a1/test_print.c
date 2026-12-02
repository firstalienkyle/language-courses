// test_print.c (A1): checks your lessons/print.s against snprintf, and captures what your
// print_* functions write to the terminal (file descriptor 1) to compare it byte by byte.
//
// Run it:   make test-a1

#define _DARWIN_C_SOURCE   // pipe, dup, dup2, read, close (POSIX, not plain C17)

#include <limits.h>
#include <unistd.h>

#include "asm_test.h"

// Defined in YOUR lessons/print.s.
void print_str(const char *s);
long format_uint(char *out, unsigned long n);
long format_int(char *out, long n);
void print_uint(unsigned long n);
void print_int(long n);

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

static void check_format_uint(unsigned long n) {
    char expect[32];
    char buf[32];
    char name[96];
    int want = snprintf(expect, sizeof expect, "%lu", n);
    memset(buf, '#', sizeof buf);
    long len = format_uint(buf, n);
    snprintf(name, sizeof name, "format_uint %lu", n);
    bool same = len == want && memcmp(buf, expect, (size_t)want) == 0;
    if (!same) {
        long shown = len >= 0 && len < 31 ? len : 0;
        buf[shown] = '\0';
        printf("  FAIL  %s  expected \"%s\" (length %d), got \"%s\" (length %ld)\n", name, expect, want, buf, len);
        fails++;
    } else {
        check(name, true);
    }
    if (n == 1234) {
        check("format_uint writes no NUL, no overrun (byte after the digits untouched)", buf[want] == '#');
    }
}

static void check_format_int(long n) {
    char expect[32];
    char buf[32];
    char name[96];
    int want = snprintf(expect, sizeof expect, "%ld", n);
    memset(buf, '#', sizeof buf);
    long len = format_int(buf, n);
    snprintf(name, sizeof name, "format_int %ld", n);
    bool same = len == want && memcmp(buf, expect, (size_t)want) == 0;
    if (!same) {
        long shown = len >= 0 && len < 31 ? len : 0;
        buf[shown] = '\0';
        printf("  FAIL  %s  expected \"%s\" (length %d), got \"%s\" (length %ld)\n", name, expect, want, buf, len);
        fails++;
    } else {
        check(name, true);
    }
    if (n == -1234) {
        check("format_int writes no NUL, no overrun", buf[want] == '#');
    }
}

int main(void) {
    char out[256];
    size_t n;

    printf("test_print: lessons/print.s\n");

    capture_begin();
    print_str("hi\n");
    n = capture_end(out, sizeof out);
    check("print_str(\"hi\\n\") writes exactly 3 bytes (no NUL)", n == 3 && memcmp(out, "hi\n", 3) == 0);

    capture_begin();
    print_str("");
    n = capture_end(out, sizeof out);
    check("print_str(\"\") writes nothing (empty string)", n == 0);

    unsigned long us[] = {0, 7, 10, 100, 1234, 4294967296UL, ULONG_MAX};
    for (size_t i = 0; i < sizeof us / sizeof us[0]; i++) {
        check_format_uint(us[i]);
    }
    long is[] = {0, -1, 42, -1234, LONG_MAX, LONG_MIN};
    for (size_t i = 0; i < sizeof is / sizeof is[0]; i++) {
        check_format_int(is[i]);
    }

    capture_begin();
    print_uint(0);
    print_uint(1234);
    print_uint(ULONG_MAX);
    n = capture_end(out, sizeof out);
    check_str("print_uint three calls in a row", "0123418446744073709551615", out);

    capture_begin();
    print_int(-5);
    print_int(LONG_MIN);
    n = capture_end(out, sizeof out);
    check_str("print_int -5 then LONG_MIN", "-5-9223372036854775808", out);
    (void)n;

    return finish();
}
