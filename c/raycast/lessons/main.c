// main.c: the game. For M1 it just draws a gradient and a square every frame.

#include "window.h"
#include "draw.h"

// Every C program starts in main. Its return value is the program's exit code:
// 0 means success, anything else means an error (try `echo $?` after it quits).
int main(void) {
    if (!window_open("Raycaster", WIDTH, HEIGHT, 3)) {
        return 1;
    }

    // The game loop: draw a picture, show it, repeat, about 60 times per second.
    while (window_frame(pixels)) {
        if (window_key_down(KEY_ESCAPE)) {
            break;
        }
        fill_gradient();
        fill_rect(130, 70, 60, 60, rgb(255, 255, 255));
    }
    return 0;
}
