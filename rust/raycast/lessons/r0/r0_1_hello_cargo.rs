// =====================================================================================
//  LESSON R0.1: cargo, your first Rust program, and running other programs
//  Run it:  cargo run --example r0_1_hello_cargo      (inside ~/Desktop/code/rust/raycast)
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. WHAT CARGO IS
//  ---------------------------------------------------------------------------------
//
//  In C you had three separate things: the compiler (clang), a build tool (make + your
//  Makefile), and nothing at all for libraries. In Python, `python file.py` runs a file
//  and pip installs packages. Rust has ONE tool for all of it: cargo.
//
//      job                           C course                 Python           Rust
//      ---------------------------   ----------------------   --------------   -----------------
//      compile one file              clang -o hello hello.c   (none)           rustc hello.rs
//      describe the project          Makefile                 pyproject.toml   Cargo.toml
//      build the project             make                     (none)           cargo build
//      build + run                   make run                 python main.py   cargo run
//      only look for errors          (none)                   (none)           cargo check
//      run the tests                 make test                pytest           cargo test
//      optimised build               clang -O2 …              (none)           cargo build --release
//
//  cargo calls the compiler (rustc) for you, with the right flags, in the right order,
//  and only recompiles what changed. You'll rarely call rustc yourself.
//
//  A fresh project is made with `cargo new name`. It contains:
//
//      name/
//      ├── Cargo.toml        [package] name, version, edition; [dependencies] (empty)
//      └── src/main.rs       fn main() { println!("Hello, world!"); }
//
//  Our project is set up slightly differently (files in lessons/, build output in the
//  hidden .build/ folder: look at Cargo.toml and .cargo/config.toml), but it is the
//  same idea.
//
//  DEBUG vs RELEASE. `cargo build` makes a DEBUG build: fast to compile, slow to run,
//  and with extra checks switched on (integer overflow panics: lesson r1_2).
//  `cargo build --release` optimises like clang -O2. The game will need --release from
//  R9 on; until then debug is fine.
//
//  ---------------------------------------------------------------------------------
//  2. THE SMALLEST PROGRAM
//  ---------------------------------------------------------------------------------
//
//      C                                  Python               Rust
//      --------------------------------   ------------------   -------------------------------
//      #include <stdio.h>                                      fn main() {
//      int main(void) {                   print("hi")              println!("hi");
//          printf("hi\n");                                     }
//          return 0;
//      }
//
//    - `fn` starts a function. main takes nothing and returns nothing here
//      (the exit code is 0 unless the program panics: R6 shows other ways).
//    - println! prints a line (the newline is added for you).
//      The ! means println is a MACRO, not a function: it is expanded at compile time,
//      which is how it can check the {} placeholders against the arguments. You'll
//      write your own macro in R10. For now: "names ending in ! are macros".
//    - Every statement ends with ;   (as in C).   Comments are // and /* */ (as in C).
//    - Placeholders: println!("{} + {} = {}", 2, 3, 2 + 3) prints   2 + 3 = 5
//      Like C's printf("%d + %d = %d\n", …) but {} works for every printable type,
//      and a wrong NUMBER of arguments is a compile error, not garbage at run time.
//      You can also put a variable's name inside: let n = 5; println!("n is {n}");
//
//  ---------------------------------------------------------------------------------
//  3. RUNNING ANOTHER PROGRAM: std::process::Command
//  ---------------------------------------------------------------------------------
//
//  In the shell you'd type:   echo built by a Rust program
//  In Python:                 subprocess.run(["echo", "built by a Rust program"])
//  In Rust:
//
//      let status = Command::new("echo")              // which program
//          .arg("built by a Rust program")            // one argument (no shell, no quoting)
//          .status()                                  // run it, wait for it to finish
//          .expect("could not start echo");           // stop with this message if it can't start
//
//    - A "method call" value.method(args) chains: each .arg(...) returns the same
//      Command, so you can keep adding. .args(["-a", "-b"]) adds several at once.
//    - .status() can FAIL (e.g. the program doesn't exist). It returns a Result: either
//      "Ok, here is the exit status" or "Err, here is what went wrong". .expect("msg")
//      takes the Ok value out, or stops the program with "msg" plus the error.
//      (Lesson r0_2 says more; R6 is all about Result.)
//    - `status.success()` is true if the exit code was 0.
//    - No shell is involved, so  ~  and  *  are NOT expanded. Command::new("ls").arg("~")
//      looks for a file literally named "~". Remember that for the build script.
//
//  ---------------------------------------------------------------------------------
//  4. WHAT A BUILD SCRIPT IS
//  ---------------------------------------------------------------------------------
//
//  A build script is a small Rust program that cargo compiles and runs BEFORE it
//  compiles your real program. In R0 yours will:
//      1. run clang to compile your C window.c into window.o          (Command, as above)
//      2. run ar to pack window.o into a library libwindow.a           (Command again)
//      3. print special lines starting with "cargo:" to standard output.
//         cargo reads them: "link this library", "rerun me if window.c changes", …
//  So a build script is just println!("cargo:…") plus Command. This lesson gives you both.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  How to read a Rust error: the first line is   error[CODE]: summary.   The next line,
//  --> file:line:column, says where. Then the code is shown with ^^^ under the exact spot,
//  and often a help: line with a suggestion. `rustc --explain E0425` explains a code.
//
//  (a) Forgetting the ! of a macro:
//          error[E0423]: cannot find function `println` in this scope
//          note: a macro named `println` exists in another namespace
//          help: use `!` to invoke the macro
//  (b) A missing ; (the error points at the NEXT line, where rustc noticed it):
//          error: expected `;`, found `println`
//  (c) A name that doesn't exist:
//          error[E0425]: cannot find value `x` in this scope
//  (d) Text in single quotes. In Rust 'a' is ONE character (a char), "abc" is text:
//          error: character literal may only contain one codepoint
//          help: if you meant to write a string literal, use double quotes
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// `use` brings a name into this file, like Python's  from subprocess import run.
// Without it you'd write std::process::Command every time.
use std::process::Command;

// A function with no parameters and no return value.
fn example_hello() {
    println!("Hello from Rust! 2 + 3 = {}", 2 + 3);

    // BROKEN (a): println("hi");
    // GOOD:       println!("hi");

    // BROKEN (b): (remove the ; at the end of the next line)
    let width = 320;
    println!("width is {width}");

    // BROKEN (c): println!("{}", x);

    // BROKEN (d): let s = 'hello';
    // GOOD:       let s = "hello";
}

// The same shape your build script will use.
fn example_run_command() {
    let status = Command::new("echo")
        .arg("built by a Rust program")
        .status()
        .expect("could not start echo");

    // An ExitStatus prints as "exit status: 0".
    println!("echo finished with: {}", status);

    // ! is "not", as in C. An if needs no ( ) around the condition, but always { }.
    if !status.success() {
        panic!("echo failed"); // panic! stops the program with a message (like abort()).
    }
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1 (in a terminal, not in this file):
//     cd ~/Desktop/code/rust
//     cargo new scratch_hello
//     cd scratch_hello
//     cargo run
//   Expected: a few "Compiling / Finished / Running" lines, then   Hello, world!
//   Open scratch_hello/Cargo.toml and scratch_hello/src/main.rs and read them.
//   Then delete the whole scratch_hello folder (rm -r ~/Desktop/code/rust/scratch_hello).
//   The course folder may only contain raycast/.

fn warmup_2() {
    // TODO(you) W2: print exactly this line, using {} three times (numbers as arguments,
    //               the third one computed with *):
    //     320 x 200 = 64000
}

fn warmup_3() {
    // TODO(you) W3: run `clang --version` with Command (one .arg), then print the status:
    //     clang exited with: exit status: 0
    //   (clang itself prints its version lines first; that's fine.)
}

fn main() {
    example_hello();
    example_run_command();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups; the clang lines depend on your version)
//
//    Hello from Rust! 2 + 3 = 5
//    width is 320
//    built by a Rust program
//    echo finished with: exit status: 0
//    320 x 200 = 64000
//    Apple clang version 21.0.0 (clang-2100.1.1.101)
//    Target: arm64-apple-darwin25.6.0
//    Thread model: posix
//    InstalledDir: /Library/Developer/CommandLineTools/usr/bin
//    clang exited with: exit status: 0
//
//  Before the warm-ups, only the first four lines appear.
// =====================================================================================
