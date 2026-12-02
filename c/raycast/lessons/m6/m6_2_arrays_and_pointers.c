// =====================================================================================
//  LESSON M6.2: arrays turn into pointers ("decay"), so pass the length
//  Run it:  make m6_2_arrays_and_pointers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. AN ARRAY'S NAME BECOMES A POINTER TO ITS FIRST ELEMENT
//  ---------------------------------------------------------------------------------
//
//      int a[10];
//      int *p = a;          the same as  int *p = &a[0];   no & needed
//      fill(a, 10, 7);      the function receives &a[0], NOT a copy of the 10 ints
//
//  This is called "decay": almost everywhere you use an array's name, C quietly turns it
//  into a pointer to element 0. Two places it doesn't: sizeof(a) (the whole array, 40
//  bytes) and &a.
//
//  In a parameter list, these three are THE SAME parameter:
//      void fill(int a[10], int n, int v)
//      void fill(int a[],   int n, int v)
//      void fill(int *a,    int n, int v)      <- write it like this: it's the honest one
//
//  So the [10] in a parameter is decoration. The function gets only an address and has NO
//  way to know how long the array is. That's why every C function that takes an array also
//  takes its length (or, like your draw functions, knows WIDTH * HEIGHT by agreement).
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      def fill(lst, v):                       void fill(int *dst, int n, int v)
//          for i in range(len(lst)): ...       the caller must say n: no len() for pointers
//      a list knows its length                 an array knows it only where it's DECLARED
//
//  This is how M6 passes the screen around: main calls  render_frame(pixels, ...)  and
//  render_frame receives a  uint32_t *buf. A test can pass its own buffer instead.
//
//  Also: because the function writes through that address, it changes the CALLER's array
//  (lesson m5_1). There's no copy, ever. Use const int * when it only reads.
//
//  ---------------------------------------------------------------------------------
//  2. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    void f(uint32_t buf[64000]) { ... sizeof(buf) ... }
//        warning: sizeof on array function parameter will return size of 'uint32_t *'
//        (aka 'unsigned int *') instead of 'uint32_t[64000]' (aka 'unsigned int[64000]')
//        [-Wsizeof-array-argument]
//    (it's 8, the size of an address. clang warns you, because it's almost always a bug.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

// Sets the first n ints at dst to v. dst may be any array (or part of one).
static void fill(int *dst, int n, int v) {
    for (int i = 0; i < n; i++) {
        dst[i] = v;
    }
}

static void print_ints(const int *a, int n) {
    for (int i = 0; i < n; i++) {
        printf(i == 0 ? "%d" : " %d", a[i]);
    }
    printf("\n");
}

// TODO(you) warm-up 1: void show_size(int a[]): prints  in function: <sizeof(a)>
//                      Read clang's warning, which is the point of this warm-up.

// TODO(you) warm-up 2: int count_above(const int *a, int n, int limit): how many of the n
//                      ints are greater than limit.

int main(void) {
    // ---- Worked examples ----
    int a[6] = { 0 };
    fill(a, 6, 7);
    print_ints(a, 6);
    fill(a + 2, 3, 1);           // a + 2 is a pointer into the middle: fills a[2], a[3], a[4]
    print_ints(a, 6);
    printf("a == &a[0]: %s\n", a == &a[0] ? "yes" : "no");
    printf("elements in a: %zu\n", sizeof a / sizeof a[0]);   // works only where a is declared

    // ---- Your turn ----

    // TODO(you) warm-up 1: int ten[10];  print  in main: <sizeof ten>  then call show_size(ten)
    //   in main: 40
    //   in function: 8

    // TODO(you) warm-up 2: int v[4] = { 4, 9, 1, 7 };  print count_above(v, 4, 5)
    //   above 5: 2

    return 0;
}

// Expected output when you're done:
//   7 7 7 7 7 7
//   7 7 1 1 1 7
//   a == &a[0]: yes
//   elements in a: 6
//   in main: 40
//   in function: 8
//   above 5: 2
