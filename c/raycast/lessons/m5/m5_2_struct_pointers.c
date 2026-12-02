// =====================================================================================
//  LESSON M5.2: pointers to structs, ->, const pointers, returning a struct
//  Run it:  make m5_2_struct_pointers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A POINTER TO A STRUCT, AND THE ARROW
//  ---------------------------------------------------------------------------------
//
//      typedef struct { float x, y; } Point;
//      Point pt = { 1, 2 };
//      Point *p = &pt;          p points at the whole struct
//
//      (*p).x = 5;              follow p, then take field x. Correct but clumsy, so C has:
//      p->x = 5;                exactly the same thing. Read -> as "the field of what p
//                               points at".
//
//      a struct VALUE:      pt.x        (dot)
//      a struct POINTER:    p->x        (arrow)
//
//  ---------------------------------------------------------------------------------
//  2. WHY PASS A STRUCT BY POINTER?
//  ---------------------------------------------------------------------------------
//
//  Passing a struct by value COPIES all of it (lesson m5_1, section 2). Two reasons to pass
//  a pointer instead:
//
//    a) the function must CHANGE the caller's struct:   void player_update(Player *player, ...)
//    b) the struct is BIG: your Map is about a kilobyte. A copy on every map_get call,
//       hundreds of times per frame, would be wasteful. This program prints the sizes.
//
//  Small structs like Vec2 (8 bytes) are fine to pass and return by value. That's why
//  vec2_add(Vec2 a, Vec2 b) RETURNS a new Vec2 instead of changing one.
//
//  ---------------------------------------------------------------------------------
//  3. const POINTERS: "you may look, but not change"
//  ---------------------------------------------------------------------------------
//
//      void point_print(const Point *p)      p->x can be READ but not assigned
//
//  The const is a promise to the CALLER: "I take your address only to save copying; I
//  won't change your struct." The compiler enforces it. In M5:
//
//      bool player_update(Player *player, const Map *map, ...)
//                         ^ changes the player   ^ only reads the map
//
//  ---------------------------------------------------------------------------------
//  4. RETURNING A STRUCT vs FILLING ONE THROUGH A POINTER
//  ---------------------------------------------------------------------------------
//
//      Point point_add(Point a, Point b) {          void point_move(Point *p, float dx, float dy) {
//          return (Point){ a.x + b.x, a.y + b.y };      p->x += dx;
//      }                                                 p->y += dy;
//      a NEW value; the inputs are unchanged         }
//                                                    CHANGES an existing struct
//
//  (Point){ ... } is a "compound literal": a struct value written in place (you met it in
//  M3: map.start = (Vec2){ x + 0.5f, y + 0.5f }).
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                clang says
//    -------------------------------------    -------------------------------------------
//    p.x   where p is a Point *               error: member reference type 'Point *' is a
//                                             pointer; did you mean to use '->'?
//    pt->x   where pt is a Point              error: member reference type 'Point' is not a
//                                             pointer; did you mean to use '.'?
//    point_move(pt, 1, 1);  (forgot &)        error: passing 'Point' to parameter of
//                                             incompatible type 'Point *'; take the address
//                                             with &
//    p->x = 3;  inside f(const Point *p)      error: cannot assign to variable 'p' with
//                                             const-qualified type 'const Point *'
//
//  clang's "did you mean" and "take the address with &" are nearly always right.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

typedef struct {
    float x, y;
} Point;

typedef struct {
    int w, h;
} Size;

typedef struct {
    int tiles[12][20];   // the same size as your Map's tiles
    float sx, sy;
} BigThing;

static Point point_add(Point a, Point b) {
    return (Point){ a.x + b.x, a.y + b.y };
}

static void point_move(Point *p, float dx, float dy) {
    p->x += dx;
    p->y += dy;
}

static void point_print(const Point *p) {
    printf("(%.1f, %.1f)\n", p->x, p->y);
}

// TODO(you) warm-up 3: void size_print(const Size *s): prints  WxH  and a newline, like 6x8
//                      (write it first: warm-ups 1 and 2 use it)

// TODO(you) warm-up 1: void size_grow(Size *s, int k): multiplies w and h by k.

// TODO(you) warm-up 2: Size size_max(Size a, Size b): a NEW Size with the larger w of the
//                      two and the larger h of the two.

int main(void) {
    // ---- Worked examples ----
    Point a = { 1, 2 };
    Point b = { 10, 20 };
    Point c = point_add(a, b);
    point_print(&c);
    point_move(&a, 0.5f, -1.0f);
    point_print(&a);

    Point *p = &b;
    p->x = 99;                    // the same as b.x = 99
    printf("b.x = %.1f\n", b.x);

    printf("sizeof(Point) = %zu bytes, sizeof(BigThing) = %zu bytes\n", sizeof(Point), sizeof(BigThing));
    printf("sizeof(a pointer) = %zu bytes, whatever it points at\n", sizeof(&a));

    // ---- Your turn ----

    // TODO(you) warm-up 1: Size s = { 3, 4 };  size_grow(&s, 2);  size_print(&s);   -> 6x8

    // TODO(you) warm-up 2: print size_max of {3, 9} and {5, 2}                       -> 5x9
    //   (size_print wants a pointer, and size_max returns a value: store the result in a
    //    variable first, then pass its address.)

    return 0;
}

// Expected output when you're done:
//   (11.0, 22.0)
//   (1.5, 1.0)
//   b.x = 99.0
//   sizeof(Point) = 8 bytes, sizeof(BigThing) = 968 bytes
//   sizeof(a pointer) = 8 bytes, whatever it points at
//   6x8
//   5x9
