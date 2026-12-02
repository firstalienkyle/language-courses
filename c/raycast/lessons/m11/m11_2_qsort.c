// =====================================================================================
//  LESSON M11.2: qsort and comparator functions
//  Run it:  make m11_2_qsort          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. ONE SORT FOR EVERY TYPE
//  ---------------------------------------------------------------------------------
//
//      Python                                  C (<stdlib.h>)
//      ------------------------------------    ------------------------------------
//      nums.sort()                             qsort(nums, n, sizeof nums[0], compare_ints);
//      scores.sort(key=lambda s: -s.points)    qsort(scores, n, sizeof scores[0], by_points_desc);
//
//  qsort knows nothing about your type: it gets a void * to the array, how many items, how
//  big one item is (lesson m11_1) and a COMPARATOR: a function (lesson m10_1) that, given
//  pointers to two items, returns
//      < 0  if the first should come first
//        0  if they're equal for sorting
//      > 0  if the second should come first
//
//      int compare_ints(const void *a, const void *b) {
//          int x = *(const int *)a;        // turn the void * back into what it really is
//          int y = *(const int *)b;
//          return (x > y) - (x < y);       // -1, 0 or 1
//      }
//
//  ---------------------------------------------------------------------------------
//  2. THE FLOAT TRAP
//  ---------------------------------------------------------------------------------
//
//      return (int)(fa - fb);         1.7 - 1.2 = 0.5, (int)0.5 = 0: "equal"! Wrong order.
//      if (fa < fb) return -1;        compare, don't subtract
//      if (fa > fb) return 1;
//      return 0;
//
//  ---------------------------------------------------------------------------------
//  3. SORTING POINTERS INSTEAD OF THE ITEMS
//  ---------------------------------------------------------------------------------
//
//  M11 sorts sprites by distance every frame. Moving whole Sprite structs is slower, and
//  the sprite array should keep its order. So sort an array of POINTERS to them:
//
//      Sprite *order[n];   order[i] = &sprites[i];
//      qsort(order, n, sizeof order[0], compare_sprites_far_first);
//
//  Now each item IS a pointer, so the comparator gets a pointer TO a pointer:
//      const Sprite *sa = *(const Sprite *const *)a;
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    a comparator with typed parameters  int cmp(const Score *a, const Score *b):
//        error: incompatible function pointer types passing 'int (const Score *, const Score *)'
//        to parameter of type 'int (* _Nonnull)(const void *, const void *)'
//        [-Wincompatible-function-pointer-types]
//    (int)(fa - fb) with floats                no message; the order is just wrong
//    sorting pointers but casting as if items:  *(const Score *)a  when a points at a
//        Score *: no message; you read the pointer's bytes as a Score (garbage names, and
//        AddressSanitizer may report a bad read)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    const char *name;
    int points;
} Score;

static int compare_ints(const void *a, const void *b) {
    int x = *(const int *)a, y = *(const int *)b;
    return (x > y) - (x < y);
}

static int by_points_desc(const void *a, const void *b) {
    const Score *sa = a, *sb = b;
    return (sa->points < sb->points) - (sa->points > sb->points);
}

static int by_name(const void *a, const void *b) {
    const char *na = *(const char *const *)a;      // the items are const char *
    const char *nb = *(const char *const *)b;
    return strcmp(na, nb);
}

// TODO(you) warm-up 1: int floats_desc(const void *a, const void *b): biggest float first,
//   by comparing (not subtracting).

// TODO(you) warm-up 2: int score_ptrs_desc(const void *a, const void *b): for an array of
//   Score *, most points first.

int main(void) {
    // ---- Worked examples ----
    int nums[5] = { 4, 1, 3, 5, 2 };
    qsort(nums, 5, sizeof nums[0], compare_ints);
    printf("%d %d %d %d %d\n", nums[0], nums[1], nums[2], nums[3], nums[4]);
    Score scores[3] = { { "ann", 7 }, { "bob", 2 }, { "cat", 9 } };
    qsort(scores, 3, sizeof scores[0], by_points_desc);
    printf("%s %s %s\n", scores[0].name, scores[1].name, scores[2].name);
    const char *names[3] = { "stone", "barrel", "brick" };
    qsort(names, 3, sizeof names[0], by_name);
    printf("%s %s %s\n", names[0], names[1], names[2]);

    // ---- Your turn ----

    // TODO(you) warm-up 1: float f[3] = { 3.5f, 1.25f, 2.0f }; sort with floats_desc:
    //   3.50 2.00 1.25

    // TODO(you) warm-up 2: Score team[3] = { { "ann", 7 }, { "bob", 2 }, { "cat", 9 } };
    //   Score *ptrs[3] pointing at team[0..2]. Sort ptrs (not team!) with score_ptrs_desc:
    //   sorted: cat 9, ann 7, bob 2
    //   array still: ann bob cat

    return 0;
}

// Expected output when you're done:
//   1 2 3 4 5
//   cat ann bob
//   barrel brick stone
//   3.50 2.00 1.25
//   sorted: cat 9, ann 7, bob 2
//   array still: ann bob cat
