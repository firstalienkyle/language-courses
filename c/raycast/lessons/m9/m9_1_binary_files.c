// =====================================================================================
//  LESSON M9.1: binary files: fwrite, fread, and a file header
//  Run it:  make m9_1_binary_files          (inside ~/Desktop/code/c/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. TEXT vs BINARY
//  ---------------------------------------------------------------------------------
//
//  A text file holds characters meant for people ("42\n" is the 3 bytes '4' '2' '\n'). A
//  binary file holds raw bytes meant for programs (the number 42 is ONE byte, 0x2A). An
//  image file is mostly binary: 3 bytes per pixel.
//
//      Python                                  C
//      ------------------------------------    ------------------------------------
//      open(path, "wb").write(b"\x52\x41")     FILE *f = fopen(path, "wb");
//                                              fwrite(bytes, 1, 2, f);
//      data = open(path, "rb").read(4)         size_t got = fread(buf, 1, 4, f);
//
//  Always add the b ("wb", "rb"). macOS treats both the same, but Windows changes '\n' bytes
//  in text mode, which breaks binary data.
//
//      fwrite(ptr, size, count, f)    writes count items of size bytes from ptr
//      fread (ptr, size, count, f)    reads up to count items into ptr
//  BOTH RETURN HOW MANY ITEMS THEY MOVED. Check it: a short file gives you fewer, and the
//  rest of your buffer keeps whatever was in it before.
//
//  ---------------------------------------------------------------------------------
//  2. A FILE FORMAT = A HEADER + DATA
//  ---------------------------------------------------------------------------------
//
//  The PPM image format (what M9 uses for screenshots and textures):
//
//      P6\n            "magic": says what kind of file this is
//      64 64\n         width and height, as TEXT
//      255\n           the biggest colour value
//      RGBRGBRGB...    width * height * 3 bytes, row by row: red, green, blue for each pixel
//
//  Writing: fprintf the header, fwrite the bytes. Reading: check the magic, read the three
//  numbers with fscanf(f, "%d %d %d", &w, &h, &max) (it returns how many it read: must be 3),
//  then exactly ONE whitespace byte (fgetc) before the pixel bytes start.
//
//  Why not fwrite the uint32_t pixel array directly? In memory a pixel 0x00RRGGBB is the
//  bytes BB GG RR 00 (little-endian, lesson m7_3): the wrong order, and a 4th byte too.
//  So you write r, g, b yourself.
//
//  To look at the bytes of any file:   hexdump -C .build/demo.gray
//      00000000  47 52 41 59 20 33 20 32  0a 00 40 80 c0 ff 10     |GRAY 3 2..@....|
//      offset    the bytes in hex                                  the same as text
//
//  ---------------------------------------------------------------------------------
//  3. COMMON MISTAKES AND THEIR EXACT MESSAGES
//  ---------------------------------------------------------------------------------
//
//    fscanf(f, "%d", w)  (forgot &)           warning: format specifies type 'int *' but the
//                                             argument has type 'int' [-Wformat]
//    ignoring fread's return value            no message: on a short file the rest of the
//                                             buffer keeps old values (the demo shows it)
//    printf("%s", data) on binary data        stops at the first 0 byte, prints junk before it
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#include <stdint.h>
#include <stdio.h>
#include <string.h>

// A made-up format: "GRAY <w> <h>\n" then w * h bytes (0 = black, 255 = white).
static int gray_save(const char *path, const uint8_t *px, int w, int h) {
    FILE *f = fopen(path, "wb");
    if (f == NULL) return -1;
    fprintf(f, "GRAY %d %d\n", w, h);
    size_t n = (size_t)(w * h);
    size_t wrote = fwrite(px, 1, n, f);
    fclose(f);
    return wrote == n ? 0 : -1;
}

static int gray_load(const char *path, uint8_t *px, int max, int *w, int *h) {
    FILE *f = fopen(path, "rb");
    if (f == NULL) return -1;
    char magic[5] = { 0 };
    if (fread(magic, 1, 4, f) != 4 || strcmp(magic, "GRAY") != 0 ||
        fscanf(f, "%d %d", w, h) != 2 || *w * *h > max || fgetc(f) != '\n') {
        fclose(f);
        return -1;
    }
    size_t n = (size_t)(*w * *h);
    size_t got = fread(px, 1, n, f);
    fclose(f);
    return got == n ? 0 : -1;
}

int main(void) {
    // ---- Worked example ----
    const uint8_t img[6] = { 0x00, 0x40, 0x80, 0xC0, 0xFF, 0x10 };
    if (gray_save(".build/demo.gray", img, 3, 2) != 0) {
        printf("could not save\n");
        return 1;
    }
    uint8_t back[16];
    int w, h;
    if (gray_load(".build/demo.gray", back, 16, &w, &h) == 0) {
        printf("loaded %d x %d: %02X %02X %02X %02X %02X %02X\n", w, h, back[0], back[1], back[2], back[3], back[4], back[5]);
    }
    // A short read: the whole file is 15 bytes (9 of header + 6 pixels). Ask for 20.
    uint8_t buf[20];
    memset(buf, 0xEE, sizeof buf);                 // fill with a marker value first
    FILE *f = fopen(".build/demo.gray", "rb");
    if (f != NULL) {
        size_t got = fread(buf, 1, 20, f);
        printf("asked for 20, got %zu; buf[19] is still 0x%02X\n", got, buf[19]);
        fclose(f);
    }

    // ---- Your turn ----

    // TODO(you) warm-up 1: fwrite the 4 bytes 0x52 0x41 0x59 0x0A to ".build/ray.bin"
    //   (check fopen and fwrite's return). Then in the terminal:  hexdump -C .build/ray.bin
    //   00000000  52 41 59 0a                                       |RAY.|

    // TODO(you) warm-up 2: read it back with fread into a uint8_t array and print
    //   read 4 bytes: 52 41 59 0A

    // TODO(you) warm-up 3: write the text "GRAY 7 5\n" to ".build/head.txt" (fprintf), read
    //   it back: check the 4-letter magic, then fscanf the two numbers:
    //   width 7 height 5
    //   Then write "GREY 7 5\n" instead and make the same code print   bad magic

    return 0;
}

// Expected output when you're done:
//   loaded 3 x 2: 00 40 80 C0 FF 10
//   asked for 20, got 15; buf[19] is still 0xEE
//   read 4 bytes: 52 41 59 0A
//   width 7 height 5        (or "bad magic" after the change)
