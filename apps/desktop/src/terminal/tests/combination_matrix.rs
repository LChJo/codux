use super::super::*;
use codux_runtime::runtime_terminal::{RuntimeTerminalBaseline, TerminalHistoryProof};
use codux_terminal_core::VtBackendKind;

fn actual_backend(requested: VtBackendKind) -> VtBackendKind {
    let unavailable = requested.unavailable_reason();
    if std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_some() {
        assert_eq!(unavailable, None, "native matrix must not fall back");
    }
    if unavailable.is_some() {
        VtBackendKind::Alacritty
    } else {
        requested
    }
}

fn model(backend: VtBackendKind) -> TerminalModel {
    let state = TerminalModel::new_for_test(80, 4, 500);
    let screen = HeadlessTerminalScreen::new_with_backend(backend, 80, 4, 500, None);
    assert_eq!(screen.backend_kind(), actual_backend(backend));
    *state.handle.screen.lock() = screen;
    state
}

fn baseline(
    host: &mut HeadlessTerminalScreen,
    end: usize,
    seq: i64,
) -> (String, RuntimeTerminalBaseline) {
    let export = host
        .baseline_snapshot_request(200000, 2000, None)
        .snapshot_with_integrity();
    baseline_from_export(export, end, seq)
}

fn baseline_from_export(
    export: codux_terminal_core::HeadlessTerminalBaselineSnapshot,
    end: usize,
    seq: i64,
) -> (String, RuntimeTerminalBaseline) {
    let history = export.history.unwrap();
    let key = export.snapshot;
    let proof = TerminalHistoryProof {
        version: 1,
        session_id: "t41".into(),
        session_instance_id: "instance".into(),
        request_id: format!("req-{seq}"),
        baseline_id: format!("baseline-{seq}"),
        cols: key.cols,
        rows: key.rows,
        margin_rows: key.margin_rows,
        margin_rows_below: key.margin_rows_below,
        buffer_end: end,
        buffer_length: history.data.chars().count(),
        output_seq: seq,
        primary_origin_complete: export.primary_origin_complete,
        line_limit_truncated: Some(history.line_limit_truncated),
        char_limit_truncated: Some(history.char_limit_truncated),
        history_scope: Default::default(),
    };
    (
        history.data,
        RuntimeTerminalBaseline {
            history_proof: Some(proof),
            screen_data: key.data,
            wrapped_rows: key.wrapped_rows,
            buffer_end: end,
            has_previous: false,
        },
    )
}

fn text(state: &TerminalModel) -> String {
    state
        .handle
        .screen
        .lock()
        .snapshot()
        .cells
        .iter()
        .map(|c| c.text.as_str())
        .collect()
}

#[test]
fn hosted_first_attach_replays_at_the_host_grid_before_live_output() {
    let mut host = HeadlessTerminalScreen::new(100, 32, 500);
    let seed = "host history\r\n".repeat(45) + "\x1b[32;94HWIN";
    host.process_replay(seed.as_bytes());
    let (history, first) = baseline(&mut host, seed.len(), 1);
    let mut pane = TerminalModel::new_for_test(72, 20, 500);
    pane.apply_verified_hosted_baseline(history.as_bytes(), &first)
        .unwrap();
    assert_eq!(pane.dimensions(), (100, 32));
    assert_eq!(*pane.handle.engine_dims.lock(), (100, 32));
    assert_eq!(pane.handle.screen.lock().snapshot(), host.snapshot());
    assert_eq!(
        pane.handle.screen.lock().primary_history(),
        host.primary_history()
    );
    pane.process_output_data(b"-OK", false);
    assert!(text(&pane).contains("WIN-OK"));
    assert!(pane.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_first_attach_after_layout_preserves_paired_primary_and_alternate() {
    use codux_runtime::runtime_terminal::TerminalHistoryScope;
    let mut host = HeadlessTerminalScreen::new(100, 32, 500);
    let seed = "Windows history\r\n".repeat(45) + "\x1b[?1049hEditor";
    host.process_replay(seed.as_bytes());
    let paired = host
        .paired_baseline_request(200000, 2000)
        .snapshot_with_integrity();
    let generation = paired.retained_generation.unwrap();
    let (history, mut first) = baseline_from_export(paired, seed.len(), 1);
    first.history_proof.as_mut().unwrap().history_scope = TerminalHistoryScope::Retained {
        generation,
        alternate: true,
    };
    let mut pane = TerminalModel::new_for_test(120, 40, 500);
    let mut layout = pane.window_size;
    layout.num_cols = 72;
    layout.num_lines = 20;
    pane.resize(72, 20, layout);
    pane.apply_model_events();
    assert_eq!(*pane.handle.engine_dims.lock(), (72, 20));
    pane.apply_verified_hosted_baseline(history.as_bytes(), &first)
        .unwrap();
    assert_eq!(pane.dimensions(), (100, 32));
    assert!(text(&pane).contains("Editor"));
    host.process_replay(b"\x1b[?1049l");
    pane.process_output_data(b"\x1b[?1049l", false);
    assert!(text(&pane).contains("history"));
    assert_eq!(
        pane.handle.screen.lock().snapshot().cells,
        host.snapshot().cells
    );
    assert_eq!(
        pane.handle.screen.lock().primary_history(),
        host.primary_history()
    );
}

#[test]
fn hosted_screen_only_alternate_accepts_the_visible_grid_without_raw_history() {
    use codux_runtime::runtime_terminal::TerminalHistoryScope;
    let mut host = HeadlessTerminalScreen::new(100, 32, 500);
    // Clear saved lines before entering a full-screen application. The host
    // can prove the active grid, but cannot export paired primary history.
    let seed = b"\x1b[3JPRIVATE\x1b[?1049h\x1b[?1hEDITOR";
    host.process_replay(seed);
    let sample = host
        .paired_baseline_request(200000, 2000)
        .snapshot_with_integrity();
    assert!(sample.retained_generation.is_none() && sample.history.is_none());
    assert!(sample.snapshot.input_mode.alternate_screen);
    let (_, mut first) = baseline(
        &mut HeadlessTerminalScreen::new(100, 32, 500),
        seed.len(),
        1,
    );
    let proof = first.history_proof.as_mut().unwrap();
    proof.history_scope = TerminalHistoryScope::Screen;
    proof.primary_origin_complete = false;
    proof.buffer_length = 0;
    proof.line_limit_truncated = None;
    proof.char_limit_truncated = None;
    first.screen_data = sample.snapshot.data;
    first.wrapped_rows = sample.snapshot.wrapped_rows;
    let mut pane = TerminalModel::new_for_test(72, 20, 500);
    assert!(pane.apply_verified_hosted_baseline(seed, &first).is_err());
    pane.apply_verified_hosted_baseline(b"", &first).unwrap();
    assert_eq!(
        pane.handle.screen.lock().snapshot().cells,
        host.snapshot().cells
    );
    assert!(pane.handle.live_input_mode().alternate_screen);
    assert!(pane.handle.live_input_mode().application_cursor);
    assert_eq!(pane.hosted_recovery_watermark, Some(seed.len()));
    pane.process_output_data(b"-OK", false);
    assert!(text(&pane).contains("EDITOR-OK"));
    assert!(pane.apply_verified_hosted_baseline(b"", &first).is_err());
    pane.process_output_data(b"\x1b[?1049lPROMPT", false);
    assert!(!pane.handle.live_input_mode().alternate_screen);
    assert!(text(&pane).contains("PROMPT"));
    assert!(!text(&pane).contains("PRIVATE"));
    assert!(pane.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_screen_only_initial_attach_replaces_a_deferred_layout_once() {
    use codux_runtime::runtime_terminal::TerminalHistoryScope;
    let mut host = HeadlessTerminalScreen::new(110, 28, 500);
    host.process_replay(b"Windows prompt");
    let (_, mut first) = baseline(&mut host, 14, 1);
    let proof = first.history_proof.as_mut().unwrap();
    proof.history_scope = TerminalHistoryScope::Screen;
    proof.primary_origin_complete = false;
    proof.buffer_length = 0;
    let mut pane = TerminalModel::new_for_test(80, 24, 500);
    pane.events
        .push_back(TerminalInternalEvent::Resize { cols: 60, rows: 16 });
    pane.apply_verified_hosted_baseline(b"", &first).unwrap();
    pane.apply_model_events();
    assert_eq!(pane.dimensions(), (110, 28));
    assert_eq!(pane.handle.screen.lock().snapshot(), host.snapshot());
    assert!(pane.apply_verified_hosted_baseline(b"", &first).is_err());
    assert!(pane.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_grid_mismatch_cannot_overwrite_content_or_install_invalid_candidates() {
    let mut host = HeadlessTerminalScreen::new(100, 32, 500);
    host.process_replay(b"remote");
    let (history, first) = baseline(&mut host, 6, 1);
    let mut pane = TerminalModel::new_for_test(80, 24, 500);
    let empty = pane.handle.screen.lock().snapshot();
    let mut invalid = baseline(&mut host, 6, 1).1;
    invalid.history_proof.as_mut().unwrap().cols = usize::MAX;
    assert!(
        pane.apply_verified_hosted_baseline(history.as_bytes(), &invalid)
            .is_err()
    );
    invalid = baseline(&mut host, 6, 1).1;
    invalid.wrapped_rows.pop();
    assert!(
        pane.apply_verified_hosted_baseline(history.as_bytes(), &invalid)
            .is_err()
    );
    invalid = baseline(&mut host, 6, 1).1;
    invalid.screen_data = "\x1b[?1049hbad".into();
    assert!(
        pane.apply_verified_hosted_baseline(history.as_bytes(), &invalid)
            .is_err()
    );
    assert_eq!(pane.handle.screen.lock().snapshot(), empty);
    assert_eq!(pane.dimensions(), (80, 24));
    assert_eq!(*pane.handle.engine_dims.lock(), (80, 24));
    assert!(pane.hosted_recovery_instance.is_none());
    pane.process_output_data(b"previous output", false);
    let previous = pane.handle.screen.lock().snapshot();
    assert!(
        pane.apply_verified_hosted_baseline(history.as_bytes(), &first)
            .is_err()
    );
    assert_eq!(pane.handle.screen.lock().snapshot(), previous);
}

fn combination(host_kind: VtBackendKind, renderer: VtBackendKind) {
    let mut host = HeadlessTerminalScreen::new_with_backend(host_kind, 80, 4, 500, None);
    let mut state = model(renderer);
    let pair = (
        host.backend_kind(),
        state.handle.screen.lock().backend_kind(),
    );
    assert_eq!(pair.0, actual_backend(host_kind));
    println!("T41 requested={host_kind:?}/{renderer:?} actual={pair:?}");
    let seed: String = (0..40).map(|row| format!("line-{row:04}\r\n")).collect();
    host.process_replay(seed.as_bytes());
    let (history, first) = baseline(&mut host, seed.len(), 1);
    let before = state.handle.screen.lock().snapshot();
    let restored = state.apply_verified_hosted_baseline(history.as_bytes(), &first);
    if pair.0 == VtBackendKind::Alacritty {
        restored.unwrap();
        assert_eq!(state.handle.screen.lock().snapshot(), host.snapshot());
        assert_eq!(
            state.handle.screen.lock().primary_history(),
            host.primary_history()
        );
        println!("T41 baseline/keyframe PASS");
    } else {
        assert!(
            !first
                .history_proof
                .as_ref()
                .unwrap()
                .primary_origin_complete
        );
        assert_eq!(
            restored.unwrap_err(),
            "Host history integrity proof is incomplete or mismatched"
        );
        assert_eq!(state.handle.screen.lock().snapshot(), before);
        println!("T41 baseline/keyframe GAP: unproved native origin; unchanged receiver");
        // The independent live-parser probe starts from a fresh replay, not an accepted hosted baseline.
        state.process_output_data(seed.as_bytes(), true);
    }
    assert!(state.written_bytes_for_test().is_empty());

    let live = b"T41-LIVE\r\n";
    host.process(live);
    state.process_output_data(live, false);
    assert_eq!(text(&state).matches("T41-LIVE").count(), 1);
    assert!(host.snapshot().data.contains("T41-LIVE"));
    println!(
        "T41 live parser PASS (hosted recovery prerequisite={})",
        pair.0 == VtBackendKind::Alacritty
    );

    // Omit a live interval at the receiver, then attempt authoritative recovery.
    let missing = b"T41-MISSING\r\n";
    host.process(missing);
    assert!(!text(&state).contains("T41-MISSING"));
    let (history, recovered) = baseline(&mut host, seed.len() + live.len() + missing.len(), 3);
    let before = state.handle.screen.lock().snapshot();
    let result = state.apply_verified_hosted_baseline(history.as_bytes(), &recovered);
    if pair.0 == VtBackendKind::Alacritty {
        result.unwrap();
        assert_eq!(text(&state).matches("T41-MISSING").count(), 1);
        assert_eq!(state.handle.screen.lock().snapshot(), host.snapshot());
        println!("T41 missing-interval baseline PASS");
    } else {
        assert!(result.is_err());
        assert_eq!(state.handle.screen.lock().snapshot(), before);
        println!("T41 missing-interval baseline GAP: native origin unproved");
    }

    // The viewport event must resize the actual desktop engine before the TUI repaint.
    host.resize(60, 6);
    assert!(state.apply_ui_event(TerminalUiEvent::Viewport {
        remote_owner: true,
        generation: 2,
        cols: 60,
        rows: 6,
    }));
    state.apply_model_events();
    assert!(state.remote_viewer);
    assert_eq!(state.viewport_generation, 2);
    let repaint = b"\x1b[?1049h\x1b[2J\x1b[3;4HT41-HANDOFF";
    host.process(repaint);
    state.process_output_data(repaint, false);
    assert_eq!(text(&state).matches("T41-HANDOFF").count(), 1);
    let snap = state.handle.screen.lock().snapshot();
    assert_eq!((snap.cols, snap.rows), (60, 6));
    assert!(snap.input_mode.alternate_screen);
    assert!(state.apply_ui_event(TerminalUiEvent::Viewport {
        remote_owner: false,
        generation: 3,
        cols: 60,
        rows: 6,
    }));
    assert!(!state.remote_viewer);
    assert_eq!(state.viewport_generation, 3);
    assert_eq!(state.handle.screen.lock().backend_kind(), pair.1);
    assert_eq!(host.backend_kind(), pair.0);
    assert!(state.written_bytes_for_test().is_empty());
    println!("T41 viewport event/repaint PASS");
}

#[test]
fn t41_matrix_alacritty_alacritty() {
    combination(VtBackendKind::Alacritty, VtBackendKind::Alacritty);
}
#[test]
fn t41_matrix_alacritty_ghostty() {
    combination(VtBackendKind::Alacritty, VtBackendKind::Ghostty);
}
#[test]
fn t41_matrix_ghostty_alacritty() {
    combination(VtBackendKind::Ghostty, VtBackendKind::Alacritty);
}
#[test]
fn t41_matrix_ghostty_ghostty() {
    combination(VtBackendKind::Ghostty, VtBackendKind::Ghostty);
}
