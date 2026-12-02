// =====================================================================================
//  LESSON M10.2: functions with "..." (variadic), stdarg.h, and your own printf wrapper
//  Run it:  make m10_2_variadic          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. printf TAKES ANY NUMBER OF ARGUMENTS. SO CAN YOUR FUNCTIONS.
//  ---------------------------------------------------------------------------------
//
//      Python                                  C (<stdarg.h>)
//      ------------------------------------    ------------------------------------
//      def total(*nums):                       int total(int count, ...) {
//          return sum(nums)                        va_list args;
//                                                  va_start(args, count);  // after `count`
//                                                  int s = 0;
//                                                  for (int i = 0; i < count; i++)
//                                                      s += va_arg(args, int);
//                                                  va_end(args);
//                                                  return s;
//                                              }
//
//  The big difference: C does NOT know how many arguments arrived, or their types. The
//  function must be TOLD: by a count (total(3, 10, 20, 30)), or by a format string (printf
//  reads "%d %s" and takes an int, then a char *). Take the wrong type or one too many and
//  you read junk: undefined behaviour, usually with no message.
//
//  Promotion: in the ... part, a float arrives as a double and a char/short as an int. So
//  va_arg(args, double), never va_arg(args, float).
//
//  ---------------------------------------------------------------------------------
//  2. FORWARDING TO vprintf: your own printf-like function
//  ---------------------------------------------------------------------------------
//
//  Every printf has a "v" twin that takes a va_list instead of ...:
//      printf -> vprintf      fprintf -> vfprintf      snprintf -> vsnprintf
//
//      void log_debug(const char *fmt, ...) {
//          va_list args;
//          va_start(args, fmt);
//          fputs("[debug] ", stderr);
//          vfprintf(stderr, fmt, args);     // printf's machinery does the formatting
//          fputc('\n', stderr);
//          va_end(args);
//      }
//
//  Every va_start needs a va_end before the function returns.
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    say("%d %s\n", 3);   (one argument short)    no message at all: %s reads junk
//    Ask clang to check YOUR function's format strings like printf's by marking it:
//        void say(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
//    (1 = the format is parameter 1, 2 = the ... start at parameter 2.) Then say("%d\n", "x"):
//        warning: format specifies type 'int' but the argument has type 'char *' [-Wformat]
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdarg.h>
#include <stdio.h>

static int total(int count, ...) {
    va_list args;
    va_start(args, count);
    int s = 0;
    for (int i = 0; i < count; i++) {
        s += va_arg(args, int);
    }
    va_end(args);
    return s;
}

// Like printf, but every message starts with "> ".
static void say(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
static void say(const char *fmt, ...) {
    va_list args;
    va_start(args, fmt);
    fputs("> ", stdout);
    vprintf(fmt, args);
    va_end(args);
}

// TODO(you) warm-up 1: double average(int count, ...): the average of count doubles.
//   (Call it with 1.0, 2.0, ...: ints are NOT converted to double, you'd read nonsense.)

// TODO(you) warm-up 2: void warn(const char *fmt, ...): prints "WARNING: ", the formatted
//   message and a newline. Mark it with the format attribute like say.

int main(void) {
    // ---- Worked examples ----
    printf("total(3, 10, 20, 30) = %d\n", total(3, 10, 20, 30));
    say("x = %d, name = %s\n", 42, "brick");
    float f = 1.5f;
    say("a float arrives as a double: %.2f\n", f);

    // ---- Your turn ----

    // TODO(you) warm-up 1: print   average = 2.50   for average(4, 1.0, 2.0, 3.0, 4.0)

    // TODO(you) warm-up 2: warn("%d walls missing in %s", 3, "level2");
    //   WARNING: 3 walls missing in level2
    //   Then try warn("%d", "oops") once and read clang's warning. Delete it.

    return 0;
}

// Expected output when you're done:
//   total(3, 10, 20, 30) = 60
//   > x = 42, name = brick
//   > a float arrives as a double: 1.50
//   average = 2.50
//   WARNING: 3 walls missing in level2
