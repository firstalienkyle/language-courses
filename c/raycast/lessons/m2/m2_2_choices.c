// =====================================================================================
//  LESSON M2.2: bool, else-if chains, switch, the ternary ?:
//  Run it:  make m2_2_choices          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. bool
//  ---------------------------------------------------------------------------------
//
//  C started without a true/false type. #include <stdbool.h> gives you one:
//
//      #include <stdbool.h>
//      bool held = true;              |   held = True
//      if (!held) { ... }             |   if not held: ...
//
//  Underneath, false is 0 and true is 1. Any number can be used as a condition:
//  0 means false, everything else means true (same as Python: if 0: never runs).
//
//  printf has no %b for bools. Print one as a number, or choose a word with ?: (below):
//
//      printf("%d\n", held);                     1
//      printf("%s\n", held ? "yes" : "no");      yes
//
//  %s prints text ("a string"); strings come properly in M3.
//
//  ---------------------------------------------------------------------------------
//  2. switch: choosing by a whole number
//  ---------------------------------------------------------------------------------
//
//      switch (day) {                          |   match day:
//      case 0:                                 |       case 0:
//          printf("Monday\n");                 |           print("Monday")
//          break;                              |
//      case 5:                                 |       case 5 | 6:
//      case 6:                                 |           print("weekend")
//          printf("weekend\n");                |
//          break;                              |
//      default:                                |       case _:
//          printf("a weekday\n");              |           print("a weekday")
//          break;                              |
//      }                                       |
//
//    - switch only works on whole numbers (int, char, enum values; enums are in M3).
//    - Each case label must be a CONSTANT: 3, 'a', or a #define. Not a variable.
//    - break leaves the switch. WITHOUT break, C carries on into the NEXT case's lines
//      ("fall-through"). That is how case 5 and case 6 share one block above. Forgetting a
//      break by accident is a silent bug: no warning, the program just does two things.
//    - default: catches everything else, like Python's case _ or a final else.
//    - Inside a function, `return` leaves the function at once, so a case that returns
//      needs no break.
//
//  ---------------------------------------------------------------------------------
//  3. THE TERNARY ?:  (an if/else that gives a value)
//  ---------------------------------------------------------------------------------
//
//      int bigger = (a > b) ? a : b;      |   bigger = a if a > b else b
//                   ^^^^^^^   ^   ^
//                   question  yes no
//
//  Use it for small choices between two VALUES. For two different ACTIONS, use if/else.
//  You can chain them, one question per line:
//
//      const char *word = n < 0 ? "negative" : n == 0 ? "zero" : "positive";
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                            clang says
//    ---------------------------------    -------------------------------------------------
//    a case without break                 NOTHING. Two cases run. (see missing_break_demo)
//    case k:      (k is a variable)       error: expression is not an integer constant
//                                         expression
//    case 1: ... case 1:                  error: duplicate case value '1'
//    case 1:                              warning: label followed by a declaration is a C23
//        int y = 2;                       extension [-Wc23-extensions]
//                                         Fix: put the case's lines in { }:  case 1: { ... }
//    bool without #include <stdbool.h>    error: unknown type name 'bool'
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdbool.h>
#include <stdio.h>

// A switch that returns text. No break needed: return leaves the function.
static const char *day_name(int d) {
    switch (d) {
    case 0: return "Monday";
    case 1: return "Tuesday";
    case 2: return "Wednesday";
    case 3: return "Thursday";
    case 4: return "Friday";
    case 5: return "Saturday";
    case 6: return "Sunday";
    default: return "no such day";
    }
}

// A chain of ternaries: one question per line.
static const char *sign_word(int n) {
    return n < 0  ? "negative"
         : n == 0 ? "zero"
         :          "positive";
}

// A function that answers yes or no returns a bool.
static bool is_weekend(int d) {
    return d == 5 || d == 6;
}

// What a forgotten break does: case 1 runs, then falls into case 2.
static void missing_break_demo(int n) {
    switch (n) {
    case 1:
        printf("  case 1 ran\n");
        // (the break is missing here)
    case 2:
        printf("  case 2 ran\n");
        break;
    default:
        printf("  default ran\n");
        break;
    }
}

// ---- Your turn (functions) ----

// TODO(you) 2: write  int clamp_to_10(int v)  that returns v, but never more than 10.
//              Use ONE return with a ternary ?: in it.

// TODO(you) 3: write  bool in_range(int v, int lo, int hi)  that is true when
//              lo <= v <= hi. (C has no chained comparisons: you need two of them and &&.)

int main(void) {
    // ---- Worked examples ----
    printf("day 2 is %s, day 9 is %s\n", day_name(2), day_name(9));
    printf("-4 is %s, 0 is %s, 7 is %s\n", sign_word(-4), sign_word(0), sign_word(7));
    for (int d = 4; d <= 6; d++) {
        printf("%s weekend? %s\n", day_name(d), is_weekend(d) ? "yes" : "no");
    }
    printf("missing break with 1:\n");
    missing_break_demo(1);

    // ---- Your turn ----

    // TODO(you) 1: a switch that prints "one", "two", "three" for 1, 2, 3 and "many" for
    //              anything else. Put it in a loop over the three numbers 1, 3, 7
    //              (e.g. int nums[3] = { 1, 3, 7 };), so it prints:
    //                  1: one
    //                  3: three
    //                  7: many

    // TODO(you) 2 (continued): print clamp_to_10(5) and clamp_to_10(15):
    //                  clamp 5 -> 5
    //                  clamp 15 -> 10

    // TODO(you) 3 (continued): print in_range(5, 0, 9) and in_range(12, 0, 9) as yes/no:
    //                  5 in 0..9? yes
    //                  12 in 0..9? no

    return 0;
}

// Expected output when you're done:
//   day 2 is Wednesday, day 9 is no such day
//   -4 is negative, 0 is zero, 7 is positive
//   Friday weekend? no
//   Saturday weekend? yes
//   Sunday weekend? yes
//   missing break with 1:
//     case 1 ran
//     case 2 ran
//   1: one
//   3: three
//   7: many
//   clamp 5 -> 5
//   clamp 15 -> 10
//   5 in 0..9? yes
//   12 in 0..9? no
