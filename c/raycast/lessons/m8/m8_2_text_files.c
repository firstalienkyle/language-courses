// =====================================================================================
//  LESSON M8.2: reading text files: fopen, fgets, fclose, errno, perror
//  Run it:  make m8_2_text_files          (inside ~/Desktop/code/c/raycast)
//  Reads:   lessons/m8/m8_2_sample.txt (4 lines; one ends in \r\n, the last has no \n)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. OPEN, READ LINE BY LINE, CLOSE
//  ---------------------------------------------------------------------------------
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      with open(path) as f:                   FILE *f = fopen(path, "r");
//                                              if (f == NULL) { ...error... }
//          for line in f:                      char line[256];
//                                              while (fgets(line, sizeof line, f) != NULL) {
//              ...                                 ...
//                                              }
//      (closed automatically)                  fclose(f);       (YOU close it, on every path)
//
//  fopen returns NULL when it fails (missing file, no permission ...). Python raises an
//  exception; C just hands you NULL and carries on. Use a NULL FILE * and you crash.
//
//  fgets(buf, size, f) reads ONE line into buf, at most size - 1 characters, and ends it
//  with '\0'. Details that matter:
//    - the '\n' at the end of the line is KEPT in buf ("abc\n\0")
//    - a Windows file has "\r\n": the '\r' is kept too
//    - the last line may have no '\n' at all
//    - a line longer than the buffer arrives in PIECES: the first call gets size - 1
//      characters (and no '\n'), the next call the rest
//    - at the end of the file it returns NULL
//
//  Stripping the end:  size_t n = strlen(line);
//                      while (n > 0 && (line[n - 1] == '\n' || line[n - 1] == '\r')) {
//                          line[--n] = '\0';
//                      }
//
//  ---------------------------------------------------------------------------------
//  2. errno AND perror: WHY did it fail?
//  ---------------------------------------------------------------------------------
//
//  When fopen (and many other library functions) fail, they store a reason code in the
//  global int errno (<errno.h>): ENOENT = no such file, EACCES = permission denied, ...
//      perror("lessons/nope.txt");     prints   lessons/nope.txt: No such file or directory
//      strerror(errno)                 the same reason as a string, for your own printf
//  errno is only meaningful RIGHT AFTER the failed call: almost any other library call can
//  change it. So call perror first, before anything else.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    not checking fopen, then fgets(buf, sizeof buf, f) with f == NULL:
//        ERROR: AddressSanitizer: SEGV on unknown address 0x000000000068 ...
//        SUMMARY: AddressSanitizer: SEGV (libsystem_c.dylib:arm64e+0x101fc) in flockfile+0x1c
//    (the crash is INSIDE the C library, so the report names flockfile, not your file. Look
//     at the next "#" lines of the report for your own function.)
//
//    a buffer too small: char line[8] splits "second line is longer" into
//        "second " "line is" " longer" ...   (7 characters + '\0' each time)
//
//    forgetting fclose: no message at all; the open file stays open until the program ends.
//    make leaks-m8_2_text_files lists it (the FILE is memory too).
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <errno.h>
#include <stdio.h>
#include <string.h>

#define SAMPLE "lessons/m8/m8_2_sample.txt"

// Counts the lines of a file and finds the longest (without its \n or \r).
// Returns -1 if the file can't be opened.
static int count_lines(const char *path, int *longest) {
    FILE *f = fopen(path, "r");
    if (f == NULL) {
        return -1;
    }
    char line[256];
    int count = 0;
    *longest = 0;
    while (fgets(line, sizeof line, f) != NULL) {
        size_t n = strlen(line);
        while (n > 0 && (line[n - 1] == '\n' || line[n - 1] == '\r')) {
            line[--n] = '\0';
        }
        count++;
        if ((int)n > *longest) {
            *longest = (int)n;
        }
    }
    fclose(f);
    return count;
}

int main(void) {
    // ---- Worked example ----
    int longest;
    int lines = count_lines(SAMPLE, &longest);
    if (lines < 0) {
        perror(SAMPLE);
        return 1;
    }
    printf("%d lines, longest %d characters\n", lines, longest);

    // ---- Your turn ----

    // TODO(you) warm-up 1: open SAMPLE yourself and print every line, numbered, with its
    //   length, after removing '\n' and '\r':
    //   1: first line (10 chars)
    //   2: second line is longer (21 chars)
    //   3:  (0 chars)
    //   4: the last line, with no newline (30 chars)
    //   Don't forget fclose. Then change the buffer to char line[8] for a moment and look at
    //   what fgets hands you. Change it back.

    // TODO(you) warm-up 2: try to open "lessons/missing.txt". When fopen returns NULL, call
    //   perror with the path and return 1. Expected (on stderr):
    //   lessons/missing.txt: No such file or directory
    //   and make says "Error 1". (Print errno too, if you're curious: ENOENT is 2.)

    return 0;
}

// Expected output when you're done:
//   4 lines, longest 30 characters
//   1: first line (10 chars)
//   2: second line is longer (21 chars)
//   3:  (0 chars)
//   4: the last line, with no newline (30 chars)
//   lessons/missing.txt: No such file or directory
