// Tests for lessons/platform/cocoa.rs (R10, TODO-5a: the pure decisions). Don't edit this file.
//
// It is part of cocoa.rs: the starter has these three lines at the very bottom of the file.
//
//     #[cfg(test)]
//     #[path = "../../tests/r10/cocoa_tests.rs"]
//     mod tests;
//
// Nothing here opens a window. The Cocoa calls of `open`, `frame`, `pump_events`,
// `show_pixels` and `drop` are checked by hand with `cargo run --example r10_smoke_window`
// (guide, steps 5 to 7); what CAN be tested without a window is the logic around them:
//
//   key_for_code_table, key_codes_are_unique          key_for_code
//   classify_*                                        classify (what to do with an event)
//   pace_*                                            pace (the 60 fps frame clock)
//
// Run:  cargo test cocoa

use super::*;

#[test]
fn key_for_code_table() {
    // The macOS key codes of Events.h (kVK_...), one by one.
    assert_eq!(key_for_code(13), Some(Key::W));
    assert_eq!(key_for_code(0), Some(Key::A));
    assert_eq!(key_for_code(1), Some(Key::S));
    assert_eq!(key_for_code(2), Some(Key::D));
    assert_eq!(key_for_code(126), Some(Key::Up));
    assert_eq!(key_for_code(125), Some(Key::Down));
    assert_eq!(key_for_code(123), Some(Key::Left));
    assert_eq!(key_for_code(124), Some(Key::Right));
    assert_eq!(key_for_code(49), Some(Key::Space));
    assert_eq!(key_for_code(48), Some(Key::Tab));
    assert_eq!(key_for_code(46), Some(Key::M));
    assert_eq!(key_for_code(53), Some(Key::Escape));
    assert_eq!(key_for_code(111), Some(Key::F12));
    // Keys the game does not use (12 is Q, 255 and 65535 are nothing).
    assert_eq!(key_for_code(12), None);
    assert_eq!(key_for_code(255), None);
    assert_eq!(key_for_code(u16::MAX), None);
    // And the table and the function agree for every key.
    for k in Key::ALL {
        assert_eq!(key_for_code(KEYCODES[k as usize]), Some(k), "{k:?}");
    }
}

#[test]
fn key_codes_are_unique() {
    // Two keys with one code would make one of them unreachable. (Checks the PROVIDED table.)
    for (i, a) in KEYCODES.iter().enumerate() {
        for b in &KEYCODES[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

const NO_FLAGS: usize = 0;
const SHIFT: usize = 1 << 17; // NSEventModifierFlagShift
const CAPS_LOCK: usize = 1 << 16; // NSEventModifierFlagCapsLock
const MOUSE_DOWN: usize = 1; // NSEventTypeLeftMouseDown
const FLAGS_CHANGED: usize = 12; // NSEventTypeFlagsChanged

#[test]
fn classify_key_down_and_up() {
    assert_eq!(
        classify(EVENT_KEY_DOWN, NO_FLAGS, 13),
        EventAction::SetKey(Key::W, true)
    );
    assert_eq!(
        classify(EVENT_KEY_UP, NO_FLAGS, 13),
        EventAction::SetKey(Key::W, false)
    );
    assert_eq!(
        classify(EVENT_KEY_DOWN, NO_FLAGS, 53),
        EventAction::SetKey(Key::Escape, true)
    );
}

#[test]
fn classify_ignores_other_modifiers() {
    // Shift and caps lock do not matter: the game wants the key, whatever else is held.
    assert_eq!(
        classify(EVENT_KEY_DOWN, SHIFT, 2),
        EventAction::SetKey(Key::D, true)
    );
    assert_eq!(
        classify(EVENT_KEY_UP, SHIFT | CAPS_LOCK, 2),
        EventAction::SetKey(Key::D, false)
    );
}

#[test]
fn classify_command_keys_pass_on() {
    // Cmd-Q, Cmd-Tab, Cmd-M...: macOS must see them (the menu, the app switcher).
    assert_eq!(
        classify(EVENT_KEY_DOWN, MODIFIER_COMMAND, 12),
        EventAction::PassOn
    );
    assert_eq!(
        classify(EVENT_KEY_DOWN, MODIFIER_COMMAND, 13),
        EventAction::PassOn,
        "even a key we know, with the Command flag"
    );
    assert_eq!(
        classify(EVENT_KEY_UP, MODIFIER_COMMAND | SHIFT, 48),
        EventAction::PassOn
    );
}

#[test]
fn classify_unknown_keys_are_swallowed() {
    // Not passed on (that would make macOS beep), and no key changes.
    assert_eq!(classify(EVENT_KEY_DOWN, NO_FLAGS, 12), EventAction::Swallow);
    assert_eq!(classify(EVENT_KEY_UP, SHIFT, 200), EventAction::Swallow);
}

#[test]
fn classify_other_events_pass_on() {
    assert_eq!(classify(MOUSE_DOWN, NO_FLAGS, 0), EventAction::PassOn);
    assert_eq!(
        classify(FLAGS_CHANGED, SHIFT, 56),
        EventAction::PassOn,
        "a modifier key by itself is not a KeyDown"
    );
    assert_eq!(
        classify(MOUSE_DOWN, NO_FLAGS, 13),
        EventAction::PassOn,
        "the key code means nothing for a mouse event"
    );
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn pace_sleeps_until_the_due_time() {
    let base = Instant::now();
    let (due, sleep) = pace(base, base + ms(5));
    assert_eq!(
        due,
        base + FRAME,
        "the next frame is due one FRAME after the last"
    );
    assert_eq!(sleep, FRAME - ms(5));
}

#[test]
fn pace_on_the_dot_and_slightly_late() {
    let base = Instant::now();
    // Exactly due: nothing to wait for, the schedule is unchanged.
    assert_eq!(pace(base, base + FRAME), (base + FRAME, Duration::ZERO));
    // 10 ms late (less than a frame): no sleep, and we KEEP the schedule so as to catch up.
    assert_eq!(
        pace(base, base + FRAME + ms(10)),
        (base + FRAME, Duration::ZERO)
    );
    // Exactly one frame late is still "not more than one frame": keep the schedule.
    assert_eq!(
        pace(base, base + FRAME + FRAME),
        (base + FRAME, Duration::ZERO)
    );
}

#[test]
fn pace_restarts_the_clock_after_a_stall() {
    let base = Instant::now();
    // More than one frame late (the debugger): restart at `now`, no burst of catch-up frames.
    let now = base + FRAME + ms(20);
    assert_eq!(pace(base, now), (now, Duration::ZERO));
    // A whole second late.
    let now = base + Duration::from_secs(1);
    assert_eq!(pace(base, now), (now, Duration::ZERO));
    // And the frame after the stall is paced from the restart point again.
    let (due, sleep) = pace(now, now + ms(3));
    assert_eq!(due, now + FRAME);
    assert_eq!(sleep, FRAME - ms(3));
}

#[test]
fn pace_does_not_drift() {
    // 600 frames (10 seconds), each needs 3 ms of work. The schedule must stay on the
    // ideal grid `base + n * FRAME`: sleeping `FRAME` after each frame (a "now + FRAME"
    // clock) would add the work time every frame and run at about 51 fps.
    let base = Instant::now();
    let mut next = base;
    let mut now = base;
    for _ in 0..600 {
        now += ms(3); // the frame's work
        let (due, sleep) = pace(next, now);
        next = due;
        now += sleep; // pretend the sleep took exactly as long as asked
    }
    assert_eq!(next, base + FRAME * 600);
    assert_eq!(now, next, "after every sleep we are exactly on time");
}
