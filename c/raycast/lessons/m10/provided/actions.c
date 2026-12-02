// actions.c: the key bindings table and the action functions (M10).
// key_name is written for you; everything marked TODO(you) is yours (the M10 guide, STEP 6-7).

#include "actions.h"
#include <stdio.h>
#include <string.h>
#include "image.h"
#include "renderer.h"

// TODO(you): the 12 bindings, in the order actions.h lists them. A row looks like
//     { "toggle_map", KEY_M, action_toggle_map },
// and a movement row like
//     { "forward", KEY_W, NULL },
// The action functions are defined further down, so their prototypes in actions.h are what
// lets you name them here.
Binding bindings[BINDING_COUNT];

// TODO(you): the six action functions.
void action_toggle_map(GameState *game) { (void)game; }
void action_toggle_overlay(GameState *game) { (void)game; }
void action_toggle_minimap(GameState *game) { (void)game; }
void action_next_renderer(GameState *game) { (void)game; }
void action_screenshot(GameState *game) { (void)game; }
void action_quit(GameState *game) { (void)game; }

// TODO(you)
int bindings_dispatch(const Binding *table, int count, GameState *game, Key key) {
    (void)table; (void)count; (void)game; (void)key;
    return 0;
}

// TODO(you)
Key binding_key(const Binding *table, int count, const char *name) {
    (void)table; (void)count; (void)name;
    return KEY_COUNT;
}

// TODO(you)
bool bindings_set(Binding *table, int count, const char *name, Key key) {
    (void)table; (void)count; (void)name; (void)key;
    return false;
}

static const char *const key_names[KEY_COUNT] = {
    [KEY_W] = "W", [KEY_A] = "A", [KEY_S] = "S", [KEY_D] = "D",
    [KEY_UP] = "UP", [KEY_DOWN] = "DOWN", [KEY_LEFT] = "LEFT", [KEY_RIGHT] = "RIGHT",
    [KEY_SPACE] = "SPACE", [KEY_TAB] = "TAB", [KEY_M] = "M", [KEY_ESCAPE] = "ESCAPE",
    [KEY_F12] = "F12", [KEY_O] = "O", [KEY_N] = "N", [KEY_Q] = "Q", [KEY_E] = "E",
};

const char *key_name(Key key) {
    if ((int)key < 0 || key >= KEY_COUNT) {
        return "?";
    }
    return key_names[key];
}

// TODO(you)
Key key_from_name(const char *name) {
    (void)name;
    return KEY_COUNT;
}

// TODO(you)
int bindings_load(Binding *table, int count, const char *path) {
    (void)table; (void)count; (void)path;
    return -1;
}
