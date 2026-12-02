// tests/m8/test_map_file.c: checks map.c for M8 (maps on the heap, loaded from text files).
// Run with `make test` (or `make test-m8`). Leak check: make leaks-test_map_file
// The map files it loads are in tests/maps/ (open them: each is a few lines).

#include <errno.h>
#include <string.h>
#include "map.h"
#include "test_util.h"
#include "map_fixture.h"

static Map map;

// true when the map is back in its map_init state (what every error must leave behind).
static bool is_empty(const Map *m) {
    return m->tiles == NULL && m->width == 0 && m->height == 0;
}

static void load_expect(const char *path, MapError want, const char *name) {
    MapError got = map_load_file(&map, path);
    check(name, got == want);
    if (want != MAP_OK) {
        check("... and the map is freed and empty again", is_empty(&map));
    }
    map_free(&map);
}

int main(void) {
    section("text_length (unchanged since M3)");
    check("\"#\" -> 1", text_length("#", 21) == 1);
    const char five[5] = { 'x', 'x', 'x', 'x', 'x' };
    check("five 'x' with no '\\0', max 5 -> 5 (stops at max)", text_length(five, 5) == 5);

    section("map_init and map_add_row");
    map_init(&map);
    check("map_init: 0 x 0, tiles NULL", is_empty(&map) && map.start_count == 0);
    check("add \"#####\": MAP_OK", map_add_row(&map, "#####") == MAP_OK);
    check("add \"#P..#\": MAP_OK", map_add_row(&map, "#P..#") == MAP_OK);
    check("add \"#####\": MAP_OK", map_add_row(&map, "#####") == MAP_OK);
    check("width 5, height 3, tiles on the heap", map.width == 5 && map.height == 3 && map.tiles != NULL);
    check("start (1.5, 1.5), start_count 1", near(map.start.x, 1.5, 1e-6) && near(map.start.y, 1.5, 1e-6) && map.start_count == 1);
    check("a shorter row: MAP_ERR_ROW_LENGTH", map_add_row(&map, "####") == MAP_ERR_ROW_LENGTH);
    check("... and the height is still 3", map.height == 3);
    check("a bad character: MAP_ERR_BAD_CHAR", map_add_row(&map, "#X..#") == MAP_ERR_BAD_CHAR);
    check("... and the height is still 3", map.height == 3);
    check("an empty row: MAP_ERR_ROW_LENGTH", map_add_row(&map, "") == MAP_ERR_ROW_LENGTH);

    section("map_get on that 5 x 3 map");
    check("(0, 0) is a wall", map_get(&map, 0, 0) == TILE_WALL);
    check("(1, 1) is floor (the P)", map_get(&map, 1, 1) == TILE_FLOOR);
    check("(3, 1) is floor", map_get(&map, 3, 1) == TILE_FLOOR);
    check("outside: (5, 0) and (-1, 1) are walls", map_get(&map, 5, 0) == TILE_WALL && map_get(&map, -1, 1) == TILE_WALL);
    check("map_is_wall(2.5, 1.5) is false", map_is_wall(&map, 2.5f, 1.5f) == false);
    map_free(&map);
    check("map_free: back to 0 x 0, tiles NULL", is_empty(&map));
    map_free(&map);
    check("double map_free is safe (no crash, still empty)", is_empty(&map));

    section("map_get on an empty map never reads tiles");
    map_init(&map);
    check("(0, 0) of a 0 x 0 map is a wall", map_get(&map, 0, 0) == TILE_WALL);

    section("map_load_file: tests/maps/good.txt");
    check("loads: MAP_OK", map_load_file(&map, "tests/maps/good.txt") == MAP_OK);
    check("8 x 5", map.width == 8 && map.height == 5);
    check("start (1.5, 1.5)", near(map.start.x, 1.5, 1e-6) && near(map.start.y, 1.5, 1e-6));
    check("(3, 2) is a wall, (2, 2) is floor", map_get(&map, 3, 2) == TILE_WALL && map_get(&map, 2, 2) == TILE_FLOOR);
    map_free(&map);

    section("map_load_file: line endings");
    const char *same[] = { "tests/maps/crlf.txt", "tests/maps/no_newline.txt", "tests/maps/blank_end.txt" };
    const char *names[] = { "\\r\\n line endings: MAP_OK, 8 x 5", "no '\\n' on the last line: MAP_OK, 8 x 5",
                            "empty lines at the end: MAP_OK, 8 x 5" };
    for (int i = 0; i < 3; i++) {
        MapError err = map_load_file(&map, same[i]);
        check(names[i], err == MAP_OK && map.width == 8 && map.height == 5);
        map_free(&map);
    }

    section("map_load_file: errors (each must leave the map freed)");
    load_expect("tests/maps/ragged.txt", MAP_ERR_ROW_LENGTH, "ragged.txt: MAP_ERR_ROW_LENGTH");
    load_expect("tests/maps/bad_char.txt", MAP_ERR_BAD_CHAR, "bad_char.txt: MAP_ERR_BAD_CHAR");
    load_expect("tests/maps/no_start.txt", MAP_ERR_NO_START, "no_start.txt: MAP_ERR_NO_START");
    load_expect("tests/maps/two_starts.txt", MAP_ERR_MANY_STARTS, "two_starts.txt: MAP_ERR_MANY_STARTS");
    load_expect("tests/maps/open.txt", MAP_ERR_NOT_CLOSED, "open.txt: MAP_ERR_NOT_CLOSED");
    load_expect("tests/maps/sealed_gap.txt", MAP_OK, "sealed_gap.txt: MAP_OK (a gap the player can't reach is fine)");
    load_expect("tests/maps/empty.txt", MAP_ERR_EMPTY, "empty.txt: MAP_ERR_EMPTY");
    load_expect("tests/maps/only_blank.txt", MAP_ERR_EMPTY, "only_blank.txt: MAP_ERR_EMPTY");
    load_expect("tests/maps/wide.txt", MAP_ERR_TOO_BIG, "wide.txt (65 wide): MAP_ERR_TOO_BIG");
    load_expect("tests/maps/tall.txt", MAP_ERR_TOO_BIG, "tall.txt (65 tall): MAP_ERR_TOO_BIG");
    load_expect("tests/maps/long_line.txt", MAP_ERR_TOO_BIG, "long_line.txt (300 chars): MAP_ERR_TOO_BIG");
    errno = 0;
    MapError err = map_load_file(&map, "tests/maps/does_not_exist.txt");
    check("a missing file: MAP_ERR_OPEN", err == MAP_ERR_OPEN);
    check("... with errno == ENOENT (so perror can explain it)", errno == ENOENT);
    check("... and the map is empty", is_empty(&map));

    section("map_is_closed on a 64 x 64 map (deep recursion)");
    static char rows[64][65];
    const char *row_ptrs[64];
    for (int y = 0; y < 64; y++) {
        for (int x = 0; x < 64; x++) {
            bool border = x == 0 || y == 0 || x == 63 || y == 63;
            rows[y][x] = border ? '#' : '.';
        }
        rows[y][64] = '\0';
        row_ptrs[y] = rows[y];
    }
    rows[1][1] = 'P';
    check("a 64 x 64 room loads row by row", load_test_map(&map, row_ptrs, 64) == MAP_OK);
    check("it is closed", map_is_closed(&map) == true);
    check("map_finish says MAP_OK", map_finish(&map) == MAP_OK);
    map_free(&map);
    rows[40][63] = '.';
    load_test_map(&map, row_ptrs, 64);
    check("with a gap in the right border: not closed", map_is_closed(&map) == false);
    check("map_finish says MAP_ERR_NOT_CLOSED", map_finish(&map) == MAP_ERR_NOT_CLOSED);
    map_free(&map);

    section("map_error_text");
    bool all_texts = true;
    for (int e = MAP_OK; e <= MAP_ERR_NO_MEMORY; e++) {
        const char *t = map_error_text((MapError)e);
        if (t == NULL || t[0] == '\0' || strcmp(t, "?") == 0) all_texts = false;
    }
    check("every MapError has its own text", all_texts);
    check("MAP_ERR_NOT_CLOSED's text mentions \"closed\"", strstr(map_error_text(MAP_ERR_NOT_CLOSED), "closed") != NULL);
    return finish();
}
