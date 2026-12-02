// actions.h: what each key does, as a TABLE of (name, key, function) bindings. (This header is
// written for you in M10; the functions are yours, in actions.c.)

#ifndef ACTIONS_H
#define ACTIONS_H

#include <stdbool.h>
#include "state.h"
#include "window.h"

// An action: a function that gets the whole game and changes something in it.
typedef void (*ActionFn)(GameState *game);

// One row of the table. on_press == NULL means a movement key: main reads it every frame
// with window_key_down instead of calling a function once per press.
typedef struct {
    const char *name;
    Key key;
    ActionFn on_press;
} Binding;

#define BINDING_COUNT 12

// The game's bindings, in this order:
//   forward W, back S, strafe_left A, strafe_right D, turn_left LEFT, turn_right RIGHT
//   (these six with on_press NULL), toggle_map M, overlay O, minimap N, renderer TAB,
//   screenshot F12, quit ESCAPE.
extern Binding bindings[BINDING_COUNT];

void action_toggle_map(GameState *game);       // flips show_map
void action_toggle_overlay(GameState *game);   // flips show_overlay
void action_toggle_minimap(GameState *game);   // flips show_minimap
void action_next_renderer(GameState *game);    // renderer_index + 1 (wrapping), renderer_select
void action_screenshot(GameState *game);       // <screenshot_dir>/shot_<n>.ppm, n = screenshot_count++
void action_quit(GameState *game);             // running = false

// Calls the on_press of EVERY binding in table whose key is key (skipping NULL ones).
// Returns how many functions it called.
int bindings_dispatch(const Binding *table, int count, GameState *game, Key key);

// The key bound to name, or KEY_COUNT if no binding has that name.
Key binding_key(const Binding *table, int count, const char *name);

// Binds name to key. false if no binding has that name.
bool bindings_set(Binding *table, int count, const char *name, Key key);

// The name of a key, as used in keys.txt: "W", "LEFT", "F12", "TAB", ... (written for you)
const char *key_name(Key key);

// The Key whose key_name is exactly name (case matters), or KEY_COUNT.
Key key_from_name(const char *name);

// Reads lines "name KEY" from a text file and applies each with bindings_set. Blank lines and
// lines starting with '#' are skipped, and so are lines with an unknown name or key.
// Returns how many lines were applied, or -1 if the file can't be opened.
int bindings_load(Binding *table, int count, const char *path);

#endif
