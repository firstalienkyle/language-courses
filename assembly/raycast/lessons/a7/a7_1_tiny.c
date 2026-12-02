// a7_1_tiny.c: three tiny C functions to LOOK at (lesson a7_1). Nothing runs from this file
// by itself: the driver x_a7_1_reading_clang.c includes it to test your assembly twins.
//
//     make listing SRC=lessons/a7/a7_1_tiny.c
//
// writes .build/listing/a7_1_tiny.O0.s and .build/listing/a7_1_tiny.O2.s (clang's assembly).

// 0..255: anything below 0 becomes 0, anything above 255 becomes 255.
int clamp255_c(int v) {
    if (v < 0) {
        return 0;
    }
    if (v > 255) {
        return 255;
    }
    return v;
}

int scale_c(int v) {
    return v * 5 + 1;
}

// The length of a NUL-terminated string (like strlen).
long len_c(const char *s) {
    long n = 0;
    while (s[n] != 0) {
        n++;
    }
    return n;
}
