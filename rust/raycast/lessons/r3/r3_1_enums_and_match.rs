// =====================================================================================
//  LESSON R3.1: enums that carry data, match, if let
//  Run it:  cargo run --example r3_1_enums_and_match
// =====================================================================================
//
//  The map has floor tiles and wall tiles, and a wall is stone, brick or wood. One
//  value must say "which of these is it?" and, for a wall, "which kind?". That is an
//  ENUM. You already used two: `Key` (R0) and the `match` on it (R2.3). Today the
//  variants get DATA.
//
//  ---------------------------------------------------------------------------------
//  1. THREE LANGUAGES, THE SAME IDEA
//  ---------------------------------------------------------------------------------
//
//   C: an enum is just named integers. Data needs a struct with a tag + a union:
//
//        enum Kind { CIRCLE, RECT };
//        struct Shape { enum Kind kind; union { double r; struct { double w, h; } rect; } u; };
//        // nothing stops you reading s.u.r when s.kind == RECT: garbage, no error
//
//   Python: a class per case (or the Enum class, which holds no data):
//
//        class Circle:  def __init__(self, r): self.r = r
//        class Rect:    def __init__(self, w, h): ...
//        if isinstance(s, Circle): ...      # you can forget a case, nobody tells you
//
//   Rust: ONE type, and every variant may carry its own data:
//
//        enum Shape { Circle(f64), Rect { w: f64, h: f64 } }
//
//        Shape::Circle(2.0)               // tuple variant: data in ( )
//        Shape::Rect { w: 2.0, h: 3.0 }   // struct variant: named data in { }
//        Pickup::Nothing                  // unit variant: no data (C's enum constant)
//
//  The variants are reached with `EnumName::Variant` (the `::` you know from
//  `Player::new`). In memory it is C's tag + union, but the compiler only lets you
//  read the data INSIDE the arm that checked the tag. The C bug above cannot happen.
//
//  ---------------------------------------------------------------------------------
//  2. match TAKES THE DATA OUT (and checks you covered every case)
//  ---------------------------------------------------------------------------------
//
//      match shape {
//          Shape::Circle(r)        => 3.14 * r * r,      // r is a name for the data
//          Shape::Rect { w, h }    => w * h,
//      }
//
//  The pattern looks like the value you would build, and the names in it become
//  variables inside that arm. R2.3 told you `match` must be EXHAUSTIVE. Here is why it
//  matters: add a new variant to the enum, and the compiler fails on EVERY `match`
//  that has no arm for it. It hands you the to-do list. In C, a new enum constant just
//  falls into `default:` and nobody notices. In your map code, adding `WallKind::Glass`
//  will point at every line that needs to learn about glass.
//
//  Useful pattern bits: `_` ignores one piece (`Shape::Rect { w, .. }` ignores the
//  rest of the fields); `A | B` matches either; `n @ 1..=9` binds and checks a range.
//
//  ---------------------------------------------------------------------------------
//  3. WHEN ONLY ONE VARIANT MATTERS: if let, let ... else, matches!
//  ---------------------------------------------------------------------------------
//
//      if let Pickup::Key(c) = p { println!("key {c}"); }        // run only for Key
//      if let Pickup::Key(c) = p { ... } else { ... }            // with an else
//      let Pickup::Key(c) = p else { return; };                  // bail out unless Key
//      let is_key = matches!(p, Pickup::Key(_));                 // just a bool
//
//  They are all a `match` with one arm you care about and `_ => {}` for the rest. Use
//  `match` when every case does something different; `if let` when one case matters;
//  `matches!` when you only want true / false (you will use it in `is_wall_at`).
//  `if let Pickup::Key(c) = p` reads "if p IS a Key, call its data c". (Single `=`:
//  it is a pattern match, not an assignment and not `==`.)
//
//  ---------------------------------------------------------------------------------
//  4. THE MISTAKES YOU WILL MEET (real messages, trimmed)
//  ---------------------------------------------------------------------------------
//
//  (a) You added a variant (Gem) and one match has no arm for it:
//          error[E0004]: non-exhaustive patterns: `Pickup::Gem` not covered
//            |     match p {
//            |           ^ pattern `Pickup::Gem` not covered
//          help: ensure that all possible cases are being handled ... adding a match arm
//      Fix: add the arm. Don't "fix" it with `_ => ...`: that silences the compiler
//      for every FUTURE variant too. Spell out each variant when the enum is yours.
//  (b) A tuple variant used in a pattern without its data:
//          error[E0532]: expected unit struct, unit variant or constant, found tuple variant `Pickup::Coins`
//            |         Pickup::Coins => ...
//            |         ^^^^^^^^^^^^^ help: use the tuple variant pattern syntax instead: `Pickup::Coins(_)`
//  (c) The wrong number of pieces in the pattern:
//          error[E0023]: this pattern has 2 fields, but the corresponding tuple variant has 1 field
//            |         Pickup::Coins(a, b) => ...
//            |                       ^  ^ expected 1 field, found 2
//  (d) Leaving off the enum name when you build a value:
//          error[E0425]: cannot find function, tuple struct or tuple variant `Coins` in this scope
//            |     let p = Coins(5);
//          help: consider importing this tuple variant   (or just write Pickup::Coins(5))
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
}

fn area(s: Shape) -> f64 {
    match s {
        Shape::Circle(r) => 3.0 * r * r, // pi is 3 today
        Shape::Rect { w, h } => w * h,
    }
}

#[derive(Debug)]
enum Pickup {
    Nothing,
    Coins(u32),
    Key(char),
}

// Every variant, every arm. Add `Gem` above and this stops compiling (mistake (a)).
fn describe(p: Pickup) -> String {
    match p {
        Pickup::Nothing => String::from("nothing"),
        Pickup::Coins(n) => format!("{n} coins"),
        Pickup::Key(c) => format!("key '{c}'"),
    }
}

// `p` is only looked at, so we borrow it: &Pickup. `if let` works through a reference.
fn key_name(p: &Pickup) -> String {
    if let Pickup::Key(c) = p {
        format!("a key called {c}")
    } else {
        String::from("not a key")
    }
}

fn is_coins(p: &Pickup) -> bool {
    matches!(p, Pickup::Coins(_))
}

// let ... else: "unless this is a Key, leave the function".
fn key_letter(p: &Pickup) -> Option<char> {
    let Pickup::Key(c) = p else {
        return None; // the else block must leave (return, break, continue, panic)
    };
    Some(*c) // `c` is a &char here because `p` is a reference: * reads the char
}

fn example_shapes() {
    println!("circle area {}", area(Shape::Circle(2.0)));
    println!("rect area {}", area(Shape::Rect { w: 2.0, h: 3.5 }));
    println!("debug print: {:?}", Shape::Rect { w: 1.0, h: 2.0 });
}

fn example_pickups() {
    let items = [Pickup::Nothing, Pickup::Coins(5), Pickup::Key('A')];
    for p in &items {
        // key_name and is_coins only LOOK, so they take &Pickup (r2_2).
        println!("{:?}: key_name = {}, is_coins = {}", p, key_name(p), is_coins(p));
    }
    println!("{}", describe(Pickup::Coins(12)));
    println!("{}", describe(Pickup::Key('Z')));
    println!("{}", describe(Pickup::Nothing));
    println!("letter: {:?} / {:?}", key_letter(&items[2]), key_letter(&items[1]));

    // BROKEN (a): add  Gem,  to enum Pickup. Read E0004. Then add the arm in describe.
    // BROKEN (b): in describe change  Pickup::Coins(n)  to  Pickup::Coins
    // BROKEN (c): change it to  Pickup::Coins(n, m)
    // BROKEN (d): let p = Coins(5);
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write  enum Light { Off, Dim(u8), Full }  and
//     fn brightness(l: Light) -> u8      Off -> 0,  Dim(n) -> n,  Full -> 255
//   (a `match`, one arm per variant, no `_`). In warmup_1 print the brightness of
//   Light::Off, Light::Dim(40) and Light::Full on one line, separated by spaces.
//   Expected:   0 40 255

fn warmup_1() {}

// TODO(you) W2: a bag of pickups is given to you. Write
//     fn total_coins(items: &[Pickup]) -> u32
//   with a `for` loop and `if let Pickup::Coins(n) = item` (item is a &Pickup; n will be
//   a &u32: write `*n` to read the number). Then print the total.
//   Expected:   coins: 7

fn warmup_2() {
    let bag = [
        Pickup::Coins(3),
        Pickup::Key('B'),
        Pickup::Nothing,
        Pickup::Coins(4),
    ];
    let _ = &bag; // remove this line when you use `bag`
}

fn main() {
    example_shapes();
    example_pickups();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    circle area 12
//    rect area 7
//    debug print: Rect { w: 1.0, h: 2.0 }
//    Nothing: key_name = not a key, is_coins = false
//    Coins(5): key_name = not a key, is_coins = true
//    Key('A'): key_name = a key called A, is_coins = false
//    12 coins
//    key 'Z'
//    nothing
//    letter: Some('A') / None
//    0 40 255
//    coins: 7
// =====================================================================================
