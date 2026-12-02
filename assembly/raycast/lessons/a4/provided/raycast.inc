// raycast.inc: constants and macros shared by your game .s files (A4; grows in A6 and A9).
// A .s file uses them after the line
//
//      .include "raycast.inc"
//
// (the Makefile passes -Ilessons, so the assembler finds this file). It holds only .equ and
// .macro lines: they produce no bytes by themselves, so every file may include it.

        .equ    WIDTH, 320              // pixels per row (WIDTH in draw.h)

// -------------------------------------------------------------------------------------
// TODO(you), A4 STEP 1:
//   HEIGHT        rows in the picture (draw.h)
//   ROW_BYTES     bytes from one row to the next
//   PIXEL_COUNT   pixels in the whole picture
//   .macro CHANNEL dst, src, lsb    puts the 8-bit channel of \src that starts at bit \lsb
//                                   into \dst (CHANNEL w9, w0, 8 -> the green of w0)
//   How to approach it: the three numbers are in draw.h; the macro is ONE instruction from
//   lesson a4_1. Lesson a4_3 shows .equ and .macro.
//   HINT 1: a row is 320 pixels of 4 bytes.
//   HINT 2: .equ accepts expressions:  .equ ROW_BYTES, WIDTH * 4
//   HINT 3: inside the macro the arguments are written \dst, \src and #\lsb:  ubfx \dst, \src, #\lsb, #8
