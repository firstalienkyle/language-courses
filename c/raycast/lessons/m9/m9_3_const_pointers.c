// =====================================================================================
//  LESSON M9.3: const and pointers: which part is read-only?
//  Run it:  make m9_3_const_pointers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. READ THE DECLARATION FROM RIGHT TO LEFT
//  ---------------------------------------------------------------------------------
//
//      const int *p            p is a pointer to an int that is const
//                              -> you can't change the int THROUGH p (*p = 5 is an error)
//                              -> p itself may point somewhere else (p = &other is fine)
//      int *const p = &a;      p is a const pointer to an int
//                              -> p always points at a (p = &b is an error)
//                              -> the int can change (*p = 5 is fine)
//      const int *const p      both: neither p nor *p can change
//
//  (const int *p and int const *p mean the same thing. What counts is which side of the *
//   the const is on.)
//
//  ---------------------------------------------------------------------------------
//  2. WHY YOU SEE IT EVERYWHERE
//  ---------------------------------------------------------------------------------
//
//  In a parameter, const T * is a promise to the caller: "I only read what you give me".
//  You've written it since M5 (const Map *map). M9 adds two more:
//
//      const Texture *textures_find(...)     the caller may look at the texture it gets
//                                            back, but not change it
//      const char *const names[]             an array of pointers that can't be changed,
//                                            each pointing at text that can't be changed:
//                                            the list of texture names in main.c
//
//  A string literal like "brick" lives in read-only memory, so a pointer to it should be
//  const char *.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    const int *p = &score;  *p = 5;          error: read-only variable is not assignable
//    int *const p = &a;  p = &b;              error: cannot assign to variable 'p' with
//                                             const-qualified type 'int *const'
//    passing a const Texture * to a function that takes Texture *:
//        warning: passing 'const Texture *' to parameter of type 'Texture *' discards
//        qualifiers [-Wincompatible-pointer-types-discards-qualifiers]
//    (the function COULD change it, which would break the promise. Make the parameter const
//     if the function only reads.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

typedef struct {
    int width;
} Texture;

static int texture_area(const Texture *t) {      // only reads: const
    return t->width * t->width;
}

int main(void) {
    // ---- Worked examples ----
    int a = 1, b = 2;

    const int *read_only = &a;        // can't write through it ...
    read_only = &b;                   // ... but it can move
    // *read_only = 5;                // error: read-only variable is not assignable
    printf("read_only points at %d\n", *read_only);

    int *const fixed = &a;            // can't move ...
    *fixed = 10;                      // ... but can write
    // fixed = &b;                    // error: cannot assign to variable 'fixed' with
    //                                //        const-qualified type 'int *const'
    printf("a is now %d\n", a);

    const int *const both = &b;
    // both = &a;  *both = 3;         // both are errors
    printf("both points at %d\n", *both);

    const char *const greetings[] = { "hello", "hola" };
    // greetings[0] = "hi";           // error: cannot assign to variable ... with const-qualified type
    printf("%s %s\n", greetings[0], greetings[1]);

    Texture t = { 8 };
    printf("area %d\n", texture_area(&t));

    // ---- Your turn ----
    // For each: write the declaration from the English, print the value, then uncomment the
    // illegal line under it once, read the message, and comment it out again.

    // TODO(you) warm-up 1: int score = 7;  a pointer `view` through which score CAN'T be changed.
    //   print   view: 7
    //   illegal line:   *view = 8;

    // TODO(you) warm-up 2: int best = 9;  a pointer `always_best` that always points at best.
    //   set best to 11 THROUGH it and print   best: 11
    //   illegal line:   always_best = &score;

    // TODO(you) warm-up 3: an array `walls` of three texture names that can't be changed in
    //   any way: "brick", "stone", "wood". Print them on one line:
    //   brick stone wood
    //   illegal line:   walls[1] = "glass";

    return 0;
}

// Expected output when you're done:
//   read_only points at 2
//   a is now 10
//   both points at 2
//   hello hola
//   area 64
//   view: 7
//   best: 11
//   brick stone wood
