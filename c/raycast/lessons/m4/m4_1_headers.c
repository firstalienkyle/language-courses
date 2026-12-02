// =====================================================================================
//  LESSON M4.1: header files, include guards, declarations vs definitions
//  Run it:  make m4_1_headers          (inside ~/Desktop/code/c/raycast)
//  Uses:    lessons/m4/x4_shapes.h, lessons/m4/x4_noguard.h (open them side by side)
// =====================================================================================
//
//  Since M2 you've written game.h and #included draw.h, copying the shape without the
//  full story. This lesson is the full story, because in M4 you write FIVE headers.
//
//  ---------------------------------------------------------------------------------
//  1. #include PASTES A FILE IN. That's all it does.
//  ---------------------------------------------------------------------------------
//
//  Before the compiler sees your .c file, the PREPROCESSOR runs. When it meets
//
//      #include "x4_shapes.h"
//
//  it replaces that line with the whole text of x4_shapes.h. The compiler never sees
//  the #include line, only the pasted text. (Lesson m4_3 shows you the pasted result.)
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      import shapes                           #include "x4_shapes.h"
//        runs shapes.py ONCE, remembers it,      pastes the text in, EVERY time you
//        a second import does nothing            write it. C has no memory of it.
//        shapes.rect_area(r)                     rect_area(r)   (no "shapes." prefix:
//                                                all names live in one big namespace)
//
//  "..." vs <...>:
//      #include "x4_shapes.h"    YOUR file: look next to this .c file first, then in the
//                                folders given with -I (the Makefile says -Ilessons)
//      #include <stdio.h>        a SYSTEM file: only look in the system folders
//
//  ---------------------------------------------------------------------------------
//  2. THE PROBLEM: pasted twice = defined twice. THE FIX: an include guard
//  ---------------------------------------------------------------------------------
//
//  A typedef or a struct may only be defined ONCE per .c file. But headers include other
//  headers: map.h will include vec2.h, player.h will include vec2.h too, and main.c
//  includes both map.h and player.h. So vec2.h is pasted into main.c twice, and Vec2 would
//  be defined twice. The fix is three lines, the same in every header:
//
//      #ifndef X4_SHAPES_H     "if the name X4_SHAPES_H is NOT defined yet ..."
//      #define X4_SHAPES_H     "... define it now (as nothing, just a marker) ..."
//      ... the header ...
//      #endif                  "... end of the if"
//
//  First paste: X4_SHAPES_H isn't defined, so everything is kept and X4_SHAPES_H becomes
//  defined. Second paste: X4_SHAPES_H IS defined, so the preprocessor skips to #endif and
//  the second copy is empty.
//
//  The guard name: by habit the file name in capitals with . -> _ (map.h -> MAP_H). It must
//  be a name used NOWHERE else in the program, because the preprocessor has only one set of
//  names for the whole .c file. (Remember that when you write map.h in M4: you already have
//  a #define called MAP_H, the map height. The guide tells you what to do.)
//
//  ---------------------------------------------------------------------------------
//  3. DECLARATION (a promise) vs DEFINITION (the thing itself)
//  ---------------------------------------------------------------------------------
//
//      int rect_area(Rect r);                     DECLARATION: "a function with this name,
//                                                 these parameters and this return type
//                                                 exists somewhere". Ends in ;  no body.
//      int rect_area(Rect r) { return r.w * r.h; }  DEFINITION: the body. Exactly ONE in the
//                                                 whole program.
//
//  You may DECLARE as often as you like (every file that calls rect_area needs to see it),
//  but DEFINE only once. That is the whole reason headers exist:
//
//      x4_shapes.h    declarations: the promise, included by everyone who calls rect_area
//      a .c file      the definition: written once
//
//  ---------------------------------------------------------------------------------
//  4. WHAT GOES IN A HEADER, AND WHAT DOESN'T
//  ---------------------------------------------------------------------------------
//
//      YES in a header                           NO, these go in the .c file
//      ---------------------------------------   ---------------------------------------
//      typedef struct { ... } Rect;              function bodies { ... }
//      typedef enum { ... } Tile;                variables:  int total = 0;   Map map;
//      #define MAP_W 20                          helpers only the .c file itself uses
//      int rect_area(Rect r);    (prototypes)    #defines only the .c file uses
//      extern Map map;           (lesson m4_2)
//      #include of headers it NEEDS (vec2.h if a struct here contains a Vec2)
//
//  Rule of thumb: a header holds exactly what ANOTHER file needs in order to CALL the
//  module, and nothing more. Everything else stays private in the .c file.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                clang says
//    -------------------------------------    -------------------------------------------
//    a header with no guard, included twice   ./x4_noguard.h:7:3: error: typedef
//                                             redefinition with different types
//                                             ('struct Circle' vs 'struct Circle')
//                                             note: './x4_noguard.h' included multiple
//                                             times, additional include site here
//                 (two identical-looking types are "different": each paste makes a NEW
//                  struct. The note tells you the real cause: included twice.)
//
//    #include "x4_shape.h"   (typo)           fatal error: 'x4_shape.h' file not found
//                 ("fatal": clang stops at once. Check the spelling and the folder.)
//
//    the header says   int rect_area(Rect r);
//    the .c file says  long rect_area(Rect r) { ... }
//                                             error: conflicting types for 'rect_area'
//                                             note: previous declaration is here
//                 (the promise and the definition must match exactly: return type,
//                  parameter types and their number. This is WHY the .c file includes its
//                  own header: the compiler then checks the two against each other.)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include "x4_shapes.h"
#include "x4_shapes.h"     // pasted a SECOND time on purpose: the guard makes it harmless

// TODO(you) warm-up 1: remove the // in front of these two lines, run make m4_1_headers and
//                      read the error (section 5). Then give x4_noguard.h an include guard
//                      (copy the three lines of x4_shapes.h, with the name X4_NOGUARD_H),
//                      run again: it builds. Leave both lines switched on.
// #include "x4_noguard.h"
// #include "x4_noguard.h"

// The DEFINITION of rect_area. Its declaration (the promise) is in x4_shapes.h.
int rect_area(Rect r) {
    return r.w * r.h;
}

// TODO(you) warm-up 2: the perimeter is 2 * (w + h).
//   a) in x4_shapes.h, below rect_area, add the DECLARATION:  int rect_perimeter(Rect r);
//   b) here, add its DEFINITION (with a body)
//   c) in main, print it for box:  perimeter: 14
//   Then, as an experiment, change the definition's return type to  long  and read the
//   "conflicting types" error. Change it back.

int main(void) {
    // ---- Worked example ----
    Rect box = { 3, 4 };
    printf("area: %d\n", rect_area(box));

    // ---- Your turn ----
    // warm-up 1 needs nothing here. If x4_noguard.h is included, this line works:
    //     Circle c = { 5 };  printf("radius: %d\n", c.radius);
    // Add it once your guard works.

    return 0;
}

// Expected output when you're done:
//   area: 12
//   perimeter: 14
//   radius: 5
