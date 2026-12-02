// =====================================================================================
//  LESSON R10.4: a glimpse of `asm!`: reading the ARM64 timer from Rust
//  Run it:  cargo run --release --example r10_4_asm_glimpse
//  (This one uses YOUR library: it builds only after TODO-8, `platform/asm.rs`, is
//  written. Its Cargo.toml lines stay commented out until the guide, step 8, says so.)
// =====================================================================================
//
//  You wrote ARM64 assembly files in the assembly course. Rust lets you put assembly
//  INSIDE a function, with the `asm!` macro. The game almost never needs it: the compiler
//  already writes good machine code (assembly A7 and A8 compared your hand-written
//  versions with clang's). It is here for the ONE thing Rust has no name for: reading a
//  CPU register that only an instruction can read. Here, the ARM64 generic timer.
//
//  Not repeated: arm64 registers and the C calling convention (assembly A1/A2),
//  `unsafe` and SAFETY comments (r0_3, r10_1), macros (r10_3).
//
//  ---------------------------------------------------------------------------------
//  1. SIDE BY SIDE
//  ---------------------------------------------------------------------------------
//
//      Python                   C (clang, GNU syntax)                  Rust
//      -----------------------  -------------------------------------  -----------------------------------------
//      time.perf_counter_ns()   unsigned long t;                       let t: u64;
//      (calls the OS; no way    __asm__ volatile("mrs %0, cntvct_el0"  unsafe { asm!("mrs {t}, cntvct_el0",
//       to write assembly)         : "=r"(t));                             t = out(reg) t,
//                                                                          options(nomem, nostack, preserves_flags)) };
//      The C version names its operands %0, %1 by position; Rust names them: `{t}`.
//
//  ---------------------------------------------------------------------------------
//  2. THE NEW IDEAS
//  ---------------------------------------------------------------------------------
//
//  (a) THE GENERIC TIMER. Every ARM64 core has a counter that goes up at a fixed rate,
//      whatever the CPU speed:
//          cntvct_el0   the count (a 64-bit number)
//          cntfrq_el0   how many counts per second: 24,000,000 on Apple Silicon
//      `mrs x0, cntvct_el0` ("move from system register") copies the count into a normal
//      register. A user program may read these two (macOS lets EL0 do it). Seconds are
//      (difference of counts) / frequency. (Rust's `Instant::now()` on macOS reads the
//      same counter through the OS: `mach_absolute_time`. Reading it yourself skips the
//      function call. The OS course, O4, uses the same registers inside the kernel.)
//
//  (b) THE SHAPE OF `asm!`:
//          asm!("template",  operands...,  options(...))
//      The template is the instruction as text, with `{name}` where a register goes.
//      Operands tell the compiler which Rust variables go in and out:
//          out(reg) x      the instruction WRITES a register; its value ends up in `x`
//          in(reg) y       the instruction READS a register holding `y`
//          inout(reg) z    both, in one register
//      `reg` means "any general-purpose register: you choose". The compiler picks one (x8,
//      say) and substitutes its name for `{t}`. You never name a register yourself.
//
//  (c) `options(...)` ARE PROMISES TO THE COMPILER:
//          nomem            the instruction does not touch memory (so the compiler may keep
//                           values in registers across it)
//          nostack          it does not use the stack
//          preserves_flags  it does not change the condition flags (NZCV)
//          pure             (only with outputs) the same inputs give the same output: it may
//                           be skipped or merged. NOT for a timer: a timer changes.
//      A false promise is undefined behaviour, and nothing checks it.
//
//  (d) `#[cfg(target_arch = "aarch64")]` compiles the item ONLY on that chip. Assembly is
//      not portable: x86 has other instructions, so other chips get other code, or
//      `compile_error!("...")`, which stops the build with your message.
//
//  (e) WHY THE COURSE OTHERWISE AVOIDS IT. `asm!` is `unsafe` because it is ENTIRELY
//      unchecked (mistake (1) says so): rustc does not know what the instruction does,
//      only what you promised. It is not portable (d). And it is almost never faster
//      than what the compiler writes (A7, A8). Use it for a register or an instruction
//      that the language cannot reach; keep it to one line in one function.
//
//  ---------------------------------------------------------------------------------
//  3. MISTAKES, WITH THE REAL MESSAGES (trimmed; rustc 1.100)
//  ---------------------------------------------------------------------------------
//
//  (1) `asm!` outside `unsafe` (BROKEN (1) below):
//          error[E0133]: use of inline assembly is unsafe and requires unsafe block
//           |     asm!("mrs {t}, cntvct_el0", t = out(reg) t, options(nomem, nostack, preserves_flags));
//           |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of inline assembly
//           = note: inline assembly is entirely unchecked and can cause undefined behavior
//
//  (2) A name in the template that has no operand (BROKEN (2): `{x}` instead of `{t}`):
//          error: there is no argument named `x`
//          error: named argument never used
//           |     unsafe { asm!("mrs {x}, cntvct_el0", t = out(reg) t); }
//           |                                          ^^^^^^^^^^^^^^ named argument never used
//
//  (3) A mistake in the INSTRUCTION. rustc does not read assembly, so the ASSEMBLER (the
//      same one as in the assembly course) complains, and shows the line it made:
//          error: unexpected token in argument list
//           |     unsafe { asm!("mrs {t}, cntvct_el0 oops", t = out(reg) t); }
//           |                   ^^^^^^^^^^^^^^^^^^^^^^^^
//          note: instantiated into assembly here
//           |     mrs x8, cntvct_el0 oops
//           |                        ^
//      (BROKEN (3): add " oops" to a template.) Notice `x8`: the register rustc chose.
//
// =====================================================================================
//  THE CODE
// =====================================================================================

#![allow(unsafe_code)] // lesson programs are not the game (see r0_3)

use raycast::platform::asm::{counter_frequency, counter_ticks};
use std::thread;
use std::time::{Duration, Instant};

// ---- Worked example: `asm!` with inputs and an output -------------------------------------------

#[cfg(target_arch = "aarch64")]
fn add_with_asm(a: u64, b: u64) -> u64 {
    let sum: u64;
    // SAFETY: `add` reads two registers and writes one: no memory, no stack, no flags
    // (a plain `add`, not `adds`), so all three options are true. `pure` is true as well:
    // the same inputs always give the same sum.
    unsafe {
        std::arch::asm!(
            "add {sum}, {a}, {b}",
            sum = out(reg) sum,
            a = in(reg) a,
            b = in(reg) b,
            options(pure, nomem, nostack, preserves_flags),
        );
    }
    // BROKEN (1): take the `unsafe { ... }` off the statement above.
    // BROKEN (2): change `{sum}` in the template to `{total}`.
    // BROKEN (3): add " oops" at the end of the template.
    sum
}

// Other chips get the plain Rust version (this is the (d) idea, in miniature).
#[cfg(not(target_arch = "aarch64"))]
fn add_with_asm(a: u64, b: u64) -> u64 {
    a + b
}

fn example_add() {
    println!("add_with_asm(40, 2) = {}", add_with_asm(40, 2));
}

// ---- Your turn --------------------------------------------------------------------------------

// TODO(you) W1: `ticks_to_ms`. The counter gives TICKS; a person wants milliseconds.
//   Write the body: `ticks` divided by `freq` is seconds, times 1000 is milliseconds. Use
//   `f64` (r4_1): `ticks as f64 * 1000.0 / freq as f64`. (Why not do it in `u64`? For a
//   DIFFERENCE of ticks it would do, but the absolute counter is about 4e13 after a
//   few minutes, and `ticks * 1_000_000_000` then needs about 75 bits: it OVERFLOWS a
//   u64. In release mode it silently wraps around, in debug mode it panics. `f64` has
//   no such cliff, at the price of about 15 digits of precision.)
//   Expected: with the stub below the program prints  ticks say 0.0 ms ...;
//   after W1 it prints about 10 to 13 ms (next to W2).
fn ticks_to_ms(_ticks: u64, _freq: u64) -> f64 {
    0.0 // your code goes here
}

// TODO(you) W2: time a 10 ms sleep with the counter AND with `Instant`, and compare.
//   Run:  cargo run --release --example r10_4_asm_glimpse
//   Expected (digits vary: macOS sleeps a little longer than asked, 10 to 13 ms, and the two
//   numbers of the second line agree to about 0.1 ms, because they read the same counter):
//       counter runs at 24000000 Hz
//       ticks say 12.5 ms, Instant says 12.5 ms
//       1M reads: counter 1.2 ms, Instant 35.0 ms
//   Then write ONE sentence in a comment below this TODO: why can reading the counter
//   directly be faster than `Instant::now()`? (HINT, only if stuck: `Instant::now()` asks
//   the OS, which reads the same counter and then scales it to nanoseconds; a function
//   call and some arithmetic per reading. The numbers of the third line differ on your
//   Mac and from run to run; what matters is that the first is clearly smaller than the
//   second: on this Mac, 20 to 50 times.)
//   The code of W2 is the `main` below: read it, run it, and answer the question.

fn main() {
    example_add();

    let freq = counter_frequency();
    println!("counter runs at {freq} Hz");

    let tick0 = counter_ticks();
    let instant0 = Instant::now();
    thread::sleep(Duration::from_millis(10));
    let ticks = counter_ticks() - tick0;
    let elapsed = instant0.elapsed();
    println!(
        "ticks say {:.1} ms, Instant says {:.1} ms",
        ticks_to_ms(ticks, freq),
        elapsed.as_secs_f64() * 1000.0
    );

    // 1,000,000 readings of each. `black_box` makes the compiler keep every call.
    let t = Instant::now();
    let mut last = 0;
    for _ in 0..1_000_000 {
        last = std::hint::black_box(counter_ticks());
    }
    let counter_time = t.elapsed();
    let t = Instant::now();
    let mut last_instant = Instant::now();
    for _ in 0..1_000_000 {
        last_instant = std::hint::black_box(Instant::now());
    }
    let instant_time = t.elapsed();
    let _ = (last, last_instant);
    println!(
        "1M reads: counter {:.1} ms, Instant {:.1} ms",
        counter_time.as_secs_f64() * 1000.0,
        instant_time.as_secs_f64() * 1000.0
    );
}

// =====================================================================================
//  EXPECTED OUTPUT (after the warm-ups; your numbers differ a little)
//
//    add_with_asm(40, 2) = 42
//    counter runs at 24000000 Hz
//    ticks say 12.5 ms, Instant says 12.5 ms
//    1M reads: counter 1.2 ms, Instant 35.0 ms
//
//  Before W1: the `ticks say` number is 0.0. Before TODO-8 (asm.rs) the program panics
//  with "not yet implemented: TODO-8 counter_frequency".
//  Run it with --release: in a debug build the loops are several times slower.
// =====================================================================================
