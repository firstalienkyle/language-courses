// Integration tests for the shared statistics and the reporter thread (R9, TODO-4, TODO-5).
// Don't edit this file.
//
// Register it in Cargo.toml (guide, step 1):
//
//     [[test]]
//     name = "stats"
//     path = "tests/r9/stats.rs"
//
// Run it:  cargo test --test stats      Expected at the end: 6 passed.
//
//     stats_counts_from_many_threads, take_report_resets,
//     take_report_on_nothing_is_zero             TODO-4
//     reporter_stops_quickly, reporter_reports   TODO-5 (and TODO-4)
//     report_line_format                         nothing: it tests PROVIDED code

use raycast::stats::{Report, Stats, format_report, spawn_reporter};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn stats_counts_from_many_threads() {
    // 8 threads add 1000 times each: exactly 8000, however the threads interleave.
    let stats = Stats::default();
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..1000 {
                    stats.wall_hits.fetch_add(1, Ordering::Relaxed);
                }
                stats.record_frame(Duration::from_millis(2));
            });
        }
    });
    assert_eq!(
        stats.take_report(),
        Report {
            frames: 8,
            wall_hits: 8000,
            avg_render: Duration::from_millis(2),
        }
    );
}

#[test]
fn take_report_resets() {
    let stats = Stats::default();
    stats.record_frame(Duration::from_millis(1));
    stats.record_frame(Duration::from_millis(3));
    stats.wall_hits.fetch_add(640, Ordering::Relaxed);
    let first = stats.take_report();
    assert_eq!(first.frames, 2);
    assert_eq!(first.wall_hits, 640);
    assert_eq!(
        first.avg_render,
        Duration::from_millis(2),
        "the mean of 1 ms and 3 ms"
    );
    // Everything is back to zero: the second report is empty.
    assert_eq!(
        stats.take_report(),
        Report {
            frames: 0,
            wall_hits: 0,
            avg_render: Duration::ZERO,
        }
    );
    assert!(
        stats.render_times.lock().unwrap().is_empty(),
        "the list of times is cleared"
    );
}

#[test]
fn take_report_on_nothing_is_zero() {
    // No frames: no division by zero.
    let report = Stats::default().take_report();
    assert_eq!(report.frames, 0);
    assert_eq!(report.avg_render, Duration::ZERO);
}

#[test]
fn reporter_stops_quickly() {
    let stats = Arc::new(Stats::default());
    let stop = Arc::new(AtomicBool::new(false));
    let handle = spawn_reporter(Arc::clone(&stats), Arc::clone(&stop), 1);
    thread::sleep(Duration::from_millis(50));
    let t0 = Instant::now();
    stop.store(true, Ordering::SeqCst);
    handle.join().unwrap();
    let waited = t0.elapsed();
    assert!(
        waited < Duration::from_millis(500),
        "the reporter needed {waited:?} to stop: it must check the flag every ~100 ms, not sleep a whole second"
    );
}

#[test]
fn reporter_reports() {
    // After one second the reporter has called take_report: the counts are back to 0.
    let stats = Arc::new(Stats::default());
    stats.record_frame(Duration::from_millis(1));
    stats.wall_hits.fetch_add(320, Ordering::Relaxed);
    let stop = Arc::new(AtomicBool::new(false));
    let handle = spawn_reporter(Arc::clone(&stats), Arc::clone(&stop), 2);
    thread::sleep(Duration::from_millis(1500));
    let left_over = stats.take_report();
    stop.store(true, Ordering::SeqCst);
    handle.join().unwrap();
    assert_eq!(
        left_over.frames, 0,
        "the reporter took the frame after ~1 s"
    );
    assert_eq!(left_over.wall_hits, 0, "and the wall hits");
}

#[test]
fn report_line_format() {
    // PROVIDED: the line the reporter prints once a second.
    let report = Report {
        frames: 60,
        wall_hits: 19200,
        avg_render: Duration::from_micros(840),
    };
    assert_eq!(
        format_report(&report, 8),
        "fps 60 | wall hits/s 19200 | render 0.84 ms | 8 threads"
    );
}
