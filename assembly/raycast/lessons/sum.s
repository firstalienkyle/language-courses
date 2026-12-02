// sum.s — an assembly function that C code calls.
//
// C sees it as:   long sum_array(const long *arr, long n);
//
// The ARM64 calling convention (the rules C and assembly agree on):
//   x0  = 1st argument  -> arr  (address of the first element)
//   x1  = 2nd argument  -> n    (how many elements)
//   x0  = return value  -> put the sum here before "ret"
//   x2..x15 are scratch registers: you may use them freely.
//
// Each "long" is 8 bytes, so element i lives at address arr + i*8.

        .text
        .global _sum_array
        .p2align 2

_sum_array:
        mov     x2, #0                  // x2 = running total, starts at 0

        // TODO(you): add up the n numbers starting at address x0 into x2.
        //
        // Instructions you'll want:
        //   cbz   x1, done        branch to "done" if x1 == 0
        //   ldr   x3, [x0], #8    load the 8-byte value at x0 into x3,
        //                         THEN add 8 to x0 (moves to the next element)
        //   add   x2, x2, x3      x2 = x2 + x3
        //   subs  x1, x1, #1      x1 = x1 - 1, and set flags (Z flag if result is 0)
        //   b.ne  loop            branch to "loop" if the last result was Not Equal to 0
        //
        // Labels are written like "loop:" on their own line.
        // Watch out: the test calls this with n = 0. Your code must not
        // read any memory in that case.
        //
        // The full instructions for this step are in lessons/a0/00_a0_guide.s.
        // Do the three lesson programs a0_1 ... a0_3 first.
        //
        // How to approach it:
        //   1. Write the loop in C on paper first:
        //          total = 0;  while (n != 0) { total += *arr++; n--; }
        //   2. Decide which register holds what: x0 arr, x1 n, x2 total, x3 the loaded value.
        //   3. Put the n == 0 test BEFORE the loop (lesson a0_3, section 4: test at the bottom
        //      plus a guard), so n = 0 never loads anything.
        //   4. make test-a0 after every change.
        //
        // HINT 1 (only if stuck): the loop body is exactly four instructions, and the guard
        //         in front of it is one more.
        // HINT 2: the shape is   guard / loop: / load / add / count down WITH flags / branch back
        // HINT 3: cbz on x1 to done  ·  loop:  ·  ldr with post-index into x3  ·  add x3 into x2
        //         ·  subs on x1  ·  b.ne to loop   (then the existing done: below)
        //
        // lldb (STEP 3 of the guide): write here the value of x0 after the first ldr, and why:
        //   x0 after the first ldr = ...

done:
        mov     x0, x2                  // return value goes in x0
        ret                             // jump back to the caller (address is in x30)
