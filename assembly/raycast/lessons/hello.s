// hello.s — your first ARM64 program on macOS (Apple Silicon)
//
// Build & run:   make hello   (inside ~/Desktop/code/assembly/raycast)
//
// This program talks to the macOS kernel directly with "system calls":
// it asks the kernel to write bytes to the terminal, then to end the program.
// No C library involved: this is as low as you can go in a normal program.

// ---------------------------------------------------------------- data ----
        .data
msg:    .ascii  "Hello from ARM64 assembly!\n"
        msg_len = . - msg        // "." = current address, so this is the byte count

// ---------------------------------------------------------------- code ----
        .text
        .global _main            // make _main visible to the linker
                                 // (macOS puts "_" in front of every C-level name)
        .p2align 2               // ARM64 instructions are 4 bytes and must be aligned

_main:
        // write(fd = 1, buf = msg, len = msg_len)
        // Arguments go in x0, x1, x2, ... ; the syscall number goes in x16.
        mov     x0, #1                  // fd 1 = stdout (the terminal)
        adrp    x1, msg@PAGE            // x1 = address of the 4 KB page msg is in
        add     x1, x1, msg@PAGEOFF     //    + msg's offset inside that page
        mov     x2, #msg_len            // number of bytes to write
        mov     x16, #4                 // syscall 4 = write
        svc     #0x80                   // "supervisor call": jump into the kernel

        // exit(status = 0)
        mov     x0, #0                  // exit status 0 = success
        mov     x16, #1                 // syscall 1 = exit
        svc     #0x80                   // never returns

// Try next:
//   1. Change the message. Does msg_len update by itself? Why?
//   2. Change "mov x0, #0" before exit to "mov x0, #7", rebuild, run,
//      then type:  echo $?   (prints the exit status your program returned)
//   3. Step through it one instruction at a time:
//        lldb .build/hello
//        (lldb) breakpoint set -n main
//        (lldb) run
//        (lldb) register read x0 x1 x2 x16
//        (lldb) stepi            (repeat, re-reading registers each time)
//
// Next: read lessons/00_READ_ME_FIRST.s, then lessons/a0/00_a0_guide.s, then
//       make a0_1_registers
