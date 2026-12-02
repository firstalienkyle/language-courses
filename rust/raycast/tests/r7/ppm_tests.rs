// Tests for ppm.rs (R7, TODO-3 and TODO-6). Don't edit this file.
//
// Include it at the bottom of lessons/ppm.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r7/ppm_tests.rs"]
//     mod ppm_tests;
//
// `use super::*;` = PpmError, parse_ppm, load_ppm, encode_ppm, next_screenshot_path.
// The fixtures are small files in tests/r7/ppm/. `load_walls_atlas` needs your copy of
// walls.ppm in lessons/assets/ (guide, step 1).
//
// Before TODO-3 / TODO-6 these panic with "not yet implemented".

use super::*;
use crate::resources::ASSETS_DIR;
use crate::texture::{Image, Texture};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/r7/ppm")
        .join(name)
}

// Header + data, as bytes.
fn ppm(header: &str, data: &[u8]) -> Vec<u8> {
    let mut v = header.as_bytes().to_vec();
    v.extend_from_slice(data);
    v
}

fn parse_err(bytes: &[u8]) -> PpmError {
    match parse_ppm(bytes) {
        Ok(_) => panic!("expected an error, but it parsed"),
        Err(e) => e,
    }
}

#[test]
fn parse_simple() {
    let bytes = ppm("P6\n2 1\n255\n", &[255, 0, 0, 0, 0, 255]);
    let img = parse_ppm(&bytes).expect("valid file");
    assert_eq!((img.width(), img.height()), (2, 1));
    assert_eq!(img.pixels(), &[0xFF0000, 0x0000FF]);
}

#[test]
fn parse_header_comments_and_whitespace() {
    let bytes = ppm("P6 # made by hand\n2\t1 # size\n255\n", &[1, 2, 3, 4, 5, 6]);
    let img = parse_ppm(&bytes).expect("comments and tabs are allowed");
    assert_eq!((img.width(), img.height()), (2, 1));
    assert_eq!(img.pixels(), &[0x010203, 0x040506]);
}

#[test]
fn not_p6() {
    assert!(matches!(
        parse_err(b"P3\n2 1\n255\n255 0 0 0 0 255\n"),
        PpmError::NotP6
    ));
    assert!(matches!(parse_err(b""), PpmError::NotP6));
}

#[test]
fn bad_maxval() {
    let bytes = ppm("P6\n2 1\n65535\n", &[0; 12]);
    let e = parse_err(&bytes);
    assert!(matches!(e, PpmError::BadMaxval(65535)), "{e:?}");
    assert_eq!(e.to_string(), "unsupported maxval 65535 (only 255)");
}

#[test]
fn too_short_reports_both_counts() {
    let bytes = ppm("P6\n2 2\n255\n", &[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let e = parse_err(&bytes);
    assert!(
        matches!(
            e,
            PpmError::TooShort {
                expected: 12,
                found: 9
            }
        ),
        "{e:?}"
    );
    assert_eq!(
        e.to_string(),
        "pixel data too short: expected 12 bytes, found 9"
    );
}

#[test]
fn extra_bytes_are_ignored() {
    let bytes = ppm("P6\n2 1\n255\n", &[1, 2, 3, 4, 5, 6, 99]);
    let img = parse_ppm(&bytes).expect("7 bytes where 6 are needed: fine");
    assert_eq!(img.pixels().len(), 2);
}

#[test]
fn bad_header_numbers() {
    assert!(matches!(parse_err(b"P6\nx 1\n255\n"), PpmError::BadHeader));
    assert!(matches!(parse_err(b"P6\n2\n"), PpmError::BadHeader));
}

#[test]
fn encode_round_trip() {
    let pixels = [0x112233, 0x445566, 0x778899, 0xAABBCC, 0xDDEEFF, 0x000001];
    let bytes = encode_ppm(&pixels, 3, 2);
    assert!(bytes.starts_with(b"P6\n3 2\n255\n"), "header is wrong");
    assert_eq!(bytes.len(), 11 + 18);
    assert_eq!(
        &bytes[11..14],
        &[0x11, 0x22, 0x33],
        "r, g, b of the first pixel"
    );
    let back = parse_ppm(&bytes).expect("what we wrote, we can read");
    assert_eq!(back, Image::new(3, 2, pixels.to_vec()));
}

#[test]
fn encode_drops_the_top_byte() {
    let bytes = encode_ppm(&[0xFF123456], 1, 1);
    assert_eq!(bytes.len(), 11 + 3);
    assert_eq!(&bytes[bytes.len() - 3..], &[0x12, 0x34, 0x56]);
}

#[test]
fn load_fixtures() {
    let img = load_ppm(&fixture("tiny.ppm")).expect("tiny.ppm");
    assert_eq!(img.pixels(), &[0xFF0000, 0x0000FF]);
    let img = load_ppm(&fixture("comment.ppm")).expect("comment.ppm");
    assert_eq!(img.pixels(), &[0x010203, 0x040506]);
    assert!(matches!(load_ppm(&fixture("p3.ppm")), Err(PpmError::NotP6)));
    assert!(matches!(
        load_ppm(&fixture("maxval16.ppm")),
        Err(PpmError::BadMaxval(65535))
    ));
    assert!(matches!(
        load_ppm(&fixture("short.ppm")),
        Err(PpmError::TooShort {
            expected: 12,
            found: 9
        })
    ));
}

#[test]
fn load_missing_file_is_io_error() {
    let e = load_ppm(Path::new("/no/such/file.ppm")).expect_err("must fail");
    assert!(matches!(e, PpmError::Io(_)), "{e:?}");
}

#[test]
fn load_walls_atlas() {
    let img = load_ppm(&Path::new(ASSETS_DIR).join("walls.ppm")).expect("walls.ppm");
    assert_eq!((img.width(), img.height()), (64, 192));
    assert!(img.tile_view(2).is_some());
    assert!(img.tile_view(3).is_none());
}

// ---- next_screenshot_path (TODO-6) ----------------------------------------------------

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("raycast-r7-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn screenshot_path_counts_up() {
    let dir = scratch_dir("shots");
    assert_eq!(
        next_screenshot_path(&dir),
        dir.join("raycast-screenshot-1.ppm")
    );
    std::fs::write(dir.join("raycast-screenshot-1.ppm"), b"x").unwrap();
    assert_eq!(
        next_screenshot_path(&dir),
        dir.join("raycast-screenshot-2.ppm")
    );
    // A gap is filled: the FIRST free number wins.
    std::fs::write(dir.join("raycast-screenshot-3.ppm"), b"x").unwrap();
    assert_eq!(
        next_screenshot_path(&dir),
        dir.join("raycast-screenshot-2.ppm")
    );
    let _ = std::fs::remove_dir_all(&dir);
}
