// tests/m9/test_image.c: checks image.c (M9: PPM files, textures, texture sets).
// Run with `make test` (or `make test-m9`). Leak check: make leaks-test_image
// The small image files it loads are in tests/images/ (hexdump -C shows their bytes).

#include <stdio.h>
#include <string.h>
#include "image.h"
#include "test_util.h"

// Reads up to max bytes of a file into buf. Returns how many it read, or -1.
static long read_all(const char *path, unsigned char *buf, long max) {
    FILE *f = fopen(path, "rb");
    if (f == NULL) return -1;
    long n = (long)fread(buf, 1, (size_t)max, f);
    fclose(f);
    return n;
}

static void reject(const char *path, const char *name) {
    Texture tex;
    tex.pixels = (uint32_t *)&tex;     // junk: texture_load_ppm must set it to NULL itself
    bool ok = texture_load_ppm(&tex, path);
    check(name, ok == false && tex.pixels == NULL);
}

int main(void) {
    unsigned char bytes[64];

    section("ppm_save");
    const uint32_t two[2] = { 0xFF0000, 0x0000FF };
    check("save a 2 x 1 image: true", ppm_save(".build/test_out.ppm", two, 2, 1) == true);
    long n = read_all(".build/test_out.ppm", bytes, sizeof bytes);
    check("exactly 17 bytes: \"P6\\n2 1\\n255\\n\" + FF 00 00 00 00 FF",
          n == 17 && memcmp(bytes, "P6\n2 1\n255\n\xFF\x00\x00\x00\x00\xFF", 17) == 0);
    const uint32_t junk_top[1] = { 0xAB123456 };
    ppm_save(".build/test_out.ppm", junk_top, 1, 1);
    n = read_all(".build/test_out.ppm", bytes, sizeof bytes);
    check("the top byte is not written: 0xAB123456 -> 12 34 56", n == 14 && memcmp(bytes + 11, "\x12\x34\x56", 3) == 0);
    check("an impossible path: false", ppm_save("/no_such_dir/x.ppm", two, 2, 1) == false);

    section("texture_load_ppm: a round trip");
    const uint32_t six[6] = { 0xFF0000, 0x00FF00, 0x0000FF, 0x123456, 0xFFFFFF, 0x000000 };
    ppm_save(".build/test_six.ppm", six, 3, 2);
    Texture tex;
    check("load what we saved: true", texture_load_ppm(&tex, ".build/test_six.ppm") == true);
    check("3 x 2", tex.width == 3 && tex.height == 2);
    check("all six pixels come back", tex.pixels != NULL && memcmp(tex.pixels, six, sizeof six) == 0);
    texture_free(&tex);
    check("texture_free: pixels NULL, 0 x 0", tex.pixels == NULL && tex.width == 0 && tex.height == 0);
    check("tests/images/red2x2.ppm: 2 x 2 red", texture_load_ppm(&tex, "tests/images/red2x2.ppm") &&
          tex.width == 2 && tex.height == 2 && tex.pixels[3] == 0xFF0000);
    texture_free(&tex);

    section("texture_load_ppm: bad files are refused (false, pixels NULL, no crash)");
    reject("tests/images/p3.ppm", "P3 (text pixels): refused");
    reject("tests/images/truncated.ppm", "truncated (too few pixel bytes): refused");
    reject("tests/images/zero_width.ppm", "width 0: refused");
    reject("tests/images/maxval16.ppm", "maxval 65535: refused");
    reject("tests/images/comment.ppm", "a # comment line: refused");
    reject("tests/images/huge.ppm", "5000 x 5000 (over TEXTURE_MAX_SIZE): refused before allocating");
    reject("tests/images/missing.ppm", "a missing file: refused");

    section("texture_set_name");
    texture_set_name(&tex, "brick");
    check("\"brick\" -> \"brick\"", strcmp(tex.name, "brick") == 0);
    texture_set_name(&tex, "a_very_long_texture_name");
    check("long names are cut to 15 characters, still terminated", strcmp(tex.name, "a_very_long_tex") == 0);
    texture_set_name(&tex, "");
    check("\"\" -> \"\"", tex.name[0] == '\0');

    section("textures_load, textures_find, textures_free");
    TextureSet set = { NULL, 0 };
    const char *const names[] = { "red2x2", "blue1x1" };
    check("load red2x2 and blue1x1 from tests/images: true", textures_load(&set, "tests/images", names, 2) == true);
    check("count 2", set.count == 2 && set.items != NULL);
    check("items[0] is named red2x2 and is 2 wide", strcmp(set.items[0].name, "red2x2") == 0 && set.items[0].width == 2);
    check("textures_find(\"blue1x1\") is &items[1]", textures_find(&set, "blue1x1") == &set.items[1]);
    check("textures_find(\"nope\") is NULL", textures_find(&set, "nope") == NULL);
    textures_free(&set);
    check("textures_free: items NULL, count 0", set.items == NULL && set.count == 0);
    const char *const half[] = { "red2x2", "missing" };
    check("red2x2 + missing: false", textures_load(&set, "tests/images", half, 2) == false);
    check("... all or nothing: items NULL, count 0", set.items == NULL && set.count == 0);
    char long_dir[251];
    memset(long_dir, 'd', 250);
    long_dir[250] = '\0';
    check("a 250-character folder name: false (the path doesn't fit)", textures_load(&set, long_dir, names, 2) == false);
    check("... and the set is empty", set.items == NULL && set.count == 0);
    return finish();
}
