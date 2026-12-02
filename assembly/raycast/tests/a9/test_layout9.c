// test_layout9.c (A9): the texture offsets you wrote in lessons/raycast.inc against the real
// offsetof / sizeof of your C course's Texture and TextureSet.
//
// The numbers come out of tests/a9/layout_table9.s, which only includes raycast.inc and lists
// the 6 names. A line says  "Texture.pixels offset  expected 24, got 0"  when your .equ is wrong.
// (All 0 means you haven't replaced the TODO values yet.)

#include <stddef.h>
#include <stdint.h>

#include "asm_test.h"
#include "image.h"

extern const int32_t asm_layout9[];

int main(void) {
    const struct {
        const char *name;
        long expected;
    } table[6] = {
        {"Texture.width offset", (long)offsetof(Texture, width)},
        {"Texture.height offset", (long)offsetof(Texture, height)},
        {"Texture.pixels offset", (long)offsetof(Texture, pixels)},
        {"Texture size", (long)sizeof(Texture)},
        {"TextureSet.items offset", (long)offsetof(TextureSet, items)},
        {"TextureSet.count offset", (long)offsetof(TextureSet, count)},
    };
    printf("texture offsets of lessons/raycast.inc\n");
    for (int i = 0; i < 6; i++) {
        check_long(table[i].name, table[i].expected, asm_layout9[i]);
    }
    return finish();
}
