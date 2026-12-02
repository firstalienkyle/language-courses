// =====================================================================================
//  LESSON A2.3: symbols: what the linker sees (.global, local labels, nm)
//  Run it:  make a2_3_symbols          (driver: lessons/a2/x_a2_3_symbols.c; it also prints nm)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. AN OBJECT FILE = MACHINE CODE + A TABLE OF NAMES
//  ---------------------------------------------------------------------------------
//
//  The C course (M4) showed this from the C side. Same here: every label you write may become
//  a SYMBOL in the .o file's table, and the linker joins the files by matching names.
//
//      nm letter    meaning                                  how you get it
//      ---------    --------------------------------------   ------------------------------
//      T            code, visible to other files             a label + .global _name
//      t            code, private to this file               a label without .global
//      D / d        data (visible / private)                 a label in .data
//      U            undefined: "someone else provides it"    you bl to a name not defined here
//      (absent)     assembler-local: never in the table      a label starting with L (Lloop)
//
//  Use L labels for loops and jump targets: they don't clutter the table, and two files can
//  both have Lloop without any clash. (The assembler also adds its own ltmp0, ltmp1 ...
//  markers for sections: ignore those.)
//
//  ---------------------------------------------------------------------------------
//  2. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    C calls helper, but helper has no .global:
//        Undefined symbols for architecture arm64:
//          "_helper", referenced from:
//              _main in x_a2_3_symbols.o
//        ld: symbol(s) not found for architecture arm64
//    the same .global name in two files:
//        duplicate symbol '_visible' in:
//            /Users/.../.build/lesson/a2_3_symbols.o       (full paths)
//            /Users/.../.build/lesson/x_a2_3_symbols.o
//        ld: 1 duplicate symbols
//    .global visible   (no _)               C's visible is _visible on macOS:
//        Undefined symbols ... "_visible", referenced from:
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .text

// long visible(long n) = 2 * helper(n): C can call this one.
        .global _visible
        .p2align 2
_visible:
        stp     x29, x30, [sp, #-16]!
        mov     x29, sp
        bl      helper                  // a local call: fine inside this file
        lsl     x0, x0, #1
        ldp     x29, x30, [sp], #16
        ret

// helper(n) = 1 + 2 + ... + n. No .global: private to this file (nm shows "t helper").
        .p2align 2
helper:
        mov     x9, #0
loop:   cbz     x0, done                // TODO(you) warm-up 2: rename loop and done to Lloop
        add     x9, x9, x0              // and Ldone, rebuild, and watch them disappear from nm.
        sub     x0, x0, #1
        b       loop
done:   mov     x0, x9
        ret

// =====================================================================================
//  THE WARM-UPS
//
//  TODO(you) warm-up 1: in x_a2_3_symbols.c, remove the // in front of the helper lines.
//    Read the "Undefined symbols" error. Then make helper callable from C: rename it _helper
//    everywhere in THIS file and add  .global _helper.  nm now shows "T _helper".
//  TODO(you) warm-up 2: see the comment in helper.
//  TODO(you) warm-up 3: in x_a2_3_symbols.c, remove the // in front of the C version of
//    visible. Read the "duplicate symbol" error. Put the // back.
//
//  EXPECTED OUTPUT (the program, then the nm listing make prints after it)
//
//   visible(4) = 20
//   (after warm-up 1 also:  helper(4) = 10)
//
//   nm .build/lesson/a2_3_symbols.o
//   0000000000000000 T _visible
//   ...              t done            (gone after warm-up 2)
//   ...              t helper          (T _helper after warm-up 1)
//   ...              t loop            (gone after warm-up 2)
//   ...              t ltmp0           (ltmp0, ltmp1: the assembler's own section
//   ...              s ltmp1            markers: ignore them)
// =====================================================================================
