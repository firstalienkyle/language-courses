// =====================================================================================
//  LESSON M3.1: char and C strings
//  Run it:  make m3_1_chars_and_strings          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  In M3 you design your level as text: '#' is a wall, '.' is floor, 'P' is where the
//  player starts. To read that text you need C's characters and strings.
//
//  ---------------------------------------------------------------------------------
//  1. A char IS A SMALL NUMBER
//  ---------------------------------------------------------------------------------
//
//  A char is one byte: a number from -128 to 127. A character in SINGLE quotes is just a
//  way of writing the number of that character in the ASCII table:
//
//      'A' is 65     'a' is 97     '0' is 48     '#' is 35     '.' is 46     ' ' is 32
//
//      char c = 'P';                      |   c = "P"           (Python has no char type)
//      printf("%c %d\n", c, c);           |   print(c, ord(c))  -> P 80
//
//  Because they are numbers you can compare and calculate with them:
//      c >= 'a' && c <= 'z'       is c a lower-case letter?
//      c - 'a' + 'A'              the same letter in upper case (or c - 32)
//
//  SINGLE vs DOUBLE quotes matter in C:  'a' is one char (a number),
//  "a" is a STRING: two bytes, 'a' and then '\0' (next section).
//
//  ---------------------------------------------------------------------------------
//  2. A C STRING IS A char ARRAY THAT ENDS IN '\0'
//  ---------------------------------------------------------------------------------
//
//  Python strings know their own length. C strings don't: a C string is chars one after
//  another, and the END is marked by the char '\0' (the number 0, "the terminator"):
//
//      char name[6] = "hello";
//
//      index:   0    1    2    3    4    5
//             +----+----+----+----+----+----+
//             | h  | e  | l  | l  | o  | \0 |      6 boxes for 5 letters!
//             +----+----+----+----+----+----+
//
//  Every function that reads a string walks until it finds '\0'. If the '\0' is missing,
//  it keeps reading whatever memory comes next: a bug the sanitizer reports.
//
//  Walking a string (Python: for ch in s):
//
//      for (int i = 0; text[i] != '\0'; i++) {      |   for ch in text:
//          ... text[i] ...                          |       ... ch ...
//      }                                            |
//
//  A function that takes text but won't change it writes the parameter as
//      int count_letter(const char text[], char letter)
//  `const` = "read only" (more in m3_2). "Hello" in double quotes can be passed to it.
//
//  printf:  %c prints one char,  %s prints a whole string (up to its '\0').
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                       clang says
//    -----------------------------   ------------------------------------------------------
//    char c = "a";                   error: incompatible pointer to integer conversion
//                                    initializing 'char' with an expression of type
//                                    'char[2]' [-Wint-conversion]
//    if (s == "abc")                 warning: result of comparison against a string literal
//                                    is unspecified (use an explicit string comparison
//                                    function instead) [-Wstring-compare]
//                                    (== compares WHERE two strings are, not their letters)
//    char s[4] = "abcd";             warning: initializer-string for character array is too
//                                    long, array size is 4 but initializer has size 5
//                                    (including the null terminating character); did you
//                                    mean to use the 'nonstring' attribute?
//                                    [-Wunterminated-string-initialization]
//                                    (4 letters fit, the '\0' doesn't: no terminator!)
//    char s[3] = "abcd";             warning: initializer-string for char array is too long
//                                    [-Wexcess-initializers]
//    s = "abc";  (s is char s[4])    error: array type 'char[4]' is not assignable
//                                    (arrays can't be assigned; copy char by char)
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>

static void char_codes(void) {
    printf("'A' = %d, 'a' = %d, '#' = %d, '.' = %d\n", 'A', 'a', '#', '.');
    char c = 'C';
    char lower = c + 32;                 // 67 + 32 = 99 = 'c'
    printf("%c in lower case is %c\n", c, lower);
}

// How often `letter` appears in `text`: walk until the '\0'.
static int count_letter(const char text[], char letter) {
    int count = 0;
    for (int i = 0; text[i] != '\0'; i++) {
        if (text[i] == letter) {
            count++;
        }
    }
    return count;
}

// Prints the letters with a space between them.
static void print_spaced(const char text[]) {
    for (int i = 0; text[i] != '\0'; i++) {
        if (i > 0) {
            printf(" ");
        }
        printf("%c", text[i]);
    }
    printf("\n");
}

// ---- Your turn (functions) ----

// TODO(you) 1: write  int count_char(const char text[], char c)  that returns how many
//              times c appears in text. (Yes, it's count_letter: type it yourself anyway,
//              without looking, then compare.)

// TODO(you) 2: write  int my_length(const char text[])  that returns how many chars come
//              before the '\0'. ("" has length 0.)

int main(void) {
    // ---- Worked examples ----
    char_codes();
    printf("'a' in banana: %d\n", count_letter("banana", 'a'));
    print_spaced("raycast");
    char word[] = "map";                 // [] without a size: the compiler counts (4 with '\0')
    printf("sizeof word = %zu, it prints as \"%s\"\n", sizeof word, word);

    // ---- Your turn ----

    // TODO(you) 1 (continued): print how many '#' are in "#..#.#":
    //                  walls: 3

    // TODO(you) 2 (continued): print the lengths of "", "P" and "#.P.#" on one line:
    //                  0 1 5

    // TODO(you) 3: char shout[] = "wall";  change it IN PLACE to upper case (a loop that
    //              subtracts 32 from every char between 'a' and 'z'), then print it:
    //                  WALL

    return 0;
}

// Expected output when you're done:
//   'A' = 65, 'a' = 97, '#' = 35, '.' = 46
//   C in lower case is c
//   'a' in banana: 3
//   r a y c a s t
//   sizeof word = 4, it prints as "map"
//   walls: 3
//   0 1 5
//   WALL
