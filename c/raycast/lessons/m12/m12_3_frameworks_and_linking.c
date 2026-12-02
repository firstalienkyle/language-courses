// =====================================================================================
//  LESSON M12.3: frameworks: headers + a shared library, and how the program finds them
//  Run it:  make m12_3_frameworks_and_linking          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A FRAMEWORK
//  ---------------------------------------------------------------------------------
//
//  A macOS framework is a folder with HEADERS (the promises, M4) and a SHARED LIBRARY (the
//  machine code, already compiled by Apple). Your M4 linking, one level up:
//
//      your .o files say  NEEDS _CGImageCreate, _objc_msgSend, _kCAFilterNearest ...
//      -framework CoreGraphics        tells the linker: look for them in CoreGraphics
//
//  The Makefile's line:   FRAMEWORKS := -framework Cocoa -framework CoreGraphics -framework QuartzCore
//
//  A SHARED library isn't copied into your program. The program only records its name, and
//  macOS loads it when the program starts (that's why every Mac program can share one copy).
//
//  ---------------------------------------------------------------------------------
//  2. otool -L: which libraries does a program load?
//  ---------------------------------------------------------------------------------
//
//      otool -L .build/raycaster
//      .build/raycaster:
//          /System/Library/Frameworks/Cocoa.framework/Versions/A/Cocoa
//          /System/Library/Frameworks/CoreGraphics.framework/Versions/A/CoreGraphics
//          /System/Library/Frameworks/QuartzCore.framework/Versions/A/QuartzCore
//          @rpath/libclang_rt.asan_osx_dynamic.dylib       (the sanitizer)
//          /usr/lib/libSystem.B.dylib                      (the C library: printf, malloc ...)
//          /System/Library/Frameworks/CoreFoundation.framework/Versions/A/CoreFoundation
//          /usr/lib/libobjc.A.dylib                        (objc_msgSend lives here)
//
//  ---------------------------------------------------------------------------------
//  3. WHAT GOES WRONG
//  ---------------------------------------------------------------------------------
//
//    a framework missing from the link line: the LINKER error of lesson m4_2, e.g.
//        Undefined symbols for architecture arm64:
//          "_kCAFilterNearest", referenced from:
//              _window_open in window.o
//        ld: symbol(s) not found for architecture arm64
//    a misspelt class or selector: links fine (they're just strings), fails at RUN time
//        (lesson m12_1)
//
// =====================================================================================
//  THE WARM-UPS (in the terminal)
// =====================================================================================
//
//  TODO(you) warm-up 1: make run once (so .build/raycaster exists), quit, then
//      otool -L .build/raycaster
//    and write the three framework names it loads here:
//
//  TODO(you) warm-up 2: in the Makefile, remove  -framework QuartzCore  from FRAMEWORKS,
//    run  make run  and read the linker error. Which of YOUR functions needs QuartzCore, and
//    for which name? Put the framework back and check that  make run  works again.
//
// =====================================================================================

#include <stdio.h>

int main(void) {
    printf("see the comments: this lesson happens in the terminal\n");
    return 0;
}

// Expected output:
//   see the comments: this lesson happens in the terminal
