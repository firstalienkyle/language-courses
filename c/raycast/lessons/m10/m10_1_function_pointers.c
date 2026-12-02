// =====================================================================================
//  LESSON M10.1: function pointers, callbacks, and tables of functions
//  Run it:  make m10_1_function_pointers          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. A FUNCTION HAS AN ADDRESS TOO
//  ---------------------------------------------------------------------------------
//
//  In Python a function is a value: you can store it, pass it, put it in a dict:
//      ops = {"add": add, "mul": mul};  ops["add"](2, 3)
//  In C a function lives at an address in memory, and a FUNCTION POINTER holds that address.
//
//      int add(int a, int b) { return a + b; }
//
//      int (*op)(int, int) = add;    op: a pointer to "a function taking (int, int),
//                                    returning int". The ( ) around *op are required.
//      op(2, 3)                      calls add: 5
//
//  The type is hard to read, so give it a name with typedef (as every C program does):
//
//      typedef int (*BinOp)(int a, int b);     BinOp = "pointer to such a function"
//      BinOp op = add;
//
//  The function's NAME, without (), is its address: add, not add() (that would CALL it).
//
//  ---------------------------------------------------------------------------------
//  2. CALLBACKS: passing a function to a function
//  ---------------------------------------------------------------------------------
//
//      void for_each(const int *a, int n, void (*visit)(int v)) {
//          for (int i = 0; i < n; i++) visit(a[i]);
//      }
//      for_each(nums, 4, print_twice);           // for_each calls YOUR function back
//
//  M10's key bindings work like that: a table row says "key M -> action_toggle_map", and the
//  dispatcher calls whatever function the row holds.
//
//  ---------------------------------------------------------------------------------
//  3. TABLES: a struct full of function pointers
//  ---------------------------------------------------------------------------------
//
//      typedef struct {
//          const char *name;
//          BinOp apply;
//      } Command;
//      Command commands[] = { { "add", add }, { "mul", mul } };
//      commands[i].apply(6, 7)
//
//  M10's Renderer is a table of drawing functions. The whole game draws through
//  renderer->draw_wall_column(...). Swap the table and every call goes to other functions:
//  the assembly course plugs in a table of functions written in assembly.
//
//  A function pointer may be NULL ("no function"). Calling NULL crashes, so check first.
//
//  ---------------------------------------------------------------------------------
//  4. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    BinOp op = half;   (half is float (float))
//        error: incompatible function pointer types initializing 'BinOp' (aka
//        'int (*)(int, int)') with an expression of type 'float (float)'
//        [-Wincompatible-function-pointer-types]
//    int (*op)(int, int) = add();   (the () CALLS add)
//        error: too few arguments to function call, expected 2, have 0
//    calling a NULL function pointer, at run time:
//        ERROR: AddressSanitizer: SEGV on unknown address 0x000000000000 (pc 0x000000000000 ...
//        (pc 0x0 = "the program tried to run code at address 0")
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdio.h>
#include <string.h>

typedef int (*BinOp)(int a, int b);

static int add(int a, int b) { return a + b; }
static int mul(int a, int b) { return a * b; }

static void print_twice(int v) {
    printf("%d %d\n", v, v);
}

// Calls visit on every element: a callback.
static void for_each(const int *a, int n, void (*visit)(int v)) {
    for (int i = 0; i < n; i++) {
        visit(a[i]);
    }
}

typedef struct {
    const char *name;
    BinOp apply;
} Command;

static const Command commands[] = {
    { "add", add },
    { "mul", mul },
};

// TODO(you) warm-up 1: int sub(int a, int b), and add { "sub", sub } to the table above it.
//   (Write sub ABOVE the table: the table needs to know the name.)

// TODO(you) warm-up 2: void print_square(int v): prints v * v and a newline.

// TODO(you) warm-up 3: int run_command(const char *name, int a, int b, int *result):
//   finds the command with that name in commands[] (strcmp), stores apply(a, b) in *result
//   and returns 1; returns 0 if there's no such command.

int main(void) {
    // ---- Worked examples ----
    BinOp op = add;
    printf("op(2, 3) = %d\n", op(2, 3));
    op = mul;
    printf("op(2, 3) = %d\n", op(2, 3));
    const int nums[2] = { 4, 7 };
    for_each(nums, 2, print_twice);
    for (size_t i = 0; i < sizeof commands / sizeof commands[0]; i++) {
        printf("%s(6, 7) = %d\n", commands[i].name, commands[i].apply(6, 7));
    }

    // ---- Your turn ----

    // TODO(you) warm-up 1: the loop above now also prints   sub(6, 7) = -1

    // TODO(you) warm-up 2: for_each(nums, 2, print_square);
    //   16
    //   49

    // TODO(you) warm-up 3: print the result of "mul" with 3 and 4, and what happens for "div":
    //   mul -> 12
    //   div -> no such command

    return 0;
}

// Expected output when you're done:
//   op(2, 3) = 5
//   op(2, 3) = 6
//   4 4
//   7 7
//   add(6, 7) = 13
//   mul(6, 7) = 42
//   sub(6, 7) = -1
//   16
//   49
//   mul -> 12
//   div -> no such command
