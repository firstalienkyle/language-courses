// =====================================================================================
//  LESSON M4.4: Makefiles: rules, dependencies, and what gets rebuilt
//  Run it:  make m4_4_makefiles          (inside ~/Desktop/code/c/raycast)
//  Uses:    lessons/m4/x4_Makefile (your first Makefile: you finish it in warm-up 1)
// =====================================================================================
//
//  This lesson is mostly reading and typing commands in the terminal. The program itself
//  only prints one line.
//
//  ---------------------------------------------------------------------------------
//  1. WHY make EXISTS
//  ---------------------------------------------------------------------------------
//
//  Lesson m4_2: each .c file becomes its own .o, then the linker joins them. With 8 files,
//  typing those commands by hand is slow, and recompiling ALL files after a one-line edit
//  is wasteful. make solves both: you write down once how each file is made and from what,
//  and make rebuilds ONLY what is older than the files it's made from.
//
//  ---------------------------------------------------------------------------------
//  2. A RULE: target, prerequisites, recipe
//  ---------------------------------------------------------------------------------
//
//      .build/x4/x4_counter.o: lessons/m4/x4_counter.c lessons/m4/x4_counter.h
//      <TAB>clang -std=c17 -c lessons/m4/x4_counter.c -o .build/x4/x4_counter.o
//
//      TARGET           the file this rule makes                   (before the :)
//      PREREQUISITES    the files it's made from                   (after the :)
//      RECIPE           the shell command(s) that make it          (next lines, each
//                                                                   starting with a TAB)
//
//  make's one idea: "if the target is missing, or ANY prerequisite has a newer date than
//  the target, run the recipe". It first does the same check for each prerequisite (they
//  may be targets of other rules), so it works its way down the chain:
//
//      counter_demo  <--  m4_2_linking.o  <--  m4_2_linking.c, x4_counter.h
//                    <--  x4_counter.o    <--  x4_counter.c,   x4_counter.h
//
//  Edit x4_counter.c: x4_counter.o is older than it -> recompile it -> now counter_demo is
//  older than x4_counter.o -> link again. m4_2_linking.o is untouched: not recompiled.
//
//  ---------------------------------------------------------------------------------
//  3. VARIABLES AND THE THREE AUTOMATIC NAMES
//  ---------------------------------------------------------------------------------
//
//      CC := clang                 a variable; use it as $(CC)
//      $@                          the target of this rule
//      $<                          the FIRST prerequisite (usually the .c file)
//      $^                          ALL the prerequisites (for linking every .o)
//
//  So the recipe above is usually written   $(CC) $(CFLAGS) -c $< -o $@
//
//  ---------------------------------------------------------------------------------
//  4. THE BIG Makefile, now that you can read it
//  ---------------------------------------------------------------------------------
//
//  Open raycast/Makefile next to this file. You don't need to edit it (it finds every .c
//  file in lessons/ by itself), but you can now read the parts that matter:
//
//      $(BUILD)/%.o: lessons/%.c | $(BUILD)      a PATTERN rule: % matches any name, so this
//      	$(CC) $(CFLAGS) -c $< -o $@               one rule compiles draw.c, map.c, input.c...
//
//      $(BUILD)/raycaster: $(GAME_OBJS)          the game: link every game .o
//      	$(CC) $(LDFLAGS) $^ $(FRAMEWORKS) -o $@
//
//      -MMD -MP  (in CFLAGS)                     clang writes a .build/xxx.d file per .o that
//                                                lists every .h the .c file included. The last
//                                                line of the Makefile reads them in. That's how
//                                                make knows that editing map.h must recompile
//                                                map.o, player.o, render.o and main.o (they all
//                                                include it), without you listing it by hand.
//
//  A test program links all the game .o files except main.o (a test has its own main)
//  and window.o (a test opens no window).
//
//  Useful flags:
//      make -n run        show the commands make WOULD run, without running them
//      make -f FILE       use FILE instead of Makefile
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    you wrote                                make says
//    -------------------------------------    -------------------------------------------
//    a recipe line indented with spaces       x4_Makefile:14: *** missing separator (did
//                                             you mean TAB instead of 8 spaces?).  Stop.
//                 (the number after the file name is the line. Many editors turn TAB into
//                  spaces; VS Code shows "Spaces: 4" or "Tab Size: 4" in the bottom bar and
//                  uses real TABs in a file named Makefile.)
//
//    a .o that no rule knows how to make      make: *** No rule to make target
//                                             `.build/x4/x4_counter.o', needed by
//                                             `.build/x4/counter_demo'.  Stop.
//
//    a link line missing one of the .o files  the LINKER's error from lesson m4_2:
//                                             Undefined symbols for architecture arm64:
//
//    nothing changed since the last build     make: `.build/x4/counter_demo' is up to date.
//                 (not an error: there was nothing to do.)
//
//  One more trap: make on macOS (version 3.81) compares dates in whole SECONDS. If you edit
//  a file in the same second as the last build, make may think nothing changed. If a
//  change seems ignored, run the command again, or make clean.
//
// =====================================================================================
//  THE WARM-UPS (in the terminal, inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  TODO(you) warm-up 1: open lessons/m4/x4_Makefile and write the missing rule for
//      x4_counter.o (its TODO says where). Then:
//          make -f lessons/m4/x4_Makefile
//          ./.build/x4/counter_demo            -> total: 7 (and your m4_2 lines)
//      Before you write the rule, try it once and read the "No rule to make target" message.
//
//  TODO(you) warm-up 2: what rebuilds when? Run each line and look which clang lines run.
//          make -f lessons/m4/x4_Makefile                      (nothing: "is up to date")
//          touch lessons/m4/x4_counter.c                       (touch = "set the date to now")
//          make -f lessons/m4/x4_Makefile                      (which files recompile?)
//          touch lessons/m4/x4_counter.h
//          make -f lessons/m4/x4_Makefile                      (and now?)
//      Write your two answers here as comments, with WHY (section 2):
//      after touching x4_counter.c:
//      after touching x4_counter.h:
//
//  TODO(you) warm-up 3: in x4_Makefile, replace the TAB at the start of ONE recipe line with
//      spaces, run it, and read the message. Put the TAB back.
//
//  TODO(you) warm-up 4: in the big Makefile's world, run
//          make -n run
//      and count the lines that contain " -c " (compile lines; there may be none if the game
//      is already built). Then  touch lessons/draw.h  and run  make -n run  again. Which .o
//      files would be recompiled now, and why those? (Hint: who includes draw.h?)
//      Write the answer here:
//
// =====================================================================================

#include <stdio.h>

int main(void) {
    printf("see the comments: this lesson happens in the terminal\n");
    return 0;
}

// Expected output:
//   see the comments: this lesson happens in the terminal
