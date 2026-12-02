// =====================================================================================
//  LESSON M8.3: the heap: malloc, calloc, realloc, free, and the bugs ASan catches
//  Run it:  make m8_3_heap          (inside ~/Desktop/code/c/raycast)
//  Leaks:   make leaks-m8_3_heap
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. STACK vs HEAP
//  ---------------------------------------------------------------------------------
//
//      STACK: local variables. Created when the function starts, gone when it returns.
//             Fast, automatic, but the SIZE must be known when you write the code
//             (Tile tiles[12][20]) and it's small (about 8 MB on macOS).
//      HEAP:  memory you ask for while the program runs, of any size, that lives until
//             YOU free it. The size can come from a file: a map 37 x 9 that you only learn
//             about when you read it.
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      lst = [0] * n                           int *a = malloc(n * sizeof *a);
//      (the garbage collector frees it         if (a == NULL) { ...out of memory... }
//       when nothing uses it any more)         ...
//                                              free(a);     YOU free it, exactly once
//
//  ---------------------------------------------------------------------------------
//  2. THE FOUR FUNCTIONS (<stdlib.h>)
//  ---------------------------------------------------------------------------------
//
//      malloc(bytes)          a block of that many bytes, NOT cleared (old junk inside)
//      calloc(count, size)    count * size bytes, all set to 0
//      realloc(p, bytes)      make p's block bigger (or smaller); may MOVE it: use the
//                             returned pointer. realloc(NULL, n) works like malloc(n).
//      free(p)                give it back. free(NULL) is allowed and does nothing.
//
//  sizeof *a means "the size of what a points at": the size is right even if you later
//  change a's type. Always multiply: malloc(n * sizeof *a), not malloc(n).
//
//  The SAFE realloc pattern (realloc returns NULL if it fails, and then the OLD block is
//  still yours; writing  a = realloc(a, ...)  would lose it):
//
//      int *grown = realloc(a, new_count * sizeof *grown);
//      if (grown == NULL) { ...error; a is still valid... }
//      a = grown;
//
//  After free(p), set p = NULL: a second free(p) is then harmless, and using p crashes
//  clearly instead of reading freed memory.
//
//  ---------------------------------------------------------------------------------
//  3. A GROWABLE ARRAY (Python's list.append, by hand)
//  ---------------------------------------------------------------------------------
//
//  Keep three things: the pointer, how many items are used, how many fit (capacity).
//  When it's full, DOUBLE the capacity with realloc. Doubling means few reallocs: 2, 4, 8,
//  16, ... In M8 your map grows the same way, one row at a time.
//
//  ---------------------------------------------------------------------------------
//  4. THE HEAP BUGS AND THEIR EXACT REPORTS (try them with DEMO 1 ... 4 below)
//  ---------------------------------------------------------------------------------
//
//    DEMO 1: writing one past the end of a malloc'ed block
//        ERROR: AddressSanitizer: heap-buffer-overflow on address 0x6020000000e0 ...
//        SUMMARY: AddressSanitizer: heap-buffer-overflow m8_3_heap.c:NN in demo
//    DEMO 2: using memory after free
//        ERROR: AddressSanitizer: heap-use-after-free on address 0x6020000000d0 ...
//    DEMO 3: freeing twice
//        ERROR: AddressSanitizer: attempting double-free on 0x6020000000d0 in thread T0:
//    DEMO 4: freeing something that wasn't malloc'ed (a local array)
//        warning: attempt to call free on non-heap object 'a' [-Wfree-nonheap-object]
//        ERROR: AddressSanitizer: attempting free on address which was not malloc()-ed
//    a LEAK (forgetting free): no error while running. make leaks-m8_3_heap shows it:
//        Process 12345: 3 leaks for 240 total leaked bytes.
//    (Python can't have these bugs: the garbage collector owns all memory.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <stdlib.h>

#define DEMO 0      // 0 = no demo. Try 1, 2, 3, 4 one at a time, then set it back.

typedef struct {
    int *items;
    int count;
    int capacity;
} IntList;

// Appends v, doubling the capacity when full. Returns 0 on success, -1 if out of memory.
static int list_push(IntList *list, int v) {
    if (list->count == list->capacity) {
        int new_capacity = list->capacity == 0 ? 2 : list->capacity * 2;
        int *grown = realloc(list->items, (size_t)new_capacity * sizeof *grown);
        if (grown == NULL) {
            return -1;                  // list->items is still valid
        }
        printf("capacity %d -> %d\n", list->capacity, new_capacity);
        list->items = grown;
        list->capacity = new_capacity;
    }
    list->items[list->count] = v;
    list->count++;
    return 0;
}

static void list_free(IntList *list) {
    free(list->items);
    list->items = NULL;
    list->count = 0;
    list->capacity = 0;
}

// Builds a list of 10 items, returns its last item, and frees the list.
static int build_and_forget(void) {
    IntList list = { NULL, 0, 0 };
    for (int i = 0; i < 10; i++) {
        if (list_push(&list, i * i) != 0) {
            list_free(&list);
            return -1;
        }
    }
    int last = list.items[list.count - 1];
    list_free(&list);                   // warm-up 3: comment this line out for a moment
    return last;
}

static void demo(void) {
#if DEMO == 1
    int *p = malloc(4 * sizeof *p);
    p[4] = 1;
    free(p);
#elif DEMO == 2
    int *p = malloc(4 * sizeof *p);
    p[0] = 1;
    free(p);
    printf("%d\n", p[0]);
#elif DEMO == 3
    int *p = malloc(4 * sizeof *p);
    free(p);
    free(p);
#elif DEMO == 4
    int a[4];
    free(a);
#endif
}

int main(void) {
    // ---- Worked examples ----
    demo();
    IntList list = { NULL, 0, 0 };
    for (int i = 1; i <= 5; i++) {
        list_push(&list, i * 10);
    }
    printf("%d items, last %d\n", list.count, list.items[list.count - 1]);
    list_free(&list);
    for (int round = 0; round < 3; round++) {
        printf("last item: %d\n", build_and_forget());
    }

    // ---- Your turn ----

    // TODO(you) warm-up 1: malloc an array of 10 ints (check for NULL!), fill it with the
    //   squares 0, 1, 4, ... 81, print them on one line, free it:
    //   0 1 4 9 16 25 36 49 64 81

    // TODO(you) warm-up 2: WITHOUT IntList: your own int pointer, count and capacity
    //   (starting at 2), and the safe realloc pattern of section 2. Push the numbers 1 ... 10.
    //   Print the capacity each time it changes, on one line, then free:
    //   capacities: 2 4 8 16

    // TODO(you) warm-up 3: in build_and_forget, comment out list_free(&list). Then run
    //       make leaks-m8_3_heap
    //   and read the report (how many leaks? how many bytes? which function malloc'ed them?).
    //   Put the line back and run it again:   0 leaks for 0 total leaked bytes.

    return 0;
}

// Expected output when you're done:
//   capacity 0 -> 2
//   capacity 2 -> 4
//   capacity 4 -> 8
//   5 items, last 50
//   (then, three times: capacity 0 -> 2 / 2 -> 4 / 4 -> 8 / 8 -> 16 and  last item: 81)
//   0 1 4 9 16 25 36 49 64 81
//   capacities: 2 4 8 16
