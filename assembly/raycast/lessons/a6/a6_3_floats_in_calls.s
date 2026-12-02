// =====================================================================================
//  LESSON A6.3: floats and Vec2 in calls, and struct offsets with .equ
//  Run it:  make a6_3_floats_in_calls           (driver: lessons/a6/x_a6_3_floats_in_calls.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. TWO LISTS OF ARGUMENT REGISTERS
//  ---------------------------------------------------------------------------------
//  (The A2 rules for x/w registers stay as they are: lesson a2_1.)
//
//  Integers and pointers take x0/w0, x1/w1 ... in order. Floats take s0, s1 ... in order.
//  The two counts do not influence each other:
//
//      C:   void f(int a, float b, int c, float d);
//      ARM64:        w0     s0       w1      s1        (NOT w0, s1, w2, s3)
//
//  A struct of floats like  Vec2 { float x, y; }  is split up: x in one float register, y in
//  the next. Passed or returned, a Vec2 is just two floats:
//
//      float vec_len(Vec2 v)                 v.x = s0, v.y = s1       result s0
//      Vec2 vec_scale(Vec2 v, float k)      v = s0, s1;  k = s2      result v: s0, s1
//      float dot(Vec2 a, Vec2 b)            a = s0, s1;  b = s2, s3
//      bool cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit)
//                      map x0, origin s0,s1, dir s2,s3, hit x1       result w0 (!)
//
//  The last line is the function you write in this step. A struct that is bigger
//  (more than 4 floats) is passed by address instead: a pointer in x0.
//
//  Callee-saved (A2) for floats: only the LOW 64 BITS of d8-d15 (so s8-s15 too). s0-s7 and
//  s16-s31 are scratch. A function that calls another one (bl _cosf) and needs a float
//  afterwards keeps it in d8-d15 and saves/restores the d register it used:
//
//      stp  d8, d9, [sp, #16]       (a frame as in A1; d is the 64-bit view, which is what
//      ...                           has to be saved: stp s8, s9 would save too little)
//
//  ---------------------------------------------------------------------------------
//  2. STRUCT FIELD OFFSETS: .equ
//  ---------------------------------------------------------------------------------
//
//  A struct is its fields one after another, each at a multiple of its own size ("alignment"),
//  and the whole struct a multiple of its biggest field. int / float / enum: 4 bytes. Pointer
//  and long / double: 8 bytes. The gaps are called padding.
//
//      C                                   ARM64                       Python (ctypes)
//      struct Sample {                     .equ S_KIND,  0             class Sample(Structure):
//          char   kind;      // 0          .equ S_COUNT, 4               _fields_ = [("kind", c_char),
//          int    count;     // 4 (3 gap)  .equ S_VALUE, 8                          ("count", c_int),
//          double value;     // 8          .equ S_SIZE,  16                         ("value", c_double)]
//      };                    // size 16
//      offsetof(Sample, value)             ldr d0, [x0, #S_VALUE]      Sample.value.offset
//
//  .equ names the number once (a4_3), the code then reads  ldr w0, [x0, #S_COUNT]  instead of
//  a magic 4. Work the numbers out on paper (kind: 0; count: next multiple of 4 after 1 = 4;
//  value: next multiple of 8 after 8 = 8; size: 16), then let the C compiler confirm with
//  offsetof: the driver does that for the Box of warm-up 3, and make test (test_layout) does
//  it for the game's structs.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    expecting a Vec2 in x0           no message: the Vec2 is in s0 and s1; x0 holds something
//                                     else, so you compute with garbage.
//    a float kept in s16 over bl _cosf    no message: s16 is scratch, cosf may overwrite it,
//                                     and the result is wrong only sometimes. Use d8-d15.
//    ldr s0, [x0, #4]  when the field is at 8   no message: you read padding or the field
//                                     before it (the driver's Box shows it).
//    stp d8, d9, [sp, #-16]! without a frame or without matching ldp   sp is not back where
//                                     it was: the check in tests/callee_check.s reports it.
//
// =====================================================================================
//  THE CODE (C calls these: see x_a6_3_floats_in_calls.c)
// =====================================================================================

        .equ    S_KIND,  0
        .equ    S_COUNT, 4
        .equ    S_VALUE, 8
        .equ    S_SIZE,  16

        .equ    P_X,     0              // struct Player { Vec2 pos; float angle; }
        .equ    P_Y,     4              // the driver's copy: pos.x 0, pos.y 4, angle 8
        .equ    P_ANGLE, 8

        .text

// Worked example 1. float vec_len(Vec2 v): sqrt(x*x + y*y). v arrives in s0 and s1.
        .global _vec_len
        .p2align 2
_vec_len:
        fmul    s2, s0, s0
        fmadd   s2, s1, s1, s2
        fsqrt   s0, s2
        ret

// Worked example 2. Vec2 vec_scale(Vec2 v, float k): v is s0, s1; k is s2. The result is
// ALSO two floats: s0, s1.
        .global _vec_scale
        .p2align 2
_vec_scale:
        fmul    s0, s0, s2
        fmul    s1, s1, s2
        ret

// Worked example 3. long sample_count(const Sample *s) and double sample_value(const Sample *s):
// fields read at their offsets. The pointer is x0 (integer list); the double result is d0.
        .global _sample_count
        .p2align 2
_sample_count:
        ldrsw   x0, [x0, #S_COUNT]      // an int field, widened to the long result
        ret

        .global _sample_value
        .p2align 2
_sample_value:
        ldr     d0, [x0, #S_VALUE]
        ret

// Worked example 4. void player_step(Player *p, float dt): moves p one step along its angle:
//      p->pos.x += cosf(p->angle) * dt;     p->pos.y += sinf(p->angle) * dt;
// It CALLS cosf / sinf, so it needs a frame, and dt and the angle have to survive the calls:
// they live in s8-s10 (saved as d8-d10), the pointer in x19 (saved too).
        .global _player_step
        .p2align 2
_player_step:
        stp     x29, x30, [sp, #-48]!
        mov     x29, sp
        stp     d8, d9, [sp, #16]
        str     d10, [sp, #32]
        str     x19, [sp, #40]
        mov     x19, x0                 // p
        fmov    s10, s0                 // dt
        ldr     s8, [x19, #P_ANGLE]     // angle
        fmov    s0, s8
        bl      _cosf                   // s0 = cos(angle); s8-s10 and x19 survive
        fmov    s9, s0
        fmov    s0, s8
        bl      _sinf                   // s0 = sin(angle)
        ldr     s1, [x19, #P_X]
        fmadd   s1, s9, s10, s1         // x = cos * dt + x
        str     s1, [x19, #P_X]
        ldr     s1, [x19, #P_Y]
        fmadd   s1, s0, s10, s1         // y = sin * dt + y
        str     s1, [x19, #P_Y]
        ldr     x19, [sp, #40]
        ldr     d10, [sp, #32]
        ldp     d8, d9, [sp, #16]
        ldp     x29, x30, [sp], #48
        ret

// TODO(you) warm-up 1: float dot(Vec2 a, Vec2 b): a.x*b.x + a.y*b.y. a = s0, s1; b = s2, s3.
//   fmul + fmadd. The driver prints dot((1,2), (3,4)) = 11.000

// TODO(you) warm-up 2: Vec2 vec_add(Vec2 a, Vec2 b): the sum, returned in s0, s1.
//   Careful: write s0 only after you have used a.x and b.x (fadd s0, s0, s2 is fine).
//   The driver prints vec_add((1,2), (3,4)) = (4.000, 6.000)

// TODO(you) warm-up 3: offsets of  struct Box { int id; float *data; float w, h; }  (the
//   driver declares it exactly so). Work them out on paper, then replace the 0s below
//   (the driver compares with offsetof), and write
//   float box_h(const Box *b)   returning b->h (one ldr). Box in the driver: h = 7.5.
//   The driver prints the table: id data w h size, and  box_h = 7.500.
        .equ    BOX_ID,   0             // TODO(you)
        .equ    BOX_DATA, 0             // TODO(you)
        .equ    BOX_W,    0             // TODO(you)
        .equ    BOX_H,    0             // TODO(you)
        .equ    BOX_SIZE, 0             // TODO(you)

// The table the driver reads (leave it as it is):
        .section __TEXT,__const
        .p2align 2
        .global _box_layout
_box_layout:
        .word   BOX_ID, BOX_DATA, BOX_W, BOX_H, BOX_SIZE

        .text
// Stubs so the driver links before you start (replace each with your function):
        .global _dot
        .p2align 2
_dot:
        ret
        .global _vec_add
        .p2align 2
_vec_add:
        ret
        .global _box_h
        .p2align 2
_box_h:
        ret
