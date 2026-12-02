// =====================================================================================
//  LESSON M11.1: void *: a pointer to "anything"
//  Run it:  make m11_1_void_pointers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. WHAT void * IS FOR
//  ---------------------------------------------------------------------------------
//
//  An int * points at an int, a Map * at a Map. A void * points at bytes of an UNKNOWN type.
//  You've used it without noticing: malloc returns void *, free takes void *, memcpy takes
//  two. That's how ONE malloc works for ints, Maps and Textures alike.
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      any variable can hold any object        void *p = &x;     any pointer converts to
//                                              int *ip = p;      void * and back, no cast
//
//  What you can NOT do with a void *: follow it (*p: how many bytes? which type?) or do
//  arithmetic on it (p + 4: 4 of what?). First convert it to a typed pointer. To move by
//  bytes, use unsigned char *:   unsigned char *bytes = p;  bytes + 4   is 4 bytes further.
//
//  ---------------------------------------------------------------------------------
//  2. GENERIC FUNCTIONS: the caller says how big an item is
//  ---------------------------------------------------------------------------------
//
//      void generic_swap(void *a, void *b, size_t size)    swaps size bytes
//      void *array_grow(void *items, int *capacity, size_t item_size)     (M11, yours)
//
//  The function never knows the type; it only moves bytes. The caller passes sizeof. That's
//  exactly how qsort sorts any array (lesson m11_2).
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    *p  with void *p                         warning: ISO C does not allow indirection on
//                                             operand of type 'void *' [-Wvoid-ptr-dereference]
//    p + 4  with void *p                      warning: arithmetic on a pointer to void is a
//                                             GNU extension [-Wgnu-pointer-arith]
//    generic_swap(&a, &b, sizeof(int)) on two doubles: no message. Only the first 4 of the
//                                             8 bytes swap: you get two broken numbers.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int x, y;
} Point;

// Swaps size bytes between a and b (they must not overlap).
static void generic_swap(void *a, void *b, size_t size) {
    unsigned char tmp[64];
    if (size > sizeof tmp) return;
    memcpy(tmp, a, size);
    memcpy(a, b, size);
    memcpy(b, tmp, size);
}

// Prints the n bytes at p in hex.
static void print_bytes(const void *p, size_t n) {
    const unsigned char *bytes = p;           // void * -> unsigned char *: now we can index
    for (size_t i = 0; i < n; i++) {
        printf("%02X ", bytes[i]);
    }
    printf("\n");
}

// TODO(you) warm-up 2: void *grow_demo(void *items, int *cap, size_t size): like M11's
//   array_grow but TRIPLING (3 if *cap is 0): realloc to the new capacity * size; on success
//   update *cap and return the new block; on failure return NULL and leave *cap alone.

int main(void) {
    // ---- Worked examples ----
    int i1 = 1, i2 = 2;
    generic_swap(&i1, &i2, sizeof i1);
    printf("ints: %d %d\n", i1, i2);
    Point p1 = { 1, 2 }, p2 = { 30, 40 };
    generic_swap(&p1, &p2, sizeof p1);
    printf("points: (%d, %d) (%d, %d)\n", p1.x, p1.y, p2.x, p2.y);
    print_bytes(&i1, sizeof i1);

    // ---- Your turn ----

    // TODO(you) warm-up 1: double d1 = 1.25, d2 = 2.5; swap them with generic_swap and print
    //   with %.2f:   2.50 1.25
    //   Then try sizeof(int) instead of sizeof d1 once: what do you get? Put it back.

    // TODO(you) warm-up 2: char *letters = NULL; int cap = 0;  grow it twice with grow_demo
    //   (check for NULL each time), then print   capacity 9   and free it.
    //   (3, then 9. To keep the old block when grow_demo fails, use the safe pattern: grow into
    //    a temporary pointer first, as in lesson m8_3.)

    return 0;
}

// Expected output when you're done:
//   ints: 2 1
//   points: (30, 40) (1, 2)
//   02 00 00 00
//   2.50 1.25
//   capacity 9
