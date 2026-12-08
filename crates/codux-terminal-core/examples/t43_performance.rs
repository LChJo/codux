use codux_terminal_core::{HeadlessTerminalScreen, VtBackendKind};
use std::{hint::black_box, time::{Duration, Instant}};

fn p95(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[(sorted.len() * 95).div_ceil(100) - 1]
}

fn mib(bytes: usize) -> f64 {
    bytes as f64 / 1_048_576.0
}

fn feed_and_fence(screen: &mut HeadlessTerminalScreen, bytes: &[u8]) {
    screen.process_replay(bytes);
    black_box(screen.input_mode());
}

#[cfg(test)]
fn resize_and_fence(screen: &mut HeadlessTerminalScreen, cols: usize, rows: usize) -> (usize, usize) {
    screen.resize(cols, rows);
    let s = screen.snapshot();
    (s.cols, s.rows)
}

#[cfg(windows)]
fn memory() -> serde_json::Value {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged: usize,
        quota_paged: usize,
        quota_peak_nonpaged: usize,
        quota_nonpaged: usize,
        pagefile: usize,
        peak_pagefile: usize,
        private_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(process: *mut std::ffi::c_void, counters: *mut Counters, size: u32) -> i32;
    }
    let mut c = Counters { cb: size_of::<Counters>() as u32, ..Default::default() };
    assert_ne!(unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) }, 0);
    serde_json::json!({"rss_bytes": c.working_set, "peak_rss_bytes": c.peak_working_set,
        "private_bytes": c.private_usage, "rss_mib": mib(c.working_set)})
}

#[cfg(not(windows))]
fn memory() -> serde_json::Value {
    panic!("Windows-only benchmark")
}

fn measurement_options(args: &[&str]) -> Result<(usize, usize, usize), &'static str> {
    if args.is_empty() {
        return Ok((500, 32, 5));
    }
    if args.len() != 4 || args[0] != "--measure" {
        return Err("expected --measure SCROLLBACK LOOPS SNAPSHOTS");
    }
    let number = |i: usize| args[i].parse::<usize>().map_err(|_| "invalid integer");
    let (history, loops, snapshots) = (number(1)?, number(2)?, number(3)?);
    if history > 500 || loops == 0 || snapshots == 0 {
        return Err("measurement bounds: history <= 500, positive samples");
    }
    Ok((history, loops, snapshots))
}

fn measurement_screen(backend: VtBackendKind, history: usize) -> HeadlessTerminalScreen {
    let s = HeadlessTerminalScreen::new_with_backend(backend, 107, 32, history, None);
    assert_eq!(s.backend_kind(), backend, "{:?}", s.backend_fallback_reason());
    s
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(args.len() >= 4, "usage: t43_performance alacritty|ghostty COUNT CORPUS...");
    let backend = match args[1].as_str() {
        "alacritty" => VtBackendKind::Alacritty,
        "ghostty" => VtBackendKind::Ghostty,
        _ => panic!("unknown backend"),
    };
    let count: usize = args[2].parse().unwrap();
    assert!([1, 10, 100].contains(&count));
    let (options, paths) = if args[3] == "--measure" {
        (&args[3..7], &args[7..])
    } else {
        (&args[3..3], &args[3..])
    };
    let (history, loops, snapshots) = measurement_options(&options.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    assert!(!paths.is_empty());
    let mut corpus = Vec::new();
    for path in paths {
        let bytes = std::fs::read(path).unwrap();
        assert!(!bytes.is_empty());
        corpus.extend(bytes);
        corpus.extend(b"\r
");
    }
    let baseline = memory();
    let mut screens: Vec<_> = (0..count).map(|_| measurement_screen(backend, history)).collect();
    std::thread::sleep(Duration::from_millis(150));
    let cold = memory();
    for s in &mut screens {
        feed_and_fence(s, &corpus);
        assert!(s.snapshot().data.contains("T36"));
    }
    let warm = memory();
    let start = Instant::now();
    for _ in 0..loops {
        for s in &mut screens {
            s.process_replay(&corpus);
        }
        for s in &screens {
            black_box(s.input_mode());
        }
    }
    let throughput_seconds = start.elapsed().as_secs_f64();
    std::thread::sleep(Duration::from_millis(150));
    let loaded = memory();
    let mut snapshot_us = Vec::new();
    let mut history_rows = Vec::new();
    for _ in 0..snapshots {
        for s in &screens {
            let start = Instant::now();
            let snapshot = black_box(s.snapshot());
            snapshot_us.push(start.elapsed().as_secs_f64() * 1e6);
            assert_eq!((snapshot.cols, snapshot.rows), (107, 32));
            assert!(snapshot.total_lines >= snapshot.rows);
            assert!(snapshot.total_lines - snapshot.rows <= history);
            history_rows.push(snapshot.total_lines - snapshot.rows);
        }
    }
    let mut resize_us = Vec::new();
    for (cols, rows) in [(80, 24), (120, 40), (80, 24), (107, 32)] {
        for s in &mut screens {
            let start = Instant::now();
            s.resize(cols, rows);
            black_box(s.input_mode());
            resize_us.push(start.elapsed().as_secs_f64() * 1e6);
            let snapshot = s.snapshot();
            assert_eq!((snapshot.cols, snapshot.rows), (cols, rows));
        }
    }
    let after_resize = memory();
    println!("{}", serde_json::json!({
        "backend": args[1], "terminals": count, "corpus_bytes": corpus.len(),
        "measurement_scrollback": history, "snapshot_rounds": snapshots,
        "loops": loops, "total_bytes": corpus.len() * count * loops,
        "throughput_seconds": throughput_seconds,
        "throughput_mib_s": mib(corpus.len() * count * loops) / throughput_seconds,
        "baseline": baseline, "cold": cold, "warm": warm, "loaded": loaded, "after_resize": after_resize,
        "snapshot_us": snapshot_us, "snapshot_p95_us": p95(&snapshot_us),
        "resize_us": resize_us, "resize_p95_us": p95(&resize_us),
        "retained_history_rows": history_rows,
    }));
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measurement_options_preserve_baseline_and_allow_deeper_sampling() {
        assert_eq!(measurement_options(&[]).unwrap(), (500, 32, 5));
        assert_eq!(measurement_options(&["--measure", "131", "2048", "100"]).unwrap(), (131, 2048, 100));
        assert!(measurement_options(&["--measure", "501", "1", "1"]).is_err());
        assert!(measurement_options(&["--measure", "131", "0", "100"]).is_err());
        assert!(measurement_options(&["--measure", "131", "1", "0"]).is_err());
    }

    #[test]
    fn measurement_history_limit_is_observable() {
        let mut screen = measurement_screen(VtBackendKind::Alacritty, 131);
        for _ in 0..300 {
            feed_and_fence(&mut screen, b"line\r\n");
        }
        let snapshot = screen.snapshot();
        assert_eq!(snapshot.total_lines - snapshot.rows, 131);
    }

    #[test]
    fn percentile_nearest_rank_and_mib() {
        assert_eq!(p95(&[1.0, 3.0, 2.0, 4.0]), 4.0);
        assert_eq!(mib(1_048_576), 1.0);
    }

    #[test]
    fn verified_feed_and_resize() {
        let mut screen = HeadlessTerminalScreen::new(80, 24, 500);
        assert_eq!(screen.backend_kind(), VtBackendKind::Alacritty);
        feed_and_fence(&mut screen, b"t43-test");
        assert!(screen.snapshot().data.contains("t43-test"));
        assert_eq!(resize_and_fence(&mut screen, 100, 30), (100, 30));
    }
}

