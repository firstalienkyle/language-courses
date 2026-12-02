// =====================================================================================
//  LESSON M6.3: undefined behaviour, the sanitizers, and clamping
//  Run it:  make m6_3_undefined_behaviour          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. WHAT "UNDEFINED BEHAVIOUR" MEANS
//  ---------------------------------------------------------------------------------
//
//  Python checks everything at run time and raises an exception: IndexError,
//  ZeroDivisionError, ... C checks almost nothing. For some mistakes the C standard says
//  the result is UNDEFINED: anything may happen. The program may seem to work, crash, or
//  misbehave much later in an unrelated place, and it may do something different with a
//  different compiler or -O2. The worst case is "seems to work".
//
//  The usual kinds, and who catches them in our build (-fsanitize=address,undefined):
//
//      mistake                                       caught by
//      -------------------------------------------   ---------------------------------
//      int overflow  (INT_MAX + 1)                   UBSan ("runtime error: ...")
//      a float too big for an int ((int)inf)         UBSan
//      array index out of range (on a real array)    UBSan, and ASan
//      pointer past the end of a buffer              ASan ("AddressSanitizer: ...")
//      using memory after free (M8)                  ASan
//      reading a local variable never given a value  NOBODY at run time (only the
//                                                    -Wuninitialized warning, sometimes)
//
//  UBSan prints its message and CONTINUES. ASan prints a report and STOPS the program.
//  Either way: a sanitizer message is a bug, even when the output looks right.
//
//  ---------------------------------------------------------------------------------
//  2. THE CURE: decide the limits BEFORE you do the risky thing
//  ---------------------------------------------------------------------------------
//
//      Python habit                             C habit
//      --------------------------------------   --------------------------------------
//      try: h = int(240 / d)                    if (d <= tiny) { h = BIG; }
//      except ZeroDivisionError: h = BIG        else           { h = (int)(240 / d); }
//
//      try: buf[i] = c                          if (i >= 0 && i < n) { buf[i] = c; }
//      except IndexError: pass                  or CLAMP i into range first
//
//  CLAMPING: forcing a number into a range [lo, hi]. In M6 the top and bottom row of a wall
//  slice are clamped to 0 ... HEIGHT - 1 before anything is written.
//
//  ---------------------------------------------------------------------------------
//  3. THE DEMOS AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//  Change  #define DEMO 0  below to 1, 2, 3 or 4, run, read the message, then set it back.
//
//    DEMO 1  INT_MAX + 1
//        m6_3_undefined_behaviour.c:NN:NN: runtime error: signed integer overflow:
//        2147483647 + 1 cannot be represented in type 'int'
//    DEMO 2  (int)(240.0f / 0.0f)                 (240 / 0 is inf for floats: lesson m5_3)
//        runtime error: inf is outside the range of representable values of type 'int'
//    DEMO 3  a[10] in int a[10]
//        runtime error: index 10 out of bounds for type 'int[10]'
//        then ASan: ERROR: AddressSanitizer: stack-buffer-overflow ... READ of size 4
//    DEMO 4  writing through a pointer one past a global array
//        ERROR: AddressSanitizer: global-buffer-overflow ... WRITE of size 4 ...
//        ... is located 0 bytes after global variable 'row' ...
//
//  The NN:NN is line:column. Every report names the line: that's where to look.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <limits.h>
#include <stdio.h>

#define DEMO 0     // 0 = no demo. Try 1, 2, 3, 4 one at a time.

static int row[8];

// TODO(you) warm-up 1: int clamp_int(int v, int lo, int hi): v, but at least lo and at most
//                      hi.

#if DEMO == 1
static void demo(void) {
    int big = INT_MAX;
    int r = big + 1;
    printf("INT_MAX + 1 = %d\n", r);
}
#elif DEMO == 2
static void demo(void) {
    float d = 0.0f;
    int h = (int)(240.0f / d);
    printf("height: %d\n", h);
}
#elif DEMO == 3
static void demo(void) {
    int a[10] = { 0 };
    int i = 10;
    printf("a[10] = %d\n", a[i]);
}
#elif DEMO == 4
static void demo(void) {
    int *p = row;
    for (int i = 0; i <= 8; i++) {      // <= : one too many
        *p = i;
        p++;
    }
    printf("done\n");
}
#else
static void demo(void) {
    printf("no demo (set DEMO to 1, 2, 3 or 4)\n");
}
#endif

int main(void) {
    // ---- Worked example ----
    demo();
    printf("row[7] = %d (globals start at 0)\n", row[7]);

    // ---- Your turn ----

    // TODO(you) warm-up 1: print clamp_int for (-5, 0, 199), (250, 0, 199), (42, 0, 199):
    //   0 199 42

    // TODO(you) warm-up 2: run DEMO 2 once and read the message. Then, here, write the SAFE
    //   version: a float d = 0.0f; if d is at most 0.15f, the height is 1600, otherwise
    //   (int)(240.0f / d). Print it:
    //   capped: 1600

    // TODO(you) warm-up 3: run DEMO 4 and find in the report: the line number of the bad
    //   write, and the name of the global it went past. Write them here as a comment:
    //   line:      variable:

    return 0;
}

// Expected output when you're done (DEMO 0):
//   no demo (set DEMO to 1, 2, 3 or 4)
//   row[7] = 0 (globals start at 0)
//   0 199 42
//   capped: 1600
