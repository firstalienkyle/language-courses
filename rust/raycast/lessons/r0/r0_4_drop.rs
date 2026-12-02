// =====================================================================================
//  LESSON R0.4: owners, scopes and Drop (cleanup that can't be forgotten)
//  Run it:  cargo run --example r0_4_drop
// =====================================================================================
//
//  ---------------------------------------------------------------------------------
//  1. THE PROBLEM, IN C AND PYTHON
//  ---------------------------------------------------------------------------------
//
//  C: every resource has a "give it back" function: malloc/free, fopen/fclose,
//  pthread_mutex_lock/unlock. YOU must call it on EVERY path out of the function:
//
//      int load(const char *path) {
//          FILE *f = fopen(path, "r");
//          if (!f) return -1;
//          if (read_header(f) != 0) return -2;    // BUG: forgot fclose(f): a leak
//          ...
//          fclose(f);
//          return 0;
//      }
//
//  Python: `with open(path) as f:` calls f.__exit__() when the block ends, whichever
//  way it ends (normally, return, exception). But only if you remember to write `with`.
//
//  ---------------------------------------------------------------------------------
//  2. RUST: EVERY VALUE HAS AN OWNER, AND THE OWNER'S SCOPE ENDS AT A }
//  ---------------------------------------------------------------------------------
//
//  A variable OWNS its value. When the variable's scope ends (at the closing } of the
//  block it was declared in), the value is DROPPED: Rust runs its cleanup code, then
//  frees its memory. The compiler inserts that call at every exit: the end of the
//  block, every `return`, every `break`, and even a panic unwinding through.
//
//      {
//          let a = Noisy { id: 1 };        // a's value is created
//          {
//              let b = Noisy { id: 2 };
//          }                               // <- b dropped here: "dropping Noisy 2"
//          println!("still in a's block");
//      }                                   // <- a dropped here: "dropping Noisy 1"
//
//  Several values in one block are dropped in REVERSE order of creation (like a stack:
//  the last one made may depend on the earlier ones, so it goes first).
//
//  This pattern has a name: RAII ("resource acquisition is initialisation"): getting
//  the resource = creating a value; giving it back = that value being dropped.
//
//  ---------------------------------------------------------------------------------
//  3. WRITING YOUR OWN CLEANUP: impl Drop
//  ---------------------------------------------------------------------------------
//
//  First the shape of a struct (R2 teaches structs; this is all you need now):
//
//      C:      struct Noisy { uint32_t id; };          struct Noisy n = { .id = 1 };
//      Rust:   struct Noisy { id: u32 }                let n = Noisy { id: 1 };
//
//  Then the cleanup code. `impl Drop for Noisy` says "here is what dropping a Noisy
//  does". (Drop is a TRAIT, a named set of methods a type can have: R4 explains traits.
//  For Drop the set is one method, `drop`.)
//
//      impl Drop for Noisy {
//          fn drop(&mut self) {             // &mut self: "the Noisy being dropped"
//              println!("dropping Noisy {}", self.id);
//          }
//      }
//
//  You NEVER call .drop() yourself (mistake (a)): Rust calls it exactly once. If you
//  want a value gone EARLY, pass it to the function drop(value): that moves the value
//  into drop's parameter, whose scope ends immediately. After that, the old variable
//  can't be used any more (mistake (b): the compiler tracks this).
//
//  ---------------------------------------------------------------------------------
//  4. DROP DURING A PANIC
//  ---------------------------------------------------------------------------------
//
//  panic!("msg") means "a bug: stop". The program UNWINDS: it leaves every function
//  on the way out, and drops every value it passes. Normally the program then ends.
//  std::panic::catch_unwind(|| { … }) runs the code between { } and STOPS the unwinding
//  there, giving back Err if a panic happened. (The |…| { … } is a function written
//  inline, a "closure": R7 explains it.) The game never catches panics; the TESTS use
//  this to prove that cleanup also happens when something goes wrong.
//
//  In R0 your window keeps a "claim" (a flag saying "a window is open"). Its Drop puts
//  the flag back. Because of section 2, that happens however the window's owner ends:
//  normally, by an early return, or by a panic.
//
//  ---------------------------------------------------------------------------------
//  5. COMMON MISTAKES (uncomment one BROKEN line at a time, run, read, undo)
//  ---------------------------------------------------------------------------------
//
//  (a) Calling the destructor yourself:
//          error[E0040]: explicit use of destructor method
//          help: consider using `drop` function
//  (b) Using a value after giving it to drop() (a preview of R2's "moves"):
//          error[E0382]: borrow of moved value: `n`
//              - move occurs because `n` has type `Noisy`, which does not implement
//                the `Copy` trait
//              - value moved here
//              ^^^^ value borrowed here after move
//      In C this is a use-after-free: it compiles and reads freed memory.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

struct Noisy {
    id: u32,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  dropping Noisy {}", self.id);
    }
}

fn example_scopes() {
    println!("example_scopes:");
    let _a = Noisy { id: 1 }; // a name starting with _ means "I don't use it otherwise"
    {
        let _b = Noisy { id: 2 };
        println!("  inner block ends");
    }
    let _c = Noisy { id: 3 };
    println!("  function ends");
    // here: _c dropped, then _a (reverse order)
}

// Returns early, and still drops everything it made.
fn example_early_return(stop_early: bool) -> u32 {
    let _n = Noisy { id: 4 };
    if stop_early {
        println!("  returning early");
        return 1; // _n is dropped here...
    }
    println!("  returning normally");
    2 // ...or here
}

fn example_drop_early() {
    println!("example_drop_early:");
    let n = Noisy { id: 5 };
    drop(n); // gone now, before the next line
    println!("  after drop(n)");
    // BROKEN (a): replace drop(n); above with   n.drop();
    // BROKEN (b): println!("{}", n.id);
}

fn example_panic() {
    println!("example_panic:");
    let result = std::panic::catch_unwind(|| {
        let _n = Noisy { id: 6 };
        panic!("something went wrong");
    });
    println!("  catch_unwind gave an error: {}", result.is_err());
}

// ---- Your turn ----------------------------------------------------------------------

// TODO(you) W1: write a  struct Lamp { }  with no fields (that's allowed) and an
//   impl Drop for Lamp  whose drop prints "lamp off". In warmup_1: print "lamp on",
//   create a Lamp in a variable, print "working", and let the function end.
//   Expected:
//     lamp on
//     working
//     lamp off

fn warmup_1() {}

// TODO(you) W2: in warmup_2, call std::panic::catch_unwind with a closure that creates a
//   Lamp in a variable and then panics with panic!("power cut"). Afterwards print
//   "recovered: " followed by result.is_err().
//   Expected (the panic message goes to the terminal's error stream; it appears in the
//   right place in a terminal; Rust 1.100 puts an empty line before it):
//
//     thread 'main' (…) panicked at lessons/r0/r0_4_drop.rs:…:…:
//     power cut
//     note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
//     lamp off
//     recovered: true

fn warmup_2() {}

fn main() {
    example_scopes();
    println!("example_early_return:");
    example_early_return(true);
    example_early_return(false);
    example_drop_early();
    example_panic();
    warmup_1();
    warmup_2();
}

// =====================================================================================
//  EXPECTED OUTPUT (before the warm-ups; the panic lines go to stderr)
//
//    example_scopes:
//      inner block ends
//      dropping Noisy 2
//      function ends
//      dropping Noisy 3
//      dropping Noisy 1
//    example_early_return:
//      returning early
//      dropping Noisy 4
//      returning normally
//      dropping Noisy 4
//    example_drop_early:
//      dropping Noisy 5
//      after drop(n)
//    example_panic:
//
//    thread 'main' (…) panicked at lessons/r0/r0_4_drop.rs:…:…:
//    something went wrong
//    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
//      dropping Noisy 6
//      catch_unwind gave an error: true
//
//  Notice "dropping Noisy 6" AFTER the panic message: the panic started, and on its way
//  out it still dropped _n. Then the warm-up lines (see W1 and W2).
// =====================================================================================
