// =====================================================================================
//  LESSON M4.2: how the linker joins .o files; extern and static
//  Run it:  make m4_2_linking          (inside ~/Desktop/code/c/raycast)
//  Uses:    lessons/m4/x4_counter.h and x4_counter.c (the Makefile builds that file
//           together with this one: see LESSON_EXTRA_m4_2_linking in the Makefile)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. TWO STAGES: compile each file ALONE, then link them together
//  ---------------------------------------------------------------------------------
//
//  clang compiles every .c file on its own, without looking at the others, into a .o
//  file ("object file") of machine code. Each .o carries two lists of names:
//
//      DEFINES  the functions and variables whose bodies/storage are in this file
//      NEEDS    names this file uses but that are defined somewhere else
//
//  The LINKER then puts all the .o files together and connects every NEED to a DEFINE:
//
//      m4_2_linking.o                         x4_counter.o
//      +-------------------------------+      +-------------------------------+
//      | DEFINES  main                 |      | DEFINES  counter_add          |
//      | NEEDS    counter_add  ------------->  |          counter_total        |
//      |          counter_total ----------->  |          clamp_add            |
//      |          printf  --+          |      | NEEDS    (nothing)            |
//      +--------------------|----------+      +-------------------------------+
//                           +-----> the C library (always linked in for you)
//
//  This is why m4_2_linking.c can call counter_add: x4_counter.h promised it exists
//  (a declaration), so the COMPILER is happy; x4_counter.o defines it, so the LINKER is
//  happy. Two different tools, two different kinds of error:
//
//      error: ... (with a file:line)          from the COMPILER: one .c file is wrong
//      Undefined symbols / duplicate symbol    from the LINKER: the files don't fit together
//      (no line number, ends in "ld: ...")
//
//  ---------------------------------------------------------------------------------
//  2. extern: a variable that lives in another file
//  ---------------------------------------------------------------------------------
//
//      int counter_total = 0;           DEFINITION: creates the variable (in ONE .c file)
//      extern int counter_total;        DECLARATION: "it exists, in some other file"
//                                       (goes in the header; makes no variable)
//
//      Python: module-level  total = 0  in counter.py, then  counter.total  elsewhere.
//      C: no "counter." prefix; the extern line is the promise, the linker finds the box.
//
//  The rule for globals: DEFINE in exactly one .c file, declare extern in its header.
//  You already met one: draw.h says  extern uint32_t pixels[...];  and draw.c defines it.
//
//  ---------------------------------------------------------------------------------
//  3. static (outside a function): PRIVATE to this file
//  ---------------------------------------------------------------------------------
//
//      static int clamp_add(int a, int b) { ... }     only this .c file can call it
//      static int calls = 0;                          only this .c file can see it
//
//  The name is left out of the .o file's DEFINES list for the outside world, so no other
//  file can link to it, and another file may use the same name for its own helper with no
//  clash. Python's leading underscore (_clamp_add) is only a polite request; C's static
//  is enforced by the linker.
//
//  (M2's  static  INSIDE a function was a different job: a local variable that keeps its
//  value between calls. Same word, two meanings. Outside a function it means "private".)
//
//  ---------------------------------------------------------------------------------
//  4. LOOKING INSIDE: nm lists the names in a .o file or program
//  ---------------------------------------------------------------------------------
//
//  After make m4_2_linking, run:   nm .build/m4_2_linking | grep -E "counter|clamp"
//
//      0000000100008090 s ___asan_binder_counter_total   (ignore the ___asan lines: the
//      0000000100008040 s ___asan_global_counter_total    sanitizer's own bookkeeping)
//      0000000100000940 T _clamp_add        (once you make it static, this becomes t)
//      00000001000009d0 T _counter_add      T = a function anyone can link to ("exported")
//      00000001000080e0 S _counter_total    S/D = a global variable anyone can link to
//
//      capital letter = visible to other files      small letter = private (static)
//      U = "undefined": this file NEEDS it from elsewhere (you see U lines when you run nm
//          on a single .o file, e.g. nm .build/map.o later in M4)
//
//  The numbers on the left are addresses and will differ on your Mac. C names get a _ in
//  front on macOS: _counter_add is just counter_add.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES (all from the linker)
//  ---------------------------------------------------------------------------------
//
//    declared in the header, called, but never DEFINED (no body anywhere):
//        Undefined symbols for architecture arm64:
//          "_counter_reset", referenced from:
//              _main in m4_2_linking-1e3d53.o
//        ld: symbol(s) not found for architecture arm64
//        clang: error: linker command failed with exit code 1 (use -v to see invocation)
//    Read it as: "main needs counter_reset, and no .o file defines it". Either the body is
//    missing, or the .o that has it isn't in the link.
//
//    a variable DEFINED in a header (int counter_total = 0; in the .h), and two .c files
//    include it:
//        duplicate symbol '_counter_total' in:
//            /.../e1-9915ca.o
//            /.../e2-d144cf.o
//        ld: 1 duplicate symbols
//    The include guard does NOT help here: it stops a double paste inside ONE .c file, but
//    each .c file is compiled separately and gets its own copy. Fix: extern in the header,
//    the definition in one .c file.
//
//    calling another file's static function:
//        Undefined symbols for architecture arm64:
//          "_clamp_add", referenced from:
//    The same message as a missing body: from outside, a private function doesn't exist.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include "x4_counter.h"

int main(void) {
    // ---- Worked example ----
    counter_add(2);
    counter_add(3);
    counter_add(2);
    printf("total: %d\n", counter_total);   // counter_total lives in x4_counter.c

    // ---- Your turn ----

    // TODO(you) warm-up 1: counter_reset sets the total back to 0.
    //   a) its declaration in x4_counter.h, its definition in x4_counter.c
    //   b) here: call it and print   after reset: 0
    //   First try ONLY a): call it here without writing the body yet, and read the
    //   "Undefined symbols" message. Then write the body.

    // TODO(you) warm-up 2: in x4_counter.c, make clamp_add static. Rebuild, then run
    //       nm .build/m4_2_linking | grep clamp
    //   and check the letter changed from T to t. Then, as an experiment, add this line
    //   above main in THIS file:   int clamp_add(int a, int b);
    //   and call  clamp_add(1, 2)  here. Read the linker error. Delete both lines again.

    // TODO(you) warm-up 3: count how often counter_add was called.
    //   a) x4_counter.c: define  int counter_calls = 0;  and add 1 to it in counter_add
    //   b) x4_counter.h: the extern declaration
    //   c) here: print   calls: 3
    //   (Print it before the reset of warm-up 1 changes anything? counter_reset only resets
    //    the total, so the order doesn't matter here.)

    return 0;
}

// Expected output when you're done:
//   total: 7
//   after reset: 0
//   calls: 3
