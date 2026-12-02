// =====================================================================================
//  R10 SMOKE TEST: does the window work, without the game? (finished code: don't edit)
//  Run it:  cargo run --release --example r10_smoke_window
//           SMOKE_FRAMES=120 cargo run --release --example r10_smoke_window     (ends by itself)
//           cargo run --release --example r10_smoke_window --features c-window  (the C backend)
// =====================================================================================
//
//  The window code cannot be unit-tested (Cocoa works only on the main thread, and
//  `cargo test` uses other threads), so you check it by eye with this program. It uses
//  ONLY the public `Window` API, exactly like the game does, so it works with the Rust
//  backend and with the C backend (`--features c-window`), and you can compare them.
//
//  It shows 8 vertical colour bars, prints a line each time a key goes down or up, and
//  at the end prints how many frames it drew and the average frames per second.
//
//  WHAT SHOULD HAPPEN (go through the list; each item says which TODO it tests):
//
//   (a) A 960 x 600 window titled "R10 smoke" opens in the middle of the screen.   TODO-4
//   (b) Eight bars, left to right: white, yellow, cyan, green, magenta, red, blue,
//       black. Sharp edges (no blur between the bars).                              TODO-3, 5b
//   (c) Press and release W A S D, the arrows, Space, Tab, M, F12: a line
//           down W
//           up W
//       for each. Press a key that is NOT in the list (Q): no line, and no beep.   TODO-5a, 5c
//   (d) Hold D, press Cmd-Tab (or click another app), release D, come back: the
//       program printed "up D"? It must not leave D stuck: after you return, no key
//       is reported down.                                                           TODO-5c
//   (e) The last line says about  frames 600, fps 60.0  (59.0 to 61.0) after ten seconds
//       (SMOKE_FRAMES=600 for exactly that many frames).                            TODO-5e
//   (f) Escape and the red close button both end the program at once. `echo $?`
//       prints 0 and the window is GONE (it does not stay on screen).               TODO-6
//   (g) Leave it running for a minute; in another terminal:
//           ps -o rss= -p $(pgrep -n r10_smoke_window)        (twice, 30 s apart)
//       The two numbers (kilobytes) differ by less than 5000.                       TODO-2, 3
//
//  Before TODO-4/5 are done the window opens and the program panics at the first
//  `todo!` ("not yet implemented"): that is how you know which function to write next.

use raycast::window::{KEY_COUNT, Key, Window};
use std::time::Instant;

const WIDTH: usize = 320;
const HEIGHT: usize = 200;
const BARS: [u32; 8] = [
    0x00FF_FFFF, // white
    0x00FF_FF00, // yellow
    0x0000_FFFF, // cyan
    0x0000_FF00, // green
    0x00FF_00FF, // magenta
    0x00FF_0000, // red
    0x0000_00FF, // blue
    0x0000_0000, // black
];

fn main() {
    let max_frames: Option<u64> = std::env::var("SMOKE_FRAMES")
        .ok()
        .and_then(|text| text.parse().ok());

    let mut window = match Window::open("R10 smoke", WIDTH, HEIGHT, 3) {
        Ok(window) => window,
        Err(e) => {
            eprintln!("could not open the window: {e}");
            std::process::exit(1);
        }
    };
    println!("window open: {} x {}", window.width(), window.height());

    // 8 bars, each 40 pixels wide, row by row (pixel (x, y) is pixels[y * WIDTH + x]).
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let x = i % WIDTH;
        *pixel = BARS[x / (WIDTH / BARS.len())];
    }

    let mut was_down = [false; KEY_COUNT];
    let mut frames: u64 = 0;
    let start = Instant::now();
    while window.frame(&pixels) {
        frames += 1;
        for key in Key::ALL {
            let down = window.key_down(key);
            if down != was_down[key as usize] {
                println!("{} {key:?}", if down { "down" } else { "up" });
                was_down[key as usize] = down;
            }
        }
        if window.key_down(Key::Escape) || max_frames.is_some_and(|max| frames >= max) {
            break;
        }
    }
    let seconds = start.elapsed().as_secs_f64();
    println!("frames {frames}, fps {:.1}", frames as f64 / seconds);
    // `window` is dropped here: with the Rust backend that CLOSES the window (TODO-6).
}
