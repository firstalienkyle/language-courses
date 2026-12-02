// =====================================================================================
//  LESSON M3.3: struct, typedef, enum
//  Run it:  make m3_3_structs_and_enums          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. struct: several values under one name
//  ---------------------------------------------------------------------------------
//
//  A struct is like a Python dataclass, but the fields and their types are fixed:
//
//      typedef struct {                  |   @dataclass
//          int x;                        |   class Point:
//          int y;                        |       x: int
//      } Point;                          |       y: int
//
//      Point p = { 3, 4 };               |   p = Point(3, 4)
//      Point q = { .x = 3, .y = 4 };     |   q = Point(x=3, y=4)
//      p.x = 10;                         |   p.x = 10
//
//    - `typedef struct { ... } Point;` gives the struct the short name Point. The ; after
//      the name is needed.
//    - Fields of the same type can share a line:  float x, y;
//    - A struct can contain a struct:  player.pos.x  (the x of the pos of the player).
//
//  ---------------------------------------------------------------------------------
//  2. ASSIGNMENT COPIES THE WHOLE STRUCT (unlike Python!)
//  ---------------------------------------------------------------------------------
//
//      Python                                C
//      ----------------------------------    ----------------------------------------
//      a = Point(1, 2)                       Point a = { 1, 2 };
//      b = a          # b IS a: one object   Point b = a;        // b is a COPY
//      b.x = 99                              b.x = 99;
//      print(a.x)     # 99                   printf("%d", a.x);  // 1: a didn't change
//
//  Same when you pass a struct to a function: the function gets its own copy. (To let a
//  function change YOUR struct, you'll use pointers in M5.)
//
//  ---------------------------------------------------------------------------------
//  3. enum: names for 0, 1, 2, ...
//  ---------------------------------------------------------------------------------
//
//      typedef enum { NORTH, EAST, SOUTH, WEST } Dir;     NORTH = 0, EAST = 1, ...
//      Dir d = EAST;
//
//  Python's enum.Enum is close. In C an enum value IS an int, so it works in switch, in
//  comparisons and as an array index. The FIRST name is 0: put the "nothing special" value
//  first (your Tile enum must start with TILE_FLOOR, so that floor = 0).
//
//  With a switch over an enum, clang warns if you forget a value (-Wswitch). That warning
//  is a friend: it finds the place you forgot when you add a new value later.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                            clang says
//    ---------------------------------    -------------------------------------------------
//    typedef struct { int x; } A          error: expected ';' after top level declarator
//    (no ; after the name)
//    struct Vec2 v;  when only the        error: variable has incomplete type 'struct Vec2'
//    typedef name Vec2 exists             (write just  Vec2 v;)
//    v.z on a Vec2 with x and y           error: no member named 'z' in 'Vec2'
//    Vec2 w = { 1, 2, 3 };                warning: excess elements in struct initializer
//                                         [-Wexcess-initializers]
//    a switch missing an enum value       warning: enumeration value 'WEST' not handled in
//                                         switch [-Wswitch]
//    TILE_DOOR (misspelt / not defined)   error: use of undeclared identifier 'TILE_DOOR';
//                                         did you mean 'TILE_FLOOR'?
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

typedef struct {
    int r, g, b;
} Color3;

typedef enum { NORTH, EAST, SOUTH, WEST } Dir;

static void print_color(Color3 c) {
    printf("color (%d, %d, %d)\n", c.r, c.g, c.b);
}

static const char *dir_name(Dir d) {
    switch (d) {
    case NORTH: return "north";
    case EAST:  return "east";
    case SOUTH: return "south";
    case WEST:  return "west";
    }
    return "?";                       // not reached, but every path must return something
}

// Changing a copy leaves the original alone.
static void copy_demo(void) {
    Color3 original = { 10, 20, 30 };
    Color3 copy = original;
    copy.r = 99;
    printf("original.r = %d, copy.r = %d\n", original.r, copy.r);
}

// ---- Your turn (types and functions) ----

// TODO(you) 1: make a type  Size  with two int fields w and h (typedef struct), and a
//              function  int area(Size s)  that returns w * h.

// TODO(you) 2: make a type  Light  as an enum with the values RED_LIGHT, AMBER_LIGHT,
//              GREEN_LIGHT, and a function  Light next_light(Light l)  that returns the next
//              light of a traffic light: RED -> GREEN -> AMBER -> RED (use a switch).
//              And  const char *light_name(Light l)  returning "RED", "AMBER", "GREEN".

// TODO(you) 3: make a type  Box  with a Size field called size and two ints x and y.

int main(void) {
    // ---- Worked examples ----
    Color3 sky = { 100, 150, 255 };
    print_color(sky);
    Color3 night = { .r = 0, .g = 0, .b = 40 };
    print_color(night);
    for (Dir d = NORTH; d <= WEST; d++) {
        printf("%d is %s\n", d, dir_name(d));
    }
    copy_demo();

    // ---- Your turn ----

    // TODO(you) 1 (continued): print the area of a Size {3, 4}:
    //                  area: 12

    // TODO(you) 2 (continued): start at RED_LIGHT and call next_light three times, printing
    //              the names with " -> " between them:
    //                  RED -> GREEN -> AMBER -> RED

    // TODO(you) 3 (continued): make a Box at (2, 3) of size 4 x 5 (one initialiser with
    //              nested { }) and print it:
    //                  box at (2, 3) size 4x5

    return 0;
}

// Expected output when you're done:
//   color (100, 150, 255)
//   color (0, 0, 40)
//   0 is north
//   1 is east
//   2 is south
//   3 is west
//   original.r = 10, copy.r = 99
//   area: 12
//   RED -> GREEN -> AMBER -> RED
//   box at (2, 3) size 4x5
