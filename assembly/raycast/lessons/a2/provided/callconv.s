// callconv.s: three functions C calls, each testing one rule of the calling convention (A2).
// C sees them as (lessons/a2/x_callconv_main.c and tests/a2/test_callconv.c):
//
//     long sum10(long a, long b, long c, long d, long e, long f, long g, long h, long i, long j);
//     long apply_sum(const long *arr, long n, long (*fn)(long));   fn(arr[0]) + ... + fn(arr[n-1])
//     void report(const char *label, long value);                  printf("%-12s%8ld\n", label, value)
//
// Check with  make test-a2  (it also runs make check-symbols) and  make callconv.
// Loop labels: start them with L (Lloop:), so they stay out of the symbol table (lesson a2_3).

        .text

// -------------------------------------------------------------------------------------
// TODO(you): _sum10
//   How to approach it: draw the stack ON ENTRY: a..h are in x0..x7, i is at [sp], j at
//   [sp, #8] (lesson a2_1 section 3). sum10 calls nothing, so it needs no frame record:
//   [sp] is still exactly where C put the 9th argument.
//   Check: the three sum10 lines, including "stack args".
//   HINT 1: eight adds for the registers, then two loads.
//   HINT 2: ldp x9, x10, [sp]    loads i and j in one instruction.
//   HINT 3: add x0, x0, x1 ... add x0, x0, x7, then add x9 and x10, ret.
        .global _sum10
        .p2align 2
_sum10:
        mov     x0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _apply_sum (x0 = arr, x1 = n, x2 = fn)
//   How to approach it: list what must SURVIVE each  blr fn  (any call may destroy x0-x18):
//   arr, n, fn and the running total. Four values -> four callee-saved registers x19-x22,
//   which you must save first and restore at the end. Frame: 16 (x29/x30) + 32 (x19-x22) = 48.
//   n = 0: return 0 without calling fn.
//   Check: the apply_sum lines, and "apply_sum: x19-x28 and sp preserved".
//   HINT 1: lesson a2_1 warm-up 3 (call_twice) is the same idea with two values.
//   HINT 2: stp x29, x30, [sp, #-48]! / mov x29, sp / stp x19, x20, [sp, #16] / stp x21, x22, [sp, #32]
//   HINT 3: total = 0; cbz n, Ldone; Lloop: ldr x0, [x19], #8 / blr x21 / add x22, x22, x0 /
//           subs x20, x20, #1 / b.ne Lloop; Ldone: mov x0, x22; restore in reverse order; ret.
        .global _apply_sum
        .p2align 2
_apply_sum:
        mov     x0, #0
        ret

// -------------------------------------------------------------------------------------
// TODO(you): _report (x0 = label, x1 = value)
//   How to approach it: printf is VARIADIC: on Apple, label and value go on the STACK, in two
//   8-byte slots starting at [sp] (lesson a2_2), and x0 is the format string. Frame record,
//   then 16 more bytes for the two slots.
//   Check: the three report lines, "report: x19-x28 and sp preserved", and make check-symbols
//   ("U _printf").
//   HINT 1: lesson a2_2 worked example 2.
//   HINT 2: sub sp, sp, #16 / stp x0, x1, [sp]   (store label and value BEFORE x0 becomes fmt)
//   HINT 3: the format "%-12s%8ld\n" in .cstring under an L label; adrp/add it into x0;
//           bl _printf; add sp, sp, #16; restore; ret.
        .global _report
        .p2align 2
_report:
        ret
