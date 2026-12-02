// =====================================================================================
//  LESSON M4.3: the preprocessor: #define macros, #if, -D from outside, clang -E
//  Run it:  make m4_3_preprocessor                          (inside ~/Desktop/code/c/raycast)
//  and:     make m4_3_preprocessor EXTRA_CFLAGS=-DSHOW_STEPS=1
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE PREPROCESSOR ONLY EDITS TEXT
//  ---------------------------------------------------------------------------------
//
//  Every line starting with # is for the preprocessor, which runs BEFORE the compiler.
//  It knows nothing about C: no types, no variables, no functions. It pastes (#include),
//  replaces words (#define) and deletes lines (#if). The compiler gets the edited text.
//
//      your .c file  --preprocessor-->  one long C text  --compiler-->  .o file
//                    (#include, #define,                  (types, errors,
//                     #if, ...)                            machine code)
//
//  You can see the edited text yourself:   clang -E -Ilessons lessons/m4/m4_3_preprocessor.c
//  (It's long, because stdio.h is pasted in. Add | tail -n 30 to see only the end.)
//
//  ---------------------------------------------------------------------------------
//  2. MACROS THAT TAKE ARGUMENTS, and why they need so many parentheses
//  ---------------------------------------------------------------------------------
//
//      #define SQUARE(x) ((x) * (x))       NO space between SQUARE and (
//
//  SQUARE(1 + 2) becomes ((1 + 2) * (1 + 2)) = 9. The argument is pasted in AS TEXT, not
//  worked out first like a Python argument. Watch what happens without parentheses:
//
//      #define SQUARE_BAD(x) x * x
//      SQUARE_BAD(1 + 2)   ->   1 + 2 * 1 + 2   ->   1 + 2 + 2   =   5      (not 9!)
//
//  And around the WHOLE body, for when the macro sits inside a bigger sum:
//
//      #define DOUBLE_BAD(x) (x) + (x)
//      10 * DOUBLE_BAD(3)  ->   10 * (3) + (3)   =   33                     (not 60!)
//
//  So the rule, every time:  ( around each use of a parameter )  and  ( around it all ).
//
//  Also: the argument is pasted in once per use. SQUARE(i++) becomes ((i++) * (i++)), which
//  changes i twice (clang: warning: multiple unsequenced modifications to 'i'). Never pass
//  something with a side effect (++, a function call that prints) to a macro.
//
//      Python                                  C macro
//      ------------------------------------    ------------------------------------
//      def square(x): return x * x             #define SQUARE(x) ((x) * (x))
//        x is worked out FIRST, once             x is pasted as text, once per use
//        has a type at run time                  no types: works on int, float, ...
//
//  When to use a macro and when a function: for constants (PI) and tiny formulas that must
//  work on any number type (DEG_TO_RAD), a macro. For anything with a loop, an if, or
//  local variables: a normal function (or a static one in its .c file).
//
//  ---------------------------------------------------------------------------------
//  3. #if: KEEP OR DELETE CODE BEFORE COMPILING
//  ---------------------------------------------------------------------------------
//
//      #if SHOW_STEPS                    if SHOW_STEPS is a non-zero number: keep the lines
//          printf("step\n");             otherwise they are deleted; the compiler never
//      #endif                            sees them (they cost nothing in the program)
//
//      #ifdef NAME   / #ifndef NAME      "is NAME defined (at all)?" / "... not defined?"
//      #else                             the other branch
//
//  The usual way to give such a switch a DEFAULT that can be changed from outside:
//
//      #ifndef SHOW_STEPS                "if nobody set SHOW_STEPS ..."
//      #define SHOW_STEPS 0              "... it's 0 (off)"
//      #endif
//
//  From outside, -D defines a name as if you had written a #define at the very top:
//
//      clang -DSHOW_STEPS=1 ...                       by hand
//      make m4_3_preprocessor EXTRA_CFLAGS=-DSHOW_STEPS=1     through our Makefile
//
//  In M4 you'll use this in render.c: a grid over the map, only when you build with
//  EXTRA_CFLAGS=-DSHOW_GRID=1.
//
//  Python has no such thing: an "if DEBUG:" in Python is still in the program and runs at
//  run time. #if decides at BUILD time.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                clang says
//    -------------------------------------    -------------------------------------------
//    #define SQUARE (x) ((x) * (x))           error: use of undeclared identifier 'x'
//    (a space before the parenthesis)         note: expanded from macro 'SQUARE'
//                 (with the space, SQUARE is a plain word that becomes "(x) ((x) * (x))";
//                  x means nothing where you used it.)
//
//    #define LIMIT 10;                        error: unexpected ';' before ')'
//    if (x < LIMIT) ...                       note: expanded from macro 'LIMIT'
//                 (the ; is pasted too: "if (x < 10;)". The error points at the USE, and
//                  the note points at the #define: when an error makes no sense, look for a
//                  "note: expanded from macro" line.)
//
//    #if 1 ... with no #endif                 error: unterminated conditional directive
//
//    SQUARE(i++)                              warning: multiple unsequenced modifications
//                                             to 'i' [-Wunsequenced]
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

#define SQUARE_BAD(x) x * x
#define SQUARE(x) ((x) * (x))
#define MIN(a, b) ((a) < (b) ? (a) : (b))

#ifndef SHOW_STEPS
#define SHOW_STEPS 0
#endif

// TODO(you) warm-up 1: write  #define CUBE(x)  here, so that CUBE(1 + 1) is 8 and
//                      100 / CUBE(2) is 12 (integer division). Parentheses!

// TODO(you) warm-up 2: below SHOW_STEPS above, give VERBOSE the same kind of default (0).

int main(void) {
    // ---- Worked examples ----
    printf("SQUARE_BAD(1 + 2) = %d\n", SQUARE_BAD(1 + 2));
    printf("SQUARE(1 + 2) = %d\n", SQUARE(1 + 2));
    printf("MIN(7, 3) = %d\n", MIN(7, 3));
    printf("SQUARE(1.5f) = %.2f\n", SQUARE(1.5f));     // works for floats too: no types

#if SHOW_STEPS
    printf("(this line exists only when built with -DSHOW_STEPS=1)\n");
#endif

    // ---- Your turn ----

    // TODO(you) warm-up 1: print   CUBE(1 + 1) = 8   and   100 / CUBE(2) = 12

    // TODO(you) warm-up 2: an #if VERBOSE block that prints   verbose: on
    //   make m4_3_preprocessor                              -> no "verbose" line
    //   make m4_3_preprocessor EXTRA_CFLAGS=-DVERBOSE=1     -> verbose: on

    // TODO(you) warm-up 3: run
    //       clang -E -Ilessons lessons/m4/m4_3_preprocessor.c | tail -n 25
    //   find the printf of warm-up 1 and write here, as a comment, what CUBE(1 + 1) became:
    //   CUBE(1 + 1) became:

    return 0;
}

// Expected output when you're done (plain make m4_3_preprocessor):
//   SQUARE_BAD(1 + 2) = 5
//   SQUARE(1 + 2) = 9
//   MIN(7, 3) = 3
//   SQUARE(1.5f) = 2.25
//   CUBE(1 + 1) = 8
//   100 / CUBE(2) = 12
// With EXTRA_CFLAGS=-DVERBOSE=1 there's one more line at the end:  verbose: on
// With EXTRA_CFLAGS=-DSHOW_STEPS=1 the "(this line exists ...)" line appears after SQUARE(1.5f).
