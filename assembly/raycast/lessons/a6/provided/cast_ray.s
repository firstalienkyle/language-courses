// cast_ray.s: asm_cast_ray, the assembly twin of cast_ray() in your C course's ray.c (A6).
// C sees it as (lessons/asm.h):
//
//     bool asm_cast_ray(const Map *map, Vec2 origin, Vec2 dir, RayHit *hit);
//
//     The DDA of C milestone M5, step for step, same tie rule, same results. true = the ray
//     hit a wall (and *hit is filled), false = it left the map. hit may be NULL.
//
// Check with  make test-a6  (test_ray), then  make run  (Tab to ASM).

        .include "raycast.inc"
        .text

// -------------------------------------------------------------------------------------
// TODO(you): _asm_cast_ray
//   Arguments:  x0 = map   s0, s1 = origin.x, origin.y   s2, s3 = dir.x, dir.y   x1 = hit
//   Result:     w0 = 1 (hit a wall) or 0 (left the map).     Calls nothing: no frame needed.
//
//   How to approach it: first copy the algorithm of your C cast_ray (the pseudo-code from
//   C milestone M5) into a comment here. Then give every variable a register BEFORE typing
//   code, and write down which one is which at the top (these are free to use: x8-x17 and
//   s0-s7, s16-s31; the arguments s0-s3, x0, x1 you keep as they are, you need them at the
//   end):
//
//       w9, w10    map_x, map_y            s4, s5    delta_x, delta_y
//       w11, w12   step_x, step_y          s6, s7    side_x, side_y
//       w13        side (0 or SIDE_NS)     s16       t (the distance of the last crossing)
//       x14        map->tiles              s17       1.0       s18  1e30     s19  scratch
//       w15        map->width              w16       map->height
//       w8, w17    scratch for the tile index and the tile
//
//   Write it in this order, checking in lldb after each part (see the guide, STEP 2):
//     PART 1  start tile: map_x, map_y = floor of origin (floor, not "cut the fraction")
//     PART 2  deltas: delta = dir == 0 ? 1e30 : |1 / dir|, for x and for y
//     PART 3  steps and first sides: dir < 0 -> step -1, side = (origin - map) * delta;
//             otherwise step +1, side = (map + 1 - origin) * delta
//     PART 4  the loop: x if side_x < side_y, else y; then the outside test, then the tile
//     PART 5  fill *hit (unless hit is NULL), and the result
//
//   The tile is read straight from the struct: tiles[map_y * width + map_x], each tile 4 bytes
//   (A3's  madd  and  [base, index, lsl #2]). map_x and map_y are signed ints: -1 must count
//   as "outside".
//
//   HINT 1 (parts 1-3): lesson a6_2 warm-up 3 is the floor; a6_1 warm-up 3 and a6_2 warm-up 2
//          are the delta. The start of side_x for dir.x < 0 uses origin.x - map_x, so you
//          need map_x back as a float: scvtf. The structure of part 3 (twice, once per axis):
//              fcmp  s2, #0.0
//              b.mi  Lneg_x
//              ... step +1, side = (map_x + 1 - origin.x) * delta_x ...
//              b     Lx_done
//          Lneg_x: ... step -1, side = (origin.x - map_x) * delta_x ...
//          Lx_done:
//   HINT 2 (what each part is made of):
//              fcvtms  w9, s0                 floor of origin.x
//              fdiv    s4, s17, s2            1.0 / dir.x  (s17 = 1.0)
//              fabs    s4, s4
//              fcmp    s2, #0.0               dir.x == 0 ?
//              fcsel   s4, s18, s4, eq        then 1e30 (s18) instead
//          the outside test for map_x:  cmp w9, w15 / b.hs Loutside   (b.hs is UNSIGNED, so
//          -1 looks huge and is caught too); same for map_y with w16.
//   HINT 3 (the loop and the end):
//          Lloop:  fcmp  s6, s7
//                  b.mi  Lstep_x               (STRICTLY less: b.mi, not b.ls / b.le)
//          y step: fmov s16, s7 / fadd s7, s7, s5 / add w10, w10, w12 / mov w13, #SIDE_NS
//                  b Lcheck
//          Lstep_x: the same for x, with side = 0 (mov w13, #0)
//          Lcheck: outside? -> mov w0, #0 and jump to the end part; else
//                  madd w8, w10, w15, w9 / ldr w17, [x14, w8, sxtw #2] / cmp w17, #TILE_WALL /
//                  b.ne Lloop, then mov w0, #1.
//          End:    cbz x1, Ldone  (NULL: store nothing!) / str s16, [x1, #RAYHIT_DISTANCE] /
//                  the point: fmadd s19, s2, s16, s0 (= dir.x * t + origin.x) / str ... /
//                  the three ints. Then ret with w0 as set above. Use the names
//                  RAYHIT_..., MAP_..., never a bare number.
//   Check: make test-a6, the lines of test_ray in the order in the guide.
        .global _asm_cast_ray
        .p2align 2
_asm_cast_ray:
        mov     w0, #0                  // stub: delete this line and the ret when you write yours
        ret
