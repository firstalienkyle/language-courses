// font.h: a tiny 5 x 7 pixel font (written for you in M10). See font.c for how a glyph is stored.

#ifndef FONT_MODULE_H
#define FONT_MODULE_H   // not FONT_H: that name is the font height below (the M4 MAP_H trap)

#include <stdint.h>

#define FONT_W 5   // pixels per character, across
#define FONT_H 7   // pixels per character, down

// The 7 row bytes of character c (bit 4 = leftmost column). Lowercase letters give the
// uppercase glyph; a character the font doesn't have gives the '?' glyph. Never NULL.
const uint8_t *font_glyph(char c);

#endif
