
// =====================================================================================
//  A6: STRUCT OFFSETS AND ENUM VALUES  (appended to lessons/raycast.inc by the guide's step 2)
// =====================================================================================
//
// The names below are the ones cast_ray.s uses, and tests/a6/layout_table.s (make test-a6)
// reads them too. Each one is 0 for now: TODO(you), replace every 0 with the right number.
//
//   How to approach it: take the structs of your C course (map.h, vec2.h, ray.h, player.h):
//
//       typedef struct { float x, y; } Vec2;
//       typedef struct { int width, height; Tile *tiles; Vec2 start; ... } Map;
//       typedef struct { float distance; Vec2 point; int map_x, map_y; Side side; } RayHit;
//       typedef struct { Vec2 pos; float angle; } Player;
//       typedef enum { TILE_FLOOR, TILE_WALL } Tile;       typedef enum { SIDE_EW, SIDE_NS } Side;
//
//   For each field write down: size (int, float, enum: 4; pointer: 8), the offset (the next
//   multiple of its size after the previous field ends), and the size of the whole struct
//   (the end of the last field, rounded up to the biggest field's size). Lesson a6_3 section 2
//   did it for Sample and Box. An enum counts as an int. VEC2_SIZE and the like are in bytes.
//   Check: make test-a6 -> every line of test_layout ok (it compares with offsetof).
//   HINT 1: a pointer needs a multiple of 8: after width and height (8 bytes) a pointer
//           starts right away, no gap.
//   HINT 2: RayHit has no padding at all: every field is 4 bytes. RAYHIT_POINT is the offset of
//           the whole Vec2 point; its x is at RAYHIT_POINT + VEC2_X, its y at + VEC2_Y.
//   HINT 3: Map: width 0, height 4, tiles 8. Vec2: 0, 4, size 8. RayHit: distance 0, point 4,
//           then three more 4-byte fields (map_x, map_y, side), size 24. Player: pos 0, then
//           angle after the 8-byte Vec2. (This only gives you the pattern: check each number.)
//
// Careful: a name defined twice is not an error, the second value silently wins (lesson a4_3).

        .equ    MAP_WIDTH,       0          // TODO(you)  Map.width    (int)
        .equ    MAP_HEIGHT,      0          // TODO(you)  Map.height   (int)
        .equ    MAP_TILES,       0          // TODO(you)  Map.tiles    (pointer to Tile)
        .equ    VEC2_X,          0          // TODO(you)
        .equ    VEC2_Y,          0          // TODO(you)
        .equ    VEC2_SIZE,       0          // TODO(you)
        .equ    RAYHIT_DISTANCE, 0          // TODO(you)
        .equ    RAYHIT_POINT,    0          // TODO(you)  the Vec2 point
        .equ    RAYHIT_MAP_X,    0          // TODO(you)
        .equ    RAYHIT_MAP_Y,    0          // TODO(you)
        .equ    RAYHIT_SIDE,     0          // TODO(you)
        .equ    RAYHIT_SIZE,     0          // TODO(you)
        .equ    PLAYER_POS,      0          // TODO(you)
        .equ    PLAYER_ANGLE,    0          // TODO(you)
        .equ    TILE_WALL,       0          // TODO(you)  the value of TILE_WALL in the enum
        .equ    SIDE_NS,         0          // TODO(you)  the value of SIDE_NS in the enum
