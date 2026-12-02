// window.c: the macOS boundary, written by YOU (M12). Opens a window, shows the pixel buffer,
// reports keys. The interface (window.h) stays exactly as it is; only this file changes.
//
// Work through the sections in order. After each, build and run  SMOKE_FRAMES=60 make smoke
// (the M12 guide says what you should see at each point). Every Objective-C call is a
// objc_msgSend cast to the method's exact type: lesson m12_1. Every number comes from an Apple
// header: lesson m12_2. Write the header file next to each constant you look up.

#include "window.h"

#include <objc/runtime.h>                // objc_getClass, sel_registerName, id, SEL, BOOL
#include <objc/message.h>                // objc_msgSend
#include <CoreGraphics/CoreGraphics.h>   // CGImage, CGRect, colour spaces
#include <time.h>                        // timespec_get, nanosleep

// =====================================================================================
//  SECTION 1: CONSTANTS
// =====================================================================================
//
//  TODO(you): an enum with the values of these Cocoa constants (AppKit's headers are
//  Objective-C, so you can't #include them: look each one up and copy the number):
//      ActivationPolicyRegular   NSApplicationActivationPolicyRegular   NSRunningApplication.h
//      StyleTitled, StyleClosable, StyleMiniaturizable   NSWindowStyleMask...   NSWindow.h
//      BackingStoreBuffered      NSBackingStoreBuffered                 NSGraphics.h
//      EventTypeKeyDown, EventTypeKeyUp   NSEventTypeKeyDown/KeyUp       NSEvent.h
//      ModifierCommand           NSEventModifierFlagCommand             NSEvent.h
//  Then:
//      static const unsigned short keycodes[KEY_COUNT] = { [KEY_W] = ..., ... };
//          all 17 keys, from Carbon's Events.h (kVK_ANSI_W, kVK_LeftArrow, kVK_F12, ...)
//      extern id const NSDefaultRunLoopMode;     (two NSString constants the frameworks
//      extern id const kCAFilterNearest;          export: declare them, the linker finds them)
//
//  HINT 1: lesson m12_2 warm-up 1 already found four of them.
//  HINT 2: enum { ActivationPolicyRegular = 0, StyleTitled = 1 << 0, ... };
//  HINT 3: the path of the headers: $(xcrun --show-sdk-path)/System/Library/Frameworks/
//          AppKit.framework/Headers/ ... and for key codes Carbon.framework/Frameworks/
//          HIToolbox.framework/Headers/Events.h

// =====================================================================================
//  SECTION 2: objc_msgSend HELPERS
// =====================================================================================
//
//  TODO(you): typedef unsigned long NSUInteger; and these static helpers, ONE cast each:
//      static SEL sel(const char *name)                       sel_registerName
//      static id  cls(const char *name)                       (id)objc_getClass
//      static id  send(id obj, const char *s)                 id (*)(id, SEL)
//      static id  send_id(id obj, const char *s, id a)        id (*)(id, SEL, id)
//      static void send_bool(id obj, const char *s, BOOL a)   void (*)(id, SEL, BOOL)
//      static void send_long(id obj, const char *s, long a)   void (*)(id, SEL, long)
//      static BOOL get_bool(id obj, const char *s)            BOOL (*)(id, SEL)
//      static NSUInteger get_uint(id obj, const char *s)      NSUInteger (*)(id, SEL)
//      static id  nsstring(const char *utf8)                  [NSString stringWithUTF8String:]
//
//  HINT 1: lesson m12_1 warm-up 1 (get_length) is get_uint for one method.
//  HINT 2: return ((id (*)(id, SEL, id))objc_msgSend)(obj, sel(s), a);
//  HINT 3: nsstring sends to the CLASS: cls("NSString"), with a const char * argument:
//          id (*)(id, SEL, const char *)

// =====================================================================================
//  SECTION 3: STATE, and window_open
// =====================================================================================
//
//  TODO(you): the private state:
//      static id app, window, layer;   static CGColorSpaceRef colorspace;
//      static int buf_w, buf_h;        static bool keys[KEY_COUNT];
//      static struct timespec next_frame;
//
//  window_open, one Objective-C line at a time (write the Objective-C as a comment above each):
//      id pool = [[NSAutoreleasePool alloc] init]
//      app = [NSApplication sharedApplication];  [app setActivationPolicy:Regular];
//      [app finishLaunching]
//      window = [[NSWindow alloc] initWithContentRect:frame styleMask:... backing:Buffered defer:NO]
//          frame = CGRectMake(0, 0, width * scale, height * scale): a CGRect BY VALUE, so a
//          one-off cast:  id (*)(id, SEL, CGRect, NSUInteger, NSUInteger, BOOL)
//      [window setReleasedWhenClosed:NO];  [window setTitle:nsstring(title)];  [window center]
//      layer: [[window contentView] setWantsLayer:YES]; layer = [[window contentView] layer];
//             [layer setMagnificationFilter:kCAFilterNearest]   (sharp, not blurry, pixels)
//      [window makeKeyAndOrderFront:nil];  [app activateIgnoringOtherApps:YES]
//      colorspace = CGColorSpaceCreateWithName(kCGColorSpaceSRGB); remember width, height
//      next_frame = now;  [pool drain];  return true (false if window is nil)
//
//  Check: SMOKE_FRAMES=60 make smoke: an empty window appears for a moment.
//
//  HINT 1: the old window.c did exactly these steps (ask Claude if you want to compare
//          one section AFTER you've written it).
//  HINT 2: send(send(cls("NSWindow"), "alloc"), ...) is alloc; then the one-off cast for init.
//  HINT 3: if a call does nothing at all: a misspelt selector or class name. Print the id
//          (printf("%p\n", (void *)window)): 0x0 means nil.

// =====================================================================================
//  SECTION 4: show_pixels
// =====================================================================================
//
//  TODO(you): static void show_pixels(const uint32_t *pixels):
//      CFDataRef data = CFDataCreate(NULL, (const UInt8 *)pixels, buf_w * buf_h * 4)  (copies)
//      CGDataProviderRef provider = CGDataProviderCreateWithCFData(data)
//      CGImageRef image = CGImageCreate(buf_w, buf_h, 8, 32, buf_w * 4, colorspace,
//          kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little, provider, NULL, false,
//          kCGRenderingIntentDefault)            (M7: the bytes are B G R x in memory)
//      [CATransaction begin]; [CATransaction setDisableActions:YES];   (no fade animation)
//      [layer setContents:image]; [CATransaction commit]
//      release all three: CGImageRelease, CGDataProviderRelease, CFRelease
//
//  Check: the 8 colour bars appear, sharp.
//
//  HINT 1: read CGImageCreate's prototype in CoreGraphics.framework/Headers/CGImage.h.
//  HINT 2: (CGBitmapInfo)kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little
//  HINT 3: send_id(layer, "setContents:", (id)image);

// =====================================================================================
//  SECTION 5: keys: set_key and pump_events
// =====================================================================================
//
//  TODO(you): static void set_key(unsigned short code, bool down): every Key whose keycodes[]
//  entry is code gets keys[k] = down.
//  static void pump_events(void): loop
//      event = [app nextEventMatchingMask:~0 untilDate:[NSDate distantPast]
//                                  inMode:NSDefaultRunLoopMode dequeue:YES]
//      until it returns nil. For KeyDown/KeyUp events WITHOUT the Command key: set_key with
//      [event keyCode] (unsigned short!) and do NOT pass them on (that would beep). Pass every
//      other event on with [app sendEvent:event]. After the loop [app updateWindows], and if
//      [app isActive] is NO, clear all keys (so Cmd-Tab doesn't leave a key stuck).
//
//  Check: each key prints pressed / released in the smoke test.
//
//  HINT 1: [event type] and [event modifierFlags] are NSUInteger: get_uint.
//  HINT 2: bool command_held = (get_uint(event, "modifierFlags") & ModifierCommand) != 0;
//  HINT 3: the cast for nextEvent...: id (*)(id, SEL, NSUInteger, id, id, BOOL)
//          and for keyCode: unsigned short (*)(id, SEL)

// =====================================================================================
//  SECTION 6: wait_for_next_frame
// =====================================================================================
//
//  TODO(you): static void wait_for_next_frame(void): next_frame += 1/60 s (carry nanoseconds
//  into seconds at 1,000,000,000); if now is before it, nanosleep the difference; if we are
//  more than one frame LATE (e.g. after pausing in lldb), next_frame = now (no catch-up burst).
//
//  Check: SMOKE_FRAMES=120 make smoke prints fps between 59.0 and 61.0.
//
//  HINT 1: lesson M2's seconds_between, in nanoseconds.
//  HINT 2: long long wait_ns = (long long)(next.tv_sec - now.tv_sec) * 1000000000LL
//                              + (next.tv_nsec - now.tv_nsec);
//  HINT 3: struct timespec pause = { wait_ns / 1000000000LL, wait_ns % 1000000000LL };

// =====================================================================================
//  SECTION 7: THE API
// =====================================================================================

bool window_open(const char *title, int width, int height, int scale) {
    // TODO(you): section 3
    (void)title;
    (void)width;
    (void)height;
    (void)scale;
    return false;
}

bool window_frame(const uint32_t *pixels) {
    // TODO(you): pool; pump_events(); visible = [window isVisible]; if visible show_pixels;
    // drain the pool; if visible wait_for_next_frame(); return visible.
    (void)pixels;
    return false;
}

bool window_key_down(Key key) {
    // TODO(you): keys[key], or false for a key outside 0 ... KEY_COUNT - 1.
    (void)key;
    return false;
}
