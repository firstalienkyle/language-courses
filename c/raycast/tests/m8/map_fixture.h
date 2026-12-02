// map_fixture.h: builds a test map from rows of text, for the test programs in tests/m8 and later.
// It uses only map_init, map_free and map_add_row, and does NOT call map_finish, so a map with an
// open edge (for the ray tests) still loads.

#ifndef MAP_FIXTURE_H
#define MAP_FIXTURE_H

#include "map.h"

// Frees whatever *map held, then adds the rows one by one. Returns the first error, or MAP_OK.
static inline MapError load_test_map(Map *map, const char *const rows[], int count) {
    map_free(map);
    map_init(map);
    for (int i = 0; i < count; i++) {
        MapError err = map_add_row(map, rows[i]);
        if (err != MAP_OK) return err;
    }
    return MAP_OK;
}

#endif
