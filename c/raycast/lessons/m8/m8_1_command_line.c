// =====================================================================================
//  LESSON M8.1: command-line arguments, exit codes, stderr
//  Run it:  make m8_1_command_line ARGS="hello 42"     (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. main CAN TAKE ARGUMENTS
//  ---------------------------------------------------------------------------------
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      import sys                              int main(int argc, char *argv[])
//      sys.argv          a list of str         argv   an array of strings
//      len(sys.argv)                           argc   how many there are
//      sys.argv[0]       the script            argv[0] the program's path
//      sys.argv[1]       first argument        argv[1] first argument (if argc > 1!)
//
//  ./.build/m8_1_command_line hello 42   gives
//
//      argc = 3
//      argv ---> +--------+
//                | argv[0]| ---> ".build/m8_1_command_line\0"
//                | argv[1]| ---> "hello\0"
//                | argv[2]| ---> "42\0"
//                | argv[3]| ---> NULL           (argv[argc] is always NULL)
//                +--------+
//
//  char *argv[] = an array of pointers to char, each pointing at the first letter of one
//  string (M3: a string is chars ending in '\0'). Every argument is TEXT, even "42": turn it
//  into a number yourself with strtol (below).
//
//  With our Makefile:   make m8_1_command_line ARGS="3 4 5"     and from M8 on also
//                       make run ARGS=lessons/level2.txt
//
//  ---------------------------------------------------------------------------------
//  2. EXIT CODES AND stderr
//  ---------------------------------------------------------------------------------
//
//  main's return value is the exit code (M1). The usual meanings:
//      0   success                              (EXIT_SUCCESS from <stdlib.h>)
//      1   it went wrong (file missing, ...)    (EXIT_FAILURE)
//      2   you called it wrongly (bad arguments)
//  After a program ends, echo $? shows its exit code. make prints "Error 2" when a recipe's
//  program returns 2.
//
//  Two output streams: printf writes to stdout (the program's results), fprintf(stderr, ...)
//  writes to stderr (complaints). Both show in the terminal, but  prog > out.txt  sends only
//  stdout to the file, so errors still reach your eyes.
//
//  ---------------------------------------------------------------------------------
//  3. TEXT -> NUMBER: strtol, and noticing bad input
//  ---------------------------------------------------------------------------------
//
//      char *end;
//      long v = strtol(text, &end, 10);    reads digits from text, base 10, and sets end to
//                                          the first character it did NOT use
//      if (end == text || *end != '\0')    nothing was read, or junk follows: not a number
//
//  ("42" -> 42, end at '\0'. "4x" -> 4, end at 'x'. "x" -> 0, end == text.)
//  Python raises ValueError for int("x"). C's atoi("x") silently returns 0: don't use it.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    int main(int argc, char argv)            error: second parameter of 'main' (argument
//                                             array) must be of type 'char **'
//    using argv[1] when argc is 1             argv[1] is NULL. printf("%s", NULL) prints
//                                             (null) on macOS (other systems crash), and
//                                             fopen(NULL, ...) crashes: SEGV. Check argc first.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <stdlib.h>

int main(int argc, char *argv[]) {
    // ---- Worked example ----
    printf("argc = %d\n", argc);
    for (int i = 0; i < argc; i++) {
        printf("argv[%d] = %s\n", i, argv[i]);
    }

    // ---- Your turn ----

    // TODO(you) warm-up 2 (do it FIRST, at the top of main, before the worked example):
    //   with no arguments (argc == 1) print to stderr
    //       usage: m8_1_command_line <numbers...>
    //   and return 2. Try:  make m8_1_command_line   (make then says "Error 2": correct!)

    // TODO(you) warm-up 3: if any argument is not a whole number, print to stderr
    //       not a number: x
    //   (with the bad argument) and return 1.   make m8_1_command_line ARGS="3 x"

    // TODO(you) warm-up 1: add up all the arguments with strtol and print
    //       sum = 12                              make m8_1_command_line ARGS="3 4 5"

    return 0;
}

// Expected output when you're done, for  make m8_1_command_line ARGS="3 4 5":
//   argc = 4
//   argv[0] = ./.build/m8_1_command_line
//   argv[1] = 3
//   argv[2] = 4
//   argv[3] = 5
//   sum = 12
