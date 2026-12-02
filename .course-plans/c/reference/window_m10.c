// window.c: the macOS boundary. Opens a window, shows your pixel buffer, reports keys.
//
// This is the ONLY file in the project that talks to macOS. It is plain C, but macOS's
// window system (Cocoa/AppKit) is written in Objective-C, so we reach it through the
// Objective-C runtime's C functions:
//
//     objc_getClass("NSWindow")      -> look up a class by name
//     sel_registerName("center")     -> look up a method name (a "selector")
//     objc_msgSend(object, sel, ...) -> call that method on that object
//
// objc_msgSend has no fixed type: it must be cast to the exact function type of the
// method being called (return type and argument types), or arguments end up in the
// wrong registers. The small send_* helpers below each do one such cast.
//
// You'll rewrite this file yourself in M12. Until then, treat it like the kernel in
// hello.s: something your program asks for a service.

#include "window.h"

#include <objc/runtime.h>          // objc_getClass, sel_registerName, id, SEL, BOOL
#include <objc/message.h>          // objc_msgSend
#include <CoreGraphics/CoreGraphics.h>   // CGImage, CGRect, colour spaces
#include <time.h>                  // clock_gettime, nanosleep (frame pacing)

// ---------------------------------------------------------------- constants ----
// Values of Cocoa enums, copied from Apple's headers (AppKit is not included,
// because its headers are Objective-C and can't be read by a C compiler).
enum {
    ActivationPolicyRegular = 0,             // a normal app with a Dock icon
    StyleTitled = 1 << 0,                    // window has a title bar
    StyleClosable = 1 << 1,                  // ... a red close button
    StyleMiniaturizable = 1 << 2,            // ... a yellow minimise button
    BackingStoreBuffered = 2,
    EventTypeKeyDown = 10,
    EventTypeKeyUp = 11,
    ModifierCommand = 1 << 20,               // the ⌘ key
};

// Global constants exported by Apple's frameworks (they are NSString objects).
extern id const NSDefaultRunLoopMode;
extern id const kCAFilterNearest;

// ---------------------------------------------------------------- objc_msgSend helpers ----
// Each helper is "call method `sel` on `obj`" with one specific type signature.
typedef unsigned long NSUInteger;

static SEL sel(const char *name) { return sel_registerName(name); }
static id cls(const char *name) { return (id)objc_getClass(name); }

static id send(id obj, const char *s) {
    return ((id (*)(id, SEL))objc_msgSend)(obj, sel(s));
}
static id send_id(id obj, const char *s, id a) {
    return ((id (*)(id, SEL, id))objc_msgSend)(obj, sel(s), a);
}
static void send_bool(id obj, const char *s, BOOL a) {
    ((void (*)(id, SEL, BOOL))objc_msgSend)(obj, sel(s), a);
}
static void send_long(id obj, const char *s, long a) {
    ((void (*)(id, SEL, long))objc_msgSend)(obj, sel(s), a);
}
static BOOL get_bool(id obj, const char *s) {
    return ((BOOL (*)(id, SEL))objc_msgSend)(obj, sel(s));
}
static NSUInteger get_uint(id obj, const char *s) {
    return ((NSUInteger (*)(id, SEL))objc_msgSend)(obj, sel(s));
}
static id nsstring(const char *utf8) {
    return ((id (*)(id, SEL, const char *))objc_msgSend)(cls("NSString"),
                                                         sel("stringWithUTF8String:"), utf8);
}

// ---------------------------------------------------------------- state ----
static id app;                        // the NSApplication
static id window;                     // our NSWindow
static id layer;                      // the CALayer that displays the picture
static CGColorSpaceRef colorspace;
static int buf_w, buf_h;              // size of the pixel buffer
static bool keys[KEY_COUNT];          // which keys are currently held
static struct timespec next_frame;    // when the next frame is due

// macOS key codes (physical key positions on a US keyboard) for each Key.
static const unsigned short keycodes[KEY_COUNT] = {
    [KEY_W] = 13, [KEY_A] = 0, [KEY_S] = 1, [KEY_D] = 2,
    [KEY_UP] = 126, [KEY_DOWN] = 125, [KEY_LEFT] = 123, [KEY_RIGHT] = 124,
    [KEY_SPACE] = 49, [KEY_TAB] = 48, [KEY_M] = 46, [KEY_ESCAPE] = 53, [KEY_F12] = 111,
    [KEY_O] = 31, [KEY_N] = 45, [KEY_Q] = 12, [KEY_E] = 14,
};

// ---------------------------------------------------------------- open ----
bool window_open(const char *title, int width, int height, int scale) {
    if (width <= 0 || height <= 0 || scale <= 0) return false;
    buf_w = width;
    buf_h = height;

    id pool = send(send(cls("NSAutoreleasePool"), "alloc"), "init");

    // [NSApplication sharedApplication], then make it a normal foreground app.
    app = send(cls("NSApplication"), "sharedApplication");
    send_long(app, "setActivationPolicy:", ActivationPolicyRegular);
    send(app, "finishLaunching");

    // [[NSWindow alloc] initWithContentRect:styleMask:backing:defer:]
    CGRect frame = CGRectMake(0, 0, (CGFloat)width * scale, (CGFloat)height * scale);
    window = send(cls("NSWindow"), "alloc");
    window = ((id (*)(id, SEL, CGRect, NSUInteger, NSUInteger, BOOL))objc_msgSend)(
        window, sel("initWithContentRect:styleMask:backing:defer:"), frame,
        StyleTitled | StyleClosable | StyleMiniaturizable, BackingStoreBuffered, NO);
    if (!window) {
        send(pool, "drain");
        return false;
    }
    send_bool(window, "setReleasedWhenClosed:", NO);   // we keep ownership of the window
    send_id(window, "setTitle:", nsstring(title));
    send(window, "center");

    // Give the window's content view a Core Animation layer to show our image,
    // scaled up with nearest-neighbour filtering so pixels stay sharp squares.
    id view = send(window, "contentView");
    send_bool(view, "setWantsLayer:", YES);
    layer = send(view, "layer");
    send_id(layer, "setMagnificationFilter:", kCAFilterNearest);

    send_id(window, "makeKeyAndOrderFront:", NULL);
    send_bool(app, "activateIgnoringOtherApps:", YES);

    colorspace = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    clock_gettime(CLOCK_MONOTONIC, &next_frame);

    send(pool, "drain");
    return true;
}

// ---------------------------------------------------------------- events ----
static void set_key(unsigned short code, bool down) {
    for (int k = 0; k < KEY_COUNT; k++) {
        if (keycodes[k] == code) keys[k] = down;
    }
}

static void pump_events(void) {
    id distant_past = send(cls("NSDate"), "distantPast");   // "don't wait for events"
    for (;;) {
        // [app nextEventMatchingMask:NSEventMaskAny untilDate:distantPast
        //                      inMode:NSDefaultRunLoopMode dequeue:YES]
        id event = ((id (*)(id, SEL, NSUInteger, id, id, BOOL))objc_msgSend)(
            app, sel("nextEventMatchingMask:untilDate:inMode:dequeue:"),
            ~(NSUInteger)0, distant_past, NSDefaultRunLoopMode, YES);
        if (!event) break;

        NSUInteger type = get_uint(event, "type");
        bool command_held = (get_uint(event, "modifierFlags") & ModifierCommand) != 0;
        if ((type == EventTypeKeyDown || type == EventTypeKeyUp) && !command_held) {
            unsigned short code = ((unsigned short (*)(id, SEL))objc_msgSend)(event, sel("keyCode"));
            set_key(code, type == EventTypeKeyDown);
            continue;   // not passed on, so macOS doesn't beep at an "unhandled" key
        }
        send_id(app, "sendEvent:", event);   // mouse clicks, the close button, etc.
    }
    send(app, "updateWindows");

    // If we're not the active app (e.g. after ⌘-Tab), we won't see key-up events,
    // so forget every key instead of leaving one stuck "down".
    if (!get_bool(app, "isActive")) {
        for (int k = 0; k < KEY_COUNT; k++) keys[k] = false;
    }
}

// ---------------------------------------------------------------- show ----
static void show_pixels(const uint32_t *pixels) {
    size_t bytes = (size_t)buf_w * (size_t)buf_h * sizeof(uint32_t);

    // Copy the buffer, because the game will overwrite it while macOS is still drawing.
    CFDataRef data = CFDataCreate(NULL, (const UInt8 *)pixels, (CFIndex)bytes);
    CGDataProviderRef provider = CGDataProviderCreateWithCFData(data);

    // Each uint32_t is 0x00RRGGBB. On Apple Silicon (little-endian) its bytes sit in
    // memory as B, G, R, unused, which is what "32Little + skip first" describes.
    CGImageRef image = CGImageCreate(
        (size_t)buf_w, (size_t)buf_h, 8, 32, (size_t)buf_w * sizeof(uint32_t), colorspace,
        (CGBitmapInfo)kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little,
        provider, NULL, false, kCGRenderingIntentDefault);

    // layer.contents = image, without the fade animation Core Animation adds by default.
    id transaction = cls("CATransaction");
    send(transaction, "begin");
    send_bool(transaction, "setDisableActions:", YES);
    send_id(layer, "setContents:", (id)image);
    send(transaction, "commit");

    CGImageRelease(image);          // the layer keeps its own reference
    CGDataProviderRelease(provider);
    CFRelease(data);
}

// Sleep until the next 1/60 s tick, so the game runs at the same speed everywhere.
static void wait_for_next_frame(void) {
    const long frame_ns = 1000000000L / 60;
    next_frame.tv_nsec += frame_ns;
    if (next_frame.tv_nsec >= 1000000000L) {
        next_frame.tv_nsec -= 1000000000L;
        next_frame.tv_sec += 1;
    }

    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    long long wait_ns = (long long)(next_frame.tv_sec - now.tv_sec) * 1000000000LL
                      + (next_frame.tv_nsec - now.tv_nsec);
    if (wait_ns > 0) {
        struct timespec pause = { (time_t)(wait_ns / 1000000000LL), (long)(wait_ns % 1000000000LL) };
        nanosleep(&pause, NULL);
    } else if (wait_ns < -frame_ns) {
        next_frame = now;   // we fell behind (e.g. paused in the debugger): don't race to catch up
    }
}

bool window_frame(const uint32_t *pixels) {
    if (!window) return false;
    id pool = send(send(cls("NSAutoreleasePool"), "alloc"), "init");

    pump_events();
    bool open = get_bool(window, "isVisible");
    if (open) show_pixels(pixels);

    send(pool, "drain");   // free the temporary objects macOS created this frame
    if (open) wait_for_next_frame();
    return open;
}

bool window_key_down(Key key) {
    if ((int)key < 0 || key >= KEY_COUNT) return false;
    return keys[key];
}
