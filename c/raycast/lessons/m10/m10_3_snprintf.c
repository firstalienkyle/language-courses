// =====================================================================================
//  LESSON M10.3: snprintf: printf into a string, safely
//  Run it:  make m10_3_snprintf          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. FORMATTING INTO A BUFFER
//  ---------------------------------------------------------------------------------
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      line = f"FPS {fps:.0f}"                 char line[32];
//                                              snprintf(line, sizeof line, "FPS %.0f", fps);
//      path = f"{d}/shot_{n}.ppm"              snprintf(path, sizeof path, "%s/shot_%d.ppm", d, n);
//
//  snprintf(buf, size, fmt, ...) works like printf but writes into buf, AT MOST size - 1
//  characters plus '\0'. It never writes past the end and always terminates (if size > 0).
//  Compare M9's path building with strlen and memcpy: one line now.
//
//  ---------------------------------------------------------------------------------
//  2. THE RETURN VALUE TELLS YOU IF IT WAS CUT
//  ---------------------------------------------------------------------------------
//
//      int n = snprintf(b, 8, "score %d", 12345);   b = "score 1", n = 11
//
//  n is the length the WHOLE text would have had. n >= size means it was cut. (n < 0 means
//  an encoding error, which doesn't happen with plain text.)
//
//  sprintf (no n) has no size: it writes as much as it likes, past the end of the buffer.
//  macOS marks it deprecated. Never use it.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    sprintf(b, "score %d", 12345) with char b[8]:
//        warning: 'sprintf' is deprecated: This function is provided for compatibility
//        reasons only.  Due to security concerns inherent in the design of sprintf(3), it is
//        highly recommended that you use snprintf(3) instead. [-Wdeprecated-declarations]
//        and at run time:  ERROR: AddressSanitizer: stack-buffer-overflow ...
//    snprintf(p, sizeof p, ...) where p is a char * parameter: sizeof p is 8 (a pointer,
//        lesson m6_2), not the buffer's size. Pass the size in as a parameter.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

int main(void) {
    // ---- Worked examples ----
    char line[32];
    float fps = 59.7f;
    snprintf(line, sizeof line, "FPS %.0f", fps);
    printf("[%s]\n", line);

    char small[8];
    int n = snprintf(small, sizeof small, "score %d", 12345);
    printf("[%s] wanted %d characters, got %zu: %s\n", small, n, sizeof small - 1,
           n >= (int)sizeof small ? "cut" : "complete");

    // ---- Your turn ----

    // TODO(you) warm-up 1: build ".build/shot_7.ppm" from the folder ".build" and the number 7
    //   in char path[64], and print it:
    //   .build/shot_7.ppm

    // TODO(you) warm-up 2: format "POS 2.5 3.5" (two floats with one decimal) into a char[8],
    //   print the buffer and whether it was cut:
    //   [POS 2.5] cut

    return 0;
}

// Expected output when you're done:
//   [FPS 60]
//   [score 1] wanted 11 characters, got 7: cut
//   .build/shot_7.ppm
//   [POS 2.5] cut
