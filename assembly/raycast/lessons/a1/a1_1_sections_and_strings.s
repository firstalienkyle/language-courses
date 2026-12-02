// =====================================================================================
//  LESSON A1.1: sections, data, strings, adrp, and system calls
//  Run it:  make a1_1_sections_and_strings          (a pure-assembly program: its own _main)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. SECTIONS: where things live in the program file
//  ---------------------------------------------------------------------------------
//
//      directive    holds                                C                       Python
//      ----------   ----------------------------------   ---------------------   -----------------
//      .text        instructions (read-only, runnable)    function bodies         def ...
//      .data        variables with a starting value       long count = 5;         count = 5
//      .bss         variables that start as all zeros     char buf[64];           buf = bytearray(64)
//      .cstring     read-only text                        "hello" literals        "hello"
//
//  Inside a section, data directives lay bytes down one after the other:
//      .ascii  "hi"      2 bytes: 'h' 'i'                 (no terminating 0!)
//      .asciz  "hi"      3 bytes: 'h' 'i' 0               (a C string)
//      .byte   7, 8      1 byte each
//      .quad   1234      8 bytes (a long)
//      .space  64        64 zero bytes (in .bss: reserve 64 bytes)
//      msg_len = . - msg      "." is the current address: the number of bytes since msg
//
//  ---------------------------------------------------------------------------------
//  2. GETTING AN ADDRESS: adrp + @PAGEOFF
//  ---------------------------------------------------------------------------------
//
//  An instruction is 32 bits, so it can't contain a 64-bit address. And the program may be
//  loaded anywhere in memory. So the address is built in two steps, relative to where the
//  instruction itself is:
//      adrp  x1, msg@PAGE        x1 = the start of the 4 KB page msg is in
//      add   x1, x1, msg@PAGEOFF     + msg's offset inside that page (0 ... 4095)
//  Every time you need the address of a label in .data, .bss or .cstring: these two lines.
//
//  ---------------------------------------------------------------------------------
//  3. SYSTEM CALLS: asking the kernel
//  ---------------------------------------------------------------------------------
//
//      number in x16, arguments in x0, x1, x2, ..., then  svc #0x80;  the result comes back in x0
//          1  exit(status)                          never returns
//          4  write(fd, address, length)            returns how many bytes were written
//      fd 1 = the terminal (stdout). This is what printf ends up doing, under the C library.
//
//  ---------------------------------------------------------------------------------
//  4. BYTES: ldrb / strb
//  ---------------------------------------------------------------------------------
//
//      ldrb  w2, [x1]        load ONE byte (0 ... 255) into w2     C: unsigned char c = *p;
//      strb  w2, [x1]        store the low byte of w2              C: *p = c;
//      ldrb  w2, [x1], #1    load, then x1 += 1                    C: c = *p++;
//  A character IS a number: 'a' is 97, 'A' is 65 (lower case is 32 more). The assembler
//  understands 'a' as 97, so  cmp w2, #'a'  works.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    add x1, x1, msg        (no @PAGEOFF)    error: expected compatible register, symbol or
//                                            integer in range [0, 4095]
//    .global main  (no _)                    Undefined symbols for architecture arm64:
//                                              "_main", referenced from:
//                                            (macOS puts _ in front of every C-level name)
//    strb into a .cstring byte               zsh: bus error  (exit status 138: the page is
//                                            read-only. Copy the text into .bss or .data first)
//    .ascii where .asciz was needed          no message: a loop looking for the 0 runs on
//                                            into whatever comes next in memory
//
// =====================================================================================
//  THE CODE
// =====================================================================================

        .cstring
first:  .asciz  "Two messages, "
second: .asciz  "same code twice.\n"
word:   .asciz  "shout"

        .bss
upper:  .space  16                      // room for the upper-case copy

        .text
        .global _main
        .p2align 2

// (Example 1 repeats the same 9 lines for each string. A1.3 turns them into a function.)
_main:
        // ---- Worked example 1: two strings, each length found by walking to the 0 ----
        adrp    x1, first@PAGE
        add     x1, x1, first@PAGEOFF
        mov     x9, x1                  // x9 walks along the string
1:      ldrb    w2, [x9], #1            // a byte, then x9 += 1
        cbnz    w2, 1b                  // until the 0
        sub     x2, x9, x1              // bytes walked ...
        sub     x2, x2, #1              // ... minus the 0 itself
        mov     x0, #1
        mov     x16, #4
        svc     #0x80

        adrp    x1, second@PAGE
        add     x1, x1, second@PAGEOFF
        mov     x9, x1
2:      ldrb    w2, [x9], #1
        cbnz    w2, 2b
        sub     x2, x9, x1
        sub     x2, x2, #1
        mov     x0, #1
        mov     x16, #4
        svc     #0x80

        // ---- Worked example 2: copy "shout" into .bss as upper case, print it ----
        adrp    x1, word@PAGE
        add     x1, x1, word@PAGEOFF
        adrp    x3, upper@PAGE
        add     x3, x3, upper@PAGEOFF
        mov     x4, x3                  // x4 = where the next byte goes
3:      ldrb    w2, [x1], #1
        cbz     w2, 5f                  // the 0: done
        cmp     w2, #'a'
        b.lo    4f                      // below 'a': keep it
        cmp     w2, #'z'
        b.hi    4f                      // above 'z': keep it
        sub     w2, w2, #32             // 'a'..'z' -> 'A'..'Z'
4:      strb    w2, [x4], #1
        b       3b
5:      mov     w2, #'\n'
        strb    w2, [x4], #1
        mov     x0, #1
        mov     x1, x3
        sub     x2, x4, x3              // how many bytes we stored
        mov     x16, #4
        svc     #0x80

        // ---- Your turn ----

        // TODO(you) warm-up 1: print "I can write to the terminal\n" three times, with a
        //   counted loop (a register from 3 down to 0, like A0's loops). Put the text in
        //   .cstring and use adrp/add for its address. Use a msg_len = . - msg constant
        //   (then the text must be .ascii, not .asciz: why?).

        // TODO(you) warm-up 2: count the 'a' bytes in "banana bandana" (put it in .cstring)
        //   and EXIT with that count as the status:  mov x0, <count>; mov x16, #1; svc #0x80
        //   Then:  echo $?   -> 6
        //   (Do warm-up 3 first, or put the exit at the very end: exit never returns.)

        // TODO(you) warm-up 3: reverse "stressed" into a .bss buffer and print it with a
        //   newline:  desserts

        mov     x0, #0                  // exit(0)
        mov     x16, #1
        svc     #0x80

// =====================================================================================
//  EXPECTED OUTPUT
//
//   Two messages, same code twice.
//   SHOUT
//   I can write to the terminal        (three times)
//   I can write to the terminal
//   I can write to the terminal
//   desserts
//   and then  echo $?  prints 6  (make also says "Error 6": your exit status, not a bug)
// =====================================================================================
