// tests/m10/test_actions.c: checks actions.c (M10: the bindings table, dispatch, actions,
// keys.txt) and fps_update. Run with `make test` (or `make test-m10`).

#include <stdio.h>
#include <string.h>
#include "actions.h"
#include "input.h"
#include "renderer.h"
#include "test_util.h"

static int calls = 0;
static void count_call(GameState *game) {
    (void)game;
    calls++;
}

int main(void) {
    section("fps_update (called in this order)");
    check("0.125 s: 0 (not half a second yet)", fps_update(0.125f) == 0.0f);
    check("0.125 s: 0", fps_update(0.125f) == 0.0f);
    check("0.125 s: 0", fps_update(0.125f) == 0.0f);
    check("0.125 s: half a second, 4 frames -> 8", near(fps_update(0.125f), 8.0, 1e-4));
    bool still8 = true;
    for (int i = 0; i < 7; i++) {
        if (!near(fps_update(0.0625f), 8.0, 1e-4)) still8 = false;
    }
    check("7 x 0.0625 s: still 8", still8);
    check("the 8th: 8 frames in 0.5 s -> 16", near(fps_update(0.0625f), 16.0, 1e-4));

    section("key_from_name");
    check("\"W\" -> KEY_W", key_from_name("W") == KEY_W);
    check("\"LEFT\" -> KEY_LEFT", key_from_name("LEFT") == KEY_LEFT);
    check("\"F12\" -> KEY_F12", key_from_name("F12") == KEY_F12);
    check("\"Q\" -> KEY_Q", key_from_name("Q") == KEY_Q);
    check("\"w\" -> KEY_COUNT (case matters)", key_from_name("w") == KEY_COUNT);
    check("\"\" and \"SPACEBAR\" -> KEY_COUNT", key_from_name("") == KEY_COUNT && key_from_name("SPACEBAR") == KEY_COUNT);

    section("bindings_dispatch");
    GameState g;
    memset(&g, 0, sizeof g);
    Binding table[3] = { { "a", KEY_M, count_call }, { "b", KEY_M, count_call }, { "c", KEY_W, NULL } };
    calls = 0;
    int n = bindings_dispatch(table, 3, &g, KEY_M);
    check("KEY_M: both callbacks run (returns 2)", n == 2 && calls == 2);
    check("KEY_W: its on_press is NULL, nothing runs (returns 0)", bindings_dispatch(table, 3, &g, KEY_W) == 0);
    check("KEY_Q: nothing bound (returns 0)", bindings_dispatch(table, 3, &g, KEY_Q) == 0);

    section("the default bindings");
    check("forward is W", binding_key(bindings, BINDING_COUNT, "forward") == KEY_W);
    check("turn_left is LEFT", binding_key(bindings, BINDING_COUNT, "turn_left") == KEY_LEFT);
    check("toggle_map is M", binding_key(bindings, BINDING_COUNT, "toggle_map") == KEY_M);
    check("renderer is TAB", binding_key(bindings, BINDING_COUNT, "renderer") == KEY_TAB);
    check("quit is ESCAPE", binding_key(bindings, BINDING_COUNT, "quit") == KEY_ESCAPE);
    check("\"nope\" -> KEY_COUNT", binding_key(bindings, BINDING_COUNT, "nope") == KEY_COUNT);
    int movement = 0;
    for (int i = 0; i < BINDING_COUNT; i++) {
        if (bindings[i].on_press == NULL) movement++;
    }
    check("exactly 6 movement bindings (on_press NULL)", movement == 6);

    section("the actions");
    memset(&g, 0, sizeof g);
    g.running = true;
    action_toggle_map(&g);
    bool first = g.show_map;
    action_toggle_map(&g);
    check("toggle_map twice: true, then false", first == true && g.show_map == false);
    action_toggle_overlay(&g);
    action_toggle_minimap(&g);
    check("toggle_overlay and toggle_minimap", g.show_overlay && g.show_minimap);
    action_quit(&g);
    check("quit: running is false", g.running == false);
    action_next_renderer(&g);
    check("next_renderer: index 1, renderer is renderers[1]", g.renderer_index == 1 && renderer == renderers[1]);
    action_next_renderer(&g);
    check("again: wraps to 0, renderer is &renderer_c", g.renderer_index == 0 && renderer == &renderer_c);
    g.screenshot_dir = ".build";
    remove(".build/shot_0.ppm");
    action_screenshot(&g);
    FILE *shot = fopen(".build/shot_0.ppm", "rb");
    check("screenshot: .build/shot_0.ppm exists, screenshot_count 1", shot != NULL && g.screenshot_count == 1);
    if (shot != NULL) fclose(shot);

    section("rebinding, and keys files");
    Binding copy[BINDING_COUNT];
    memcpy(copy, bindings, sizeof copy);
    check("bindings_set(turn_left, Q): true", bindings_set(copy, BINDING_COUNT, "turn_left", KEY_Q) == true);
    check("... binding_key(turn_left) is now Q", binding_key(copy, BINDING_COUNT, "turn_left") == KEY_Q);
    check("... the real table is unchanged", binding_key(bindings, BINDING_COUNT, "turn_left") == KEY_LEFT);
    check("bindings_set(\"nope\", Q): false", bindings_set(copy, BINDING_COUNT, "nope", KEY_Q) == false);
    memcpy(copy, bindings, sizeof copy);
    check("tests/keys/good.txt: 2 lines applied", bindings_load(copy, BINDING_COUNT, "tests/keys/good.txt") == 2);
    check("... turn_left Q, turn_right E", binding_key(copy, BINDING_COUNT, "turn_left") == KEY_Q &&
          binding_key(copy, BINDING_COUNT, "turn_right") == KEY_E);
    memcpy(copy, bindings, sizeof copy);
    check("tests/keys/bad.txt: only its 1 good line applied", bindings_load(copy, BINDING_COUNT, "tests/keys/bad.txt") == 1);
    check("... overlay is now N", binding_key(copy, BINDING_COUNT, "overlay") == KEY_N);
    check("a missing file: -1", bindings_load(copy, BINDING_COUNT, "tests/keys/missing.txt") == -1);
    return finish();
}
