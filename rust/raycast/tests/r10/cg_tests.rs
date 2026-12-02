// Tests for lessons/platform/cg.rs (R10, TODO-3). Don't edit this file.
//
// It is part of cg.rs: the starter has these three lines at the very bottom of the file.
//
//     #[cfg(test)]
//     #[path = "../../tests/r10/cg_tests.rs"]
//     mod tests;
//
// CoreGraphics images and colour spaces may be used from any thread (unlike AppKit), so
// these tests run fine on `cargo test`'s worker threads.
//
// They also ask CoreGraphics what it made of YOUR arguments (bits per pixel, bytes per
// row, the bytes themselves). That is how the tests catch a swapped width and height or a
// forgotten release: the compiler cannot.
//
// Run:  cargo test cg_     Which tests pass when:
//   TODO-3a repr(C):            cgrect_layout (a pin: it can pass before, see its comment)
//   TODO-3b from_pixels:        cg_image_has_the_right_shape, cg_image_holds_a_copy_of_the_pixels,
//                               cg_image_wrong_length_panics
//   TODO-3b and 3c (releases):  cg_image_does_not_leak (the CFData and the image: 150 MB if wrong;
//                               it cannot see a leaked data PROVIDER (tiny): the review can)

use super::*;
use std::mem::{align_of, offset_of, size_of};

// What CoreGraphics knows about an image (more of the C API, only for these tests).
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGImageGetBitsPerComponent(image: CGImageRef) -> usize;
    fn CGImageGetBitsPerPixel(image: CGImageRef) -> usize;
    fn CGImageGetBytesPerRow(image: CGImageRef) -> usize;
    fn CGImageGetBitmapInfo(image: CGImageRef) -> u32;
    fn CGImageGetDataProvider(image: CGImageRef) -> CGDataProviderRef;
    // Returns a NEW reference (+1): we must CFRelease it.
    fn CGDataProviderCopyData(provider: CGDataProviderRef) -> CFDataRef;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetLength(data: CFDataRef) -> isize;
    fn CFDataGetBytePtr(data: CFDataRef) -> *const u8;
}

fn srgb() -> ColorSpace {
    ColorSpace::srgb().expect("sRGB colour space")
}

// The bytes CoreGraphics holds for `image`, copied out (and the temporary reference released).
fn image_bytes(image: &CgImage) -> Vec<u8> {
    // SAFETY: `image.0` is a live CGImage (owned by `image`).
    let provider = unsafe { CGImageGetDataProvider(image.0) };
    assert!(!provider.is_null(), "the image must have a data provider");
    // SAFETY: `provider` is the live provider of the image (owned by the image).
    let data = unsafe { CGDataProviderCopyData(provider) };
    assert!(!data.is_null());
    // SAFETY: `data` is a live CFData that we own until the CFRelease below.
    let len = unsafe { CFDataGetLength(data) } as usize;
    // SAFETY: as above; the pointer is valid for `len` bytes while we hold `data`.
    let bytes = unsafe { std::slice::from_raw_parts(CFDataGetBytePtr(data), len) }.to_vec();
    // SAFETY: we own this reference (CopyData returned +1) and release it once.
    unsafe { CFRelease(data) };
    bytes
}

#[test]
fn cgrect_layout() {
    // These are C's numbers. NOTE: this test can already pass BEFORE you add `#[repr(C)]`,
    // because rustc happens to lay these simple structs out in C's order. The attribute
    // is what makes it a PROMISE: it is required, and this test pins the result.
    assert_eq!(size_of::<CGPoint>(), 16);
    assert_eq!(size_of::<CGSize>(), 16);
    assert_eq!(size_of::<CGRect>(), 32);
    assert_eq!(align_of::<CGRect>(), 8);
    assert_eq!(offset_of!(CGPoint, y), 8);
    assert_eq!(offset_of!(CGSize, height), 8);
    assert_eq!(offset_of!(CGRect, origin), 0);
    assert_eq!(offset_of!(CGRect, size), 16);
    // The four doubles in memory order are x, y, width, height.
    let r: CGRect = CGRect {
        origin: CGPoint { x: 1.0, y: 2.0 },
        size: CGSize {
            width: 3.0,
            height: 4.0,
        },
    };
    // SAFETY: CGRect is four f64 (32 bytes); an [f64; 4] has the same size and every bit
    // pattern is a valid f64.
    let flat: [f64; 4] = unsafe { std::mem::transmute::<CGRect, [f64; 4]>(r) };
    assert_eq!(flat, [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn cg_image_has_the_right_shape() {
    // 3 wide, 2 high (NOT square: a swapped width and height shows).
    let pixels = [
        0x00FF_0000u32,
        0x0000_FF00,
        0x0000_00FF,
        0x0012_3456,
        0x0078_9ABC,
        0x00DE_F012,
    ];
    let cs = srgb();
    let image = CgImage::from_pixels(&pixels, 3, 2, &cs).expect("an image");
    assert_eq!(image.width(), 3);
    assert_eq!(image.height(), 2);
    assert!(!image.as_id().is_null());
    // SAFETY: `image.0` is a live CGImage; these are plain getters.
    let (bpc, bpp, bpr, info) = unsafe {
        (
            CGImageGetBitsPerComponent(image.0),
            CGImageGetBitsPerPixel(image.0),
            CGImageGetBytesPerRow(image.0),
            CGImageGetBitmapInfo(image.0),
        )
    };
    assert_eq!(bpc, 8, "8 bits per colour component");
    assert_eq!(bpp, 32, "32 bits per pixel");
    assert_eq!(bpr, 3 * 4, "bytes per row = width * 4");
    assert_eq!(
        info,
        K_CG_IMAGE_ALPHA_NONE_SKIP_FIRST | K_CG_BITMAP_BYTE_ORDER_32_LITTLE,
        "no alpha, first byte skipped, 32-bit little endian: 0x00RRGGBB"
    );
}

#[test]
fn cg_image_holds_a_copy_of_the_pixels() {
    let cs = srgb();
    let mut pixels = vec![0x0011_2233u32, 0x0044_5566, 0x0077_8899, 0x00AA_BBCC];
    let expected: Vec<u8> = pixels.iter().flat_map(|p| p.to_ne_bytes()).collect();
    let image = CgImage::from_pixels(&pixels, 2, 2, &cs).expect("an image");
    // The game overwrites its buffer every frame. The image must not notice.
    pixels.fill(0xFFFF_FFFF);
    drop(pixels);
    let bytes = image_bytes(&image);
    assert_eq!(bytes.len(), 16);
    assert_eq!(
        bytes, expected,
        "same bytes as the pixels had when the image was made"
    );
    // On a little-endian Mac 0x00112233 is the bytes 33 22 11 00: B, G, R, unused.
    assert_eq!(&bytes[..4], &[0x33, 0x22, 0x11, 0x00]);
}

// The resident memory of this process in kilobytes, from `ps` (macOS has it everywhere).
fn rss_kb() -> i64 {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .expect("run ps");
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .expect("ps prints a number")
}

#[test]
fn cg_image_does_not_leak() {
    // 600 images of 256 x 256 pixels, each with a 256 KB copy of the pixels. If `from_pixels`
    // forgets to release the CFData it created, or `Drop for CgImage` forgets the image,
    // that is 150 MB of leaked memory (measured). Done right, the memory stays flat.
    let cs = srgb();
    let pixels = vec![0x0000_8000u32; 256 * 256];
    let before = rss_kb();
    for _ in 0..600 {
        let image = CgImage::from_pixels(&pixels, 256, 256, &cs).expect("an image");
        assert_eq!(image.width(), 256);
    }
    let growth_mb = (rss_kb() - before) / 1024;
    assert!(
        growth_mb < 50,
        "memory grew by {growth_mb} MB: a CFData or a CgImage is not released"
    );
}

#[test]
#[should_panic(expected = "pixel buffer has 3 pixels, the window needs 4")]
fn cg_image_wrong_length_panics() {
    let cs = srgb();
    let _ = CgImage::from_pixels(&[0u32; 3], 2, 2, &cs);
}
