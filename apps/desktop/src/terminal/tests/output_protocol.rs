use super::super::*;

#[test]
fn tracks_synchronized_output_across_chunks() {
    let mut depth = 0;
    let mut tail = Vec::new();

    assert_eq!(
        update_synchronized_output_state(b"\x1b[?202", &mut depth, &mut tail),
        SyncOutputUpdate::default()
    );
    assert_eq!(depth, 0);

    assert_eq!(
        update_synchronized_output_state(b"6hpartial frame", &mut depth, &mut tail),
        SyncOutputUpdate {
            entered_from_idle: true,
            exited_to_idle: false,
            should_notify: false,
        }
    );
    assert_eq!(depth, 1);

    assert_eq!(
        update_synchronized_output_state(b"done\x1b[?2026l", &mut depth, &mut tail),
        SyncOutputUpdate {
            entered_from_idle: false,
            exited_to_idle: true,
            should_notify: true,
        }
    );
    assert_eq!(depth, 0);
}
#[test]
fn reports_notify_when_synchronized_output_ends() {
    let mut depth = 0;
    let mut tail = Vec::new();

    assert_eq!(
        update_synchronized_output_state(b"\x1b[?2026hframe\x1b[?2026l", &mut depth, &mut tail),
        SyncOutputUpdate {
            entered_from_idle: true,
            exited_to_idle: true,
            should_notify: true,
        }
    );
    assert_eq!(depth, 0);
}
#[test]
fn tracks_nested_synchronized_output() {
    let mut depth = 0;
    let mut tail = Vec::new();

    assert_eq!(
        update_synchronized_output_state(
            b"\x1b[?2026houter\x1b[?2026hinner",
            &mut depth,
            &mut tail,
        ),
        SyncOutputUpdate {
            entered_from_idle: true,
            exited_to_idle: false,
            should_notify: false,
        }
    );
    assert_eq!(depth, 2);

    assert_eq!(
        update_synchronized_output_state(b"\x1b[?2026l", &mut depth, &mut tail),
        SyncOutputUpdate {
            entered_from_idle: false,
            exited_to_idle: false,
            should_notify: true,
        }
    );
    assert_eq!(depth, 1);

    assert_eq!(
        update_synchronized_output_state(b"\x1b[?2026l", &mut depth, &mut tail),
        SyncOutputUpdate {
            entered_from_idle: false,
            exited_to_idle: true,
            should_notify: true,
        }
    );
    assert_eq!(depth, 0);
}
#[test]
fn protocol_flags_detect_cursor_and_color_requests() {
    assert_eq!(
        terminal_protocol_flags(b"\x1b[?25lhello\x1b[?25h\x1b]10;?\x07\x1b]11;?\x07"),
        TerminalProtocolFlags {
            show_cursor: true,
            hide_cursor: true,
            osc_10_request: true,
            osc_11_request: true,
        }
    );
}
#[test]
fn color_scheme_protocol_tracks_subscription_and_queries_across_chunks() {
    let mut state = TerminalColorSchemeState::default();

    assert_eq!(
        update_terminal_color_scheme_state(b"\x1b[?203", &mut state),
        TerminalColorSchemeUpdate::default()
    );
    assert!(!state.updates_enabled);

    assert_eq!(
        update_terminal_color_scheme_state(b"1h\x1b[?996n", &mut state),
        TerminalColorSchemeUpdate {
            enabled: true,
            disabled: false,
            query_count: 1,
            ..TerminalColorSchemeUpdate::default()
        }
    );
    assert!(state.updates_enabled);

    assert_eq!(
        update_terminal_color_scheme_state(b"\x1b[?2031l", &mut state),
        TerminalColorSchemeUpdate {
            enabled: false,
            disabled: true,
            query_count: 0,
            ..TerminalColorSchemeUpdate::default()
        }
    );
    assert!(!state.updates_enabled);
}
#[test]
fn osc_notifications_parse_titles_chunks_and_skip_progress() {
    let mut tail = Vec::new();

    // OSC 9 body, OSC 777 title;body, ConEmu progress filtered out.
    let found = scan_terminal_osc_notifications(
        b"\x1b]9;done building\x07\x1b]777;notify;Build;finished ok\x1b\\\x1b]9;4;1;50\x07",
        &mut tail,
    );
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].title, None);
    assert_eq!(found[0].body, "done building");
    assert_eq!(found[1].title.as_deref(), Some("Build"));
    assert_eq!(found[1].body, "finished ok");

    // A sequence split across reads is carried in the tail and reported once.
    let first = scan_terminal_osc_notifications(b"\x1b]9;par", &mut tail);
    assert!(first.is_empty());
    let second = scan_terminal_osc_notifications(b"tial\x07", &mut tail);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].body, "partial");
    let third = scan_terminal_osc_notifications(b"no sequences here", &mut tail);
    assert!(third.is_empty());
}
#[test]
fn color_scheme_report_matches_xterm_codes() {
    assert_eq!(
        terminal_color_scheme_report_for(ColorPalette::default().is_dark()),
        b"\x1b[?997;1n"
    );

    let light = ColorPalette::builder()
        .background(0xee, 0xee, 0xee)
        .foreground(0x11, 0x11, 0x11)
        .build();
    assert_eq!(
        terminal_color_scheme_report_for(light.is_dark()),
        b"\x1b[?997;2n"
    );
}
#[test]
fn hosted_history_is_replayed_without_queries_and_preserves_normal_and_alt_grid() {
    let mut state = TerminalModel::new_for_test(80, 24, 100);
    state.process_output_data(b"BASE\r\n", false);
    state.process_output_data(b"GAP\r\n\x1b[?996n\x1b[6n\x1b[c", true);
    assert!(state.written_bytes_for_test().is_empty());
    state.process_output_data(b"\x1b[?1049hALT\x1b[?996n", true);
    let alt = state.handle.screen.lock().snapshot();
    assert!(alt.input_mode.alternate_screen);
    assert!(alt.cells.iter().any(|cell| cell.text == "A"));
    assert!(state.written_bytes_for_test().is_empty());
    state.process_output_data(b"\x1b[?1049lLIVE\x1b[?996n", false);
    let normal = state.handle.screen.lock().snapshot();
    assert!(!normal.input_mode.alternate_screen);
    let text: String = normal.cells.iter().map(|cell| cell.text.as_str()).collect();
    for marker in ["BASE", "GAP", "LIVE"] {
        assert_eq!(text.matches(marker).count(), 1);
    }
    assert_eq!(state.written_bytes_for_test().len(), b"\x1b[?997;1n".len());
}

#[test]
fn output_queue_does_not_merge_historical_queries_into_live_bytes() {
    let mut state = TerminalModel::new_for_test(80, 24, 100);
    for (bytes, replay) in [(b"history".to_vec(), true), (b"\x1b[?996n".to_vec(), true), (b"live".to_vec(), false)] {
        state.enqueue_output(RuntimeTerminalOutput { bytes, replay, baseline: None, recovery_ack: None });
    }
    let first = state.take_pending_output().unwrap();
    assert!(first.replay);
    assert_eq!(first.bytes, b"history\x1b[?996n");
    let second = state.take_pending_output().unwrap();
    assert!(!second.replay);
    assert_eq!(second.bytes, b"live");
    assert!(state.take_pending_output().is_none());
}

#[test]
fn color_scheme_queries_write_current_scheme() {
    let mut state = TerminalModel::new_for_test(10, 4, 100);
    state.colors = ColorPalette::builder()
        .background(0xee, 0xee, 0xee)
        .foreground(0x11, 0x11, 0x11)
        .build();

    state.respond_to_color_scheme_queries(2);

    assert_eq!(state.written_bytes_for_test(), b"\x1b[?997;2n\x1b[?997;2n");
}
// Drive one output chunk through the sync scanner and a snapshot publish,
// the way process_output_bytes + the async publish do in production.
fn feed_and_publish(state: &mut TerminalModel, bytes: &[u8]) {
    let _update = state.update_synchronized_output_state(bytes);
    state.process_bytes(bytes);
    let snapshot = state.handle.screen.lock().snapshot();
    state.publish_completed_snapshot(snapshot, Duration::ZERO);
}

#[test]
fn synchronized_frame_commit_publishes_snapshot_cursor() {
    let mut state = TerminalModel::new_for_test(80, 25, 100);

    // Settled state: prompt drawn, cursor at row 23 col 3 (1-based).
    feed_and_publish(&mut state, b"codex\x1b[23;3H");
    let settled = state.handle.snapshot().cursor;
    assert_eq!((settled.row, settled.col, settled.visible), (22, 2, true));

    // Publish the cursor reported by the terminal engine for this frame. Do
    // not hold an older cursor: Windows TUI input relies on the latest cursor
    // position moving with typed text.
    feed_and_publish(
        &mut state,
        b"\x1b[?2026h\x1b[?25l\x1b[19;2H\x1b[Kworking\x1b[25;31H\x1b[K\x1b[?25h\x1b[?2026l",
    );
    let frame = state.handle.snapshot().cursor;
    assert_eq!((frame.row, frame.col, frame.visible), (24, 30, true));

    // A later correction still publishes normally.
    feed_and_publish(&mut state, b"\x1b[?25l\x1b[24;6H\x1b[?25h");
    let corrected = state.handle.snapshot().cursor;
    assert_eq!(
        (corrected.row, corrected.col, corrected.visible),
        (23, 5, true)
    );
}

#[test]
fn color_scheme_update_reports_theme_change_when_subscribed() {
    let mut state = TerminalModel::new_for_test(10, 4, 100);
    state.color_scheme_state.updates_enabled = true;

    state.update_colors(
        ColorPalette::builder()
            .background(0xee, 0xee, 0xee)
            .foreground(0x11, 0x11, 0x11)
            .build(),
    );
    assert_eq!(state.written_bytes_for_test(), b"\x1b[?997;2n");

    state.update_colors(
        ColorPalette::builder()
            .background(0xdd, 0xdd, 0xdd)
            .foreground(0x22, 0x22, 0x22)
            .build(),
    );
    assert_eq!(state.written_bytes_for_test(), b"\x1b[?997;2n");

    state.update_colors(ColorPalette::default());
    assert_eq!(state.written_bytes_for_test(), b"\x1b[?997;2n\x1b[?997;1n");
}

#[test]
fn hosted_baseline_rebuild_preserves_history_anchor_and_suppresses_queries() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(20, 4, 100);
    let mut host = HeadlessTerminalScreen::new(20, 4, 100);
    let base = "first界\r\nrepeat重\r\nrepeat重\r\n界界界界界界界界界界界\r\nline3\r\nline4\r\nline5\r\n";
    state.process_output_data(base.as_bytes(), false);
    host.process_replay(base.as_bytes());
    state.handle.screen.lock().scroll_to_offset(2);
    let before = state.handle.screen.lock().snapshot();
    let primary_before = state.handle.screen.lock().primary_history().unwrap();
    assert!(primary_before.1.iter().any(|(_, wrapped)| *wrapped));
    host.process_replay(b"GAP\r\nBOUNDARY\r\n");
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let mut history = history.unwrap().into_bytes();
    history.extend_from_slice(b"\x1b[?996n\x1b[6n");
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 1000, has_previous: false,
    };
    assert!(state.apply_hosted_baseline(&history, &baseline).is_ok());
    let after = state.handle.screen.lock().snapshot();
    assert_eq!(before.cells, after.cells);
    assert_eq!(before.wrapped_rows, after.wrapped_rows);
    assert_eq!(after.display_offset, before.display_offset + 2);
    assert!(state.written_bytes_for_test().is_empty());
    let screen = state.handle.screen.lock();
    assert!(screen.primary_history().unwrap().1.starts_with(&primary_before.1));
    let bottom = screen.snapshot_at_offset_request(0).snapshot();
    assert!(bottom.cells.iter().map(|cell| cell.text.as_str()).collect::<String>().contains("BOUNDARY"));
}

#[test]
fn hosted_baseline_retention_failure_keeps_original_screen() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(12, 3, 100);
    state.process_output_data(b"first\r\nsecond\r\nthird\r\nfourth\r\nfifth\r\n", false);
    state.handle.screen.lock().scroll_to_offset(2);
    let before = state.handle.screen.lock().snapshot();
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: "\x1b[?1049l\x1b[2JNEW".into(),
        wrapped_rows: vec![],
        buffer_end: 1000,
        has_previous: false,
    };
    assert!(state.apply_hosted_baseline(b"NEW", &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), before);
}

#[test]
fn hosted_alternate_baseline_requires_complete_raw_history() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(12, 3, 100);
    let raw = b"PRIMARY\r\n\x1b[?1049hALT";
    state.process_output_data(raw, false);
    let before = state.handle.screen.lock().snapshot();
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: "\x1b[?1049h\x1b[2JGAP".into(),
        wrapped_rows: vec![],
        buffer_end: 1000,
        has_previous: true,
    };
    assert!(state.apply_hosted_baseline(raw, &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), before);
}

#[test]
fn hosted_baseline_restores_hidden_primary_history_and_anchor() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(12, 3, 100);
    let mut host = HeadlessTerminalScreen::new(12, 3, 100);
    let base = "repeat界\r\nrepeat界\r\nabcdefghijklmnop\r\nline4\r\nline5\r\n";
    state.process_output_data(base.as_bytes(), false);
    host.process_replay(base.as_bytes());
    state.handle.screen.lock().scroll_to_offset(2);
    let before = state.handle.screen.lock().snapshot();
    state.process_output_data(b"\x1b[?1049hALT", false);
    host.process_replay(b"\x1b[?1049hALT\x1b[?1049lGAP\r\nBOUNDARY\r\n");
    let alt = state.handle.screen.lock().snapshot();
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 1000, has_previous: false,
    };
    assert!(state.apply_hosted_baseline(b"WRONG", &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), alt);
    let history = history.unwrap();
    let changed = history.replace("repeat", "change");
    assert!(state.apply_hosted_baseline(changed.as_bytes(), &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), alt);
    assert!(state.apply_hosted_baseline(history.as_bytes(), &baseline).is_ok());
    let after = state.handle.screen.lock().snapshot();
    assert!(!after.input_mode.alternate_screen);
    assert_eq!(before.cells, after.cells);
    assert_eq!(before.wrapped_rows, after.wrapped_rows);
    assert_eq!(after.display_offset, before.display_offset + 2);
    assert!(state.written_bytes_for_test().is_empty());
}
// A content-equal retained prefix cannot identify old rows.
#[test]
fn hosted_repeated_retention_boundary_requires_row_identity() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(20, 4, 3000);
    let mut host = HeadlessTerminalScreen::new(20, 4, 2000);
    let old = "RPT\r\n".repeat(100) + "BASE\r\n";
    state.process_output_data(old.as_bytes(), false);
    host.process_replay(old.as_bytes());
    state.handle.screen.lock().scroll_to_offset(80);
    let before = state.handle.screen.lock().snapshot();
    let primary_before = state.handle.screen.lock().primary_history().unwrap();
    let bottom_before = state.handle.screen.lock().snapshot_at_offset_request(0).snapshot();
    host.process_replay(("RPT\r\n".repeat(2100) + "GAP\r\n").as_bytes());
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let history = history.unwrap();
    assert!(!history.contains("BASE") && history.contains("GAP"));
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 12000, has_previous: false,
    };
    let result = state.apply_hosted_baseline(history.as_bytes(), &baseline);
    let after = state.handle.screen.lock().snapshot();
    println!("retention diagnostic result={result:?} before lines={} after lines={} anchor={} -> {}", before.total_lines, after.total_lines, before.display_offset, after.display_offset);
    assert!(result.is_err(), "truncated repeated rows cannot prove the old prefix; BASE was discarded");
    assert_eq!(before, after);
    assert_eq!(state.handle.screen.lock().primary_history().unwrap(), primary_before);
    assert_eq!(
        state.handle.screen.lock().snapshot_at_offset_request(0).snapshot(),
        bottom_before
    );
    assert!(state.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_baseline_rejects_saturated_hidden_primary_without_mutating_it() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(20, 4, 3000);
    let mut host = HeadlessTerminalScreen::new(20, 4, 2000);
    let old = "RPT\r\n".repeat(100) + "BASE\r\n";
    state.process_output_data(old.as_bytes(), false);
    host.process_replay(old.as_bytes());
    state.handle.screen.lock().scroll_to_offset(80);
    let normal = state.handle.screen.lock().snapshot();
    state.process_output_data(b"\x1b[?1049hALT", false);
    let before = state.handle.screen.lock().snapshot();
    let primary_before = state.handle.screen.lock().primary_history().unwrap();

    // Save a complete-window response for a later successful recovery.
    host.process_replay(b"GAP\r\n");
    let (complete, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let complete_baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 1000, has_previous: false,
    };
    host.process_replay(("RPT\r\n".repeat(2100) + "GAP\r\n").as_bytes());
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let mut history = history.unwrap();
    assert!(!history.contains("BASE"));
    history.push_str("\x1b[6n\x1b[?996n");
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 12000, has_previous: false,
    };
    assert!(state.apply_hosted_baseline(history.as_bytes(), &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), before);
    assert_eq!(state.handle.screen.lock().primary_history().unwrap(), primary_before);
    assert!(state.written_bytes_for_test().is_empty());

    assert!(state.apply_hosted_baseline(complete.unwrap().as_bytes(), &complete_baseline).is_ok());
    let after = state.handle.screen.lock().snapshot();
    assert!(!after.input_mode.alternate_screen);
    assert_eq!(after.cells, normal.cells);
    assert_eq!(after.display_offset, normal.display_offset + 1);
    assert!(state.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_baseline_rejects_candidate_local_scrollback_saturation() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut state = TerminalModel::new_for_test(20, 4, 20);
    let mut host = HeadlessTerminalScreen::new(20, 4, 2000);
    let old = "RPT\r\n".repeat(10) + "BASE\r\n";
    state.process_output_data(old.as_bytes(), false);
    host.process_replay(old.as_bytes());
    state.handle.screen.lock().scroll_to_offset(5);
    let before = state.handle.screen.lock().snapshot();
    let primary_before = state.handle.screen.lock().primary_history().unwrap();
    host.process_replay(("RPT\r\n".repeat(30) + "GAP\r\n").as_bytes());
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let history = history.unwrap();
    assert!(history.contains("BASE"));
    let baseline = RuntimeTerminalBaseline {
        history_proof: None,
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 1000, has_previous: false,
    };
    assert!(state.apply_hosted_baseline(history.as_bytes(), &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), before);
    assert_eq!(state.handle.screen.lock().primary_history().unwrap(), primary_before);
    assert!(state.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_baseline_wire_cannot_distinguish_smaller_host_retention_origin() {
    let mut complete = HeadlessTerminalScreen::new(20, 4, 100);
    let mut truncated = HeadlessTerminalScreen::new(20, 4, 20);
    let old = "RPT\r\n".repeat(10);
    complete.process_replay(old.as_bytes());
    truncated.process_replay(old.as_bytes());
    let short = "RPT\r\n".repeat(12) + "GAP\r\n";
    let long = "RPT\r\n".repeat(60) + "GAP\r\n";
    // No-op bytes can equalize the raw character watermark without adding rows.
    let padding = "\0".repeat(long.len() - short.len());
    let short = short + &padding;
    assert_eq!(short.chars().count(), long.chars().count());
    complete.process_replay(short.as_bytes());
    truncated.process_replay(long.as_bytes());
    let (complete_history, complete_key) =
        complete.baseline_snapshot_request(200000, 2000, None).snapshot();
    let (truncated_history, truncated_key) =
        truncated.baseline_snapshot_request(200000, 2000, None).snapshot();
    assert_eq!(complete_key.total_lines, 24);
    assert_eq!(complete_history, truncated_history);
    assert_eq!(complete_key, truncated_key);
}

#[test]
fn hosted_retained_recovery_rejects_a_new_origin_even_with_identical_cells() {
    use codux_runtime::runtime_terminal::{
        RuntimeTerminalBaseline, TerminalHistoryProof, TerminalHistoryScope,
    };
    let mut state = TerminalModel::new_for_test(20, 4, 100);
    let mut host = HeadlessTerminalScreen::new(20, 4, 100);
    host.process_replay("RPT\r\n".repeat(12).as_bytes());
    let sample = host
        .paired_baseline_request(20000, 100)
        .snapshot_with_integrity();
    let generation = sample.retained_generation.unwrap();
    let history = sample.history.unwrap().data;
    let mut baseline = RuntimeTerminalBaseline {
        history_proof: Some(TerminalHistoryProof {
            version: 1,
            session_id: "s".into(),
            session_instance_id: "instance".into(),
            request_id: "r".into(),
            baseline_id: "b".into(),
            cols: 20,
            rows: 4,
            margin_rows: 0,
            margin_rows_below: 0,
            buffer_end: 100,
            buffer_length: history.chars().count(),
            output_seq: 1,
            primary_origin_complete: false,
            line_limit_truncated: Some(false),
            char_limit_truncated: Some(false),
            history_scope: TerminalHistoryScope::Retained {
                generation,
                alternate: false,
            },
        }),
        screen_data: sample.snapshot.data,
        wrapped_rows: sample.snapshot.wrapped_rows,
        buffer_end: 100,
        has_previous: false,
    };
    state
        .apply_verified_hosted_baseline(history.as_bytes(), &baseline)
        .unwrap();
    state.handle.screen.lock().scroll_to_offset(5);
    let before = state.handle.screen.lock().snapshot();
    for (generation, alternate) in [(generation + 1, false), (generation, true), (0, false)] {
        baseline.history_proof.as_mut().unwrap().history_scope = TerminalHistoryScope::Retained {
            generation,
            alternate,
        };
        assert!(
            state
                .apply_verified_hosted_baseline(history.as_bytes(), &baseline)
                .is_err()
        );
        assert_eq!(state.handle.screen.lock().snapshot(), before);
    }
    assert_eq!(state.hosted_grid_generation, Some(generation));
    assert!(state.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_verified_history_rejects_unknown_and_mismatched_origin_before_install() {
    use codux_runtime::runtime_terminal::{RuntimeTerminalBaseline, TerminalHistoryProof};
    let mut state = TerminalModel::new_for_test(20, 4, 100);
    let mut host = HeadlessTerminalScreen::new(20, 4, 100);
    let old = "RPT\r\n".repeat(10);
    state.process_output_data(old.as_bytes(), false);
    host.process_replay(old.as_bytes());
    state.handle.screen.lock().scroll_to_offset(5);
    state.start_selection(TerminalSelectionPoint { line: 0, col: 0 });
    state.update_selection(TerminalSelectionPoint { line: 0, col: 2 });
    let selected = state.selected_text();
    let selection = state.selection_range();
    let before = state.handle.screen.lock().snapshot();
    let before_history = state.handle.screen.lock().primary_history();
    host.process_replay(b"GAP\r\n");
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let history = history.unwrap();
    let mut baseline = RuntimeTerminalBaseline {
        history_proof: None, screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: 100, has_previous: false,
    };
    let proof = TerminalHistoryProof {
        version: 1, session_id: "s".into(), session_instance_id: "instance".into(),
        request_id: "r".into(), baseline_id: "b".into(), cols: 20, rows: 4,
        margin_rows: 0, margin_rows_below: 0, buffer_end: 100,
        buffer_length: history.chars().count(), output_seq: 1, primary_origin_complete: true,
        line_limit_truncated: Some(false), char_limit_truncated: Some(false),
        history_scope: Default::default(),
    };
    assert!(state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).is_err());
    baseline.history_proof = Some(proof.clone());
    baseline.history_proof.as_mut().unwrap().primary_origin_complete = false;
    assert!(state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).is_err());
    baseline.history_proof = Some(proof.clone());
    baseline.history_proof.as_mut().unwrap().cols = 21;
    assert!(state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), before);
    assert_eq!(state.handle.screen.lock().primary_history(), before_history);
    assert_eq!(state.selected_text(), selected);
    assert_eq!(state.selection_range(), selection);
    baseline.history_proof = Some(proof);
    assert!(state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).is_ok());
    let accepted = state.handle.screen.lock().snapshot();
    baseline.history_proof.as_mut().unwrap().session_instance_id = "other".into();
    assert!(state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).is_err());
    assert_eq!(state.handle.screen.lock().snapshot(), accepted);
    assert!(state.written_bytes_for_test().is_empty());
}

#[test]
fn hosted_ghostty_client_rejects_truncated_long_history() {
    use codux_runtime::runtime_terminal::{RuntimeTerminalBaseline, TerminalHistoryProof};
    use codux_terminal_core::VtBackendKind;
    let mut state = TerminalModel::new_for_test(80, 4, 500);
    let client = HeadlessTerminalScreen::new_with_backend(VtBackendKind::Ghostty, 80, 4, 500, None);
    if client.backend_kind() != VtBackendKind::Ghostty {
        assert!(std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_none(), "Ghostty required for this test run");
        assert_eq!(client.backend_kind(), VtBackendKind::Alacritty);
        return;
    }
    assert_eq!(client.backend_kind(), VtBackendKind::Ghostty);
    *state.handle.screen.lock() = client;
    let mut host = HeadlessTerminalScreen::new(80, 4, 1000);
    for row in 0..600 {
        host.process_replay(format!("line-{row:04}\r\n").as_bytes());
    }
    let export = host.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
    assert!(export.primary_origin_complete);
    let history = export.history.unwrap().data;
    let key = export.snapshot;
    assert_eq!(key.total_lines - key.rows, 597);
    let end = history.chars().count();
    let baseline = RuntimeTerminalBaseline {
        history_proof: Some(TerminalHistoryProof {
            version: 1, session_id: "s".into(), session_instance_id: "instance".into(),
            request_id: "r".into(), baseline_id: "b".into(), cols: 80, rows: 4,
            margin_rows: 0, margin_rows_below: 0, buffer_end: end,
            buffer_length: end, output_seq: 1, primary_origin_complete: true,
            line_limit_truncated: Some(false), char_limit_truncated: Some(false),
            history_scope: Default::default(),
        }),
        screen_data: key.data, wrapped_rows: key.wrapped_rows,
        buffer_end: end, has_previous: false,
    };
    let before = state.handle.screen.lock().snapshot();
    let error = state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).unwrap_err();
    assert_eq!(error, "Host baseline history cannot be retained exactly by Ghostty");
    assert_eq!(state.handle.screen.lock().snapshot(), before);
    state.process_output_data("local marker\r\n".repeat(10).as_bytes(), false);
    state.handle.screen.lock().scroll_to_offset(3);
    let before = state.handle.screen.lock().snapshot();
    let before_history = state.handle.screen.lock().primary_history();
    assert!(before.total_lines > before.rows);
    assert_eq!(state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).unwrap_err(), error);
    assert_eq!(state.handle.screen.lock().snapshot(), before);
    assert_eq!(state.handle.screen.lock().primary_history(), before_history);
    assert!(state.written_bytes_for_test().is_empty());
}
#[test]
fn hosted_ghostty_client_accepts_exact_short_history() {
    use codux_runtime::runtime_terminal::{RuntimeTerminalBaseline, TerminalHistoryProof};
    use codux_terminal_core::VtBackendKind;
    let mut state = TerminalModel::new_for_test(80, 4, 500);
    let client = HeadlessTerminalScreen::new_with_backend(VtBackendKind::Ghostty, 80, 4, 500, None);
    if client.backend_kind() != VtBackendKind::Ghostty {
        assert!(std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_none(), "Ghostty required for this test run");
        return;
    }
    *state.handle.screen.lock() = client;
    let mut host = HeadlessTerminalScreen::new(80, 4, 500);
    for row in 0..40 {
        host.process_replay(format!("line-{row:04}\r\n").as_bytes());
    }
    let exported = host.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
    assert!(exported.primary_origin_complete);
    let history = exported.history.unwrap().data;
    let key = exported.snapshot;
    let end = history.chars().count();
    let baseline = RuntimeTerminalBaseline {
        history_proof: Some(TerminalHistoryProof {
            version: 1, session_id: "s".into(), session_instance_id: "instance".into(),
            request_id: "r".into(), baseline_id: "b".into(), cols: 80, rows: 4,
            margin_rows: 0, margin_rows_below: 0, buffer_end: end,
            buffer_length: end, output_seq: 1, primary_origin_complete: true,
            line_limit_truncated: Some(false), char_limit_truncated: Some(false),
            history_scope: Default::default(),
        }),
        screen_data: key.data.clone(), wrapped_rows: key.wrapped_rows.clone(),
        buffer_end: end, has_previous: false,
    };
    state.apply_verified_hosted_baseline(history.as_bytes(), &baseline).unwrap();
    assert_eq!(state.handle.screen.lock().snapshot(), key);
    assert_eq!(state.handle.screen.lock().primary_history(), host.primary_history());
    assert!(state.written_bytes_for_test().is_empty());
}
