// =====================================================================================
//  LESSON R8.1: trait objects (`dyn Trait`, `Box<dyn Trait>`): different types in ONE list
//  Run it:  cargo run --example r8_1_trait_objects
// =====================================================================================
//
//  The game now has barrels, coins and guards. They are three different types, but the
//  game wants ONE list and one loop: "update every entity". In TODO-2 you write
//  `impl Entity for Barrel / Coin / Guard`, in TODO-3 you build a `Vec<Box<dyn Entity>>`.
//  You know traits (r4_2: `impl Add for Vec2`) and generics with bounds (r7_2:
//  `sample<T: Texture>`). Today: the OTHER way to use a trait, `dyn Trait`.
//
//  ---------------------------------------------------------------------------------
//  1. THE IDEA: a list of different types, each with its own behaviour
//  ---------------------------------------------------------------------------------
//
//      Python                     C (M10: function pointers)        Rust
//      -------------------------  --------------------------------  ---------------------------
//      class Drum:                typedef struct Instrument {       trait Instrument {
//        def play(s): ...           void (*play)(void *self);          fn play(&mut self) -> String;
//      class Flute:                 void *self;                    }
//        def play(s): ...         } Instrument;                    struct Drum { ... }
//      band = [Drum(), Flute()]   Instrument band[2] = {            struct Flute;
//      for i in band:               {drum_play, &drum},              let band: Vec<Box<dyn Instrument>>
//          i.play()                 {flute_play, &flute} };               = vec![Box::new(Drum {..}),
//      (every call is looked up   for (...) band[i].play(            Box::new(Flute)];
//       by NAME at run time:        band[i].self);                 for i in band.iter_mut() { i.play(); }
//       "duck typing")            (YOU build the table by hand)     (the compiler builds the table)
//
//  `dyn Instrument` means "some type that implements Instrument, I do not know which".
//  Behind the scenes it is exactly your C table: a pointer to the data PLUS a pointer
//  to a table of function pointers (the "vtable"), one table per type, made by the
//  compiler. A call `i.play()` follows the table pointer to the right function. A
//  reference or a Box to a `dyn` is therefore TWO words, a "fat pointer" (the example
//  prints the sizes). In Python EVERY call works this way. In Rust it is your choice.
//
//  Three ways to write the type of "something that implements Instrument":
//
//      &dyn Instrument          a borrowed one          (&mut dyn Instrument to change it)
//      Box<dyn Instrument>      an OWNED one, on the heap
//      Vec<Box<dyn Instrument>> a list of owned ones, each can be a different type
//
//  WHY `Box`? A `Drum` and a `Flute` have different sizes, but a Vec needs equal-sized
//  slots. A `Box<T>` is ONE POINTER to a value on the heap: every Box has the same size
//  whatever it points to. `Box::new(x)` is `malloc` + move x in. When the Box goes out
//  of scope the value is dropped and the memory freed (r0_4: Drop). You never call
//  `free`, and you cannot forget or double free. One owner, always (r2_2).
//
//  ---------------------------------------------------------------------------------
//  2. STATIC vs DYNAMIC: generics or `dyn`?
//  ---------------------------------------------------------------------------------
//
//      fn play_twice<T: Instrument>(i: &mut T)       fn play_any(i: &mut dyn Instrument)
//      -------------------------------------------   ------------------------------------
//      generic (r7_2): one COPY of the function      one function, a table lookup per call
//      per type; the call is a direct jump           (a call you cannot inline)
//      the type is known at compile time             the type is known only at run time
//      a Vec<T> holds ONE type                       a Vec<Box<dyn ..>> holds MANY types
//
//  Rule of thumb: generics when the type is known and the code is hot (`sample<T>` runs
//  for every pixel: generic). `dyn` when you need to mix types in one collection or
//  one variable (`Vec<Box<dyn Entity>>`: ten calls per frame, not a million).
//
//  TWO MORE THINGS in the trait itself:
//    - DEFAULT METHODS: a method with a body in the trait (`describe` below). Types get
//      it for free, and may write their own to override it. Python calls this
//      inheritance. Rust has no inheritance of data: only traits with default methods.
//    - DYN COMPATIBILITY: not every trait can become `dyn`. The vtable has ONE entry per
//      method, so a method may not be generic (`fn f<T>(..)`: infinitely many copies) and
//      may not return `Self` (the caller would not know the size). Mistake 4.
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (1) A list of ONE type, two types pushed:
//          let mut v: Vec<Drum> = Vec::new();  v.push(Drum { hits: 0 });  v.push(Flute);
//      error[E0308]: mismatched types
//        |     ... v.push(Flute);
//        |         ---- ^^^^^ expected `Drum`, found `Flute`
//        |         |
//        |         arguments to this method are incorrect
//      Fix: the list type must be `Vec<Box<dyn Instrument>>`, and each push `Box::new(..)`.
//
//  (2) Writing the trait name where a type is needed (very common, it is the old syntax):
//          let mut v: Vec<Box<Instrument>> = Vec::new();
//      error[E0782]: expected a type, found a trait
//        |     Vec<Box<Instrument>>
//        |             ^^^^^^^^^^
//      help: you can add the `dyn` keyword if you want a trait object
//        |     Vec<Box<dyn Instrument>>
//        |              +++
//      Fix: do what the help line says.
//
//  (3) `dyn` without a Box (or a &):
//          let mut v: Vec<dyn Instrument> = Vec::new();
//      error[E0277]: the size for values of type `dyn Instrument` cannot be known at compilation time
//        |     Vec<dyn Instrument>
//        |         ^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
//        = help: the trait `Sized` is not implemented for `dyn Instrument`
//      A `dyn` value has no fixed size, so it can only live BEHIND a pointer: `&dyn`,
//      `&mut dyn`, `Box<dyn>`. This is why slots of a Vec need a Box.
//
//  (4) A trait that is not dyn compatible (a generic method; the game's TODO-2 makes
//      you do this on purpose):
//          trait Instrument { ...  fn tune<T: Debug>(&self, _t: T) {} ... }
//          fn play_any(i: &mut dyn Instrument) -> String { ... }
//      error[E0038]: the trait `Instrument` is not dyn compatible
//        |     fn play_any(i: &mut dyn Instrument) -> String {
//        |                         ^^^^^^^^^^^^^^ `Instrument` is not dyn compatible
//        |     trait Instrument {
//        |           ---------- this trait is not dyn compatible...
//        |         fn tune<T: std::fmt::Debug>(&self, _t: T) {}
//        |            ^^^^ ...because method `tune` has generic type parameters
//        = help: consider moving `tune` to another trait
//      (A method that returns `Self`, like `fn copy(&self) -> Self`, gives the same
//      error: "...because method `copy` references the `Self` type in its return type".)
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

// ---- Worked example: an orchestra ------------------------------------------------------

trait Instrument {
    fn name(&self) -> &str;
    fn play(&mut self) -> String;
    // A default method: every Instrument gets it, and may override it.
    fn describe(&self) -> String {
        format!("a {}", self.name())
    }
}

struct Drum {
    hits: u32,
}

struct Flute;

impl Instrument for Drum {
    fn name(&self) -> &str {
        "drum"
    }
    fn play(&mut self) -> String {
        self.hits += 1;
        format!("boom #{}", self.hits)
    }
}

impl Instrument for Flute {
    fn name(&self) -> &str {
        "flute"
    }
    fn play(&mut self) -> String {
        "toot".to_string()
    }
    // Overrides the default.
    fn describe(&self) -> String {
        "a wooden flute".to_string()
    }
}

// Static dispatch: the compiler makes one copy per type (r7_2).
fn play_twice<T: Instrument>(i: &mut T) -> String {
    format!("{} {}", i.play(), i.play())
}

// Dynamic dispatch: one copy; `play` is found through the vtable.
fn play_any(i: &mut dyn Instrument) -> String {
    format!("{} {}", i.play(), i.play())
}

fn example() {
    // Two different types in ONE Vec: each is boxed, and the Vec's type says `dyn`.
    let mut orchestra: Vec<Box<dyn Instrument>> = vec![Box::new(Drum { hits: 0 }), Box::new(Flute)];
    for inst in orchestra.iter_mut() {
        println!("{} says {}", inst.describe(), inst.play());
    }

    // The same function body, two ways. `&mut drum` is a `&mut Drum`; where a
    // `&mut dyn Instrument` is wanted, Rust turns it into one (adds the vtable pointer).
    let mut drum = Drum { hits: 10 };
    println!("generic: {}", play_twice(&mut drum));
    println!("dyn:     {}", play_any(&mut drum));
    // `&mut *boxed` borrows the thing INSIDE a Box<dyn ..>: a `&mut dyn Instrument`.
    println!("dyn:     {}", play_any(&mut *orchestra[1]));

    // Fat pointers: a plain reference is one word (8 bytes), a `&dyn` or Box<dyn> is two.
    println!(
        "sizes: &Drum {}, &dyn Instrument {}, Box<dyn Instrument> {}",
        size_of::<&Drum>(),
        size_of::<&dyn Instrument>(),
        size_of::<Box<dyn Instrument>>()
    );

    // BROKEN (1): add   let mut one: Vec<Drum> = Vec::new(); one.push(Drum { hits: 0 }); one.push(Flute);
    // BROKEN (2): change the type of `orchestra` to  Vec<Box<Instrument>>
    // BROKEN (3): add   let mut bare: Vec<dyn Instrument> = Vec::new();
    // BROKEN (4): add to the trait (with a body, so the impls need no change)
    //       fn tune<T: std::fmt::Debug>(&self, _t: T) {}
}

// ---- Your turn -------------------------------------------------------------------------

trait Light {
    fn lumens(&self) -> u32;
    // A default method: "800 lm".
    fn label(&self) -> String {
        format!("{} lm", self.lumens())
    }
}

struct Bulb;
struct Candle;

// TODO(you) W1 (part 1): the two `lumens` bodies: a Bulb gives 800, a Candle gives 30.
impl Light for Bulb {
    fn lumens(&self) -> u32 {
        todo!("W1 Bulb")
    }
}

impl Light for Candle {
    fn lumens(&self) -> u32 {
        todo!("W1 Candle")
    }
}

// TODO(you) W1 (part 2): `total_lumens`: the sum over a list of MIXED lights.
//   One loop or one chain (r7_1: `map` + `sum`). The slice type is the point:
//   `&[Box<dyn Light>]`.
//   Then, in warmup_1, write the list yourself: a `Vec<Box<dyn Light>>` with a Bulb and
//   a Candle, print every `label()`, then the total.
//   Expected:
//       800 lm
//       30 lm
//       total 830 lm
//   (HINT, only if stuck: `lights.iter().map(|l| l.lumens()).sum()`: the sum type is the
//   function's return type. Or start with `let mut total = 0;` and a `for`.)
fn total_lumens(_lights: &[Box<dyn Light>]) -> u32 {
    todo!("W1 total_lumens")
}

fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: the generic twin: `total_generic<T: Light>(lights: &[T]) -> u32`, the same
//   sum. Call it with a `Vec<Bulb>` of two bulbs (`&bulbs` works: a &Vec<T> becomes a &[T]).
//   Expected:
//       generic total 1600 lm
//   Then write, in a comment, ONE sentence: why can `total_generic` NOT take the list of
//   W1 (a Bulb and a Candle)? (Think about what `T` is for one call. Try it: the error
//   is E0308, like mistake 1.)
//   (HINT, only if stuck: it is the same body as W1, only the parameter type changes.)
fn total_generic<T: Light>(_lights: &[T]) -> u32 {
    todo!("W2")
}

fn warmup_2() {
    // your code goes here
}

fn main() {
    example();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    a drum says boom #1
//    a wooden flute says toot
//    generic: boom #11 boom #12
//    dyn:     boom #13 boom #14
//    dyn:     toot toot
//    sizes: &Drum 8, &dyn Instrument 16, Box<dyn Instrument> 16
//    800 lm
//    30 lm
//    total 830 lm
//    generic total 1600 lm
//
//  Before the warm-ups: warnings "trait `Light` is never used", "struct is never
//  constructed" (Bulb, Candle) and "function is never used" (total_lumens,
//  total_generic): expected. The program does not
//  panic: the stubs are never called.
// =====================================================================================
