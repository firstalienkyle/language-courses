// x_callconv_main.c: the C program that calls your lessons/callconv.s (A2). Written for you.
// Run it:  make callconv
//
// Expected output when callconv.s is done:
//   walls             14
//   floor             77
//   doors              4
//   sum10             55

long sum10(long a, long b, long c, long d, long e, long f, long g, long h, long i, long j);
long apply_sum(const long *arr, long n, long (*fn)(long));
void report(const char *label, long value);

static long square(long v) {
    return v * v;
}

typedef struct {
    const char *label;
    long values[4];
    long count;
} Item;

int main(void) {
    const Item items[] = {
        { "walls", { 1, 2, 3 }, 3 },
        { "floor", { 4, 5, 6 }, 3 },
        { "doors", { 2 }, 1 },
    };
    for (int i = 0; i < 3; i++) {
        report(items[i].label, apply_sum(items[i].values, items[i].count, square));
    }
    report("sum10", sum10(1, 2, 3, 4, 5, 6, 7, 8, 9, 10));
    return 0;
}
