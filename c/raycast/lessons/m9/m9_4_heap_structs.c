// =====================================================================================
//  LESSON M9.4: a heap array of structs that own heap memory themselves
//  Run it:  make m9_4_heap_structs          (inside ~/Desktop/code/c/raycast)
//  Leaks:   make leaks-m9_4_heap_structs
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. MANY STRUCTS IN ONE BLOCK
//  ---------------------------------------------------------------------------------
//
//      Item *items = calloc(n, sizeof *items);      n structs side by side, all zeroed
//      items[i].count = 3;                          a normal array from here on
//
//  M9's TextureSet is exactly this: a Texture *items array of count textures.
//
//  ---------------------------------------------------------------------------------
//  2. STRUCTS THAT OWN MEMORY: free the INSIDE first
//  ---------------------------------------------------------------------------------
//
//      items ---> +----------------------+----------------------+
//                 | Item 0               | Item 1               |
//                 |  name "apple"        |  name "pear"         |
//                 |  history ----+       |  history ----+       |
//                 +--------------|-------+--------------|-------+
//                                v                      v
//                          [ 3, 5, 2 ]             [ 7, 1 ]        (separate heap blocks)
//
//  Free order: each items[i].history first, THEN items. Free items first and you've lost
//  the only pointers to the history blocks: they leak (and reading items[i] after free is a
//  use-after-free). A texture is the same: each Texture owns its pixels.
//
//  ---------------------------------------------------------------------------------
//  3. ALL OR NOTHING
//  ---------------------------------------------------------------------------------
//
//  Loading 3 textures and the 3rd fails? Free the 2 already loaded, free the array, and
//  report failure with an EMPTY set. The caller then never has a half-loaded set to worry
//  about. (Free the ones already loaded: for (int j = 0; j < i; j++).)
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    free(items) before the histories         no message while running; make leaks-...
//                                             lists the history blocks as leaks
//    free(items[i])  (a struct, not a pointer) error: passing 'Item' to parameter of
//                                             incompatible type 'void *'
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    char name[12];
    int *history;      // count ints on the heap, owned by this item
    int count;
} Item;

typedef struct {
    Item *items;
    int count;
} Inventory;

// Gives *item a name and a copy of values. Returns 0, or -1 if out of memory.
static int item_init(Item *item, const char *name, const int *values, int n) {
    strncpy(item->name, name, sizeof item->name - 1);
    item->name[sizeof item->name - 1] = '\0';
    item->history = malloc((size_t)n * sizeof *item->history);
    if (item->history == NULL) return -1;
    memcpy(item->history, values, (size_t)n * sizeof *item->history);
    item->count = n;
    return 0;
}

// TODO(you) warm-up: void inventory_free(Inventory *inv): frees every item's history, then
//   the items array, and leaves inv empty (items NULL, count 0).

int main(void) {
    // ---- Worked example ----
    Inventory inv = { NULL, 0 };
    inv.items = calloc(2, sizeof *inv.items);
    if (inv.items == NULL) return 1;
    const int apple[3] = { 3, 5, 2 };
    const int pear[2] = { 7, 1 };
    if (item_init(&inv.items[0], "apple", apple, 3) == 0) inv.count = 1;
    if (item_init(&inv.items[1], "pear", pear, 2) == 0) inv.count = 2;
    for (int i = 0; i < inv.count; i++) {
        printf("%s: %d entries, first %d\n", inv.items[i].name, inv.items[i].count, inv.items[i].history[0]);
    }

    // ---- Your turn ----
    // TODO(you) warm-up:
    //   1. make the inventory hold THREE items (calloc 3) and add "plum" with history { 4 }
    //   2. print   3 items
    //   3. call your inventory_free(&inv) at the end
    //   4. make leaks-m9_4_heap_structs   ->   0 leaks for 0 total leaked bytes.
    //   5. experiment: make inventory_free free ONLY the items array (skip the histories).
    //      make leaks-m9_4_heap_structs now reports the history blocks, e.g.
    //          Process 12345: 3 leaks for ... total leaked bytes.   (one per history block)
    //      Put the histories back.
    //   (Memory that something still points at when the program ends isn't counted as a
    //    leak, which is why the worked example alone reports 0: inv still points at it.)

    return 0;
}

// Expected output when you're done:
//   apple: 3 entries, first 3
//   pear: 2 entries, first 7
//   plum: 1 entries, first 4
//   3 items
