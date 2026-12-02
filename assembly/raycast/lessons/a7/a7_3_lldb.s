// =====================================================================================
//  LESSON A7.3: lldb as an assembly debugger
//  Run it:  make a7_3_lldb                 (driver: lessons/a7/x_a7_3_lldb.c)
//  Debug it: lldb .build/a7_3_lldb
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE IDEA: you debug WITHOUT variable names
//  ---------------------------------------------------------------------------------
//
//  You used lldb since A0: breakpoint, run, register read, si. In C you would type
//  "frame variable" and see  i = 3  and  p = 0x...  by NAME. In assembly there are no
//  names or types: only registers and memory. So you ask the two questions yourself:
//      "what is in this register?"   -> register read
//      "what is in this memory?"     -> memory read
//
//      Python                    C (-O0, with names)         assembly (lldb)
//      print(i)                  (lldb) frame variable i     (lldb) register read w3
//      print(p[0:4])             (lldb) p p[0]@4             (lldb) memory read -f x -s 4 -c 4 $x0
//      the line that crashed     the line number             (lldb) disassemble --pc
//
//  ---------------------------------------------------------------------------------
//  2. THE COMMANDS (each transcript below was run on a build of THIS lesson)
//  ---------------------------------------------------------------------------------
//
//  First use may ask you to allow debugging (Developer Mode): check with
//      DevToolsSecurity -status
//  and, if it says disabled, run  sudo DevToolsSecurity -enable  once yourself.
//
//  Start and stop at the function, then look at its code:
//
//      (lldb) breakpoint set -n fill_n
//      Breakpoint 1: where = a7_3_lldb`fill_n + 4, address = 0x0000000100000584
//      (lldb) run
//      Process 27093 stopped
//      * thread #1, queue = 'com.apple.main-thread', stop reason = breakpoint 1.1
//            frame #0: 0x0000000100000584 a7_3_lldb`fill_n at a7_3_lldb.s:94
//      -> 94  	        str     w2, [x0, w3, uxtw #2]   // p[i] = v
//      (lldb) disassemble --pc
//      a7_3_lldb`fill_n:
//      ->  0x100000584 <+4>:  str    w2, [x0, w3, uxtw #2]
//          0x100000588 <+8>:  add    w3, w3, #0x1
//          0x10000058c <+12>: cmp    w3, w1
//          0x100000590 <+16>: b.ls   0x100000584               ; <+4>
//
//  "Where am I" is  disassemble --pc  (the arrow => marks the NEXT instruction to run).
//
//  Registers, flags and memory:
//
//      (lldb) register read x0 w1 w2 w3
//            x0 = 0x000000016fdfe4f8
//            w1 = 0x00000008
//            w2 = 0x00000007
//            w3 = 0x6fdfe51c
//      (lldb) memory read -f x -s 4 -c 10 $x0
//      0x16fdfe4f8: 0x00000000 0x00000000 0x00000000 0x00000000
//      0x16fdfe508: 0x00000000 0x00000000 0x00000000 0x00000000
//      0x16fdfe518: 0x0000abcd 0x00000000
//      (lldb) register read cpsr
//          cpsr = 0x80001000
//      (lldb) register read -f binary cpsr
//          cpsr = 0b10000000000000000001000000000000
//
//  The flags: cpsr holds them in its top four bits, 31..28, in the order  N Z C V  (negative,
//  zero, carry, overflow). In the transcript, cpsr = 0x80001000: the top hex digit is 8 =
//  binary 1000, so N = 1 and the others 0. (That was right after  cmp w3, w1  with 1 and 8:
//  1 - 8 is negative.) Do a different one on paper: cmp w0, w1 with 5 and 5. The difference is
//  0, so Z = 1; N = 0; "carry" on a subtraction means NO borrow was needed, so C = 1; V = 0.
//  NZCV = 0110 binary = 6. Warm-up 2 asks you to read it for 3 and 5.
//
//  Stepping:
//      si / stepi   run ONE instruction; into a bl it goes inside
//      ni / nexti   run one instruction; a bl is run as a whole and you stop after it
//      finish       run until the current function returns
//      c            continue          bt     the call stack (which function called which)
//
//  THE BEST TOOL: a WATCHPOINT. The CPU itself stops the program the moment a memory address
//  is written. You do not need to know WHERE the bug is: only WHAT got damaged. Here the
//  guard cell next to the cells changed. Inside fill_n, x0 = the first cell, and the guard
//  sits 8 cells * 4 bytes = 32 bytes after it:
//
//      (lldb) breakpoint set -n fill_n
//      (lldb) run
//      (lldb) watchpoint set expression -l c -w write -s 4 -- $x0 + 32
//      Watchpoint created: Watchpoint 1: addr = 0x16fdfe518 size = 4 state = enabled type = w
//      (lldb) breakpoint delete 1
//      (lldb) continue
//      Watchpoint 1 hit:
//      old value: 43981
//      new value: 7
//      * thread #1, queue = 'com.apple.main-thread', stop reason = watchpoint 1
//            frame #0: 0x0000000100000588 a7_3_lldb`fill_n at a7_3_lldb.s:95
//         94  	        str     w2, [x0, w3, uxtw #2]   // p[i] = v
//      -> 95  	        add     w3, w3, #1              // i++
//      (lldb) register read w3
//            w3 = 0x00000008
//      //
//      //  (The cells are 0..7, the guard was 0xABCD = 43981: the old value. w3 = 8 means the store
//      //   just before the arrow wrote CELL 8, the ninth. lldb prints a stray "Watchpoint 1 hit" line
//      //   when you set it: ignore that one; the real hit is after continue.)
//
//  The arrow shows the instruction AFTER the store that wrote (the CPU reports the stop once
//  the store is done), so the faulty store is the line just above the arrow. That is a
//  machine-level "who wrote this?", and no print statement could tell you.
//
//  A breakpoint at an address instead of a name:   breakpoint set -a 0x100003f40
//  List / remove:   breakpoint list     breakpoint delete 1     watchpoint delete 1
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES
//  ---------------------------------------------------------------------------------
//
//    breakpoint set -n fill_n, then  continue  stops again and again
//        no error: the breakpoint is at fill_n + 4, which is INSIDE the loop (lldb skipped the first
//        instruction, the mov, as if it were a "prologue"). It stops at every round. For a watchpoint
//        delete it first:  breakpoint delete 1.   To stop at the very first instruction:
//        breakpoint set -n fill_n -K false
//    (lldb) watchpoint set expression -w write -s 4 -- $x0 + 32
//        error: Could not find type system for language assembly: TypeSystem for language assembly doesn't exist
//        -> there is no C-style "type" in assembly: tell lldb to read the expression as C:  -l c
//    register read x0   after si over a ret: you are in the CALLER now, the registers belong to
//        it. Check where you are with  disassemble --pc  before you trust them.
//    memory read $x0    without -f x -s 4 -c N: lldb picks its own format and size. For a
//        uint32_t array always say -s 4 (4-byte units), -f x (hex), -c how many.
//    A watchpoint stops at the instruction AFTER the store: don't blame the arrow's line.
//
//  ---------------------------------------------------------------------------------
//  4. THE CODE
//  ---------------------------------------------------------------------------------

        .text

// void fill_n(uint32_t *p, int n, uint32_t v): p[0..n-1] = v.   THERE IS A BUG IN IT.
// (Warm-up 1: find it with a watchpoint, as in the transcript, then fix it.)
        .global _fill_n
        .p2align 2
_fill_n:
        mov     w3, #0                  // i = 0
Lfn_loop:
        str     w2, [x0, w3, uxtw #2]   // p[i] = v
        add     w3, w3, #1              // i++
        cmp     w3, w1
        b.ls    Lfn_loop                // keep going while i <= n   (unsigned compare)
        ret

// int flags_nzcv(void): returns the four flags N Z C V after  cmp w0, w1  with 3 and 5,
// as the number NZCV (N is the highest of the four bits).
        .global _flags_nzcv
        .p2align 2
_flags_nzcv:
        mov     w0, #3
        mov     w1, #5
        cmp     w0, w1
        // TODO(you) warm-up 2: put a breakpoint on this line:  breakpoint set -n flags_nzcv, then
        //   si  until the arrow is on the instruction after the cmp, then:
        //       (lldb) register read cpsr
        //   and write the four flags as one number in w0, instead of the 0 below.
        //   (Read the bits from cpsr, not from your head: the point is to see it once.)
        mov     w0, #0
        ret

//  ---------------------------------------------------------------------------------
//  5. WARM-UPS
//  ---------------------------------------------------------------------------------
//
// TODO(you) warm-up 1: find the overrun with the watchpoint (section 2), write down the ADDRESS
//   of the store that did it:  0x__________   and the line of this file it is.
//   Then fix the loop. The driver prints "guard intact" when it is right.
//   (Think: which of the two things is wrong, the instruction before the branch or the
//   branch's condition? What should the condition be for "i < n"?)
//
// TODO(you) warm-up 2: flags_nzcv above. The driver prints  flags_nzcv() = 8  when right.
//
// TODO(you) warm-up 3: no code. In the game (needs the C course through M10: make check-c):
//       make .build/raycast        (or any make test-aN that builds it)
//       lldb .build/raycast
//       (lldb) disassemble -n asm_fill_rect
//   Match THREE lines of the listing to three lines of YOUR fill_rect.s and write them here,
//   as  "address  instruction   <- the line of my source"  (a comment is enough):
//       1.
//       2.
//       3.
//   Note what the listing has that your file does not: the addresses (0x...) and no labels:
//   a branch shows its target address instead of Lrow.
