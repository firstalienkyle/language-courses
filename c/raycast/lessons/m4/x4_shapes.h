// x4_shapes.h: a small header for lesson m4_1 (not part of the game).
// The three # lines are its include guard (lesson m4_1, section 2).

#ifndef X4_SHAPES_H
#define X4_SHAPES_H

typedef struct {
    int w, h;
} Rect;

// The area of a rectangle: w * h. (The body is in m4_1_headers.c.)
int rect_area(Rect r);

// TODO(you) warm-up 2: add the prototype of rect_perimeter here.

#endif
