// Tests for texture.rs (R7, TODO-1 and TODO-2). Don't edit this file.
//
// Include it at the bottom of lessons/texture.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r7/texture_tests.rs"]
//     mod texture_tests;
//
// `use super::*;` = Texture, Image, TextureView, Checker, sample.
//
// Before TODO-1 / TODO-2 these panic with "not yet implemented".
// image_new_wrong_len_panics and image_texel_row_major test code that is PROVIDED for
// Image::new, but `texel` of Image is TODO-1, so image_texel_row_major fails until then.

use super::*;

#[test]
fn image_texel_row_major() {
    let img = Image::new(2, 2, vec![1, 2, 3, 4]);
    assert_eq!(img.width(), 2);
    assert_eq!(img.height(), 2);
    assert_eq!(img.texel(1, 0), 2);
    assert_eq!(img.texel(0, 1), 3);
    assert_eq!(img.texel(1, 1), 4);
}

#[test]
fn image_new_wrong_len_panics_with_message() {
    let result = std::panic::catch_unwind(|| Image::new(2, 2, vec![1, 2, 3]));
    let payload = result.expect_err("Image::new must panic for 3 pixels and a 2x2 size");
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    assert!(
        text.contains("Image::new: 3 pixels for 2x2"),
        "panic text was: {text}"
    );
}

#[test]
fn view_new_wrong_len_panics_with_message() {
    // TextureView::new has the same rule as Image::new (TODO-1), with its own name in the text.
    let data = [1u32, 2, 3];
    let result = std::panic::catch_unwind(|| TextureView::new(2, 2, &data).width());
    let payload = result.expect_err("3 pixels for a 2x2 view must panic");
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    assert!(
        text.contains("TextureView::new: 3 pixels for 2x2"),
        "panic text was: {text}"
    );
}

#[test]
fn checker_pattern() {
    let c = Checker {
        size: 8,
        cell: 4,
        a: 1,
        b: 2,
    };
    assert_eq!(c.width(), 8);
    assert_eq!(c.height(), 8);
    assert_eq!(c.texel(0, 0), 1);
    assert_eq!(c.texel(4, 0), 2);
    assert_eq!(c.texel(4, 4), 1);
    assert_eq!(c.texel(7, 3), 2);
    assert_eq!(c.texel(3, 7), 2);
}

#[test]
fn view_wraps_all_pixels() {
    let img = Image::new(2, 2, vec![10, 20, 30, 40]);
    let v = img.view();
    assert_eq!((v.width(), v.height()), (2, 2));
    assert_eq!(v.texel(1, 1), 40);
    assert!(std::ptr::eq(v.pixels().as_ptr(), img.pixels().as_ptr()));
}

#[test]
fn tile_view_borrows_rows() {
    // A 2 x 6 atlas = three 2 x 2 tiles stacked vertically. Tile 1 starts at pixel 4.
    let atlas = Image::new(2, 6, (0..12).collect());
    let v = atlas.tile_view(1).expect("tile 1 exists");
    assert_eq!(v.width(), 2);
    assert_eq!(v.height(), 2);
    assert_eq!(v.texel(0, 0), 4);
    assert_eq!(v.texel(1, 1), 7);
    // The proof that it BORROWS: the view points at the atlas's own memory.
    assert!(
        std::ptr::eq(v.pixels().as_ptr(), &atlas.pixels()[4]),
        "tile_view must borrow a sub-slice of the atlas, not copy it"
    );
    assert_eq!(v.pixels().len(), 4);
    assert!(atlas.tile_view(0).is_some());
    assert!(atlas.tile_view(2).is_some());
    assert!(atlas.tile_view(3).is_none());
    assert!(atlas.tile_view(1000).is_none());
}

fn grid4() -> Image {
    // pixel = x + 10 * y
    Image::new(4, 4, (0..16).map(|i| (i % 4) + 10 * (i / 4)).collect())
}

#[test]
fn sample_wraps_and_clamps() {
    let img = grid4();
    assert_eq!(sample(&img, 0.0, 0.0), 0);
    assert_eq!(sample(&img, 0.99, 0.0), 3);
    assert_eq!(sample(&img, 1.0, 0.0), 0, "u = 1.0 wraps to 0");
    assert_eq!(
        sample(&img, -0.25, 0.0),
        3,
        "negative u wraps from the right"
    );
    assert_eq!(sample(&img, 0.5, 0.5), 22);
    assert_eq!(
        sample(&img, 0.999999999, 0.999999999),
        33,
        "just below 1.0 must not index past the edge"
    );
    assert_eq!(sample(&img, 0.0, 1.5), 20, "v wraps too");
}

#[test]
fn sample_never_goes_out_of_range() {
    // -1e-17 is a hair below zero: rem_euclid gives 1.0 (!), times 4 is 4: one past the end.
    let img = grid4();
    assert_eq!(sample(&img, -1e-17, -1e-17), 33);
    for i in 0..1000 {
        let t = (i as f64) / 997.0 - 0.3;
        let _ = sample(&img, t, 1.0 - t); // must not panic
    }
}

#[test]
fn sample_is_generic() {
    let c = Checker {
        size: 8,
        cell: 4,
        a: 1,
        b: 2,
    };
    assert_eq!(sample(&c, 0.6, 0.1), 2);
    let img = grid4();
    assert_eq!(sample(&img.view(), 0.5, 0.5), 22);
    // A tall tile of an atlas: tile 2 of a 4 x 12 atlas starts at pixel 32.
    let atlas = Image::new(4, 12, (0..48).collect());
    let t = atlas.tile_view(2).unwrap();
    assert_eq!(sample(&t, 0.0, 0.0), 32);
    assert_eq!(sample(&t, 0.99, 0.99), 47);
}
