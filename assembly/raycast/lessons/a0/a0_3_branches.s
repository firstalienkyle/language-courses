// =====================================================================================
//  LESSON A0.3: labels, branches, flags, loops
//  Run it:  make a0_3_branches          (driver: lessons/a0/x_a0_3_branches.c)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. LABELS AND b (goto)
//  ---------------------------------------------------------------------------------
//
//  The CPU runs instructions one after another. A BRANCH makes it continue somewhere else.
//  A label (a name followed by a colon) names an address you can branch to.
//
//      ASM                 C                     Python
//      ---------------     -------------------   ------------------------
//      b    Lagain         goto again;           (no goto: Python only has loops)
//      Lagain:             again:
//
//  Assembly has no if, while or for. Every one of them is built from labels and branches.
//  Name your labels with a capital L in front (Lloop, Ldone): lesson A2 explains why.
//
//  ---------------------------------------------------------------------------------
//  2. FLAGS: THE CPU REMEMBERS THE LAST COMPARISON
//  ---------------------------------------------------------------------------------
//
//  `cmp x0, x1` computes x0 - x1, throws the result away, and keeps four FLAGS about it:
//
//      N  the result was Negative          Z  the result was Zero (so x0 == x1)
//      C  Carry (unsigned: x0 >= x1)       V  oVerflow (signed result didn't fit)
//
//  A conditional branch b.<cond> then looks at the flags:
//
//      cmp  x0, x1             then        C (signed long)     Python
//      ----------------------------------- ------------------- -------------
//      b.eq  L     jump if x0 == x1        if (x0 == x1)        if x0 == x1
//      b.ne  L     jump if x0 != x1        if (x0 != x1)        if x0 != x1
//      b.lt  L     jump if x0 <  x1        if (x0 <  x1)        if x0 <  x1
//      b.le  L     jump if x0 <= x1        ...
//      b.gt  L     jump if x0 >  x1
//      b.ge  L     jump if x0 >= x1
//
//  (lt/le/gt/ge are for SIGNED numbers. Lesson A3 adds the unsigned ones.)
//
//  Some instructions set the flags AND keep their result: they end in s.
//      subs x1, x1, #1         x1 = x1 - 1, and Z = 1 if x1 became 0
//      adds x0, x0, x1         x0 = x0 + x1, and the flags describe the sum
//  Plain sub/add do NOT touch the flags. That's on purpose: you can do arithmetic between
//  the compare and the branch without destroying the comparison.
//
//  Two branches that need no flags at all:
//      cbz   x1, L             jump if x1 == 0      ("compare and branch if zero")
//      cbnz  x1, L             jump if x1 != 0
//
//  ---------------------------------------------------------------------------------
//  3. AN if / else
//  ---------------------------------------------------------------------------------
//
//      C                         ASM (x0 = a, x1 = b)            Python
//      ----------------------    -----------------------------   ------------------
//      if (a < b) {              cmp   x0, x1                    if a < b:
//          a = b;                b.ge  Lskip   // OPPOSITE test       a = b
//      }                         mov   x0, x1
//                                Lskip:
//
//  Notice: you branch AROUND the body, so the test is the opposite of C's (lt -> ge).
//
//  ---------------------------------------------------------------------------------
//  4. LOOPS, TWO WAYS
//  ---------------------------------------------------------------------------------
//
//    TEST AT THE TOP (C's while)            TEST AT THE BOTTOM (C's do/while)
//      while (n != 0) {                       if (n == 0) goto done;  <- the guard
//          total += n;                        do {
//          n--;                                   total += n;
//      }                                          n--;
//                                             } while (n != 0);
//    Lloop:                                   cbz   x0, Ldone
//      cbz   x0, Ldone                      Lloop:
//      add   x1, x1, x0                       add   x1, x1, x0
//      sub   x0, x0, #1                       subs  x0, x0, #1
//      b     Lloop                            b.ne  Lloop
//    Ldone:                                 Ldone:
//      (2 branches per round)                 (1 branch per round: what compilers do)
//
//  Python's version:   while n != 0:  total += n;  n -= 1
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .text

// ---- Worked example 1:  long count_up_sum(long n)  ->  1 + 2 + ... + n  (0 if n <= 0)
        .global _count_up_sum
        .p2align 2
_count_up_sum:                          // x0 = n (counts down), x1 = total
        mov     x1, #0
        cmp     x0, #0
        b.le    Lcus_done               // n <= 0: skip the loop, total stays 0
Lcus_loop:
        add     x1, x1, x0              // total += n
        subs    x0, x0, #1              // n -= 1, and set Z if it became 0
        b.ne    Lcus_loop               // not zero yet: go round again
Lcus_done:
        mov     x0, x1                  // result in x0
        ret

// ---- Worked example 2:  long max2(long a, long b)
        .global _max2
        .p2align 2
_max2:
        cmp     x0, x1
        b.ge    Lmax_done               // a >= b: a (in x0) is already the answer
        mov     x0, x1                  // otherwise the answer is b
Lmax_done:
        ret

// ---- Worked example 3:  long count_set_values(const long *a, long n)  ->  how many a[i] != 0
        .global _count_set_values
        .p2align 2
_count_set_values:                      // x0 = pointer, x1 = elements left, x2 = count
        mov     x2, #0
        cbz     x1, Lcsv_done           // n == 0: don't read anything
Lcsv_loop:
        ldr     x3, [x0], #8            // x3 = *a++
        cbz     x3, Lcsv_next           // zero: don't count it
        add     x2, x2, #1
Lcsv_next:
        subs    x1, x1, #1
        b.ne    Lcsv_loop
Lcsv_done:
        mov     x0, x2
        ret

// =====================================================================================
//  COMMON MISTAKES (reproduced on this Mac)
// =====================================================================================
//
//  1. A typo in a label name:       b.ne  Lcus_lop        (instead of Lcus_loop)
//       lessons/a0/a0_3_branches.s:195:1: error: assembler local symbol 'Lcus_lop' not defined
//     The line number points near the END of the file (where the assembler noticed);
//     search the file for the name. A typo in a label WITHOUT the L, like `b.ne loopp`, gives
//       error: conditional branch requires assembler-local label. 'loopp' is external.
//     (the assembler thinks the name might come from another file, which a conditional
//     branch can't reach; the file name in front may be a temporary copy in /var/folders).
//
//  2. sub instead of subs before b.ne. sub doesn't set the flags, so b.ne keeps looking at
//     an OLD comparison (in count_up_sum: cmp x0, #0 said "not equal") and the loop never
//     ends. The program hangs: press Ctrl+C. make then prints
//       make: *** [a0_3_branches] Interrupt: 2
//
//  3. Forgetting the n == 0 guard. Delete the `cbz x1, Lcsv_done` line in count_set_values.
//     The driver's second call passes n = 0: the loop reads a[0] anyway, then subs turns 0
//     into -1, and x1 never comes back to 0. The loop walks up through memory until it hits
//     an address that doesn't exist. This driver is built with the sanitizer, which catches
//     the crash and even names your line (it calls it a stack overflow because the array
//     lives on the stack):
//       AddressSanitizer:DEADLYSIGNAL
//       ==63302==ERROR: AddressSanitizer: stack-overflow on address 0x00016b940000 ...
//           #0 0x0001044c0cbc in count_set_values a0_3_branches.s:123
//       make: *** [a0_3_branches] Error 134
//     Without the sanitizer (lesson A1's programs) the same crash reads
//       zsh: segmentation fault  ./.build/...
//     sum.s has exactly this trap: the test calls it with n = 0.
//
// =====================================================================================
//  YOUR TURN
// =====================================================================================

// TODO(you) 1:  long countdown_steps(long n)  ->  how many times `subs ..., #1` runs before
//               the value reaches 0 (n >= 1). Use subs + b.ne and a counter.
//               The driver prints  countdown_steps(7) = 7
        .global _countdown_steps
        .p2align 2
_countdown_steps:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// TODO(you) 2:  long abs_val(long v)  ->  |v|   (cmp, a branch, neg)
//               The driver prints  abs_val(-5) = 5   and   abs_val(5) = 5
        .global _abs_val
        .p2align 2
_abs_val:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// TODO(you) 3:  long find_index(const long *a, long n, long v)
//               -> the index of the first element equal to v, or -1 if there is none.
//               Keep the index in a register that starts at 0; mov x0, #-1 is allowed.
//               The driver prints  find_index({4, 8, 15}, 15) = 2   and   find 9 -> -1
        .global _find_index
        .p2align 2
_find_index:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// =====================================================================================
//  EXPECTED OUTPUT (after the three TODOs; before them the last four lines show 0)
//
//   count_up_sum(4) = 10
//   count_up_sum(-3) = 0
//   max2(3, 9) = 9
//   max2(-2, -8) = -2
//   count_set_values({3, 0, 7, 0, 1}) = 3
//   count_set_values(s, 0) = 0
//   countdown_steps(7) = 7
//   abs_val(-5) = 5
//   abs_val(5) = 5
//   find_index({4, 8, 15}, 15) = 2
//   find_index({4, 8, 15}, 9) = -1
// =====================================================================================
