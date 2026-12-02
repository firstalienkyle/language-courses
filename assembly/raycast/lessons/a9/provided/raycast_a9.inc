// =====================================================================================
//  A9: TEXTURE OFFSETS AND THE 3D COLOURS  (appended to lessons/raycast.inc by the guide's step 2)
// =====================================================================================
//
// The six names below are the ones textured_column.s and render_frame.s use, and
// tests/a9/layout_table9.s (make test-a9) reads them too. Each one is 0 for now:
// TODO(you), replace every 0 with the right number.
//
//   How to approach it: it is the same job as A6 (lesson a6_3, section 2). Your C course's image.h:
//
//       #define TEXTURE_NAME_MAX 16                      (look it up: the number matters!)
//       typedef struct { char name[TEXTURE_NAME_MAX]; int width, height; uint32_t *pixels; } Texture;
//       typedef struct { Texture *items; int count; } TextureSet;
//
//   For each field write down: size (char: 1 each, int: 4, pointer: 8), the offset (the next
//   multiple of its size after the previous field ends) and the size of the whole struct
//   (the end of the last field, rounded up to the biggest field's size).
//   Check: make test-a9 -> every line of test_layout9 ok (it compares with offsetof).
//   HINT 1: name is an ARRAY of TEXTURE_NAME_MAX chars: it takes that many bytes, and the next
//           field (an int) must start at a multiple of 4.
//   HINT 2: width and height are two ints one after the other; pixels is a pointer, so its
//           offset is the next multiple of 8 after height ends.
//   HINT 3: TextureSet: items (pointer) at 0, then count (int) right after it: 8.
//           (Texture: width follows the 16-byte name. Check each number against the compiler.)

        .equ    TEXTURE_WIDTH,   0          // TODO(you)  Texture.width   (int)
        .equ    TEXTURE_HEIGHT,  0          // TODO(you)  Texture.height  (int)
        .equ    TEXTURE_PIXELS,  0          // TODO(you)  Texture.pixels  (pointer to uint32_t)
        .equ    TEXTURE_SIZE,    0          // TODO(you)  sizeof(Texture)
        .equ    TEXSET_ITEMS,    0          // TODO(you)  TextureSet.items (pointer to Texture)
        .equ    TEXSET_COUNT,    0          // TODO(you)  TextureSet.count (int)

// Given: the 3D colours and sizes of your C course's render.h (if you chose other values there,
// change them here too: the tests compare the two). Not part of the layout test.
        .equ    COLOR_CEILING,   0x383848
        .equ    COLOR_GROUND,    0x585040
        .equ    COLOR_WALL_3D,   0xB0B0C0
        .equ    HALF_HEIGHT,     100             // HEIGHT / 2
