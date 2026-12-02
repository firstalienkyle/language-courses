// =====================================================================================
//  LESSON M1.1: what a C program looks like, variables, printing
//  Run it:  make m1_1_hello          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE SHAPE OF A C PROGRAM
//  ---------------------------------------------------------------------------------
//
//  The real code of this file starts further down, after these comments. Here is the
//  smallest useful C program, and the same thing in Python:
//
//      #include <stdio.h>                       |   count = 3
//                                               |   print(f"count is {count}")
//      int main(void) {                         |
//          int count = 3;                       |
//          printf("count is %d\n", count);      |
//          return 0;                            |
//      }                                        |
//
//  Line by line:
//
//    #include <stdio.h>   C has almost nothing built in. Even printing comes from a
//                         library: <stdio.h> ("standard input/output") makes printf known.
//
//    int main(void) {     Python runs a file top to bottom. C runs ONE function, called
//                         main, and nothing else unless main calls it.
//                         "int" = main gives back a whole number. "void" = it takes no inputs.
//
//    int count = 3;       A variable. The FIRST time you mention it, you write its type.
//
//    printf(...)          C's print. %d is replaced by the value of count.
//                         \n means "new line"; printf doesn't add one for you.
//
//    return 0;            Ends main. The 0 becomes the program's EXIT CODE: 0 = "it worked".
//                         After a program runs, type  echo $?  in the terminal to see it.
//
//  Three rules that apply everywhere:
//
//    - Every statement ends with a semicolon  ;
//    - Blocks of code go inside braces  { }   Indentation is only for people; C ignores it.
//    - Comments are  // to the end of the line   or   /* across several lines */
//
//  ---------------------------------------------------------------------------------
//  2. HOW IT RUNS: COMPILE, THEN LINK
//  ---------------------------------------------------------------------------------
//
//  Python reads your .py file while it runs. C is translated into machine code FIRST,
//  by a program called the compiler (here: clang). `make m1_1_hello` really runs:
//
//      clang -std=c17 -Wall -Wextra ... lessons/m1/m1_1_hello.c -o .build/m1_1_hello
//      ./.build/m1_1_hello
//
//  A program made of several files is built in two stages:
//
//      main.c ──compile──> main.o ┐
//      draw.c ──compile──> draw.o ├──link──> raycaster   (the program you run)
//
//    compile: turns ONE .c file into machine code (.o). Calls to functions in other files
//             are left as "fill this in later" notes.
//    link:    joins all the .o files and fills in those notes. The error
//             "ld: symbol(s) not found" means some function was never written anywhere.
//
//  ---------------------------------------------------------------------------------
//  3. VARIABLES AND TYPES
//  ---------------------------------------------------------------------------------
//
//  In Python a variable can hold anything and change type later. In C every variable has
//  ONE type for its whole life, and the type decides how much memory it takes.
//
//      int lives = 3;          whole numbers, about -2.1 billion to +2.1 billion
//      double speed = 1.5;     numbers with decimals (Python's float)
//      char letter = 'A';      one character, in SINGLE quotes
//      bool alive = true;      true / false (needs #include <stdbool.h>)
//
//      lives = lives - 1;      using it later: no type in front
//
//  The raycaster also uses types from <stdint.h> whose size is in their name:
//
//      type        size      range                     used for
//      --------    -------   -----------------------   ----------------------------
//      int         4 bytes   -2147483648..2147483647   x, y, loop counters
//      uint8_t     1 byte    0..255                    one colour channel (red, green or blue)
//      uint32_t    4 bytes   0..4294967295             one whole pixel colour
//      size_t      8 bytes   0..very large             sizes of things in memory
//
//  "u" means UNSIGNED: no negative numbers.
//  sizeof(type) asks the compiler how many bytes a type takes: sizeof(uint32_t) is 4.
//
//  Constants are usually made with #define. It works like search-and-replace before compiling:
//
//      #define WIDTH 320        no "=" and no ";"
//
//  ---------------------------------------------------------------------------------
//  4. QUOTES MATTER
//  ---------------------------------------------------------------------------------
//
//      'A'       ONE character  (single quotes)
//      "hello"   text           (double quotes)
//
//  In Python both kinds of quote mean the same. In C they don't. 'hello' is a mistake,
//  and clang warns: "multi-character character constant".
//
//  ---------------------------------------------------------------------------------
//  5. PRINTING WITH printf
//  ---------------------------------------------------------------------------------
//
//  printf takes a text with PLACEHOLDERS, then the values to fill in, in order:
//
//      printf("x is %d and y is %d\n", x, y);       ->   x is 7 and y is 2
//
//  You choose the placeholder, and it must match the type:
//
//      %d    int                         %c    char
//      %u    unsigned whole number       %s    text
//      %f    double                      %zu   size_t (e.g. the result of sizeof)
//      %x    whole number in hex         %06X  hex, uppercase, padded to 6 digits
//
//  Wrong placeholder? clang warns:
//      "format specifies type 'int' but the argument has type 'double'"
//
// =====================================================================================
//  THE CODE: worked examples first, then your TODOs
// =====================================================================================

#include <stdio.h>
#include <stdint.h>

int main(void) {
    // ---- Worked examples (read them, run the file, compare with the output) ----

    int year = 2026;
    printf("The year is %d\n", year);

    double half = 7.0 / 2;
    printf("7.0 / 2 = %f\n", half);

    char initial = 'C';
    printf("This course is about %c\n", initial);

    printf("A uint32_t takes %zu bytes\n", sizeof(uint32_t));

    int a = 7;
    int b = 3;
    printf("%d + %d = %d\n", a, b, a+b);
    printf("%d / %d = %d, remainder %d\n", a, b, a/b, a%b);

    // ---- Your turn ----

    // TODO(you) 1: make two int variables, a = 7 and b = 3.
    //              Print their sum like this:      7 + 3 = 10
    //              (Three %d placeholders in one printf, then a, b, a + b.)

    // TODO(you) 2: print the whole-number division and the remainder like this:
    //              7 / 3 = 2, remainder 1
    //              (Division is  a / b, remainder is  a % b.)
    //              Why is it 2 and not 2.33? You'll find out in lesson m1_2.

    return 0;
}

// Expected output when you're done:
//   The year is 2026
//   7.0 / 2 = 3.500000
//   This course is about C
//   A uint32_t takes 4 bytes
//   7 + 3 = 10
//   7 / 3 = 2, remainder 1
