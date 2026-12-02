// =====================================================================================
//  LESSON A0.1: registers, mov, add, sub, neg, ret
//  Run it:  make a0_1_registers          (inside ~/Desktop/code/assembly/raycast)
//  Driver:  lessons/a0/x_a0_1_registers.c (the C program that calls these functions and
//           prints what they return: there's no printing in assembly until A1)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. WHAT A REGISTER IS
//  ---------------------------------------------------------------------------------
//
//  A register is a 64-bit variable built into the CPU. There are 31 of them, numbered
//  0 ... 30. They have no names and no types: the SAME register holds a pointer in one
//  instruction and a counter in the next. You decide what each one means, and you write
//  that down in a comment, because nobody else will.
//
//      x5   all 64 bits of register 5       like a C  long   (or a pointer)
//      w5   only the LOW 32 bits of it      like a C  int
//
//      x5:  [ upper 32 bits  |  lower 32 bits ]
//                              \____ w5 ____/
//
//  RULE: writing a w register sets the upper 32 bits of the x register to ZERO.
//        `mov w5, #7` leaves x5 = 7, whatever was in it before.
//
//  Python has no such thing (its ints never overflow); C does: an int is 32 bits and wraps.
//
//  ---------------------------------------------------------------------------------
//  2. HOW C CALLS YOUR FUNCTION (a preview; the full rules are lesson A2)
//  ---------------------------------------------------------------------------------
//
//      long add3(long a, long b, long c);       C calls it like any C function
//
//      a arrives in x0, b in x1, c in x2      (arguments 1..8 arrive in x0..x7)
//      you put the result in x0, then `ret`   (ret jumps back to the caller)
//
//  For an `int` argument you use w0, w1, ... and return in w0.
//
//  ---------------------------------------------------------------------------------
//  3. THE FIRST INSTRUCTIONS
//  ---------------------------------------------------------------------------------
//
//      ASM                    C                    Python
//      --------------------   ------------------   ----------------
//      mov  x0, #5            x0 = 5;              x0 = 5
//      mov  x0, x1            x0 = x1;             x0 = x1
//      add  x0, x1, x2        x0 = x1 + x2;        x0 = x1 + x2
//      add  x0, x0, #1        x0 += 1;             x0 += 1
//      sub  x0, x1, x2        x0 = x1 - x2;        x0 = x1 - x2
//      neg  x0, x1            x0 = -x1;            x0 = -x1
//      ret                    return x0;           return x0
//
//    - The DESTINATION comes first, like the left side of `=`.
//    - Most arithmetic takes THREE operands: destination, left, right. The destination may
//      be one of the others (`add x0, x0, #1`).
//    - A number written in the instruction is an "immediate" and starts with #.
//      add/sub immediates must be 0 ... 4095 (bigger ones: lesson A1).
//    - All operands must be the same size: all x, or all w.
//
//  ---------------------------------------------------------------------------------
//  4. THE SHAPE OF A FUNCTION THAT C CAN CALL
//  ---------------------------------------------------------------------------------
//
//          .text                  this is code (not data)
//          .global _add3          make the name visible to the linker (= not `static` in C)
//          .p2align 2             start at an address that is a multiple of 4
//      _add3:                     the label: the function's name with a "_" in front
//          add     x0, x0, x1     (macOS puts "_" in front of every C-level name:
//          add     x0, x0, x2      C's add3 is _add3 in assembly)
//          ret
//
//  `//` starts a comment, like in C.
//
//  ---------------------------------------------------------------------------------
//  5. HOW THIS PROGRAM IS BUILT (what `make a0_1_registers` prints)
//  ---------------------------------------------------------------------------------
//
//      clang -g -Ilessons -c lessons/a0/a0_1_registers.s -o .build/lesson/a0_1_registers.o
//            ^ assemble: your text -> machine code (4 bytes per instruction)
//      clang ... -c lessons/a0/x_a0_1_registers.c -o .build/lesson/x_a0_1_registers.o
//            ^ compile the C driver
//      clang ... .build/lesson/x_a0_1_registers.o .build/lesson/a0_1_registers.o -o .build/a0_1_registers
//            ^ link: the driver's call to add3 gets connected to your _add3
//
//  ---------------------------------------------------------------------------------
//  6. TRY IT IN lldb (the debugger: you'll use it in every step)
//  ---------------------------------------------------------------------------------
//
//      make a0_1_registers                       (builds .build/a0_1_registers)
//      lldb .build/a0_1_registers
//      (lldb) breakpoint set -n add3 -K false    stop at add3's FIRST instruction
//      (lldb) run
//               -> 111   add  x0, x0, x1        lldb shows your source line, -> = next to run
//      (lldb) register read x0 x1 x2
//               x0 = 0x000000000000000a          the three arguments 10, 20, 30, in hex
//               x1 = 0x0000000000000014
//               x2 = 0x000000000000001e
//      (lldb) stepi                              run ONE instruction
//      (lldb) register read x0
//               x0 = 0x000000000000001e          30 = 10 + 20
//      (lldb) continue                           run to the end
//      (lldb) quit
//
//  -K false: without it, lldb skips what it guesses is "setup code" at the start of a
//  function and stops one instruction later (add3 + 4). In assembly there is no setup code
//  to skip, so always add -K false.
//  register read prints hex. `register read -f d x0` prints decimal.
//  The first time, macOS may ask for your password to let lldb control a program.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .text

// ---- Worked example 1:  long add3(long a, long b, long c)  ->  a + b + c
        .global _add3
        .p2align 2
_add3:                                  // x0 = a, x1 = b, x2 = c
        add     x0, x0, x1              // x0 = a + b
        add     x0, x0, x2              // x0 = a + b + c
        ret                             // the caller finds the result in x0

// ---- Worked example 2:  int wrap32(void)  ->  0
// A 32-bit register wraps around: 0xFFFFFFFF + 1 does not fit, so it becomes 0.
        .global _wrap32
        .p2align 2
_wrap32:
        mov     w0, #-1                 // w0 = 0xFFFFFFFF (= -1 as an int)
        add     w0, w0, #1              // 0xFFFFFFFF + 1 = 0x1_00000000: the 1 falls off
        ret

// ---- Worked example 3:  long top_half_cleared(void)  ->  7
// Writing w0 clears the top half of x0.
        .global _top_half_cleared
        .p2align 2
_top_half_cleared:
        mov     x0, #-1                 // x0 = 0xFFFFFFFFFFFFFFFF (all 64 bits set)
        mov     w0, #7                  // w0 = 7, AND the upper 32 bits of x0 become 0
        ret                             // C sees 7, not 0xFFFFFFFF00000007

// ---- Worked example 4:  long negate_sum(long a, long b)  ->  -(a + b)
        .global _negate_sum
        .p2align 2
_negate_sum:
        add     x0, x0, x1
        neg     x0, x0
        ret

// =====================================================================================
//  COMMON MISTAKES (all reproduced on this Mac with Apple clang 21)
// =====================================================================================
//
//  1. Mixing sizes:            add  x0, w1, w2
//       error: invalid operand for instruction
//               add x0, w1, w2
//                       ^
//
//  2. A constant that doesn't fit a mov:      mov  x0, #0x12345
//       error: expected compatible register or logical immediate
//     (mov can only build some patterns in one instruction; A1 shows movz/movk for the rest)
//
//  3. An add/sub immediate above 4095:        sub  x0, x1, #5000
//       error: expected compatible register, symbol or integer in range [0, 4095]
//
//  4. Forgetting `ret`. Nothing stops the CPU at the end of your function: it runs straight
//     into whatever comes next in memory. Delete the `ret` of add3: no message at all, but
//     add3 falls into wrap32's instructions, and the driver prints
//       add3(10, 20, 30) = 0
//     Delete the `ret` of negate_sum: it falls into the double_it stub and prints
//       negate_sum(3, 4) = 0
//     Delete the `ret` of the LAST function in the file (w_add): it runs into whatever the
//     linker put after your code. Here that happens to be the linker's jump to printf, so
//     nothing visible happens: pure luck. In a program of your own (lesson A1) the same
//     mistake ends with  zsh: illegal hardware instruction  (make: ... Illegal instruction: 4).
//
//  5. Forgetting `.global _add3`. The label is then private to this file, and the linker
//     can't connect the driver's call to it:
//       Undefined symbols for architecture arm64:
//         "_add3", referenced from:
//             _main in x_a0_1_registers.o
//       ld: symbol(s) not found for architecture arm64
//       clang: error: linker command failed with exit code 1 (use -v to see invocation)
//
// =====================================================================================
//  YOUR TURN. Each function below is a "stub": it returns 0 so the program builds and
//  runs before you start. Replace the stub line with your own instructions.
// =====================================================================================

// TODO(you) 1:  long double_it(long v)  ->  v * 2, using one add (no multiply yet)
//               The driver prints  double_it(21) = 42
        .global _double_it
        .p2align 2
_double_it:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// TODO(you) 2:  long diff(long a, long b)  ->  a - b
//               The driver prints  diff(5, 8) = -3
        .global _diff
        .p2align 2
_diff:
        mov     x0, #0                  // stub: replace this line with your code
        ret

// TODO(you) 3:  int w_add(int a, int b)  ->  a + b, in 32-bit registers
//               The driver prints  w_add(2147483647, 1) = -2147483648
//               Then write ONE sentence here explaining why it isn't 2147483648:
//               ...
        .global _w_add
        .p2align 2
_w_add:
        mov     w0, #0                  // stub: replace this line with your code
        ret

// =====================================================================================
//  EXPECTED OUTPUT (after the three TODOs; before them the last three lines show 0)
//
//   add3(10, 20, 30) = 60
//   wrap32() = 0
//   top_half_cleared() = 7
//   negate_sum(3, 4) = -7
//   double_it(21) = 42
//   diff(5, 8) = -3
//   w_add(2147483647, 1) = -2147483648
// =====================================================================================
