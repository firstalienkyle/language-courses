// =====================================================================================
//  LESSON M12.2: reading Apple's headers: constants, methods, C functions, key codes
//  Run it:  make m12_2_reading_headers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  Nobody remembers these values. You look them up in the SDK's header files: the same .h
//  files you've written since M4, just bigger. This lesson is mostly terminal work.
//
//  ---------------------------------------------------------------------------------
//  1. WHERE THE HEADERS ARE
//  ---------------------------------------------------------------------------------
//
//      xcrun --show-sdk-path
//          /Library/Developer/CommandLineTools/SDKs/MacOSX.sdk
//      SDK=$(xcrun --show-sdk-path)          (keep it in a shell variable)
//      ls $SDK/System/Library/Frameworks/AppKit.framework/Headers/      windows, events, apps
//         $SDK/System/Library/Frameworks/CoreGraphics.framework/Headers/  images (plain C)
//         $SDK/System/Library/Frameworks/Carbon.framework/Frameworks/HIToolbox.framework/
//              Headers/Events.h                                       key codes
//
//      grep -n "NSWindowStyleMaskClosable" $SDK/System/Library/Frameworks/AppKit.framework/Headers/*.h
//      .../NSWindow.h:57:    NSWindowStyleMaskClosable = 1 << 1,
//
//  ---------------------------------------------------------------------------------
//  2. THE FOUR KINDS OF THING YOU'LL LOOK UP
//  ---------------------------------------------------------------------------------
//
//  a) ENUM VALUES (NS_ENUM / NS_OPTIONS): copy the number into your own enum.
//         NSWindowStyleMaskTitled = 1 << 0,              NSWindow.h
//         NSEventTypeKeyDown = 10,                       NSEvent.h
//         NSEventModifierFlagCommand = 1 << 20,          NSEvent.h
//     (AppKit's headers are Objective-C, so a C file can't #include them: that's why you copy.)
//
//  b) OBJECTIVE-C METHODS: turn the declaration into a cast.
//         - (nullable NSEvent *)nextEventMatchingMask:(NSEventMask)mask
//               untilDate:(nullable NSDate *)expiration inMode:(NSRunLoopMode)mode
//               dequeue:(BOOL)deqFlag;                                    NSApplication.h:354
//     "-" = an instance method. Return type NSEvent * -> id. Each "name:(Type)arg" part is one
//     argument; NSEventMask is an unsigned long long-sized NSUInteger, NSDate * and
//     NSRunLoopMode (a string) are id, BOOL stays BOOL. The selector is all the name parts
//     joined: "nextEventMatchingMask:untilDate:inMode:dequeue:". So:
//         id (*)(id, SEL, NSUInteger, id, id, BOOL)
//     A @property (copy) NSString *title; means two methods: title and setTitle:.
//
//  c) C FUNCTIONS (CoreGraphics): call them directly, no cast; just read the parameters.
//         CGImageRef CGImageCreate(size_t width, size_t height, size_t bitsPerComponent,
//             size_t bitsPerPixel, size_t bytesPerRow, CGColorSpaceRef space,
//             CGBitmapInfo bitmapInfo, CGDataProviderRef provider, const CGFloat *decode,
//             bool shouldInterpolate, CGColorRenderingIntent intent);      CGImage.h:106
//
//  d) KEY CODES (physical key positions on a US keyboard):
//         kVK_ANSI_A = 0x00,  kVK_ANSI_W = 0x0D,  kVK_Escape = 0x35,
//         kVK_LeftArrow = 0x7B,  kVK_F12 = 0x6F                             Events.h
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

// Looked up already (worked example):
enum {
    Titled = 1 << 0,      // NSWindowStyleMaskTitled, NSWindow.h
    KEY_CODE_A = 0x00,    // kVK_ANSI_A, Events.h
};

// TODO(you) warm-up 1: look these four up with grep and fill in the numbers (and write the
//   header file name in a comment next to each, like the two above):
enum {
    Closable = 0,         // NSWindowStyleMaskClosable
    KeyDown = 0,          // NSEventTypeKeyDown
    KEY_CODE_W = 0,       // kVK_ANSI_W
    KEY_CODE_F12 = 0,     // kVK_F12
};

int main(void) {
    // ---- Worked example ----
    printf("Titled=%d kVK_ANSI_A=%d\n", Titled, KEY_CODE_A);

    // ---- Your turn ----
    // TODO(you) warm-up 1 (above) makes this line print the right numbers:
    printf("Closable=%d KeyDown=%d kVK_ANSI_W=%d kVK_F12=%d\n", Closable, KeyDown, KEY_CODE_W, KEY_CODE_F12);

    // TODO(you) warm-up 2: find the declaration of  activateIgnoringOtherApps:  in
    //   NSApplication.h, write it here as a comment, and print the C cast type you'd use:
    //   void (*)(id, SEL, BOOL)

    return 0;
}

// Expected output when you're done:
//   Titled=1 kVK_ANSI_A=0
//   Closable=2 KeyDown=10 kVK_ANSI_W=13 kVK_F12=111
//   void (*)(id, SEL, BOOL)
