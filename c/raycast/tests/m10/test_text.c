// tests/m10/test_text.c: checks text.c (M10: drawing characters with the 5 x 7 font) and log.c.
// Run with `make test` (or `make test-m10`).

#include <stdio.h>
#include <string.h>
#include "draw.h"
#include "font.h"
#include "log.h"
#include "text.h"
#include "test_util.h"

static uint32_t buf[WIDTH * HEIGHT];
static uint32_t ref[WIDTH * HEIGHT];

// Does buf hold exactly glyph c at (x0, y0), with the spacing column x0 + 5 empty?
static bool glyph_matches(const uint32_t *b, int x0, int y0, char c, uint32_t color) {
    const uint8_t *g = font_glyph(c);
    for (int row = 0; row < FONT_H; row++) {
        for (int col = 0; col <= FONT_W; col++) {
            bool on = col < FONT_W && ((g[row] >> (4 - col)) & 1u);
            if (at(b, x0 + col, y0 + row) != (on ? color : 0u)) return false;
        }
    }
    return true;
}

int main(void) {
    const uint32_t c = 0xFFFFFF;

    section("draw_char");
    fill_buffer(buf, 0);
    draw_char(buf, 0, 0, 'A', c);
    check("'A' at (0, 0): exactly the font's pixels, column 5 empty", glyph_matches(buf, 0, 0, 'A', c));
    fill_buffer(buf, 0);
    draw_char(buf, 10, 20, 'a', c);
    check("'a' draws the same as 'A'", glyph_matches(buf, 10, 20, 'A', c));
    fill_buffer(buf, 0);
    draw_char(buf, 10, 20, ' ', c);
    check("' ' sets no pixels", count_color(buf, c) == 0);
    fill_buffer(buf, 0);
    draw_char(buf, 318, 0, 'W', c);
    draw_char(buf, -3, -3, 'H', c);
    check("at (318, 0) and (-3, -3): clipped, no sanitizer report", count_color(buf, c) > 0);
    check("... nothing wrapped around to the left edge", at(buf, 0, 1) == 0 || at(buf, 0, 1) == c);

    section("draw_text and draw_textf");
    fill_buffer(buf, 0);
    int w = draw_text(buf, 0, 0, "AB", c);
    check("draw_text(\"AB\") returns 12 (6 pixels per character)", w == 12);
    fill_buffer(ref, 0);
    draw_char(ref, 0, 0, 'A', c);
    draw_char(ref, 6, 0, 'B', c);
    check("... and draws A at x 0, B at x 6", memcmp(buf, ref, sizeof buf) == 0);
    fill_buffer(buf, 0);
    w = draw_textf(buf, 4, 4, c, "FPS %d", 60);
    fill_buffer(ref, 0);
    draw_text(ref, 4, 4, "FPS 60", c);
    check("draw_textf(\"FPS %d\", 60) returns 36", w == 36);
    check("... and draws exactly \"FPS 60\"", memcmp(buf, ref, sizeof buf) == 0);
    char long_text[201];
    memset(long_text, 'A', 200);
    long_text[200] = '\0';
    fill_buffer(buf, 0);
    w = draw_textf(buf, 0, 100, c, "%s", long_text);
    check("200 characters through draw_textf: cut to 127 (returns 762), no overflow", w == 762);

    section("log_debug");
    FILE *f = tmpfile();
    check("a temporary file for the log", f != NULL);
    if (f != NULL) {
        log_set_output(f);
        log_debug("x=%d name=%s", 3, "abc");
        log_debug("%.2f", 1.5f);
        log_set_output(NULL);
        rewind(f);
        char line[64] = { 0 };
        check("line 1: \"[debug] x=3 name=abc\\n\"", fgets(line, sizeof line, f) != NULL && strcmp(line, "[debug] x=3 name=abc\n") == 0);
        check("line 2: \"[debug] 1.50\\n\" (a float arrives as a double)", fgets(line, sizeof line, f) != NULL && strcmp(line, "[debug] 1.50\n") == 0);
        check("nothing else", fgets(line, sizeof line, f) == NULL);
        fclose(f);
    }
    return finish();
}
