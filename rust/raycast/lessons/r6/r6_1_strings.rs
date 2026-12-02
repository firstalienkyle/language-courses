// =====================================================================================
//  LESSON R6.1: text in Rust: String, &str, UTF-8, lines() and chars()
//  Run it: cargo run --example r6_1_strings
// =====================================================================================
//
//  Map files are text. To read them you need to know what Rust text really is. You have
//  used `&str` since R0 ("a piece of text", `&'static str` for literals) and `String`
//  came out of `format!` in r1_2. Today both get their proper explanation.
//
//  ---------------------------------------------------------------------------------
//  1. TWO TEXT TYPES, SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python               C (you know it)             Rust
//      -------------------  --------------------------  ------------------------------
//      s = "hello"          char *s = "hello";          let s: &str = "hello";
//        (one type, str,      a pointer to bytes,         a BORROWED VIEW: pointer + length.
//         immutable)          ended by a NUL byte '\0'    No NUL at the end. Cannot grow.
//      s = "hel"            char buf[16]; strcpy(...)   let mut s: String = String::from("hel");
//      s += "lo"            malloc + strcat + free      s.push_str("lo");
//                                                       A String OWNS heap memory: pointer +
//                                                       length + capacity. It grows. It is
//                                                       freed by itself when it goes out of
//                                                       scope (R0, Drop). It is a Vec<u8>
//                                                       that promises to be valid UTF-8.
//      len(s)               strlen(s) walks the bytes   s.len() is O(1): the length is stored.
//                           until it finds the NUL      It counts BYTES.
//
//  The one-line rule:
//
//      String   = the text, owned. You can change it. Somebody has to keep it alive.
//      &str     = a look at some text that somebody else owns (or at a literal).
//
//  The same relation as Vec<T> and &[T] (r1_3). A `&str` can point into a String, into
//  a literal, or into a part of either. Because it is just pointer + length, passing it
//  to a function copies 16 bytes and nothing else (the example prints the sizes).
//
//  C difference: a Rust string knows its length, so there is no NUL to forget, no
//  strlen loop, no buffer overflow from strcat. And it can never hold invalid UTF-8
//  (next section): the compiler and the library keep that promise for you.
//
//  CONVERTING (all of these exist in your head from Python's `str(x)`, but here the
//  difference between "view" and "owner" is visible):
//
//      &str  -> String     String::from("a")   "a".to_string()   "a".to_owned()   format!("{x}")
//      String -> &str      s.as_str()   or just  &s  (the compiler converts & String into
//                          &str by itself where a &str is expected: "deref coercion")
//      literal             "hello" is a &'static str: the bytes live in the program for
//                          its whole run. (R7 explains the `'static`.)
//
//  WHICH TYPE FOR A FUNCTION?  (the rule you will use all course)
//
//      parameter            take &str.     It accepts a literal, a &String, a piece of a
//                                          string. Take String only if you must OWN it.
//      result, new text     return String. You built something new, so you hand over
//                                          the owner. (`initials` below.)
//      result, a piece of   return &str.   The result points INTO the input, so no copy
//        the input                         is made. (`longest_line` below. The compiler
//                                          works out that the result lives as long as the
//                                          input: rule "one input reference in -> the
//                                          result borrows from it". R7 names this rule.)
//
//  ---------------------------------------------------------------------------------
//  2. UTF-8: A CHARACTER IS NOT A BYTE
//  ---------------------------------------------------------------------------------
//
//  Rust text is always UTF-8 (as are macOS files). 'e' takes 1 byte. 'é' takes 2. '日'
//  takes 3. An emoji takes 4. In C you treated a char as a byte and never cared, because
//  your maps were ASCII. Now a map file can contain an 'é' on purpose (a test does), and
//  the error message must say "column 3", not "column 4".
//
//      "héllo".len()               6      BYTES  (like C's strlen)
//      "héllo".chars().count()     5      CHARACTERS (Unicode scalar values, `char`)
//
//  Consequences:
//
//    - `s[0]` does not exist. Position 0 is a byte index, a character at "position 0"
//      has no cheap answer (the 3rd character starts at an unknown byte). Rust refuses
//      instead of guessing. Use `s.chars().nth(0)` (an Option<char>: the string might
//      be empty) or iterate.
//    - Slicing `&s[a..b]` uses BYTE offsets. It works only if a and b fall on
//      character borders. Otherwise it PANICS at run time ("not a char boundary").
//    - Column numbers for people count CHARACTERS: use `.chars().enumerate()`, never
//      the byte positions of `.find()`. `char_indices()` gives (byte_offset, char)
//      when you need both.
//
//  THE TOOLS (all on &str; none of them changes the original):
//
//      s.chars()               iterator over the characters      (like Python: for c in s)
//      s.char_indices()        iterator over (byte offset, char)
//      s.lines()               iterator over the lines, WITHOUT the "\n" or "\r\n"
//                              (the line ending is cut off for you, both kinds; one final
//                              newline does not create an empty last line)
//      s.trim()                a &str without leading/trailing whitespace
//      s.split_whitespace()    iterator over the words
//      s.parse::<T>()          Result<T, _>: "42".parse::<i32>() is Ok(42) (r0_2)
//      s.is_empty()            len() == 0
//      .enumerate()            adds a counter: (0, a), (1, b), ...   (starts at 0!)
//
//  An iterator is something you loop over with `for`. R7 explains what they are; today
//  you only use them in `for` loops and with `.next()` / `.count()`.
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) A &str where a String is expected (the most common one):
//          fn takes_owned(s: String) -> usize { s.len() }
//          takes_owned("hello");
//      error[E0308]: mismatched types
//        |     takes_owned("hello");
//        |     ----------- ^^^^^^^ expected `String`, found `&str`
//      help: try using a conversion method
//        |     takes_owned("hello".to_string());
//      Fix: either do what the help says, or (better) change the function to take &str.
//
//  (b) A function that returns a reference but has nothing to borrow from:
//          fn make() -> &str { "hi" }
//      error[E0106]: missing lifetime specifier
//        |     fn make() -> &str { "hi" }
//        |                  ^ expected named lifetime parameter
//        = help: this function's return type contains a borrowed value, but there is
//                no value for it to be borrowed from
//      help: instead, you are more likely to want to return an owned value
//        |     fn make() -> String { "hi" }
//      Fix: return a String (the owner). The compiler can only attach the result to an
//      INPUT reference; with no input, there is nothing to attach it to.
//
//  (c) Returning a view of something you built inside the function:
//          fn shouted(word: &str) -> &str {
//              let text = format!("{}!", word.to_uppercase());
//              &text
//          }
//      error[E0515]: cannot return reference to local variable `text`
//        |     &text
//        |     ^^^^^ returns a reference to data owned by the current function
//      `text` is freed when the function ends. The view would point at freed memory:
//      the exact C bug of returning the address of a local array. Fix: return `text`
//      itself, with the type String.
//
//  (d) Indexing text with a number:
//          let c = s[0];
//      error[E0277]: the type `str` cannot be indexed by `{integer}`
//        |     let c = s[0];
//        |               ^ string indices are ranges of `usize`
//        = note: you can use `.chars().nth()` or `.bytes().nth()`
//      Fix: `s.chars().nth(0)` (an Option<char>), or loop with `chars()`.
//
//  (e) Cutting in the middle of a character. This one COMPILES and panics at run time:
//          let s = String::from("héllo");
//          println!("{}", &s[0..2]);
//      thread 'main' panicked at ...:
//      end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
//      Fix: don't slice with numbers you guessed. Use chars(), or char_indices() to
//      get borders, or `s.get(0..2)`, which returns None instead of panicking.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// ---- Worked example 1: build new text -> return a String ----------------------------
// "ada lovelace" -> "AL". `out` is built here, so the owner (String) is returned.
fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace() {
        // `next()` gives the first char of the word, as an Option (a word is never empty
        // here, but the type does not know that).
        if let Some(c) = word.chars().next() {
            out.push(c.to_ascii_uppercase());
        }
    }
    out
}

// ---- Worked example 2: return a piece of the input -> return a &str -------------------
// No copy: `best` is a view into `text`. The result may be used as long as `text` lives.
// (.len() counts bytes; for a ruler of characters you would use chars().count().)
fn longest_line(text: &str) -> &str {
    let mut best = "";
    for line in text.lines() {
        if line.len() > best.len() {
            best = line;
        }
    }
    best
}

fn takes_owned(s: String) -> usize {
    s.len()
}

fn example_string_and_str() {
    let literal: &str = "hello"; // a view of bytes inside the program
    let mut owned: String = String::from("hel"); // heap memory, ours
    owned.push_str("lo"); // `push_str` takes a &str; `push` takes one char
    owned.push('!');
    println!("owned = {owned}, literal = {literal}");

    // &String turns into &str by itself:
    let view: &str = &owned;
    println!(
        "view = {view}, same text as literal + '!': {}",
        view == "hello!"
    );

    // The two sizes. A &str is 16 bytes (pointer + length), a String 24 (pointer +
    // capacity + length), whatever the text says. Nothing is copied when you pass a &str.
    println!(
        "size_of::<&str>() = {}, size_of::<String>() = {}",
        std::mem::size_of::<&str>(),
        std::mem::size_of::<String>()
    );

    // Ways to get a String:
    let a = String::from("x");
    let b = "x".to_string();
    let c = format!("{}{}", "x", "");
    println!("all equal: {}", a == b && b == c);

    println!("takes_owned: {}", takes_owned(owned.clone()));
    // BROKEN (a): add   takes_owned("hello");
    // BROKEN (b): add, at the top level:   fn make() -> &str { "hi" }
    // BROKEN (c): add, at the top level:   fn shouted(word: &str) -> &str {
    //                 let text = format!("{}!", word.to_uppercase()); &text }
}

fn example_initials_and_longest() {
    println!("initials: {}", initials("ada lovelace"));
    let text = "ray\nraycaster\ncast";
    println!("longest line: {}", longest_line(text));
}

// ---- Worked example 3: bytes versus characters ---------------------------------------
fn example_utf8_len() {
    let s = "héllo";
    println!("{s}: {} bytes, {} chars", s.len(), s.chars().count());
    // char_indices: where does each character start (in bytes)?
    for (byte, c) in s.char_indices() {
        println!("  byte {byte}: {c}");
    }
    // The 2nd character, safely, as an Option:
    println!("2nd char: {:?}", s.chars().nth(1));
    // A slice on borders is fine: bytes 0..1 is "h", bytes 1..3 is "é".
    println!("&s[1..3] = {}", &s[1..3]);
    // `get` is the version that never panics:
    println!("s.get(0..2) = {:?}", s.get(0..2));
    // BROKEN (d): add   let c = s[0];
    // BROKEN (e): add   println!("{}", &s[0..2]);   (compiles, then panics)
}

// ---- Worked example 4: lines() and line numbers --------------------------------------
// The text has a Windows line ending (\r\n), a blank line and a final newline.
// `{:?}` prints a string with its escapes visible, so you can see there is no \r.
fn example_lines_with_numbers() {
    let text = "ab\r\ncd\n\nef\n";
    // enumerate() counts from 0, people count lines from 1: add one.
    for (i, line) in text.lines().enumerate() {
        println!("line {}: {:?}", i + 1, line);
    }
    // parse: trim first, then parse. Err when it is not a number.
    for word in ["42", " 7 ", "x9"] {
        println!("{:?} -> {:?}", word, word.trim().parse::<i32>());
    }
}

// ---- Your turn -------------------------------------------------------------------------

// W1: build new text.
// TODO(you) W1: replace the todo!() by a body that returns the text uppercased, followed
//   by one '!'. (`s.to_uppercase()` gives a String; then `push('!')`, or use format!.)
//   Then remove the `//` from the two lines in warmup_1 and run.
//   Expected:   HELLO!
fn shout(_s: &str) -> String {
    todo!("W1")
}

// W2: count characters, not bytes.
// TODO(you) W2: replace the todo!() by a loop over `line.chars()` that counts the
//   characters equal to `c`. Then remove the `//` in warmup_2 and run.
//   Expected:   2
//   (If you used .len() or bytes anywhere, 'ñ' and 'ú' would break it: they are 2 bytes.)
fn count_char(_line: &str, _c: char) -> usize {
    todo!("W2")
}

// W3: return a piece of the input.
// TODO(you) W3: the first word of `s` (words are separated by whitespace), or the empty
//   string "" when there is none. No copy: the return type is &str. Try
//   `s.split_whitespace().next()`, which is an Option<&str>; `.unwrap_or("")` finishes it.
//   Then remove the `//` in warmup_3 and run.
//   Expected:   "ray" and ""
fn first_word(_s: &str) -> &str {
    todo!("W3")
}

fn warmup_1() {
    // println!("{}", shout("hello"));
}

fn warmup_2() {
    // println!("{}", count_char("ñandú ñ", 'ñ'));
}

fn warmup_3() {
    // println!("{:?} and {:?}", first_word("ray cast"), first_word(""));
}

fn main() {
    example_string_and_str();
    example_initials_and_longest();
    example_utf8_len();
    example_lines_with_numbers();
    warmup_1();
    warmup_2();
    warmup_3();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1, W2 and W3)
//
//    owned = hello!, literal = hello
//    view = hello!, same text as literal + '!': true
//    size_of::<&str>() = 16, size_of::<String>() = 24
//    all equal: true
//    takes_owned: 6
//    initials: AL
//    longest line: raycaster
//    héllo: 6 bytes, 5 chars
//      byte 0: h
//      byte 1: é
//      byte 3: l
//      byte 4: l
//      byte 5: o
//    2nd char: Some('é')
//    &s[1..3] = é
//    s.get(0..2) = None
//    line 1: "ab"
//    line 2: "cd"
//    line 3: ""
//    line 4: "ef"
//    "42" -> Ok(42)
//    " 7 " -> Ok(7)
//    "x9" -> Err(ParseIntError { kind: InvalidDigit })
//    HELLO!
//    2
//    "ray" and ""
//
//  Warnings you will see before the warm-ups are done ("function `shout` is never used",
//  and the same for count_char and first_word): expected; they go away with W1-W3.
//  The program does NOT panic before you do the warm-ups: the calls are commented out.
// =====================================================================================
