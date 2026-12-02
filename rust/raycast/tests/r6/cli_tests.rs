// Tests for the command-line code (R6, TODO-4). Don't edit this file.
//
// Include it at the bottom of lessons/cli.rs:
//
//     #[cfg(test)]
//     #[path = "../tests/r6/cli_tests.rs"]
//     mod cli_tests;
//
// `use super::*;` = map_path_from_args, DEFAULT_MAP, USAGE, and GameError (cli.rs imports it).
//
// Before TODO-4 these panic with "not yet implemented".

use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_args_gives_default() {
    let a = args(&["raycast"]);
    assert_eq!(map_path_from_args(&a).unwrap(), DEFAULT_MAP);
}

#[test]
fn one_arg_is_the_path() {
    let a = args(&["raycast", "x.txt"]);
    let path = map_path_from_args(&a).unwrap();
    assert_eq!(path, "x.txt");
    // The proof that it BORROWS instead of copying: the returned &str points at the very
    // same bytes as the argument's String.
    assert!(
        std::ptr::eq(path.as_ptr(), a[1].as_ptr()),
        "the path must be a borrow of args[1], not a copy"
    );
}

#[test]
fn too_many_args_is_usage() {
    let a = args(&["raycast", "a", "b"]);
    match map_path_from_args(&a) {
        Err(GameError::Usage(m)) => assert_eq!(m, USAGE),
        other => panic!("expected Err(Usage), got {other:?}"),
    }
}

#[test]
fn usage_text() {
    assert_eq!(USAGE, "usage: raycast [map.txt]");
    assert!(DEFAULT_MAP.ends_with("/lessons/assets/level1.txt"));
}
