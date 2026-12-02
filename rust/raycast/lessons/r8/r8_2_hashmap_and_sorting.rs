// =====================================================================================
//  LESSON R8.2: HashMap (lookup by name) and sorting with `sort_by`
//  Run it:  cargo run --example r8_2_hashmap_and_sorting
// =====================================================================================
//
//  Two jobs in the game:
//    - TODO-3 and TODO-4: sprite pictures live in a `HashMap<String, Image>`, found by
//      name (`"coin"`), and `census` counts the entities by kind in a `HashMap`.
//    - TODO-6: sprites must be drawn FAR to NEAR, so the draw list is sorted by distance,
//      and the distance is an `f64`.
//  Sorting itself you did in C M11 (`qsort` with a comparator function). Here the
//  comparator is a closure (r7_1), and `f64` brings one new trap.
//
//  ---------------------------------------------------------------------------------
//  1. HASHMAP: a dictionary
//  ---------------------------------------------------------------------------------
//
//      Python                       C                          Rust
//      ---------------------------  -------------------------  -------------------------------
//      d = {}                       (no dictionary in C: an    let mut m = HashMap::new();
//      d["coin"] = 3                 array + a search loop,    m.insert("coin", 3);
//      d["coin"]  # KeyError if      or write your own hash    m["coin"]       // PANICS if absent
//        missing                     table)                    m.get("coin")   // Option<&i32>
//      d.get("coin")  # or None                               m.contains_key("coin")
//      d.get("x", 0)                                           m.get("x").copied().unwrap_or(0)
//      d["w"] = d.get("w", 0) + 1                              *m.entry("w").or_insert(0) += 1
//      for k, v in d.items():                                  for (k, v) in &m { ... }
//
//  Always `use std::collections::HashMap;`. The key type must support `==` and hashing
//  (integers, `char`, `String`, `&str`: yes. `f64`: NO, because of NaN). Keys and values
//  are OWNED by the map; that is why the game's map is `HashMap<String, Image>`: a
//  `String` key lives as long as the map, while a borrowed `&str` key would need a
//  lifetime (r7_3). You can look up a `String`-keyed map with a plain `&str`:
//  `m.get("coin")` (no allocation to look something up).
//
//  The four methods you need:
//    insert(k, v)        stores; returns the OLD value as an Option (None if new)
//    get(&k)             returns `Option<&V>`: the key may be missing, so the compiler
//                        makes you handle it (r4_3). `m[&k]` panics instead.
//    entry(k).or_insert(v)  "the slot for k, created with v if absent", returns `&mut V`:
//                        THE way to count (`*slot += 1`). One lookup, no `if contains`.
//    iteration           `for (k, v) in &m`: in NO PARTICULAR ORDER. Not even the same
//                        order on two runs! (Python dicts remember insertion order; a
//                        Rust HashMap does not.) To print in order, collect and sort.
//
//  ---------------------------------------------------------------------------------
//  2. SORTING: `sort_by` with a closure, and why `f64` is special
//  ---------------------------------------------------------------------------------
//
//      Python                          C (M11)                   Rust
//      ------------------------------  ------------------------  ---------------------------------
//      v.sort()                        qsort(v, n, size, cmp)    v.sort()                     (Ord types)
//      v.sort(key=lambda p: p[1])      int cmp(const void *a,    v.sort_by_key(|p| p.1)
//      v.sort(key=..., reverse=True)      const void *b) {       v.sort_by(|a, b| b.1.cmp(&a.1))
//      sorted(v) # a new list              return x - y; }       (sorts IN PLACE, no new list)
//
//  The comparator returns an `Ordering`: `Less`, `Equal` or `Greater`
//  (`use std::cmp::Ordering;`, rarely needed by name). `a.cmp(&b)` gives one for any
//  type with a total order (integers, `char`, `String`, tuples of those).
//    - descending: swap the sides: `b.cmp(a)`  (or `v.sort(); v.reverse()`)
//    - two keys, "score, then name": `a.score.cmp(&b.score).then(a.name.cmp(&b.name))`
//      (`then_with(|| ...)` when the second comparison is expensive).
//    - the sort is STABLE: equal items keep their order, as in Python.
//    - `sort_by_key(|x| key)` when the key is one value (not for floats, see below).
//
//  `f64` is NOT `Ord`: because NaN is neither smaller nor bigger than anything, floats have
//  no total order, so `v.sort()` does not compile (mistake 1). The two ways out:
//    a.partial_cmp(b)  -> Option<Ordering> (None when a NaN is involved). People
//                         write `.unwrap()` on it, and then ONE NaN in the data PANICS
//                         the whole sort. In a game loop that is a crash.
//    a.total_cmp(b)    -> Ordering, always. Defines an order for every float: -inf < ...
//                         < -0.0 < +0.0 < ... < +inf < NaN. Never panics.
//  The game uses `total_cmp`. (A sprite's distance can be NaN if some formula divided
//  0 by 0: you do not want the sort to crash for that.)
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL COMPILER MESSAGES (trimmed)
//  ---------------------------------------------------------------------------------
//
//  (1) Sorting floats with `sort`:
//          let mut v: Vec<f64> = vec![2.5, 1.0];   v.sort();
//      error[E0277]: the trait bound `f64: Ord` is not satisfied
//        |     v.sort();
//        |       ^^^^ the trait `Ord` is not implemented for `f64`
//        = help: the following other types implement trait `Ord`:
//                  i128 / i16 / i32 / i64 / i8 / isize / u128 / u16 and 4 others
//      Fix: `v.sort_by(|a, b| a.total_cmp(b));`
//
//  (2) Indexing a missing key (a RUN-time panic, it compiles):
//          println!("{}", m["zoe"]);
//      thread 'main' panicked at src/main.rs:5:20:
//      no entry found for key
//      Fix: `m.get("zoe")` and handle the None.
//
//  (3) Using the Option from `get` as if it were the number:
//          let n = m.get("a") + 1;
//      error[E0369]: cannot add `{integer}` to `Option<&i32>`
//        |     let n = m.get("a") + 1;
//        |             ---------- ^ - {integer}
//        |             |
//        |             Option<&i32>
//      Fix: `m.get("a").copied().unwrap_or(0) + 1`, or `if let Some(n) = m.get("a")`.
//
//  (4) Keeping the reference from `get` while changing the map:
//          let first = m.get("a").unwrap();
//          m.insert("b".to_string(), 2);
//          println!("{first}");
//      error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
//        |     let first = m.get("a").unwrap();
//        |                 - immutable borrow occurs here
//        |     m.insert("b".to_string(), 2);
//        |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
//        |     println!("{first}");
//        |               ----- immutable borrow later used here
//      `insert` may move every entry to a new place (the table grows): `first` would
//      dangle. In C that is a pointer into a realloc'ed array (C M4). Here it cannot
//      compile. Fix: copy the value out (`.copied()`, `.clone()`) before changing the map.
//
//  Every BROKEN line in the code below produces one of these. Try them.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

use std::collections::HashMap;
use std::panic::catch_unwind;

// ---- Worked example 1: counting words with `entry` -------------------------------------

fn example_word_count() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        // `entry(word)` finds the slot (or makes it with 0); `or_insert` returns a
        // `&mut u32` to it; `*` reaches the number (r2_2).
        *counts.entry(word).or_insert(0) += 1;
    }

    // Iteration order is unspecified: collect into a Vec and sort it first.
    let mut pairs: Vec<(&str, u32)> = counts.into_iter().collect();
    pairs.sort(); // tuples compare field by field: word, then count
    println!("words: {pairs:?}");

    // `get` returns an Option: the missing key is handled, not a crash.
    let mut m: HashMap<String, u32> = HashMap::new();
    m.insert("coin".to_string(), 5);
    println!(
        "coin {:?}, zoe {:?}, has coin: {}",
        m.get("coin"), // looked up with a &str although the keys are Strings
        m.get("zoe"),
        m.contains_key("coin")
    );
    println!("insert again returns the old value: {:?}", m.insert("coin".to_string(), 6));

    // BROKEN (2): add   println!("{}", m["zoe"]);          (a panic at run time)
    // BROKEN (3): add   let n = m.get("coin") + 1;
    // BROKEN (4): add   let first = m.get("coin").unwrap();
    //                   m.insert("barrel".to_string(), 1);
    //                   println!("{first}");
}

// ---- Worked example 2: sort by score (high first), then by name ------------------------

fn example_scoreboard() {
    let mut board = vec![("zoe", 7), ("amy", 9), ("bob", 7), ("cat", 3)];
    // b before a: DESCENDING score. `then`: when the scores are equal, ascending name.
    board.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("board: {board:?}");

    // One key, ascending: sort_by_key.
    board.sort_by_key(|p| p.0);
    println!("by name: {board:?}");
}

// ---- Worked example 3: sorting floats --------------------------------------------------

fn example_sort_floats() {
    // partial_cmp(...).unwrap(): fine until a NaN arrives. The sort runs inside
    // `catch_unwind` so that the program can go on after the panic (the panic message goes
    // to stderr: that is expected).
    let mut data = vec![2.5, f64::NAN, 1.0, 9.0];
    let result = catch_unwind(move || {
        data.sort_by(|a, b| a.partial_cmp(b).unwrap());
        data
    });
    println!("partial_cmp + unwrap on a NaN panicked: {}", result.is_err());

    // total_cmp: an order for every float. Descending (far to near): b before a.
    // NaN counts as the biggest value, so it comes FIRST in a descending sort.
    let mut data = vec![2.5, f64::NAN, 1.0, 9.0];
    data.sort_by(|a, b| b.total_cmp(a));
    println!("total_cmp, descending: {data:?}");

    // BROKEN (1): add   let mut v: Vec<f64> = vec![2.5, 1.0];   v.sort();
}

// ---- Your turn -------------------------------------------------------------------------

// TODO(you) W1: count the letters of a text with `entry`.
//   `count_letters("raycaster")` gives a map from `char` to how many times it appears.
//   Walk the text with `text.chars()` (r6_1).
//   In warmup_1: call it on "raycaster", collect the pairs into a Vec, sort them by letter,
//   and print them on ONE line as `letter:count` separated by spaces.
//   Expected:
//       a:2 c:1 e:1 r:2 s:1 t:1 y:1
//   (HINT, only if stuck: `*counts.entry(c).or_insert(0) += 1;` inside the loop.
//   To print: build a `Vec<String>` with `.map(|(c, n)| format!("{c}:{n}"))`, then
//   `.join(" ")`. Sort the `Vec<(char, usize)>` with `sort()`: a char is Ord.)
fn count_letters(_text: &str) -> HashMap<char, usize> {
    todo!("W1")
}

fn warmup_1() {
    // your code goes here
}

// TODO(you) W2: sort things far to near with `sort_by` and `total_cmp`.
//   Each item is (name, distance). Sort the slice IN PLACE, biggest distance first.
//   In warmup_2: sort `vec![("tree", 4.5), ("rock", 9.0), ("bush", 1.25)]` and print the
//   names in order, separated by spaces.
//   Expected:
//       rock tree bush
//   (HINT, only if stuck: descending means the second item goes on the left:
//   `items.sort_by(|a, b| b.1.total_cmp(&a.1));`. Why `&a.1` and not `a.1`? total_cmp
//   takes a reference. Then try `partial_cmp(..).unwrap()` instead and put a NaN in the
//   data to see the panic of example 3.)
fn far_to_near(_items: &mut [(&str, f64)]) {
    todo!("W2")
}

fn warmup_2() {
    // your code goes here
}

fn main() {
    example_word_count();
    example_scoreboard();
    example_sort_floats();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (after W1 and W2)
//
//    words: [("and", 2), ("bat", 1), ("cat", 1), ("hat", 1), ("the", 3)]
//    coin Some(5), zoe None, has coin: true
//    insert again returns the old value: Some(5)
//    board: [("amy", 9), ("bob", 7), ("zoe", 7), ("cat", 3)]
//    by name: [("amy", 9), ("bob", 7), ("cat", 3), ("zoe", 7)]
//    partial_cmp + unwrap on a NaN panicked: true
//    total_cmp, descending: [NaN, 9.0, 2.5, 1.0]
//    a:2 c:1 e:1 r:2 s:1 t:1 y:1
//    rock tree bush
//
//  Between the `by name` line and the `partial_cmp` line, stderr shows the panic message
//  `thread 'main' ... panicked at ...: called `Option::unwrap()` on a `None` value`
//  (the order of stdout and stderr lines on screen can differ): expected.
//
//  Before the warm-ups: warnings "function is never used" for count_letters and
//  far_to_near: expected. The program does not panic: the stubs are never called.
// =====================================================================================
