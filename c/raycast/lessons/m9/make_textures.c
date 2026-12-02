// make_textures.c: writes the wall and sprite textures the game uses, as binary PPM files:
//     lessons/brick.ppm    64 x 64 red-brown bricks with mortar lines
//     lessons/stone.ppm    64 x 64 grey blocks with a little noise
//     lessons/barrel.ppm   64 x 64 a barrel on a magenta (0xFF00FF) background (for M11:
//                          magenta means "transparent" there)
//
// Run it with:  make textures       (inside ~/Desktop/code/c/raycast)
//
// This file is a TOOL, written for you, not a lesson. It's not part of the game. After M9 it's
// worth reading: it's a second example of writing a binary file, the same format as your
// ppm_save. The noise comes from a fixed integer hash, so the files are identical every run.

#include <stdint.h>
#include <stdio.h>

#define SIZE 64

typedef uint32_t (*TexelFn)(int x, int y);   // a function pointer (you'll meet them in M10)

// A cheap, repeatable "random" number 0..255 from two coordinates.
static uint32_t hash(int x, int y) {
    uint32_t h = (uint32_t)x * 374761393u + (uint32_t)y * 668265263u;
    h = (h ^ (h >> 13)) * 1274126177u;
    return (h ^ (h >> 16)) & 0xFF;
}

static uint32_t rgb3(uint32_t r, uint32_t g, uint32_t b) {
    return (r << 16) | (g << 8) | b;
}

static uint32_t brick(int x, int y) {
    int row = y / 16;                              // 4 rows of bricks
    int shift = (row % 2) ? 16 : 0;                // every other row shifted half a brick
    int mortar = (y % 16 == 0) || ((x + shift) % 32 == 0);
    if (mortar) {
        return rgb3(170, 165, 150);
    }
    uint32_t n = hash(x, y) % 24;
    return rgb3(150 + n, 60 + n / 2, 40 + n / 3);
}

static uint32_t stone(int x, int y) {
    int edge = (x % 32 == 0) || (y % 32 == 0) || ((x + 1) % 32 == 0) || ((y + 1) % 32 == 0);
    uint32_t n = hash(x, y) % 40;
    uint32_t g = edge ? 70 : 115 + n;
    return rgb3(g, g, g + 8);
}

static uint32_t barrel(int x, int y) {
    int dx = x - 32;
    int half_width = y < 6 || y > 58 ? 0 : 20 + (y > 16 && y < 48 ? 4 : 0);
    if (dx < -half_width || dx >= half_width) {
        return 0xFF00FF;                           // background: transparent in M11
    }
    if (y % 18 < 3) {
        return rgb3(50, 45, 40);                   // dark hoops
    }
    uint32_t n = hash(x, y) % 20;
    uint32_t light = (uint32_t)(dx < 0 ? 0 : dx);  // a little lighter on the right
    return rgb3(120 + n + light, 70 + n / 2 + light / 2, 30 + n / 3);
}

// Writes one SIZE x SIZE binary PPM (P6). Returns 0 on success.
static int write_ppm(const char *path, TexelFn texel) {
    FILE *f = fopen(path, "wb");
    if (f == NULL) {
        perror(path);
        return 1;
    }
    fprintf(f, "P6\n%d %d\n255\n", SIZE, SIZE);
    for (int y = 0; y < SIZE; y++) {
        for (int x = 0; x < SIZE; x++) {
            uint32_t c = texel(x, y);
            fputc((int)((c >> 16) & 0xFF), f);     // red first ...
            fputc((int)((c >> 8) & 0xFF), f);
            fputc((int)(c & 0xFF), f);             // ... blue last
        }
    }
    if (fclose(f) != 0) {
        perror(path);
        return 1;
    }
    printf("wrote %s\n", path);
    return 0;
}

int main(void) {
    int failed = 0;
    failed += write_ppm("lessons/brick.ppm", brick);
    failed += write_ppm("lessons/stone.ppm", stone);
    failed += write_ppm("lessons/barrel.ppm", barrel);
    return failed ? 1 : 0;
}
