// state.h: everything the game knows, in one struct, so an action function (M10) can be
// given ONE pointer and change whatever it needs. (Written for you in M10.)

#ifndef STATE_H
#define STATE_H

#include <stdbool.h>
#include "image.h"
#include "map.h"
#include "player.h"

typedef struct GameState {
    Map map;
    Player player;
    TextureSet textures;
    bool running;                // false = leave the game loop
    bool show_map;               // M: the top-down map instead of 3D
    bool show_overlay;           // O: the debug overlay (fps, position, renderer)
    bool show_minimap;           // N: the small map in the corner
    int renderer_index;          // TAB cycles through the renderer tables
    float fps;                   // frames per second, from fps_update
    int screenshot_count;        // screenshots taken so far: shot_0.ppm, shot_1.ppm, ...
    const char *screenshot_dir;  // "lessons" in the game, ".build" in the tests
} GameState;

#endif
