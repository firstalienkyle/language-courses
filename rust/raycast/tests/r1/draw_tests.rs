// Tests for the drawing functions (R1). Don't edit this file.
//
// R1-R4: include it at the bottom of lessons/main.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r1/draw_tests.rs"]
//     mod draw_tests;
//
// From R5 the same file is included from lessons/draw.rs instead (the R5 guide says how).
// `use super::*;` = everything in the file that includes this one.

use super::*;

// A fresh black 320 x 200 buffer.
fn blank() -> Vec<u32> {
    vec![0; WIDTH * HEIGHT]
}

// How many pixels have colour c.
fn count(p: &[u32], c: u32) -> usize {
    p.iter().filter(|&&v| v == c).count()
}

#[test]
fn rgb_packs_channels() {
    assert_eq!(rgb(0x12, 0x34, 0x56), 0x123456);
    assert_eq!(rgb(255, 255, 255), 0xFFFFFF);
    assert_eq!(rgb(255, 0, 0), 0xFF0000);
    assert_eq!(rgb(0, 0, 1), 0x000001);
}

#[test]
fn clear_sets_every_pixel() {
    let mut p = blank();
    clear(&mut p, 0x123456);
    assert_eq!(p[0], 0x123456);
    assert_eq!(p[63_999], 0x123456);
    assert_eq!(p[100 * 320 + 160], 0x123456);
    assert_eq!(count(&p, 0x123456), 64_000);
}

#[test]
fn put_pixel_ignores_off_screen() {
    let mut p = blank();
    put_pixel(&mut p, -1, 0, 7);
    put_pixel(&mut p, 320, 0, 7);
    put_pixel(&mut p, 0, 200, 7);
    put_pixel(&mut p, 0, -1, 7);
    put_pixel(&mut p, i32::MIN, i32::MIN, 7);
    assert_eq!(count(&p, 0), 64_000, "an off-screen pixel was drawn");
    put_pixel(&mut p, 319, 199, 7);
    assert_eq!(p[63_999], 7, "(319, 199) is the last pixel");
}

#[test]
fn clip_span_cases() {
    assert_eq!(clip_span(-5, 10, 320), (0, 5));
    assert_eq!(clip_span(315, 100, 320), (315, 320));
    assert_eq!(clip_span(400, 5, 320), (320, 320));
    assert_eq!(clip_span(10, 0, 320), (10, 10));
    assert_eq!(clip_span(10, -3, 320), (10, 10));
    assert_eq!(clip_span(i32::MAX - 1, 10, 320), (320, 320));
    assert_eq!(clip_span(i32::MIN, i32::MAX, 320), (0, 0));
}

#[test]
fn fill_rect_inside() {
    let mut p = blank();
    fill_rect(&mut p, 10, 20, 5, 3, 0xFF);
    assert_eq!(count(&p, 0xFF), 15);
    assert_eq!(p[20 * WIDTH + 10], 0xFF, "top-left corner (10, 20)");
    assert_eq!(p[22 * WIDTH + 14], 0xFF, "bottom-right corner (14, 22)");
    assert_eq!(
        p[20 * WIDTH + 15],
        0,
        "(15, 20) is just right of the rectangle"
    );
    assert_eq!(
        p[23 * WIDTH + 10],
        0,
        "(10, 23) is just below the rectangle"
    );
}

#[test]
fn fill_rect_clips() {
    let cases = [
        ((-5, -5, 10, 10), 25),
        ((315, 195, 100, 100), 25),
        ((400, 10, 5, 5), 0),
        ((10, 10, 0, 5), 0),
        ((10, 10, 5, -3), 0),
        ((i32::MAX - 1, 0, 10, 10), 0),
    ];
    for ((x, y, w, h), expected) in cases {
        let mut p = blank();
        fill_rect(&mut p, x, y, w, h, 0xFF);
        assert_eq!(
            count(&p, 0xFF),
            expected,
            "fill_rect(x {x}, y {y}, w {w}, h {h})"
        );
    }
}
