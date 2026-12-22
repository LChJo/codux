use super::*;

struct Fixture {
    commit: parking_lot::Mutex<()>,
    history: parking_lot::Mutex<RingHistory>,
    screen: parking_lot::Mutex<HeadlessTerminalScreen>,
}

impl Fixture {
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self {
        Self {
            commit: parking_lot::Mutex::new(()),
            history: parking_lot::Mutex::new(RingHistory::new(128 * 1024)),
            screen: parking_lot::Mutex::new(HeadlessTerminalScreen::new(cols, rows, scrollback)),
        }
    }

    fn output(&self, text: &str) {
        let _commit = self.commit.lock();
        self.history.lock().push_text(text);
        self.screen.lock().process(text.as_bytes());
    }

    fn queue(&self, chars: usize, viewport: Option<usize>) -> PendingTerminalBaseline {
        PendingTerminalBaseline::queue(
            &self.commit,
            &self.history,
            &self.screen,
            chars,
            viewport,
            false,
        )
    }

    fn sample(&self, chars: usize, viewport: Option<usize>) -> TerminalBaselineSnapshot {
        self.queue(chars, viewport).finish()
    }

    fn assert_legacy(
        &self,
        baseline: &TerminalBaselineSnapshot,
        chars: usize,
        viewport: Option<usize>,
    ) {
        let (raw_data, raw_offset, raw_length, raw_end) = self.history.lock().snapshot_tail(chars);
        let (parsed, screen) = self
            .screen
            .lock()
            .baseline_snapshot_request(chars, REMOTE_SCREEN_SCROLLBACK_CAP, viewport)
            .snapshot();
        let (data, offset, length) = match parsed {
            Some(data) => {
                let length = data.chars().count();
                (data, 0, length)
            }
            None => (raw_data, raw_offset, raw_length),
        };
        assert_eq!(
            (
                &baseline.data,
                baseline.offset,
                baseline.buffer_length,
                baseline.buffer_end,
                &baseline.screen
            ),
            (&data, offset, length, raw_end, &screen)
        );
    }
}

fn assert_truncation(baseline: &TerminalBaselineSnapshot, line: bool, chars: bool) {
    let truncation = baseline
        .integrity
        .compact_export
        .as_ref()
        .expect("compact export");
    assert_eq!(
        (
            truncation.line_limit_truncated,
            truncation.char_limit_truncated
        ),
        (line, chars)
    );
}

#[test]
fn identical_compact_and_keyframe_carry_distinct_origin() {
    let complete = Fixture::new(20, 4, 100);
    let shifted = Fixture::new(20, 4, 20);
    complete.output(&"RPT\r\n".repeat(23));
    shifted.output(&"RPT\r\n".repeat(63));
    let a = complete.sample(8192, None);
    let b = shifted.sample(8192, None);
    assert_eq!(a.data, b.data);
    assert_eq!(a.screen, b.screen);
    assert_eq!((a.offset, a.buffer_length), (b.offset, b.buffer_length));
    assert!(a.integrity.primary_origin_complete);
    assert!(!b.integrity.primary_origin_complete);
    assert_truncation(&a, false, false);
    assert_truncation(&b, false, false);
    complete.assert_legacy(&a, 8192, None);
    shifted.assert_legacy(&b, 8192, None);
}

#[test]
fn export_limits_remain_independent_of_origin() {
    let short = Fixture::new(20, 4, 100);
    short.output(&"中文abcdefghijk\r\n".repeat(12));
    let long = Fixture::new(20, 4, 3000);
    // Exercise the fixed runtime export cap without changing the production policy.
    long.output(&"RPT\r\n".repeat(2005));
    for (fixture, chars, line_cut, char_cut) in [
        (&short, 200000, false, false),
        (&short, 30, false, true),
        (&long, 200000, true, false),
        (&long, 30, true, true),
    ] {
        let baseline = fixture.sample(chars, Some(4));
        assert!(baseline.integrity.primary_origin_complete);
        assert_truncation(&baseline, line_cut, char_cut);
        fixture.assert_legacy(&baseline, chars, Some(4));
    }
}

#[test]
fn shrink_expand_clear_and_reflow_do_not_restore_origin() {
    let fixture = Fixture::new(20, 4, 2000);
    fixture.output(&"old\r\n".repeat(600));
    assert!(
        fixture
            .sample(200000, None)
            .integrity
            .primary_origin_complete
    );
    fixture.screen.lock().set_scrollback(1000);
    assert!(
        fixture
            .sample(200000, None)
            .integrity
            .primary_origin_complete
    );
    fixture.output("\x1b[?1049hALT");
    fixture.screen.lock().set_scrollback(500);
    let alt = fixture.sample(200000, None);
    assert!(!alt.integrity.primary_origin_complete);
    assert!(alt.integrity.compact_export.is_none());
    fixture.screen.lock().set_scrollback(2000);
    fixture.output("\x1b[?1049l");
    assert_eq!(
        fixture.screen.lock().primary_history().unwrap().1.len(),
        500
    );
    assert!(
        !fixture
            .sample(200000, None)
            .integrity
            .primary_origin_complete
    );
    fixture.screen.lock().clear();
    assert!(
        !fixture
            .sample(200000, None)
            .integrity
            .primary_origin_complete
    );
    fixture.screen.lock().resize(10, 3);
    assert!(
        !fixture
            .sample(200000, None)
            .integrity
            .primary_origin_complete
    );

    for clear in [true, false] {
        let fresh = Fixture::new(20, 4, 100);
        fresh.output(&"wrappedabcdefghijklmno\r\n".repeat(8));
        assert!(fresh.sample(8192, None).integrity.primary_origin_complete);
        if clear {
            fresh.screen.lock().clear();
        } else {
            fresh.screen.lock().resize(10, 3);
        }
        assert!(!fresh.sample(8192, None).integrity.primary_origin_complete);
        fresh.screen.lock().resize(20, 4);
        fresh.output("new\r\n");
        assert!(!fresh.sample(8192, None).integrity.primary_origin_complete);
    }
}

#[test]
fn queued_baseline_binds_geometry_raw_watermark_and_viewport() {
    let fixture = Fixture::new(20, 4, 100);
    fixture.output(&"旧行\r\n".repeat(20));
    fixture.screen.lock().scroll_to_offset(5);
    let before = fixture.screen.lock().snapshot();
    let unstacked = fixture.queue(8192, None);
    let old = fixture.sample(8192, Some(8));
    fixture.assert_legacy(&old, 8192, Some(8));
    assert_eq!(fixture.screen.lock().snapshot(), before);
    assert_eq!(old.screen.display_offset, 0);
    assert_eq!(old.buffer_end, 80);
    let queued = fixture.queue(8192, Some(8));
    // A later commit and resize must not leak into a queued baseline.
    fixture.output("\x1b[?1049hALT");
    let alt = fixture.sample(16, Some(8));
    assert!(alt.screen.input_mode.alternate_screen);
    assert!(alt.integrity.primary_origin_complete);
    assert!(alt.integrity.compact_export.is_none());
    fixture.assert_legacy(&alt, 16, Some(8));
    fixture.screen.lock().resize(10, 3);
    let after = fixture.sample(8192, Some(8));
    assert_eq!((after.screen.cols, after.screen.rows), (10, 3));
    assert!(!after.integrity.primary_origin_complete);
    assert!(after.integrity.compact_export.is_none());
    assert!(after.buffer_end > old.buffer_end);
    let earlier = queued.finish();
    assert_eq!(
        (
            &earlier.data,
            earlier.offset,
            earlier.buffer_length,
            earlier.buffer_end,
            &earlier.screen
        ),
        (
            &old.data,
            old.offset,
            old.buffer_length,
            old.buffer_end,
            &old.screen
        )
    );
    // A remote viewport includes overscan rows; its geometry is not PTY size.
    assert_eq!((earlier.screen.cols, earlier.screen.rows), (20, 8));
    assert_eq!(earlier.screen.margin_rows, 4);
    let unstacked = unstacked.finish();
    assert_eq!((unstacked.screen.cols, unstacked.screen.rows), (20, 4));
    assert_eq!(unstacked.buffer_end, old.buffer_end);
    assert_eq!(unstacked.integrity, old.integrity);
    assert_eq!(earlier.integrity, old.integrity);
    assert!(earlier.integrity.primary_origin_complete);
}

#[test]
fn baseline_and_replay_do_not_answer_queries() {
    let fixture = Fixture::new(20, 4, 100);
    let replies = Arc::new(parking_lot::Mutex::new(Vec::new()));
    let captured = replies.clone();
    *fixture.screen.lock() = HeadlessTerminalScreen::new_with_responder(
        20,
        4,
        100,
        Some(Arc::new(move |bytes| {
            captured.lock().extend_from_slice(bytes);
        })),
    );
    fixture.output("hello\r\n\x1b[6n");
    let _ = fixture.screen.lock().snapshot();
    let live_replies = replies.lock().clone();
    assert!(!live_replies.is_empty());
    let baseline = fixture.sample(8192, None);
    assert_eq!(*replies.lock(), live_replies);
    fixture.screen.lock().process_replay(b"\x1b[6n");
    fixture.assert_legacy(&baseline, 8192, None);
    assert_eq!(*replies.lock(), live_replies);
}

#[test]
fn compact_baseline_preserves_restored_history_and_overlap_watermark() {
    let fixture = Fixture::new(40, 8, 200);
    for index in 0..80 {
        fixture.output(&format!("history-{index:03}\r\n"));
    }
    for index in 0..500 {
        fixture.output(&format!("\x1b[1;1Hprogress-{index:03}"));
    }
    let baseline = fixture.sample(2048, Some(8));
    fixture.assert_legacy(&baseline, 2048, Some(8));
    assert!(baseline.data.contains("history-005"));
    assert!(baseline.data.chars().count() <= 2048);
    let mut restored = codux_terminal_core::RemotePtySession::<String>::new(2048);
    restored.resize_screen(40, 8);
    restored.replace_from_baseline(
        &baseline.data,
        Some(&baseline.screen.data),
        Some(&baseline.screen.wrapped_rows),
        Some(baseline.buffer_length),
        Some(baseline.buffer_end),
        Some(1),
    );
    assert!(restored.screen_snapshot().total_lines > 70);
    restored.scroll_screen_pixels(80.0 * 10.0, 10.0);
    assert!(restored.screen_snapshot().data.contains("history-005"));
    restored.scroll_screen_pixels(-800.0, 10.0);
    let current = restored.screen_snapshot();
    restored.append_live(
        "\x1b[1;1Hprogress-499",
        None,
        Some(baseline.buffer_end),
        Some(2),
    );
    assert_eq!(current, restored.screen_snapshot());
    restored.append_live(
        "prefixNEW",
        Some(baseline.buffer_length + 3),
        Some(baseline.buffer_end + 3),
        Some(3),
    );
    assert!(restored.content().ends_with("NEW"));
    assert!(restored.screen_snapshot().data.contains("progress-499NEW"));
}

#[test]
fn failed_worker_sample_keeps_raw_projection_without_proof() {
    let fixture = Fixture::new(20, 4, 100);
    fixture.output("old\r\nnew\r\n");
    let raw = fixture.history.lock().snapshot_tail(5);
    let baseline = TerminalBaselineSnapshot::from_sample(
        raw.clone(),
        codux_terminal_core::HeadlessTerminalBaselineSnapshot::default(),
    );
    assert_eq!(
        (
            baseline.data,
            baseline.offset,
            baseline.buffer_length,
            baseline.buffer_end
        ),
        raw
    );
    assert_eq!(baseline.screen, TerminalScreenSnapshot::default());
    assert!(!baseline.integrity.primary_origin_complete);
    assert!(baseline.integrity.compact_export.is_none());
}

#[test]
fn wire_proof_preserves_origin_and_export_evidence() {
    let fixture = Fixture::new(20, 4, 2000);
    fixture.output(&"RPT\r\n".repeat(600));
    let proof = fixture.sample(200000, None).history_proof("session", "instance", "req", 7);
    assert!(proof.primary_origin_complete);
    assert_eq!(proof.line_limit_truncated, Some(false));
    assert_eq!(proof.char_limit_truncated, Some(false));
    assert_eq!((proof.cols, proof.rows), (20, 4));
    let small = fixture.sample(30, None).history_proof("session", "instance", "req", 7);
    assert_eq!(small.char_limit_truncated, Some(true));
    assert_ne!(proof.baseline_id, small.baseline_id);
    fixture.screen.lock().set_scrollback(500);
    fixture.screen.lock().set_scrollback(2000);
    assert!(!fixture.sample(200000, None).history_proof("session", "instance", "req", 7).primary_origin_complete);
    fixture.output("\x1b[?1049hALT");
    let alt = fixture.sample(200000, None).history_proof("session", "instance", "req", 7);
    assert_eq!(alt.line_limit_truncated, None);
    assert_eq!(alt.char_limit_truncated, None);
}

#[test]
fn atomic_window_projection_and_peer_gate_keep_false_distinct_from_missing() {
    use codux_protocol::{protect_terminal_history, terminal_buffer_payloads};
    let fixture = Fixture::new(20, 4, 2000);
    fixture.output(&"RPT\r\n".repeat(600));
    let window = |sample: TerminalBaselineSnapshot| {
        let mut sample = sample;
        sample.session_instance_id = Some("instance".into());
        sample.into_history_window("session", Some("req".into()), 7)
    };
    let mut complete = window(fixture.sample(200000, None));
    protect_terminal_history(&mut complete, Some(1));
    assert!(!complete.baseline_failed);
    let chunks = terminal_buffer_payloads(&complete, 7, Some(4096));
    assert!(chunks.iter().all(|p| p["historyProof"]["primaryOriginComplete"] == true));
    let mut old = window(fixture.sample(200000, None));
    protect_terminal_history(&mut old, None);
    assert!(old.baseline_failed && old.data.is_empty() && old.history_proof.is_none());
    fixture.screen.lock().set_scrollback(500);
    fixture.screen.lock().set_scrollback(2000);
    let mut shifted = window(fixture.sample(200000, None));
    protect_terminal_history(&mut shifted, Some(1));
    // The retained history is unprovable, but the current grid is exact: the
    // baseline downgrades to the screen alone instead of refusing outright.
    let downgraded = &terminal_buffer_payloads(&shifted, 7, Some(4096))[0];
    assert!(downgraded.get("baselineFailed").is_none());
    assert_eq!(downgraded["historyScope"], "screen");
    assert_eq!(downgraded["data"], "");
    assert_eq!(downgraded["bufferLength"], 0);
    assert_eq!(downgraded["historyProof"]["historyScope"], "screen");
    assert_eq!(downgraded["historyProof"]["bufferLength"], 0);
    assert_eq!(downgraded["historyProof"]["primaryOriginComplete"], false);
    assert!(downgraded["screenData"].as_str().is_some_and(|data| !data.is_empty()));
    assert_eq!(
        downgraded["screenWrappedRows"].as_array().map(Vec::len),
        downgraded["historyProof"]["rows"].as_u64().map(|rows| rows as usize),
    );
    assert!(
        downgraded["historyNotice"].as_str().is_some_and(|notice| notice.contains("cannot prove retained history origin")),
        "the notice keeps the real refusal reason",
    );
    assert!(codux_protocol::validate_terminal_history_proof("session", "req", downgraded).is_ok());

    // Without a usable keyframe there is nothing installable, so the refusal
    // stays a refusal.
    let mut keyframe_less = window(fixture.sample(200000, None));
    keyframe_less.screen_data = None;
    protect_terminal_history(&mut keyframe_less, Some(1));
    let rejected = &terminal_buffer_payloads(&keyframe_less, 7, Some(4096))[0];
    assert_eq!(rejected["baselineFailed"], true);
    assert_eq!(rejected["data"], "");
    assert!(rejected.get("screenData").is_none());
    assert_eq!(rejected["historyProof"]["primaryOriginComplete"], false);
}

#[test]
fn proof_instance_epoch_is_distinct_across_new_lifetimes() {
    let first = new_history_instance_id();
    let second = new_history_instance_id();
    assert_ne!(first, second);
    let fixture = Fixture::new(20, 4, 2000);
    let mut sample = fixture.sample(200000, None);
    sample.session_instance_id = Some(first.clone());
    let first_proof = sample.wire_history_proof("same-logical-session", "r1", 1).unwrap();
    let second_proof = sample.wire_history_proof("same-logical-session", "r2", 2).unwrap();
    assert_eq!(first_proof.session_instance_id, first);
    assert_eq!(second_proof.session_instance_id, first);
    assert_ne!(first_proof.baseline_id, second_proof.baseline_id);
}
