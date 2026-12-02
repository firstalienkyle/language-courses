// =====================================================================================
//  LESSON R6.2: Result, `?`, your own error type, reading files, command-line arguments
//  Run it:  cargo run --example r6_2_result_and_errors
//  With arguments (W4):  cargo run --example r6_2_result_and_errors -- a b
//                        (the `--` ends cargo's own options; what follows is for the program)
// =====================================================================================
//
//  Your map loader has to survive three kinds of bad input: a file that is not there,
//  a map with a typo in it, and a user who types the wrong command. In C M8 you handled
//  the first with `fopen` returning NULL, `errno` and `perror`. Reading files and
//  checking for failure is NOT new. What is new is how Rust makes the failure part of
//  the TYPE, so that you cannot forget it, and how little code that takes.
//  You know the first steps: Result and `?` appeared in r0_2 (parse) and in Window::open.
//  Today you build your own error type.
//
//  ---------------------------------------------------------------------------------
//  1. THE SAME IDEA, THREE LANGUAGES
//  ---------------------------------------------------------------------------------
//
//      Python                   C (M8)                          Rust
//      -----------------------  ------------------------------  ---------------------------
//      try:                     FILE *f = fopen(p, "r");        match fs::read_to_string(p) {
//          t = open(p).read()   if (f == NULL) {                    Ok(text) => ...,
//      except OSError as e:         perror(p); return 1; }          Err(e) => ...,
//          print(e)                                              }
//      forget `try`: the        forget the `if`: the program    forget it: a WARNING (unused
//      program crashes later    crashes later, or worse          Result), and you cannot use
//      with a traceback         carries on with NULL             the text without looking
//      the signature does       the signature does not say       the signature SAYS it:
//      not say it can raise     fopen can fail                   -> Result<String, io::Error>
//      raise ValueError(...)    return -1 / set errno            return Err(MyError::Bad)
//      (caller: try/except)     (caller: if (r < 0))             (caller: match, or `?`)
//
//  Result is an enum (r3_1), like Option (r4_3):
//
//      enum Result<T, E> { Ok(T), Err(E) }
//
//  `Ok` carries the good value, `Err` carries the reason. An unused Result gives
//  `warning: unused Result that must be used` (Result is marked #[must_use]; you can mark
//  your own functions' results with #[must_use] too).
//
//  ---------------------------------------------------------------------------------
//  2. THE `?` OPERATOR (the whole point of today)
//  ---------------------------------------------------------------------------------
//
//      let text = fs::read_to_string(path)?;
//
//  means exactly:
//
//      let text = match fs::read_to_string(path) {
//          Ok(t) => t,                          // good: continue with the value
//          Err(e) => return Err(From::from(e)), // bad: leave THIS function now, returning
//      };                                       //      the error (converted, see below)
//
//  Two rules follow:
//    1. `?` can only be used in a function that itself returns a Result (or Option).
//    2. The error is converted with `From`. If the function's error type is MyError and
//       the failing call gives an io::Error, there must be an `impl From<io::Error> for
//       MyError`. Then the `?` wraps it for you. That one `impl` is what lets one
//       line replace C's  `if (f == NULL) { perror(...); cleanup; return -1; }`.
//
//  `Option` to `Result`:  `opt.ok_or(error)` turns None into Err(error):
//
//      let (key, value) = line.split_once('=').ok_or(MyError::NoEquals)?;
//
//  (`split_once` cuts a &str at the first '=' and returns Option<(&str, &str)>.)
//
//  ---------------------------------------------------------------------------------
//  3. YOUR OWN ERROR TYPE: an enum that CARRIES the details
//  ---------------------------------------------------------------------------------
//
//  A bare error code (C's -1, errno) cannot say "line 3, column 7". A Rust enum
//  variant can hold data (r3_1), so each failure carries what its message needs:
//
//      enum ConfigError {
//          Io(io::Error),                         // the file system said no
//          BadLine { line: usize, text: String }, // a line we cannot read
//          BadNumber { line: usize, key: String },
//      }
//
//  An error type needs three small impls (all in the code below):
//
//    - `#[derive(Debug)]`: automatic. (It cannot also derive PartialEq: io::Error has
//      none. Tests use `matches!(e, ConfigError::BadLine { .. })` instead.)
//    - `impl fmt::Display`: the text for people, used by `{}`. A `match` on self with one
//      `write!(f, "...", ...)` per variant. `write!` is `println!` that writes into `f`.
//    - `impl std::error::Error for ConfigError {}`: empty. It only says "this is an
//      error type", so it can be boxed, passed on, reported by generic code.
//    - `impl From<io::Error> for ConfigError`: for `?`.
//
//  Never `println!` an error from deep inside a function. Return it; let main print it
//  ONCE. Then the text exists in exactly one place (Display), in tests and in the
//  program alike.
//
//  PANIC OR RESULT? (the rule of thumb for the whole game; the guide's TODO-6)
//
//      bad INPUT (a file, a user, the file system)       ->  return Err(...)
//      a BUG in our own code (a rule we promised)        ->  panic!  (assert!, expect)
//
//  A missing map file is not a bug: it happens, so it is a Result. A pixel buffer of the
//  wrong length is OUR bug: no user input can cause it, nobody could do anything useful
//  with an Err, so `check_frame_len` stays a panic. Python's exceptions blur the two; C
//  has `assert` for one and return codes for the other. Same split here.
//
//  THE PROGRAM SIDE
//
//      fn main() -> ExitCode        ExitCode::SUCCESS is 0, ExitCode::from(1) is 1
//      eprintln!("error: {e}");     prints to STDERR (like C's fprintf(stderr, ...))
//
//  The shape you will use in the game (`main` is tiny; `run` does the work and returns
//  a Result; `main` is the only place that prints errors and picks the exit code):
//
//      fn main() -> ExitCode {
//          match run() {
//              Ok(()) => ExitCode::SUCCESS,
//              Err(e) => { eprintln!("error: {e}"); ExitCode::from(1) }
//          }
//      }
//
//  ARGUMENTS (C M8: argc / argv):
//
//      let args: Vec<String> = std::env::args().collect();
//      args[0]       the program's own path, like argv[0]
//      args.len()    argc (so "no arguments" means len() == 1)
//      args.get(1)   Option<&String>: the first real argument, or None
//
//  `env::args()` is an iterator (R7); `.collect()` turns it into a Vec. Each argument is
//  a String. If an argument is not valid UTF-8, `args()` panics (std::env::args_os()
//  avoids that; the game does not need it).
//
//  ---------------------------------------------------------------------------------
//  4. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) `?` in a function that returns nothing:
//          fn broken() { let t = fs::read_to_string("x.txt")?; println!("{t}"); }
//      error[E0277]: the `?` operator can only be used in a function that returns
//                    `Result` or `Option` (or another type that implements `FromResidual`)
//        |     fn broken() { let t = fs::read_to_string("x.txt")?; ...
//        |     ---------                                      ^ cannot use the `?` operator
//        |     |                                                in a function that returns `()`
//        |     this function should return `Result` or `Option` to accept `?`
//      Fix: make the function return Result<(), YourError>, and end with Ok(()).
//
//  (b) `?` on an error your type cannot be made from:
//          fn load(p: &str) -> Result<String, MyError> { let t = fs::read_to_string(p)?; Ok(t) }
//      error[E0277]: `?` couldn't convert the error to `MyError`
//        |     let t = fs::read_to_string(p)?;
//        |             ---------------------^ the trait `From<std::io::Error>` is not
//        |             |                      implemented for `MyError`
//        |             this can't be annotated with `?` because it has type
//        |             `Result<_, std::io::Error>`
//      note: `MyError` needs to implement `From<std::io::Error>`
//      Fix: write that impl (see ConfigError below).
//
//  (c) Ignoring a Result:
//          fs::read_to_string("x.txt");
//      warning: unused `Result` that must be used
//        = note: this `Result` may be an `Err` variant, which should be handled
//      help: use `let _ = ...` to ignore the resulting value
//      It is only a warning, so it compiles. It is the C bug "never checked fopen's
//      result", caught for free. Fix: handle it. `let _ =` says "I know and I don't
//      care": rare, and a reviewer will ask why.
//
//  (d) Printing an error type with `{}` when it has no Display:
//          println!("error: {}", e);
//      error[E0277]: `MyError` doesn't implement `std::fmt::Display`
//        |     println!("error: {}", e);
//        |                      --   ^ `MyError` cannot be formatted with the default formatter
//        = note: in format strings you may be able to use `{:?}` (or `{:#?}` for
//                pretty-print) instead
//      Fix: implement Display. (`{:?}` works but prints code-like text, not for users.)
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::path::Path;
use std::process::ExitCode;

// ---- Worked example: a tiny config format "key=value" ---------------------------------
// width=640
// height=480
#[derive(Debug, PartialEq)]
struct Config {
    width: u32,
    height: u32,
}

#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    BadLine { line: usize, text: String },
    BadNumber { line: usize, key: String },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "{e}"),
            ConfigError::BadLine { line, text } => {
                write!(
                    f,
                    "line {line}: cannot read '{text}' (expected width=N or height=N)"
                )
            }
            ConfigError::BadNumber { line, key } => {
                write!(f, "line {line}: '{key}' is not a number")
            }
        }
    }
}

// Empty: Debug + Display are all it needs.
impl std::error::Error for ConfigError {}

// The line that makes `?` work on io::Error inside a function that returns ConfigError.
impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> ConfigError {
        ConfigError::Io(e)
    }
}

// Pure: text in, Result out. Testable with string literals, no file needed.
fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let mut config = Config {
        width: 320,
        height: 200,
    };
    for (i, line) in text.lines().enumerate() {
        let number = i + 1; // lines count from 1
        if line.trim().is_empty() {
            continue; // blank lines are fine
        }
        // ok_or: None -> Err(...), then `?` returns it from here.
        let (key, value) = line.split_once('=').ok_or(ConfigError::BadLine {
            line: number,
            text: line.to_string(),
        })?;
        let key = key.trim();
        let slot = match key {
            "width" => &mut config.width,
            "height" => &mut config.height,
            _ => {
                return Err(ConfigError::BadLine {
                    line: number,
                    text: line.to_string(),
                });
            }
        };
        // A match on the Result of parse, spelled out. (W2 later does the same with `?`.)
        *slot = match value.trim().parse::<u32>() {
            Ok(n) => n,
            Err(_) => {
                return Err(ConfigError::BadNumber {
                    line: number,
                    key: key.to_string(),
                });
            }
        };
    }
    Ok(config)
}

// The file part: ONE `?`. The io::Error becomes ConfigError::Io through From.
fn load_config(path: &Path) -> Result<Config, ConfigError> {
    let text = fs::read_to_string(path)?;
    parse_config(&text)
}

fn example_config() {
    match parse_config("width=640\nheight=480\n") {
        Ok(c) => println!("config: {c:?}"),
        Err(e) => println!("error: {e}"),
    }
    // Errors, with their line numbers. `{}` uses Display.
    for bad in ["width=640\nheight 480", "width=abc", "colour=red"] {
        match parse_config(bad) {
            Ok(c) => println!("config: {c:?}"),
            Err(e) => println!("error: {e}"),
        }
    }
    // A file that does not exist: the io::Error arrives wrapped in ConfigError::Io, and
    // its Display is the operating system's text (the same text as C's perror).
    match load_config(Path::new("no/such/config.txt")) {
        Ok(c) => println!("config: {c:?}"),
        Err(e) => println!("error: {e}"),
    }
    // BROKEN (a): add, at the top level:
    //       fn broken() { let t = fs::read_to_string("x.txt")?; println!("{t}"); }
    // BROKEN (b): in `load_config`, delete the `impl From<io::Error> for ConfigError`
    //       block above (comment it out) and build.
    // BROKEN (c): add here:   fs::read_to_string("x.txt");
    // BROKEN (d): comment out the `impl fmt::Display for ConfigError` block and build.
}

// ---- Worked example: panic is for bugs --------------------------------------------------
// The caller PROMISED x < width. A broken promise is a bug in our code, not bad input:
// assert! panics with a message that names the numbers. No Result: nobody could do
// anything useful with an Err here.
fn pixel_at(pixels: &[u32], width: usize, x: usize, y: usize) -> u32 {
    assert!(x < width, "x = {x} is outside the width {width}");
    pixels[y * width + x]
}

fn example_panic() {
    let pixels = [1, 2, 3, 4];
    println!("pixel (1, 1) = {}", pixel_at(&pixels, 2, 1, 1));
    // BROKEN (run-time): add   pixel_at(&pixels, 2, 2, 0);
    //   thread 'main' panicked at ...: x = 2 is outside the width 2
}

// ---- Worked example: arguments ----------------------------------------------------------
fn example_args() {
    let args: Vec<String> = std::env::args().collect();
    // args[0] is the program itself (its text changes from machine to machine): do not print it.
    println!(
        "args[0] (the program name) is there: {}",
        !args[0].is_empty()
    );
    println!("first real argument: {:?}", args.get(1));
}

// ---- Your turn -------------------------------------------------------------------------

// A size like "320x200".
#[derive(Debug)]
enum SizeError {
    NoX,
    BadNumber(ParseIntError),
}

// TODO(you) W1 (part 1): write the Display text:
//     NoX          ->  missing 'x'
//     BadNumber(e) ->  bad number: {e}        (e is the ParseIntError; it has a Display)
impl fmt::Display for SizeError {
    fn fmt(&self, _f: &mut fmt::Formatter) -> fmt::Result {
        todo!("W1 display")
    }
}

// TODO(you) W1 (part 2): parse_size.
//   "320x200" -> Ok((320, 200)).   Use `split_once('x')` and `.ok_or(SizeError::NoX)?`
//   to get the two halves, then parse each with `.parse::<u32>()`. In THIS version look at
//   the parse result with a `match` and return Err(SizeError::BadNumber(e)) on failure
//   (a `return Err(...)` inside the match arm).
//   Then remove the `//` in warmup_1 and run.
//   Expected:
//       320x200 -> (320, 200)
//       320-200 -> error: missing 'x'
//       320xabc -> error: bad number: invalid digit found in string
fn parse_size(_s: &str) -> Result<(u32, u32), SizeError> {
    todo!("W1")
}

// TODO(you) W2: the same function, shorter. Add (here, below)
//       impl From<ParseIntError> for SizeError { ... }     // wraps it in BadNumber
//   then write parse_size_q: the same as parse_size but every `match` on `parse()` is
//   replaced by `?`:   let w = w_text.parse::<u32>()?;
//   Then remove the `//` in warmup_2 and run.
//   Expected: the same three results as W1, each line starting with `q: `.
fn parse_size_q(_s: &str) -> Result<(u32, u32), SizeError> {
    todo!("W2")
}

// TODO(you) W3: read the first line of a file.
//   One `?` for the read; then the first line (`text.lines().next()` is an Option<&str>,
//   `.unwrap_or("")`), as an owned String. Nothing prints inside the function.
//   Then remove the `//` in warmup_3 and run. The lesson file itself is a good test file.
//   Expected:
//       first line of the lesson: 88 chars
//       error: No such file or directory (os error 2)
//   (Run from ~/Desktop/code/rust/raycast, the folder cargo runs in.)
fn read_first_line(_path: &Path) -> Result<String, io::Error> {
    todo!("W3")
}

fn warmup_1() {
    // for text in ["320x200", "320-200", "320xabc"] {
    //     match parse_size(text) {
    //         Ok(size) => println!("{text} -> {size:?}"),
    //         Err(e) => println!("{text} -> error: {e}"),
    //     }
    // }
}

fn warmup_2() {
    // for text in ["320x200", "320-200", "320xabc"] {
    //     match parse_size_q(text) {
    //         Ok(size) => println!("q: {text} -> {size:?}"),
    //         Err(e) => println!("q: {text} -> error: {e}"),
    //     }
    // }
}

fn warmup_3() {
    // match read_first_line(Path::new("lessons/r6/r6_2_result_and_errors.rs")) {
    //     Ok(line) => println!("first line of the lesson: {} chars", line.chars().count()),
    //     Err(e) => println!("error: {e}"),
    // }
    // match read_first_line(Path::new("no/such/file.txt")) {
    //     Ok(line) => println!("first line: {line}"),
    //     Err(e) => println!("error: {e}"),
    // }
}

// TODO(you) W4: print the arguments after the program name, as a slice: `&args[1..]`
//   (with no arguments that slice is empty: 1..1 is fine). Print it with {:?}.
//   Run both ways:   cargo run --example r6_2_result_and_errors
//                    cargo run --example r6_2_result_and_errors -- a b
//   Expected (last line of output):   0 extra args: []     and      2 extra args: ["a", "b"]
fn warmup_4() {
    // your code goes here
}

// `main` returns an ExitCode, and `run` is where the work (and the `?`) lives. This is
// the shape of the game's main. Here run() always succeeds, so the exit code is 0.
fn run() -> Result<(), ConfigError> {
    example_config();
    example_panic();
    example_args();
    warmup_1();
    warmup_2();
    warmup_3();
    warmup_4();
    // `?` in a function that returns Result: on Err it would return from run().
    let c = parse_config("width=640")?;
    println!("run: width is {}", c.width);
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}"); // STDERR
            ExitCode::from(1)
        }
    }
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1-W4, run without arguments)
//
//    config: Config { width: 640, height: 480 }
//    error: line 2: cannot read 'height 480' (expected width=N or height=N)
//    error: line 1: 'width' is not a number
//    error: line 1: cannot read 'colour=red' (expected width=N or height=N)
//    error: No such file or directory (os error 2)
//    pixel (1, 1) = 4
//    args[0] (the program name) is there: true
//    first real argument: None
//    320x200 -> (320, 200)
//    320-200 -> error: missing 'x'
//    320xabc -> error: bad number: invalid digit found in string
//    q: 320x200 -> (320, 200)
//    q: 320-200 -> error: missing 'x'
//    q: 320xabc -> error: bad number: invalid digit found in string
//    first line of the lesson: 88 chars
//    error: No such file or directory (os error 2)
//    0 extra args: []
//    run: width is 640
//
//  Before the warm-ups: warnings "never used / never read" for SizeError's variants and
//  the warm-up functions: expected. The program does not panic: the warm-up calls are
//  commented out. `echo $?` after a run prints 0.
// =====================================================================================
