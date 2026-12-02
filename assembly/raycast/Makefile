# =====================================================================================
#  Assembly course Makefile. Run every command inside ~/Desktop/code/assembly/raycast.
#  You never need to edit this file. Start with lessons/00_READ_ME_FIRST.s.
# =====================================================================================
#
#  make hello                 build and run lessons/hello.s
#  make a0_1_registers        build and run ONE lesson program (any lessons/aN/aN_k_*.s),
#                             together with its C driver lessons/aN/x_aN_k_*.c if it has one
#  make test                  run the tests of every step you have reached (see REACHED below)
#  make test-a0 ... test-a9   run the tests of one step
#  make numbers               (A1) your pure-assembly program lessons/numbers.s + lessons/print.s
#  make callconv              (A2) lessons/a2/x_callconv_main.c + your lessons/callconv.s
#  make check-symbols         (A2) nm checks on the callconv program
#  make check-c               (A3+) is the C course ready (through M10)? did the renames work?
#  make run                   (A3+) the C raycaster with YOUR assembly linked in. Tab cycles
#                             C -> C flat -> ASM.   Extras:  make run SHOW=clear
#                             make run DIM=160      make run ARGS=lessons/level2.txt
#  make listing SRC=draw      (A7) clang's own assembly for a C file, at -O0 and -O2
#                             (SRC=draw means ../../c/raycast/lessons/draw.c; a path is used as is)
#  make disasm FN=asm_clear   (A7) disassemble one function of the game program
#  make count FN=asm_clear    (A7) how many instructions that function has
#  make check-own             (A7) fails if one of your .s files contains pasted clang output
#  make bench                 (A9) milliseconds per frame: C -O0, C -O2, your assembly
#  make clean                 delete the build output (the hidden .build folder)
#
#  How an assembly program is built (lesson a0_1 explains it):
#    1. assemble: each .s file -> a .o file of machine code   (clang -c file.s)
#    2. compile:  each .c file -> a .o file                    (clang -c file.c)
#    3. link:     all the .o files -> one program              (clang a.o b.o -o program)

CC    := clang
BUILD := .build
TB    := $(BUILD)/tests

# The C raycaster you wrote in the C course. It is NOT copied: the game steps (A3+) compile
# its files straight from there and link them with your assembly.
CROOT := ../../c/raycast
CDIR  := $(CROOT)/lessons

# Assembly: -g = debug info for lldb; -Ilessons = where `.include "raycast.inc"` is found.
ASFLAGS := -g -Ilessons
# C (drivers, tests, the C game): the same strict flags as the C course. The sanitizers check
# the C code only: they can't see inside your assembly.
CFLAGS  := -std=c17 -Wall -Wextra -Wpedantic -g -O0 -fsanitize=address,undefined -fno-common \
           -Ilessons -Itests -I$(CDIR) -MMD -MP
LDFLAGS := -fsanitize=address,undefined

# -------------------------------------------------------------------------------------
#  The C game (A3+): compiled from $(CDIR), linked with the glue and your assembly
# -------------------------------------------------------------------------------------
# GAME_READY is non-empty once the C course has reached M10 (renderer.h exists).
GAME_READY := $(wildcard $(CDIR)/renderer.h)
# The C game's modules: the same rule as the C course's Makefile, i.e. every .c file directly in
# its lessons/ folder except the lesson programs (m<digit>..._*.c) and 00_READ_ME_FIRST.c.
C_SRCS := $(if $(GAME_READY),$(filter-out $(CDIR)/00_% $(wildcard $(CDIR)/m[0-9]*_*.c),$(wildcard $(CDIR)/*.c)))
C_GAME := $(basename $(notdir $(C_SRCS)))
C_LIB  := $(filter-out main window,$(C_GAME))
FRAMEWORKS := $(if $(GAME_READY),$(shell sed -n 's/^FRAMEWORKS *:= *//p' $(CROOT)/Makefile))

# Three C files get a symbol renamed while compiling, so the glue can supply its own version
# without editing your C course: a 3-entry renderer list, a texture recorder and a HUD hook.
C_RENAME_renderer := -Drenderers=renderers_c_course -Drenderer_count=renderer_count_c_course \
                     -Drenderer_select=renderer_select_c_course
C_RENAME_render   := -Drender_set_textures=render_set_textures_c
C_RENAME_window   := -Dwindow_frame=window_frame_os
HAS_SPRITES := $(if $(wildcard $(CDIR)/sprite.c),1,0)

C_LIB_OBJS  := $(C_LIB:%=$(BUILD)/c/%.o)
C_GAME_OBJS := $(C_GAME:%=$(BUILD)/c/%.o)
# Your game files. Only the ones that exist are linked.
GAME_ASM    := clear fill_rect color wall_column cast_ray shade_neon render_frame textured_column
ASM_OBJS    := $(patsubst lessons/%.s,$(BUILD)/asm/%.o,$(wildcard $(GAME_ASM:%=lessons/%.s)))
GLUE_OBJS   := $(BUILD)/glue/glue_renderer.o $(BUILD)/glue/glue_hud.o
# The HUD uses asm_shade_pixels (A8) only once you have written it (a weak reference).
WEAK_LD     := -Wl,-U,_asm_shade_pixels

# -------------------------------------------------------------------------------------
#  Lesson programs: lessons/aN/aN_k_<topic>.s (+ lessons/aN/x_aN_k_<topic>.c, a C driver)
# -------------------------------------------------------------------------------------
LESSONS := $(basename $(notdir $(wildcard lessons/a[0-9]/a[0-9]_*.s)))
ldir     = lessons/$(firstword $(subst _, ,$1))
ldriver  = $(wildcard $(call ldir,$1)/x_$1.c)

# Extra objects / link flags / after-run commands for a few lessons.
LESSON_AFTER_a2_3_symbols := @echo; echo "nm $(BUILD)/lesson/a2_3_symbols.o"; nm $(BUILD)/lesson/a2_3_symbols.o
LESSON_EXTRA_a8_3_when_simd_helps := $(filter %/shade_neon.o %/color.o,$(ASM_OBJS))
LESSON_LD_a8_3_when_simd_helps    := -Wl,-U,_asm_shade_pixels
LESSON_EXTRA_a9_2_measuring := $(if $(GAME_READY),$(C_LIB_OBJS) $(BUILD)/glue/glue_renderer.o $(ASM_OBJS) \
                               $(TB)/game_stubs.o $(if $(wildcard lessons/sum.s),$(BUILD)/asm/sum.o))
LESSON_LD_a9_2_measuring    := -Wl,-U,_sum_array -Wl,-U,_asm_clear
a8_3_when_simd_helps: $(LESSON_EXTRA_a8_3_when_simd_helps)
a9_2_measuring: $(LESSON_EXTRA_a9_2_measuring)

$(LESSONS): %: | $(BUILD)/lesson
	$(CC) $(ASFLAGS) -c $(call ldir,$@)/$@.s -o $(BUILD)/lesson/$@.o
	$(if $(call ldriver,$@),$(CC) $(CFLAGS) -c $(call ldriver,$@) -o $(BUILD)/lesson/x_$@.o)
	$(CC) $(if $(call ldriver,$@),$(LDFLAGS) $(BUILD)/lesson/x_$@.o) $(BUILD)/lesson/$@.o \
	      $(LESSON_EXTRA_$@) $(LESSON_LD_$@) -o $(BUILD)/$@
	@echo "./$(BUILD)/$@ $(ARGS)"; ./$(BUILD)/$@ $(ARGS); s=$$?; \
	  if [ $$s -ge 128 ]; then exit $$s; fi; \
	  if [ $$s -ne 0 ]; then echo "(exit status $$s)"; fi
	$(LESSON_AFTER_$@)

# -------------------------------------------------------------------------------------
#  hello, numbers (A1), callconv (A2)
# -------------------------------------------------------------------------------------
need = test -f lessons/$1 || { echo "lessons/$1 doesn't exist yet: create it first (lessons/$2/00_$2_guide.s)."; exit 1; }

hello: | $(BUILD)
	$(CC) $(ASFLAGS) lessons/hello.s -o $(BUILD)/hello
	./$(BUILD)/hello

numbers: | $(BUILD)
	@$(call need,numbers.s,a1)
	@$(call need,print.s,a1)
	$(CC) $(ASFLAGS) lessons/numbers.s lessons/print.s -o $(BUILD)/numbers
	./$(BUILD)/numbers

callconv: $(BUILD)/callconv
	./$(BUILD)/callconv

$(BUILD)/callconv: $(BUILD)/lesson/x_callconv_main.o $(BUILD)/asm/callconv.o
	$(CC) $(LDFLAGS) $^ -o $@

$(BUILD)/lesson/x_callconv_main.o: lessons/a2/x_callconv_main.c | $(BUILD)/lesson
	$(CC) $(CFLAGS) -c $< -o $@

# nm letters: T = global code defined here, U = undefined here (a library provides it).
check-symbols: $(BUILD)/callconv
	@ok=1; nm $(BUILD)/callconv > $(BUILD)/callconv.nm; \
	for s in 'T _sum10' 'T _apply_sum' 'T _report' 'U _printf'; do \
	  if grep -q " $$s\$$" $(BUILD)/callconv.nm; then echo "  ok    nm shows $$s"; \
	  else echo "  FAIL  nm should show $$s"; ok=0; fi; done; \
	loc=`nm $(BUILD)/asm/callconv.o | grep ' t ' | grep -v ' t ltmp'`; \
	if [ -n "$$loc" ]; then echo "  FAIL  local labels visible in nm (start loop labels with L):"; echo "$$loc"; ok=0; \
	else echo "  ok    no loop labels in nm (they start with L)"; fi; \
	[ $$ok = 1 ]

# -------------------------------------------------------------------------------------
#  Building pieces
# -------------------------------------------------------------------------------------
INC := $(wildcard lessons/raycast.inc)

$(BUILD)/asm/%.o: lessons/%.s $(INC) | $(BUILD)/asm
	$(CC) $(ASFLAGS) -c $< -o $@

$(BUILD)/c/%.o: $(CDIR)/%.c | $(BUILD)/c
	$(CC) $(CFLAGS) $(C_RENAME_$*) -c $< -o $@

$(BUILD)/glue/%.o: lessons/%.c | $(BUILD)/glue
	$(CC) $(CFLAGS) -DHAS_SPRITES=$(HAS_SPRITES) -c $< -o $@

vpath test_%.c  $(wildcard tests/a[0-9])
vpath %.s       tests tests/a6 tests/a9

$(TB)/%.o: %.c | $(TB)
	$(CC) $(CFLAGS) -DHAS_SPRITES=$(HAS_SPRITES) -c $< -o $@
$(TB)/game_stubs.o: tests/game_stubs.c | $(TB)
	$(CC) $(CFLAGS) -c $< -o $@
$(TB)/%.o: %.s $(INC) | $(TB)
	$(CC) $(ASFLAGS) -c $< -o $@

# -------------------------------------------------------------------------------------
#  The game
# -------------------------------------------------------------------------------------
$(BUILD)/raycast: $(C_GAME_OBJS) $(GLUE_OBJS) $(ASM_OBJS)
	$(CC) $(LDFLAGS) $^ $(FRAMEWORKS) $(WEAK_LD) -o $@

# The game opens lessons/level1.txt etc. by relative path, so it runs from the C folder.
# SHOW and DIM reach the game as environment variables (read by lessons/glue_hud.c).
run: check-c
	@$(MAKE) --no-print-directory $(BUILD)/raycast
	cd $(CROOT) && SHOW=$(SHOW) DIM=$(DIM) $(CURDIR)/$(BUILD)/raycast $(ARGS)

check-c:
	@test -n "$(GAME_READY)" || { \
	  echo "The game steps (A3-A9) need the C course through M10:"; \
	  echo "  $(CDIR)/renderer.h is missing. Finish C M10 first (A0-A2 don't need it)."; exit 1; }
	@$(MAKE) -s --no-print-directory $(BUILD)/c/renderer.o $(BUILD)/c/render.o $(BUILD)/c/window.o
	@nm $(BUILD)/c/renderer.o | grep -q '_renderers_c_course' || { echo "check-c: renderer.c rename didn't take"; exit 1; }
	@nm $(BUILD)/c/render.o   | grep -q '_render_set_textures_c' || { echo "check-c: render.c rename didn't take"; exit 1; }
	@nm $(BUILD)/c/window.o   | grep -q '_window_frame_os' || { echo "check-c: window.c rename didn't take"; exit 1; }
	@echo "check-c: C course found ($(C_GAME))"

# -------------------------------------------------------------------------------------
#  Tests. Each test prints "ok"/"FAIL" lines; its exit code = number of failures.
# -------------------------------------------------------------------------------------
$(TB)/test_sum:      $(TB)/test_sum.o $(BUILD)/asm/sum.o
$(TB)/test_print:    $(TB)/test_print.o $(BUILD)/asm/print.o
$(TB)/test_callconv: $(TB)/test_callconv.o $(BUILD)/asm/callconv.o $(TB)/callee_check.o
$(TB)/test_layout:   $(TB)/test_layout.o $(TB)/layout_table.o
$(TB)/test_layout9:  $(TB)/test_layout9.o $(TB)/layout_table9.o
$(TB)/test_sum $(TB)/test_print $(TB)/test_callconv $(TB)/test_layout $(TB)/test_layout9:
	$(CC) $(LDFLAGS) $^ -o $@

# Game tests link the C library (all of it except main.c and window.c), the renderer glue,
# all your game .s files, the register checker and do-nothing window_* stand-ins.
GAME_TESTS := test_fill test_renderer_asm test_color test_column test_ray test_rewrite \
              test_neon test_textured test_render_frame
GAME_TEST_LINK := $(C_LIB_OBJS) $(BUILD)/glue/glue_renderer.o $(ASM_OBJS) $(TB)/game_stubs.o $(TB)/callee_check.o
# test_renderer_asm checks every table entry, also the asm_* functions of steps you haven't
# reached (their files don't exist yet): -U lets those stay missing; the test sees them as NULL.
ASM_SYMS := asm_clear asm_fill_rect asm_rgb asm_shade_color asm_color_byte asm_add_color_sat \
            asm_draw_wall_column asm_cast_ray asm_shade_pixels asm_draw_floor_ceiling \
            asm_draw_crosshair asm_draw_textured_column asm_render_frame
ASM_WEAK_LD := $(ASM_SYMS:%=-Wl,-U,_%)
$(GAME_TESTS:%=$(TB)/%): $(TB)/%: $(TB)/%.o $(GAME_TEST_LINK)
	$(CC) $(LDFLAGS) $^ $(ASM_WEAK_LD) -o $@

# Which steps have you reached? A step counts once its first file of yours exists.
# (A7 rewrites A3's files, so it counts from A6 on: its checks pass on A3 code too.)
REACHED := a0 $(if $(wildcard lessons/print.s),a1) $(if $(wildcard lessons/callconv.s),a2) \
           $(if $(wildcard lessons/clear.s lessons/fill_rect.s),a3) $(if $(wildcard lessons/color.s),a4) \
           $(if $(wildcard lessons/wall_column.s),a5) $(if $(wildcard lessons/cast_ray.s),a6 a7) \
           $(if $(wildcard lessons/shade_neon.s),a8) \
           $(if $(wildcard lessons/render_frame.s lessons/textured_column.s),a9)

test:
	@failed=0; for s in $(REACHED); do \
	  echo "== $$s ============================================================"; \
	  $(MAKE) --no-print-directory test-$$s || failed=1; done; \
	if [ $$failed = 1 ]; then echo "== some checks failed: scroll up to the FAIL lines"; fi; exit $$failed

# Build quietly (errors still show), then run every program, carrying on after a failure.
build  = $(MAKE) -s --no-print-directory $(addprefix $(TB)/,$1)
runall = f=0; for t in $1; do ./$(TB)/$$t || f=1; done; exit $$f

test-a0:
	@$(call need,sum.s,a0)
	@$(call build,test_sum)
	@$(call runall,test_sum)

test-a1:
	@$(call need,print.s,a1)
	@$(call build,test_print)
	@$(call runall,test_print)

test-a2:
	@$(call need,callconv.s,a2)
	@$(call build,test_callconv)
	@f=0; ./$(TB)/test_callconv || f=1; $(MAKE) -s --no-print-directory check-symbols || f=1; exit $$f

test-a3: check-c
	@$(call need,clear.s,a3)
	@$(call need,fill_rect.s,a3)
	@$(call build,test_fill test_renderer_asm)
	@f=0; ./$(TB)/test_fill || f=1; ./$(TB)/test_renderer_asm 3 || f=1; exit $$f

test-a4: check-c
	@$(call need,color.s,a4)
	@$(call build,test_color test_renderer_asm)
	@f=0; ./$(TB)/test_color || f=1; ./$(TB)/test_renderer_asm 4 || f=1; exit $$f

test-a5: check-c
	@$(call need,wall_column.s,a5)
	@$(call build,test_column test_renderer_asm)
	@f=0; ./$(TB)/test_column || f=1; ./$(TB)/test_renderer_asm 5 || f=1; exit $$f

test-a6: check-c
	@$(call need,cast_ray.s,a6)
	@$(call need,raycast.inc,a4)
	@$(call build,test_layout test_ray test_renderer_asm)
	@f=0; ./$(TB)/test_layout || f=1; ./$(TB)/test_ray || f=1; ./$(TB)/test_renderer_asm 6 || f=1; exit $$f

test-a7: check-c
	@$(call need,clear.s,a3)
	@$(call need,fill_rect.s,a3)
	@$(call build,test_rewrite)
	@f=0; ./$(TB)/test_rewrite || f=1; $(MAKE) -s --no-print-directory check-own || f=1; exit $$f

test-a8: check-c
	@$(call need,shade_neon.s,a8)
	@$(call build,test_neon)
	@$(call runall,test_neon)

test-a9: check-c
	@$(call need,render_frame.s,a9)
	@$(call need,textured_column.s,a9)
	@$(call build,test_layout9 test_textured test_render_frame test_renderer_asm)
	@f=0; for t in test_layout9 test_textured test_render_frame; do ./$(TB)/$$t || f=1; done; \
	 ./$(TB)/test_renderer_asm 9 || f=1; exit $$f

# -------------------------------------------------------------------------------------
#  A7: reading clang's output
# -------------------------------------------------------------------------------------
# Listings are made WITHOUT the sanitizers: their extra checking code would bury yours.
LSRC  = $(if $(findstring /,$(SRC)),$(SRC),$(CDIR)/$(SRC).c)
LNAME = $(basename $(notdir $(LSRC)))
listing: | $(BUILD)/listing
	@test -n "$(SRC)" || { echo "usage: make listing SRC=draw   (or SRC=path/to/file.c)"; exit 1; }
	$(CC) -S -std=c17 -I$(CDIR) -Ilessons -O0 $(LSRC) -o $(BUILD)/listing/$(LNAME).O0.s
	$(CC) -S -std=c17 -I$(CDIR) -Ilessons -O2 $(LSRC) -o $(BUILD)/listing/$(LNAME).O2.s
	@echo "wrote $(BUILD)/listing/$(LNAME).O0.s"; echo "wrote $(BUILD)/listing/$(LNAME).O2.s"

DISASM = objdump -d --no-show-raw-insn --disassemble-symbols=_$(FN) $(BUILD)/raycast
disasm: check-c
	@$(MAKE) -s --no-print-directory $(BUILD)/raycast
	@$(DISASM)
count: check-c
	@$(MAKE) -s --no-print-directory $(BUILD)/raycast
	@echo "$(FN): `$(DISASM) | grep -cE '^ +[0-9a-f]+:'` instructions"

# Markers that clang writes and people don't. A line containing "// quoted:" is allowed.
OWN_MARKERS := \.cfi_|; %bb\.|Ltmp|Lloh|\.build_version|\.subsections_via_symbols
check-own:
	@bad=`grep -nE '$(OWN_MARKERS)' $(wildcard lessons/*.s lessons/raycast.inc) /dev/null | grep -v '// quoted:'`; \
	if [ -n "$$bad" ]; then echo "  FAIL  check-own: these lines look pasted from clang's output:"; \
	  echo "$$bad"; exit 1; else echo "  ok    check-own"; fi

# -------------------------------------------------------------------------------------
#  A9: make bench  (C library at -O0 and at -O2, no sanitizers)
# -------------------------------------------------------------------------------------
BENCH_CFLAGS := -std=c17 -Wall -g -I$(CDIR) -Ilessons -Itests -DHAS_SPRITES=$(HAS_SPRITES)
$(BUILD)/c-O0/%.o: $(CDIR)/%.c | $(BUILD)/c-O0
	$(CC) $(BENCH_CFLAGS) -O0 $(C_RENAME_$*) -c $< -o $@
$(BUILD)/c-O2/%.o: $(CDIR)/%.c | $(BUILD)/c-O2
	$(CC) $(BENCH_CFLAGS) -O2 $(C_RENAME_$*) -c $< -o $@
$(BUILD)/c-O0/x_%.o: lessons/%.c | $(BUILD)/c-O0
	$(CC) $(BENCH_CFLAGS) -O0 -c $< -o $@
$(BUILD)/c-O2/x_%.o: lessons/%.c | $(BUILD)/c-O2
	$(CC) $(BENCH_CFLAGS) -O2 -c $< -o $@
$(BUILD)/c-O0/t_%.o: tests/a9/%.c | $(BUILD)/c-O0
	$(CC) $(BENCH_CFLAGS) -O0 -c $< -o $@
$(BUILD)/c-O2/t_%.o: tests/a9/%.c | $(BUILD)/c-O2
	$(CC) $(BENCH_CFLAGS) -O2 -c $< -o $@
$(BUILD)/c-O0/s_%.o: tests/%.c | $(BUILD)/c-O0
	$(CC) $(BENCH_CFLAGS) -O0 -c $< -o $@
$(BUILD)/c-O2/s_%.o: tests/%.c | $(BUILD)/c-O2
	$(CC) $(BENCH_CFLAGS) -O2 -c $< -o $@
BENCH_PARTS = $(C_LIB:%=$(BUILD)/c-O$1/%.o) $(BUILD)/c-O$1/x_glue_renderer.o \
              $(BUILD)/c-O$1/t_bench_render.o $(BUILD)/c-O$1/s_game_stubs.o $(ASM_OBJS)
$(BUILD)/bench_O0: $(call BENCH_PARTS,0)
	$(CC) $^ -o $@
$(BUILD)/bench_O2: $(call BENCH_PARTS,2)
	$(CC) $^ -o $@
bench: check-c
	@$(MAKE) -s --no-print-directory $(BUILD)/bench_O0 $(BUILD)/bench_O2
	@echo "C compiled at -O0 (no sanitizers):"; cd $(CROOT) && $(CURDIR)/$(BUILD)/bench_O0
	@echo "C compiled at -O2 (no sanitizers):"; cd $(CROOT) && $(CURDIR)/$(BUILD)/bench_O2

# -------------------------------------------------------------------------------------
$(BUILD) $(BUILD)/lesson $(BUILD)/asm $(BUILD)/c $(BUILD)/glue $(TB) $(BUILD)/listing $(BUILD)/c-O0 $(BUILD)/c-O2:
	mkdir -p $@

clean:
	rm -rf $(BUILD)

-include $(wildcard $(BUILD)/*/*.d)

.PHONY: hello numbers callconv check-symbols run check-c test listing disasm count check-own bench clean \
        $(LESSONS) test-a0 test-a1 test-a2 test-a3 test-a4 test-a5 test-a6 test-a7 test-a8 test-a9
