// =====================================================================================
//  LESSON M12.1: talking to Objective-C from C: objc_msgSend and function-pointer casts
//  Run it:  make m12_1_objc_messages          (inside ~/Desktop/code/c/raycast)
//  (The Makefile links it with -framework Foundation: lesson m12_3.)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. OBJECTS AND MESSAGES
//  ---------------------------------------------------------------------------------
//
//  macOS's window system is written in Objective-C, where a method call looks like
//      [window setTitle:@"Raycaster"]          "send the message setTitle: to window"
//  Under the hood, EVERY such call is one C function from the Objective-C runtime:
//      objc_msgSend(window, sel_registerName("setTitle:"), title)
//
//      Objective-C                 C (<objc/runtime.h>, <objc/message.h>)
//      -------------------------   -------------------------------------------------
//      NSString                    objc_getClass("NSString")    a class, looked up by name
//      @selector(length)           sel_registerName("length")   a method name (a SEL)
//      [s length]                  objc_msgSend(s, sel)         send it
//      id                          id      a pointer to any object
//      BOOL, YES, NO               BOOL    (not C's bool: a different type on purpose)
//
//      Python: getattr(obj, "length")()  is the same idea: the method is found by NAME at run time.
//
//  ---------------------------------------------------------------------------------
//  2. THE CAST: why every call needs one
//  ---------------------------------------------------------------------------------
//
//  The SDK declares objc_msgSend as taking NO arguments: void objc_msgSend(void). You must
//  cast it to the exact function type of the method you're calling (lesson m10_1), because
//  on Apple Silicon each argument travels in a register chosen by its TYPE: a float goes in a
//  different register than an int. A wrong cast compiles fine and then reads garbage or
//  crashes.
//
//      [s length]        returns NSUInteger, takes no arguments:
//          NSUInteger n = ((NSUInteger (*)(id, SEL))objc_msgSend)(s, sel_registerName("length"));
//
//  Read the cast slowly: ( NSUInteger (*)(id, SEL) ) objc_msgSend
//      "treat objc_msgSend as a pointer to a function taking (id, SEL) and returning NSUInteger"
//  Every method gets the two hidden first arguments: the object (id) and the selector (SEL).
//  A method with one id argument:  id (*)(id, SEL, id).
//
//  Wrap each shape in a small helper, so the cast is written once (your window.c does this).
//
//  ---------------------------------------------------------------------------------
//  3. MEMORY: autorelease pools, and nil
//  ---------------------------------------------------------------------------------
//
//  Many Cocoa methods return objects that are freed "later": when the current autorelease
//  POOL is drained. Make a pool (alloc + init), do your work, drain it. Your window.c makes
//  one per frame, so each frame's temporary objects are freed every frame.
//
//  Sending a message to nil (NULL) does nothing and returns 0. Handy, and dangerous: a
//  misspelt class name gives nil, and then nothing happens, silently.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    objc_msgSend(s, sel)   (no cast)         error: too many arguments to function call,
//                                             expected 0, have 2
//    a misspelt selector "lenght", at run time:
//        *** Terminating app due to uncaught exception 'NSInvalidArgumentException', reason:
//        '-[NSTaggedPointerString lenght]: unrecognized selector sent to instance 0x...'
//    a misspelt class name "NSSting"          objc_getClass returns NULL (nil); every message
//                                             to it returns 0; nothing is printed at all
//    a cast with the wrong return type        no message ever: garbage values or a crash
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <objc/message.h>
#include <objc/runtime.h>
#include <stdio.h>

typedef unsigned long NSUInteger;

static SEL sel(const char *name) {
    return sel_registerName(name);
}

static id cls(const char *name) {
    return (id)objc_getClass(name);
}

// [obj s]  for a method that takes nothing and returns an object.
static id send(id obj, const char *s) {
    return ((id (*)(id, SEL))objc_msgSend)(obj, sel(s));
}

// [NSString stringWithUTF8String:utf8]
static id nsstring(const char *utf8) {
    return ((id (*)(id, SEL, const char *))objc_msgSend)(cls("NSString"), sel("stringWithUTF8String:"), utf8);
}

// [s UTF8String]: back to a C string (valid until the pool is drained).
static const char *c_string(id s) {
    return ((const char *(*)(id, SEL))objc_msgSend)(s, sel("UTF8String"));
}

// TODO(you) warm-up 1: static NSUInteger get_length(id s): [s length]. (Then use it below
//   instead of the one-off cast in the worked example.)

// TODO(you) warm-up 2: static id append(id a, id b): [a stringByAppendingString:b].
//   The cast: id (*)(id, SEL, id).

int main(void) {
    id pool = send(send(cls("NSAutoreleasePool"), "alloc"), "init");

    // ---- Worked example ----
    id word = nsstring("raycast");
    NSUInteger n = ((NSUInteger (*)(id, SEL))objc_msgSend)(word, sel("length"));
    id upper = send(word, "uppercaseString");
    printf("length %lu upper %s\n", n, c_string(upper));
    printf("a misspelt class is nil: %p\n", (void *)cls("NSSting"));

    // ---- Your turn ----

    // TODO(you) warm-up 1: printf the length of "hello, window" with get_length:
    //   13

    // TODO(you) warm-up 2: join "ray" and "cast" with append and print the result:
    //   raycast
    //   Then, once, misspell the selector ("stringByApendingString:"), run, and read the
    //   "unrecognized selector" exception. Fix it.

    send(pool, "drain");
    return 0;
}

// Expected output when you're done:
//   length 7 upper RAYCAST
//   a misspelt class is nil: 0x0
//   13
//   raycast
