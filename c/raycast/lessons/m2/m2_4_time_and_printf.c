// =====================================================================================
//  LESSON M2.4: reading the clock (time.h), delta time, printf formats
//  Run it:  make m2_4_time_and_printf          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. struct timespec: a time in two parts
//  ---------------------------------------------------------------------------------
//
//  <time.h> describes a moment as a STRUCT, a record with named fields (you'll write your
//  own structs in M3; for now you only read the fields with a dot):
//
//      struct timespec {
//          time_t tv_sec;     // whole seconds        (time_t is a long on this Mac)
//          long   tv_nsec;    // plus nanoseconds     0 ... 999,999,999
//      };
//
//  1.75 seconds is { tv_sec = 1, tv_nsec = 750000000 }.
//
//  Reading the clock:
//
//      struct timespec now;                 |   import time
//      timespec_get(&now, TIME_UTC);        |   now = time.time()
//      printf("%ld\n", (long)now.tv_sec);   |   print(int(now))
//
//  The & means "here is WHERE to write the answer" (pointers, M5). timespec_get fills in
//  both fields of now.
//
//  Why not clock()? clock() measures CPU time: it stands still while the program waits for
//  the next frame, so it would make the game think almost no time has passed.
//
//  ---------------------------------------------------------------------------------
//  2. THE TIME BETWEEN TWO MOMENTS
//  ---------------------------------------------------------------------------------
//
//  Subtract seconds from seconds and nanoseconds from nanoseconds, then combine:
//
//      from { 5, 250000000 }   (5.25 s)
//      to   { 7,         0 }   (7.00 s)
//      seconds:      7 - 5         =  2
//      nanoseconds:  0 - 250000000 = -250000000      negative is FINE: 2 - 0.25 = 1.75
//
//  Two traps, both silent:
//    - 250000000 / 1000000000 is 0 (int / int, M2.1). Divide by 1000000000.0 instead.
//    - tv_sec is about 1,700,000,000 today. A float has only ~7 digits, so (float)tv_sec
//      can't even tell 1700000000 from 1700000001. Subtract FIRST (small numbers), convert
//      to double after.
//
//  ---------------------------------------------------------------------------------
//  3. DELTA TIME
//  ---------------------------------------------------------------------------------
//
//  A game loop runs "about" 60 times per second: sometimes a frame takes 16 ms, sometimes
//  20 ms, on a slow computer 40 ms. If the square moved 2 pixels PER FRAME, it would move
//  slower on a slow computer. Instead it moves by
//
//      position += speed * dt        speed in pixels per SECOND, dt = seconds since last frame
//
//  60 frames of dt = 1/60 and 30 frames of dt = 1/30 both add up to one second, so the
//  square travels the same distance either way.
//
//  ---------------------------------------------------------------------------------
//  4. printf FORMATS (your main debugging tool for now)
//  ---------------------------------------------------------------------------------
//
//      format    for                     example              prints
//      -------   ---------------------   ------------------   --------------
//      %d        int                     printf("%d", 42)     42
//      %ld       long                    (long)ts.tv_sec      1700000000
//      %u        unsigned int            300u                 300
//      %x  %X    unsigned, in hex        255                  ff   FF
//      %08X      hex, 8 wide, 0-padded   255                  000000FF
//      %f        float or double         2.5                  2.500000
//      %.3f      3 digits after point    2.5                  2.500
//      %6.1f     6 wide, 1 digit         2.5                  "   2.5"
//      %5d       int, 5 wide (right)     42                   "   42"
//      %-6s      text, 6 wide (left)     "ab"                 "ab    "
//      %zu       a size (sizeof)         sizeof(int)          4
//      %%        a percent sign                               %
//
//  The type must match the format: printf can't check what you pass; clang warns instead.
//  For tv_sec, cast to long and use %ld: time_t is a long here, but not on every computer.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                            clang says
//    ---------------------------------    -------------------------------------------------
//    struct timespec without #include     error: variable has incomplete type 'struct timespec'
//    <time.h>
//    printf("%d", ts.tv_sec)              warning: format specifies type 'int' but the argument
//                                         has type '__darwin_time_t' (aka 'long') [-Wformat]
//    printf("%d %d\n", 3)                 warning: more '%' conversions than data arguments
//                                         [-Wformat-insufficient-args]
//    ts.tv_nsec / 1000000000              NO MESSAGE. Always 0. Use 1000000000.0
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <time.h>

// Two hand-made moments, 1.75 s apart.
static void elapsed_fixed(void) {
    struct timespec start;
    start.tv_sec = 3;
    start.tv_nsec = 500000000;          // 3.5 s
    struct timespec end;
    end.tv_sec = 5;
    end.tv_nsec = 250000000;            // 5.25 s

    double seconds = (double)(end.tv_sec - start.tv_sec);        // 2
    double nanos = (double)(end.tv_nsec - start.tv_nsec);        // -250000000
    printf("elapsed: %.3f s\n", seconds + nanos / 1000000000.0);
}

// Times a busy loop with the real clock. The number changes every run (and depends on the
// computer), so it is NOT in the expected output below.
static void measure_loop(void) {
    struct timespec before;
    struct timespec after;
    timespec_get(&before, TIME_UTC);
    volatile long sum = 0;              // volatile: don't let the compiler skip the loop
    for (long i = 0; i < 50000000; i++) {
        sum += i;
    }
    timespec_get(&after, TIME_UTC);
    double secs = (double)(after.tv_sec - before.tv_sec)
                + (double)(after.tv_nsec - before.tv_nsec) / 1000000000.0;
    fprintf(stderr, "(50 million additions took %.3f s; this line varies)\n", secs);
}

static void format_table(void) {
    printf("[%d] [%5d] [%-5d]\n", 42, 42, 42);
    printf("[%f] [%.2f] [%6.1f]\n", 2.5, 2.5, 2.5);
    printf("[%x] [%X] [%08X]\n", 3054u, 3054u, 3054u);
    printf("[%s] [%-6s] [%6s]\n", "ab", "ab", "ab");
    printf("[%zu] [100%%]\n", sizeof(double));
}

int main(void) {
    // ---- Worked examples ----
    elapsed_fixed();
    measure_loop();                     // prints to stderr, so it isn't part of the check
    format_table();

    // ---- Your turn ----

    // TODO(you) 1: make two struct timespec values, { 5, 250000000 } and { 7, 0 }, and print
    //              the seconds between them with %.3f:
    //                  1.750
    //              (follow elapsed_fixed; work out on paper first why a negative nanosecond
    //              difference is fine)

    // TODO(you) 2: print this table with ONE printf format used three times:
    //              printf("%-6s|%5d|%8.2f\n", name, count, price)
    //                  apple |    3|    0.50
    //                  pear  |   12|    1.25
    //                  melon |    1|    3.00

    // TODO(you) 3: print 255 four ways on one line with %d %x %X %08X:
    //                  255 ff FF 000000FF
    //              (%x wants an unsigned value: write 255u)

    return 0;
}

// Expected output when you're done (stdout only; the "took ... s" line goes to stderr):
//   elapsed: 1.750 s
//   [42] [   42] [42   ]
//   [2.500000] [2.50] [   2.5]
//   [bee] [BEE] [00000BEE]
//   [ab] [ab    ] [    ab]
//   [8] [100%]
//   1.750
//   apple |    3|    0.50
//   pear  |   12|    1.25
//   melon |    1|    3.00
//   255 ff FF 000000FF
