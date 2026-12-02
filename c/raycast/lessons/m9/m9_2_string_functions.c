// =====================================================================================
//  LESSON M9.2: string.h: strlen, strcmp, strncpy, memcpy, and their traps
//  Run it:  make m9_2_string_functions          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE FUNCTIONS
//  ---------------------------------------------------------------------------------
//
//      Python                       C (<string.h>)            notes
//      ---------------------------  ------------------------  ------------------------------
//      len(s)                       strlen(s)                 counts up to '\0' (your M3
//                                                             text_length without the max)
//      a == b                       strcmp(a, b) == 0         0 means EQUAL. < 0: a sorts
//                                                             first; > 0: b sorts first
//      s.startswith(...) etc.       strncmp(a, b, n)          compares at most n chars
//      dst = src  (a copy)          strncpy(dst, src, n)      see the trap below
//      bytes copy                   memcpy(dst, src, n)       copies exactly n bytes; YOU
//                                                             track lengths and '\0'
//      bytearray(n)                 memset(p, 0, n)           sets n bytes to one value
//      s.find(c)                    strchr(s, c)              pointer to the first c, or NULL
//
//  A C string can't be assigned or compared with = and ==: those work on the ADDRESS
//  (char name[8]; name = "brick" is an error; a == b asks "same address?").
//
//  ---------------------------------------------------------------------------------
//  2. THE strncpy TRAP
//  ---------------------------------------------------------------------------------
//
//      char s[4];
//      strncpy(s, "brick", 4);     copies 'b' 'r' 'i' 'c' ... and NO '\0' (no room left)!
//      printf("%s", s);            reads past s looking for a '\0'
//
//  strncpy only adds '\0' if the source is SHORTER than n. The safe habit, every time:
//      strncpy(dst, src, size - 1);
//      dst[size - 1] = '\0';
//  M9's texture_set_name does exactly this.
//
//  ---------------------------------------------------------------------------------
//  3. BUILDING A PATH BY HAND
//  ---------------------------------------------------------------------------------
//
//  "lessons" + "/" + "brick" + ".ppm" into char path[256]: first add up the lengths
//  (+1 for the '\0') and refuse if it doesn't fit; then memcpy each part to its offset.
//  (In M10 snprintf does this in one line. Doing it by hand once shows what it saves you.)
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    strncpy(s, "brick", 4) then printf("%s", s) with char s[4]:
//        ERROR: AddressSanitizer: stack-buffer-overflow on address ...
//    char name[8]; name = "brick";            error: array type 'char[8]' is not assignable
//    if (strcmp(a, b)) { ...same... }         no message: strcmp returns 0 for EQUAL, so this
//                                             branch runs when they are DIFFERENT
//    memcpy(s + 2, s, 6)  (overlapping)       ERROR: AddressSanitizer: memcpy-param-overlap:
//                                             memory ranges [...) and [...) overlap
//                                             (use memmove when source and target overlap)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

// Copies src into dst (size bytes big), cutting it if needed. dst always ends with '\0'.
static void safe_copy(char *dst, size_t size, const char *src) {
    strncpy(dst, src, size - 1);
    dst[size - 1] = '\0';
}

static bool has_suffix(const char *s, const char *suffix) {
    size_t ls = strlen(s), lx = strlen(suffix);
    return ls >= lx && strcmp(s + ls - lx, suffix) == 0;
}

int main(void) {
    // ---- Worked examples ----
    char small[6];
    safe_copy(small, sizeof small, "stonework");
    printf("safe_copy into 6 bytes: \"%s\" (length %zu)\n", small, strlen(small));
    printf("has_suffix(\"brick.ppm\", \".ppm\"): %s\n", has_suffix("brick.ppm", ".ppm") ? "yes" : "no");
    printf("strcmp(\"abc\", \"abc\") = %d\n", strcmp("abc", "abc"));
    const char *dot = strchr("brick.ppm", '.');
    printf("after the dot: %s\n", dot != NULL ? dot + 1 : "(none)");

    // ---- Your turn ----

    // TODO(you) warm-up 1: join "textures", "/", "brick", ".ppm" into char path[32] using
    //   strlen and memcpy only (don't forget the final '\0'):
    //   textures/brick.ppm

    // TODO(you) warm-up 2: print only the SIGN of strcmp (-, 0 or +) for
    //   ("brick", "stone"), ("stone", "stone"), ("stone", "brick"):
    //   - 0 +

    // TODO(you) warm-up 3: char s[4]; strncpy(s, "brick", 4); printf("%s\n", s);
    //   Run it and read the sanitizer report. Then fix it: copy at most 3 and set s[3] = '\0':
    //   bri

    return 0;
}

// Expected output when you're done:
//   safe_copy into 6 bytes: "stone" (length 5)
//   has_suffix("brick.ppm", ".ppm"): yes
//   strcmp("abc", "abc") = 0
//   after the dot: ppm
//   textures/brick.ppm
//   - 0 +
//   bri
