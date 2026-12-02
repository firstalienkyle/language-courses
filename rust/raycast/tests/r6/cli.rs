// Integration test: the REAL program, started as a child process (R6, TODO-4 and TODO-5).
// Don't edit this file. Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "cli"
//     path = "tests/r6/cli.rs"
//
// Run it:  cargo test --test cli
//
// Cargo builds the program first and tells the test where it is (CARGO_BIN_EXE_raycast).
// A bad map must print ONE line on stderr, exit with code 1, and never open a window.
// If your `run` opens the window BEFORE loading the map, the child would stay alive: the
// 5-second guard below kills it and fails the test with a message about the window.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Outcome {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run_program(args: &[&str]) -> Outcome {
    let mut child = Command::new(env!("CARGO_BIN_EXE_raycast"))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("could not start the program");
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait failed") {
            Some(_) => break,
            None if start.elapsed() > Duration::from_secs(5) => {
                child.kill().ok();
                child.wait().ok();
                panic!(
                    "the program was still running after 5 seconds: did it open a window \
                     before it checked the map? (args: {args:?})"
                );
            }
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    let out = child
        .wait_with_output()
        .expect("could not collect the output");
    Outcome {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

#[test]
fn bad_map_exits_1_with_message() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/r6/maps/bad-tile.txt");
    let out = run_program(&[path]);
    assert_eq!(out.code, Some(1), "stderr was: {}", out.stderr);
    assert_eq!(
        out.stderr,
        format!("error: {path}: line 4, column 7: unknown tile 'x'\n")
    );
    assert_eq!(out.stdout, "", "nothing may be printed on stdout");
}

#[test]
fn missing_file_exits_1() {
    let out = run_program(&["/no/such/map.txt"]);
    assert_eq!(out.code, Some(1), "stderr was: {}", out.stderr);
    assert!(
        out.stderr
            .starts_with("error: /no/such/map.txt: No such file or directory"),
        "stderr was: {}",
        out.stderr
    );
}

#[test]
fn too_many_args_exits_1() {
    let out = run_program(&["a", "b"]);
    assert_eq!(out.code, Some(1), "stderr was: {}", out.stderr);
    assert_eq!(out.stderr, "error: usage: raycast [map.txt]\n");
}
