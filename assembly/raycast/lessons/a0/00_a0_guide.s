// =====================================================================================
//  STEP A0: ADDING UP AN ARRAY                                    (comments only)
// =====================================================================================
//
//  WHAT YOU'LL BUILD
//    Your first assembly function that C calls:   long sum_array(const long *arr, long n);
//    It lives in lessons/sum.s (already there, with a TODO). A C test calls it with eight
//    different arrays and compares the answers with a C version. Then you watch it run,
//    one instruction at a time, in lldb.
//
//    What you'll see at the end:
//        make test-a0
//        test_sum: sum_array from lessons/sum.s
//          ok    1..5
//          ...
//          ok    1..1000
//        all checks passed
//
//  ---------------------------------------------------------------------------------
//  THE BIG PICTURE: WHAT A CPU ACTUALLY DOES
//  ---------------------------------------------------------------------------------
//
//    C you know                                What the CPU really has
//    ------------------------------------      -----------------------------------------
//    variables with names and types            31 registers x0..x30, 64 bits each, no types
//    arrays, structs, pointers                 memory: one huge array of bytes
//    for, while, if                            "jump to that address", maybe only if a flag says so
//    return value                              "the caller looks in x0"
//
//    Every C line you've written became a few of these instructions. clang did that for you;
//    now you do it by hand. Here is sum_array three ways:
//
//    Python                         C                                    ASM (what you'll write)
//    ---------------------------    -----------------------------------  -----------------------
//    def sum_array(arr, n):         long sum_array(const long *arr,      x0 = arr, x1 = n
//        total = 0                                 long n) {             x2 = total
//        i = 0                          long total = 0;                  (the guard: n == 0?)
//        while n != 0:                  while (n != 0) {                 loop: load *arr, arr += 8
//            total += arr[i]                total += *arr++;                   total += it
//            i += 1                         n--;                               n -= 1 (set flags)
//            n -= 1                     }                                      n != 0? -> loop
//        return total                   return total;                    x0 = total, ret
//                                   }
//
//    The registers when C calls sum_array:
//
//        x0 = arr   (an ADDRESS: where element 0 starts in memory)
//        x1 = n     (how many elements)
//        x30 = where to go back to (ret uses it: don't touch it this step)
//
//    Memory, for arr = {1, 2, 3}:
//
//        address:  arr     arr+8    arr+16
//                 [  1  ] [  2  ]  [  3  ]      each long is 8 bytes, so the next element
//                                                is 8 BYTES further, not 1
//
//  ---------------------------------------------------------------------------------
//  STEP-BY-STEP
//  ---------------------------------------------------------------------------------
//
//  STEP 1  Lessons (read, run, do the TODO(you)s until the output matches EXPECTED OUTPUT):
//            make a0_1_registers      registers, mov, add, sub, ret        (+ lldb, section 6)
//            make a0_2_memory         ldr, str, byte offsets, post-index
//            make a0_3_branches       flags, cmp, b.cond, cbz, subs, loops
//          In each file, break one thing from its COMMON MISTAKES on purpose and read the
//          message, then undo it.
//
//  STEP 2  lessons/sum.s: write sum_array.
//            C prototype:   long sum_array(const long *arr, long n);
//            In:            x0 = arr, x1 = n
//            Out:           x0 = the sum (it wraps around like C's unsigned long: no checks)
//            May use:       x2 ... x15 freely (scratch registers)
//            Must:          - return 0 WITHOUT reading memory when n == 0 (arr may be NULL)
//                           - use x registers for the values (they can be bigger than 2^32)
//                           - read exactly n elements, not n + 1
//          Run make test-a0 after every change.
//
//  STEP 3  lldb: watch it run (see HOW TO CHECK below for what you should see).
//            lldb .build/tests/test_sum
//            (lldb) breakpoint set -n sum_array -K false
//            (lldb) run
//            (lldb) register read x0 x1            arr (an address like 0x000000016fdfe1c0) and 5
//            (lldb) memory read -f d -s 8 -c 5 $x0 the five longs at arr: 1 2 3 4 5
//            (lldb) stepi                          repeat 5 times; after each one:
//            (lldb) register read x0 x2 x3         watch x0 move by 8 and x2 grow
//            (lldb) continue
//            (lldb) quit
//          Then write, at the bottom of the comment in sum.s, the value of x0 after the first
//          ldr and why it changed by 8.
//
//  STEP 4  Tell Claude in the chat. You'll get a review and two questions (below).
//
//  ---------------------------------------------------------------------------------
//  HOW TO APPROACH sum_array
//  ---------------------------------------------------------------------------------
//
//    1. Write the C loop on paper:  total = 0; while (n != 0) { total += *arr++; n--; }
//    2. Give every C variable a register and write that as a comment at the top:
//         x0 arr, x1 n, x2 total, x3 the value just loaded
//    3. Test-at-the-bottom loop + guard (lesson a0_3, section 4). The guard (n == 0 -> done)
//       goes BEFORE the label of the loop: otherwise n = 0 would still load once.
//    4. The result must end up in x0 (sum.s already has the mov at done:).
//
//    HINT 1 (only if stuck): count_set_values in a0_3 is almost the same loop.
//    HINT 2: guard, then 4 instructions in the loop: ldr (post-index), add, subs, b.ne.
//    HINT 3: the guard is cbz on the register that holds n; the load is the a0_2 post-index
//            form with #8; subs counts n down by 1; b.ne goes back to the loop label.
//
//  ---------------------------------------------------------------------------------
//  HOW TO CHECK
//  ---------------------------------------------------------------------------------
//
//    make test-a0       (or make test: it runs every step you've reached)
//
//    Before you start (the given sum.s returns 0):
//          FAIL  1..5  expected 15, got 0
//          FAIL  mixed signs  expected -20, got 0
//          FAIL  one element  expected 42, got 0
//          ok    empty (n=0)
//          ok    NULL, n=0 (must not load)
//          FAIL  needs x registers  expected 8589934592, got 0
//          FAIL  wraps like C  expected -9223372036854775808, got 0
//          FAIL  1..1000  expected 500500, got 0
//        6 check(s) failed
//        make: *** [test-a0] Error 1
//
//    When it's right: eight "ok" lines and "all checks passed".
//
//    What a FAIL usually means:
//      "NULL, n=0" crashes (Segmentation fault / AddressSanitizer: SEGV)
//                          -> the guard is missing or after the loop label
//      "needs x registers" -> you added w registers (only 32 bits)
//      "1..1000" off by 1001 or "one element" wrong -> the loop runs once too often
//      every result is an address-like number -> the result isn't in x0
//
//    lldb (STEP 3), on the first call (arr = {1, 2, 3, 4, 5}):
//      memory read shows      0x16fdfe1c0: 1   0x16fdfe1c8: 2   ...  (addresses differ per run)
//      after the ldr          x0 is 8 more than before, x3 = 1
//      after the add          x2 = 1
//
//  ---------------------------------------------------------------------------------
//  QUESTIONS (answer them in the chat after the review)
//  ---------------------------------------------------------------------------------
//    1. What would sum_array return for {-1} if you kept the total in w2 instead of x2, and why?
//    2. Why does subs need the s, but cbz doesn't?
//
//  NEXT: lessons/a1/00_a1_guide.s
// =====================================================================================
