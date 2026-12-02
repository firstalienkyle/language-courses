# Raycaster Makefile. Run these inside the raycast folder:
#
#   make run                  build and start the game (Escape quits)
#   make run ARGS=lessons/level2.txt     ... with arguments for the game (from M8)
#   make m1_1_hello           build and run a lesson program (any lessons/m*_*.c or lessons/mN/m*_*.c)
#   make m8_1_command_line ARGS="3 4 5"  ... with arguments for the lesson program
#   make test                 run the tests of every milestone you've reached
#   make test-m5              run only the tests of one milestone (test-m1 ... test-m12)
#   make smoke                open the window test pattern (SMOKE_FRAMES=120 make smoke stops by itself)
#   make clean                delete the build output (the hidden .build folder)
#
#   From M4:  make check-modules       EXTRA_CFLAGS=-DSHOW_GRID=1 (extra compiler flags for everything)
#   From M8:  make leaks-<lesson or test>   (e.g. make leaks-m8_3_heap, make leaks-test_map)
#   From M9:  make textures
#   M12:      make check-window, make smoke-plain
#
# You never need to edit this file to add your own code: every .c file you create in lessons/
# (game.c, map.c, ...) is compiled into the game automatically. Lesson programs (m*_*.c) and
# 00_READ_ME_FIRST.c are not part of the game.
#
# How a C program is built (lesson m1_1 explains this, M4 goes deeper):
#   1. compile: each .c file -> its own .o file of machine code
#   2. link:    all the .o files -> one program

CC    := clang
BUILD := .build

# -std=c17: the C standard we use. -Wall -Wextra -Wpedantic: warn about anything suspicious.
# -g: debug info. -fsanitize: stop with a report on memory mistakes and undefined behaviour.
# -fno-common: Apple clang would otherwise put a global without an initialiser (like
#   uint32_t pixels[...]) in a "common" block that AddressSanitizer does not guard, so a pointer
#   running off the end of pixels (M6) would go unreported. It also turns "a variable defined in
#   a header" into a clear "duplicate symbol" link error (M4).
# -Ilessons: look for .h files in lessons/. -MMD -MP: track which .h files each .c uses.
# EXTRA_CFLAGS: add your own flags from the command line, e.g. EXTRA_CFLAGS=-DSHOW_GRID=1 (M4).
EXTRA_CFLAGS ?=
CFLAGS  := -std=c17 -Wall -Wextra -Wpedantic -g -O0 -fsanitize=address,undefined -fno-common -Ilessons -MMD -MP $(EXTRA_CFLAGS)
LDFLAGS := -fsanitize=address,undefined
FRAMEWORKS := -framework Cocoa -framework CoreGraphics -framework QuartzCore

# The same flags without the sanitizers, for the leak checker (it can't read sanitized programs).
PLAIN_CFLAGS := $(filter-out -fsanitize=%,$(CFLAGS))

# ---- what is what ---------------------------------------------------------------------------
# Lesson programs: lessons/m<digit>..._*.c and lessons/<folder>/m<digit>..._*.c
LESSON_SRCS := $(wildcard lessons/m[0-9]*_*.c lessons/*/m[0-9]*_*.c)
LESSONS     := $(basename $(notdir $(LESSON_SRCS)))

# The game: every other .c file directly in lessons/.
PROJECT_SRCS := $(filter-out lessons/00_% $(LESSON_SRCS),$(wildcard lessons/*.c))
GAME_OBJS    := $(patsubst lessons/%.c,$(BUILD)/%.o,$(PROJECT_SRCS))
# Test programs have their own main and open no window: they link everything except these two.
LIB_SRCS := $(filter-out lessons/main.c lessons/window.c,$(PROJECT_SRCS))
LIB_OBJS := $(filter-out $(BUILD)/main.o $(BUILD)/window.o,$(GAME_OBJS))

# Extra source files or flags for single lesson programs.
LESSON_EXTRA_m4_2_linking         := lessons/m4/x4_counter.c
LESSON_EXTRA_m12_1_objc_messages  := -framework Foundation

# ---- which milestone are you at? -------------------------------------------------------------
# A milestone counts as reached once one of your headers declares something it introduces.
declares = $(shell grep -l -s -w -e '$(1)' lessons/*.h)
REACHED := 1
REACHED += $(if $(call declares,delta_time),2)
REACHED += $(if $(call declares,map_get),3)
REACHED += $(if $(wildcard lessons/vec2.h),4)
REACHED += $(if $(call declares,cast_ray),5)
REACHED += $(if $(call declares,render_frame),6)
REACHED += $(if $(call declares,shade_color),7)
REACHED += $(if $(call declares,map_load_file),8)
REACHED += $(if $(call declares,texture_load_ppm),9)
REACHED += $(if $(call declares,bindings_dispatch),10)
REACHED += $(if $(call declares,draw_sprite),11)
REACHED += $(if $(shell grep -L -s 'rewrite this file yourself in M12' lessons/window.c),12)
REACHED := $(strip $(REACHED))
CURRENT := $(lastword $(REACHED))
# The M2, M3 and M4 tests check interfaces that the next milestone replaces (the square goes,
# game.h is split up, the globals become pointers), so they only run while you're at that milestone.
RETIRED := $(foreach n,2 3 4,$(if $(filter $(n),$(CURRENT)),,$(n)))
RUN_MILESTONES := $(filter-out $(RETIRED),$(REACHED))

# The test files of milestone N.
tests_for = $(sort $(wildcard tests/m$(1)/test_*.c))

# $(call run_tests,<test .c files>): build and run each one, keep going after a failure.
# A test file whose first lines contain "// needs: name" is skipped until a header declares name,
# and one whose first lines contain "// retired-by: name" is skipped once a header declares name.
define run_tests
@if ! $(MAKE) --no-print-directory -s game-objects; then \
    echo; echo "Your game code doesn't compile yet (see the first error above). Fix that first."; exit 1; fi; \
failed=""; ran=0; \
for src in $(1); do \
    need=$$(sed -n '1,15s|^// needs: *||p' $$src | head -n 1); \
    if [ -n "$$need" ] && ! grep -q -s -w -e "$$need" lessons/*.h; then \
        echo "== $$src: skipped (it needs $$need, which none of your headers declares)"; continue; fi; \
    gone=$$(sed -n '1,15s|^// retired-by: *||p' $$src | head -n 1); \
    if [ -n "$$gone" ] && grep -q -s -w -e "$$gone" lessons/*.h; then \
        echo "== $$src: retired (a later milestone changed what it checks; newer tests take over)"; continue; fi; \
    echo "== $$src"; ran=$$((ran + 1)); \
    bin=$(BUILD)/$${src%.c}; \
    if $(MAKE) --no-print-directory -s $$bin && ./$$bin; then :; else failed="$$failed $$src"; fi; \
done; \
echo "--------------------------------------------------------------------"; \
if [ -n "$$failed" ]; then echo "test programs with failures:$$failed"; exit 1; fi; \
echo "$$ran test program(s), all passed"
endef

# ---- the commands ----------------------------------------------------------------------------
run: $(BUILD)/raycaster
	./$(BUILD)/raycaster $(ARGS)

test:
	@echo "You're at M$(CURRENT). Running the tests of: $(addprefix M,$(RUN_MILESTONES))"
	$(call run_tests,$(foreach n,$(RUN_MILESTONES),$(call tests_for,$(n))))

test-m%:
	$(call run_tests,$(call tests_for,$*))

smoke: $(BUILD)/window_smoke
	./$(BUILD)/window_smoke

$(LESSONS): %: | $(BUILD)
	$(CC) $(CFLAGS) $(filter %/$@.c,$(LESSON_SRCS)) $(LESSON_EXTRA_$@) -o $(BUILD)/$@
	./$(BUILD)/$@ $(ARGS)

# M4: private helpers stay private, and only map.c touches the tiles array.
check-modules: $(BUILD)/map.o
	@nm $(BUILD)/map.o | grep -q ' t _tile_from_char' || \
	    { echo "check-modules: nm finds no private (t) tile_from_char in map.o: make it a static function in map.c"; exit 1; }
	@if grep -n 'tiles\[' lessons/*.c | grep -v '^lessons/map.c'; then \
	    echo "check-modules: only map.c may use tiles[ ... ] (the lines above): call map_get instead"; exit 1; fi
	@echo "modules ok"

# M8: leak checks. Builds a copy without sanitizers in .build/plain/ and runs it under `leaks`.
#   make leaks-m8_3_heap      a lesson program
#   make leaks-test_map       a test program (with all your game code except main.c and window.c)
leak_srcs = $(or $(strip $(filter %/$(1).c,$(LESSON_SRCS)) $(filter %.c,$(LESSON_EXTRA_$(1)))),$(filter %/$(1).c,$(wildcard tests/m*/*.c)) $(LIB_SRCS))
leaks-%: | $(BUILD)/plain/debug.plist
	@test -n "$(strip $(call leak_srcs,$*))" -a -n "$(filter %/$*.c,$(LESSON_SRCS) $(wildcard tests/m*/*.c))" || \
	    { echo "no lesson program or test called $*"; exit 1; }
	$(CC) $(PLAIN_CFLAGS) -Itests $(call leak_srcs,$*) $(filter-out %.c,$(LESSON_EXTRA_$*)) -o $(BUILD)/plain/$*
	@codesign -s - -f --entitlements $(BUILD)/plain/debug.plist $(BUILD)/plain/$* 2>/dev/null
	@leaks --atExit -- ./$(BUILD)/plain/$* $(ARGS) > $(BUILD)/plain/$*.leaks 2>&1; \
	    sed -n '/^leaks Report/,$$p' $(BUILD)/plain/$*.leaks | grep -v '^leaks Report'; \
	    grep -q ' 0 leaks for 0 total' $(BUILD)/plain/$*.leaks

# M9: write the textures lessons/brick.ppm, stone.ppm, barrel.ppm.
textures: | $(BUILD)
	$(CC) $(CFLAGS) lessons/m9/make_textures.c -o $(BUILD)/make_textures
	./$(BUILD)/make_textures

# M12: your window.c exports exactly the three window.h functions, and window.h is unchanged.
REFERENCE := ../../.course-plans/c/reference
check-window: $(BUILD)/window.o
	@exported=$$(nm -g $(BUILD)/window.o | awk '$$2 == "T" { print $$3 }' | sort | tr '\n' ' '); \
	if [ "$$exported" != "_window_frame _window_key_down _window_open " ]; then \
	    echo "check-window: window.o should export exactly _window_frame _window_key_down _window_open"; \
	    echo "              it exports: $$exported"; \
	    echo "              (make every other function and variable static)"; exit 1; fi
	@if [ -f $(REFERENCE)/window_m10.h ] && ! diff -q lessons/window.h $(REFERENCE)/window_m10.h >/dev/null; then \
	    echo "check-window: lessons/window.h has changed since M10 (it must stay the same):"; \
	    diff $(REFERENCE)/window_m10.h lessons/window.h; exit 1; fi
	@echo "window ok"

smoke-plain: | $(BUILD)/plain
	$(CC) $(PLAIN_CFLAGS) tests/window_smoke.c lessons/window.c $(FRAMEWORKS) -o $(BUILD)/plain/window_smoke
	@echo "built $(BUILD)/plain/window_smoke"

# Everything the test programs link with.
game-objects: $(LIB_OBJS)

# --- link stage ---
$(BUILD)/raycaster: $(GAME_OBJS)
	$(CC) $(LDFLAGS) $^ $(FRAMEWORKS) -o $@

$(BUILD)/window_smoke: $(BUILD)/window_smoke.o $(BUILD)/window.o
	$(CC) $(LDFLAGS) $^ $(FRAMEWORKS) -o $@

# A test program: tests/<name>.c (or tests/mN/<name>.c) + all your game code except main and window.
$(BUILD)/tests/%: tests/%.c $(LIB_OBJS)
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -Itests $< $(LIB_OBJS) -o $@

# --- compile stage ($< = the .c file, $@ = the .o file) ---
$(BUILD)/%.o: lessons/%.c | $(BUILD)
	$(CC) $(CFLAGS) -c $< -o $@

$(BUILD)/%.o: tests/%.c | $(BUILD)
	$(CC) $(CFLAGS) -c $< -o $@

$(BUILD):
	mkdir -p $@

$(BUILD)/plain:
	mkdir -p $@

# The leak checker may only look inside programs signed with this permission.
$(BUILD)/plain/debug.plist: | $(BUILD)/plain
	@printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' \
	    '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">' \
	    '<plist version="1.0"><dict><key>com.apple.security.get-task-allow</key><true/></dict></plist>' > $@

clean:
	rm -rf $(BUILD)

-include $(wildcard $(BUILD)/*.d $(BUILD)/tests/*.d $(BUILD)/tests/*/*.d)

.PHONY: run test game-objects smoke clean check-modules check-window smoke-plain textures $(LESSONS)
