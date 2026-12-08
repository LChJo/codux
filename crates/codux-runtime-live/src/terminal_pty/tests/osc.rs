use super::*;

fn watcher_fixture(
    tag: &str,
) -> (
    std::path::PathBuf,
    Arc<AIRuntimeBridge>,
    String,
    AIRuntimeTerminalOutputWatcher,
) {
    let dir = std::env::temp_dir().join(format!("codux-{tag}-{}", Uuid::new_v4()));
    let bridge = Arc::new(AIRuntimeBridge::with_paths(
        dir.join("root"),
        dir.join("temp"),
        dir.join("home"),
    ));
    bridge.ensure_started().expect("runtime should start");
    let terminal_id = format!("test-{tag}-{}", Uuid::new_v4());
    let binding = AIRuntimeTerminalBinding {
        root_project_id: Some("project-1".to_string()),
        worktree_id: Some("worktree-1".to_string()),
        terminal_id: terminal_id.clone(),
        project_id: "worktree-1".to_string(),
        slot_id: "slot-1".to_string(),
        title: "Terminal".to_string(),
        cwd: "/tmp/project".to_string(),
        tool: None,
        is_active: false,
        session_key: Some("session-1".to_string()),
        terminal_instance_id: Some("terminal-instance-1".to_string()),
    };
    let watcher = AIRuntimeTerminalOutputWatcher::new(binding, Arc::clone(&bridge));
    (dir, bridge, terminal_id, watcher)
}

fn push_output(watcher: &mut AIRuntimeTerminalOutputWatcher, terminal_id: &str, bytes: &[u8]) {
    watcher.handle_terminal_event(&TerminalEvent::Output {
        session_id: terminal_id.to_string(),
        text: String::new(),
        bytes: bytes.to_vec(),
        buffer_length: bytes.len(),
        buffer_end: bytes.len(),
    });
}

fn push_exit(watcher: &mut AIRuntimeTerminalOutputWatcher, terminal_id: &str) {
    watcher.handle_terminal_event(&TerminalEvent::Exit {
        session_id: terminal_id.to_string(),
        exit_code: Some(0),
    });
}

#[test]
fn pi_program_status_tracks_turns_while_shell_command_is_running() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("pi-program-status");
    let replies = Arc::new(parking_lot::Mutex::new(Vec::new()));
    let received = Arc::clone(&replies);
    watcher.program_status_responder = Some(Arc::new(move |bytes| {
        received.lock().extend_from_slice(bytes);
    }));
    push_output(&mut watcher, &terminal_id, b"\x1b]75");
    push_output(&mut watcher, &terminal_id, b"01;?\x1b\\");
    assert_eq!(replies.lock().as_slice(), PROGRAM_STATUS_REPLY);
    push_output(&mut watcher, &terminal_id, b"\x1b]133;C\x07");
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);

    // Joi/Pi keeps the interactive process alive between agent turns.
    for (report, expected) in [
        ("idle", TerminalStatusState::Idle),
        ("working", TerminalStatusState::Working),
        ("blocked", TerminalStatusState::Waiting),
        ("working", TerminalStatusState::Working),
        ("done", TerminalStatusState::Completed),
        ("idle", TerminalStatusState::Idle),
        ("working", TerminalStatusState::Working),
        ("error", TerminalStatusState::Error),
        ("idle", TerminalStatusState::Idle),
        ("working", TerminalStatusState::Working),
        ("idle", TerminalStatusState::Idle),
    ] {
        // Older progress hints sharing the same output read must not override
        // the explicit lifecycle, and BEL must not swallow the preceding ST.
        let sequence = format!("\x1b]7501;state={report}:app=pi\x1b\\\x1b]9;4;3\x07");
        push_output(&mut watcher, &terminal_id, sequence.as_bytes());
        let status = wait_for_terminal_status(&bridge, &terminal_id, expected);
        assert_eq!(status.source, "terminal-program-status-osc");
    }
    assert!(bridge.terminal_statuses_snapshot().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(windows)]
#[test]
#[ignore = "requires installed Joi CLI and Node paths; offline, no model request"]
fn joi_installed_tui_negotiates_program_status_over_pty() {
    let node = std::env::var("CODUX_TEST_JOI_NODE").expect("Node executable path");
    let cli = std::env::var("CODUX_TEST_JOI_CLI").expect("Joi CLI script path");
    let dir = std::env::temp_dir().join(format!("codux-joi-pty-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let bridge = Arc::new(AIRuntimeBridge::with_paths(
        dir.join("root"),
        dir.join("temp"),
        dir.join("home"),
    ));
    let manager = TerminalManager::with_ai_runtime(Arc::clone(&bridge));
    let (session, rx) = manager.attach_or_create_with_context(
        TerminalPtyConfig {
            shell: Some("powershell.exe".into()),
            command: Some(format!("& '{node}' '{cli}' --agent-dir '{}' --offline --no-session --no-approve --no-extensions", dir.join("agent").display())),
            cwd: Some(dir.to_string_lossy().into_owned()),
            env: Some(HashMap::from([("PI_PROGRAM_STATUS".into(), "".into())])),
            ..Default::default()
        }, None, Arc::new(|_| true),
    ).unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut status = None;
    let mut output = Vec::new();
    while Instant::now() < deadline && status.is_none() {
        for bytes in rx.try_iter() {
            output.extend(bytes);
        }
        for event in bridge.drain_supervisor_events() {
            if let AIRuntimeSupervisorEvent::TerminalStatus { status: candidate } = event {
                if candidate.terminal_id == session.id()
                    && candidate.source == "terminal-program-status-osc"
                {
                    status = Some(candidate.state);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    manager
        .kill_and_wait(session.id(), Duration::from_secs(5))
        .unwrap();
    let _ = std::fs::remove_dir_all(dir);
    let query_seen = output
        .windows(b"\x1b]7501;?".len())
        .any(|w| w == b"\x1b]7501;?");
    let report_seen = output
        .windows(b"\x1b]7501;state=".len())
        .any(|w| w == b"\x1b]7501;state=");
    assert!(
        query_seen && report_seen,
        "expected a native Joi query and report"
    );
    assert!(
        matches!(
            status,
            Some(TerminalStatusState::Idle | TerminalStatusState::Waiting)
        ),
        "Joi did not report an initial idle or blocked state: {status:?}, query={query_seen}, report={report_seen}, bytes={}",
        output.len()
    );
}

#[test]
fn pi_program_status_parser_handles_split_metadata_and_ignores_child_records() {
    let mut parser = TerminalOscParser::default();
    assert!(parser.push(b"\x1b]7501;state=done:id=child\x07").is_empty());
    assert!(parser.push(b"\x1b]7501;state=unknown\x07").is_empty());
    let report = format!(
        "\x1b]7501;state=working:app=pi:msg={}\x1b\\",
        "YWFh".repeat(300)
    );
    assert!(parser.push(&report.as_bytes()[..700]).is_empty());
    assert_eq!(
        parser.push(&report.as_bytes()[700..]),
        vec![TerminalOscEvent::ProgramStatus(
            TerminalProgramStatus::Working
        )]
    );
}

#[test]
fn terminal_progress_osc_emits_working_status_without_session_mutation() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-progress-start");

    push_output(&mut watcher, &terminal_id, b"\x1b]9;4;3\x07");

    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    assert_eq!(status.source, "terminal-progress-osc");
    assert_eq!(status.project_id.as_deref(), Some("project-1"));
    assert_eq!(status.worktree_id.as_deref(), Some("worktree-1"));
    assert!(bridge.runtime_state_snapshot().sessions.is_empty());

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_progress_osc_emits_completed_status() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-progress-idle");

    push_output(&mut watcher, &terminal_id, b"\x1b]9;4;0\x07");

    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Completed);
    assert_eq!(status.source, "terminal-progress-osc");
    assert_eq!(bridge.terminal_statuses_snapshot(), vec![status.clone()]);

    assert!(bridge.drain_supervisor_events().is_empty());
    assert_eq!(bridge.terminal_statuses_snapshot(), vec![status]);
    assert!(!bridge.remove_session(&terminal_id));
    assert!(bridge.terminal_statuses_snapshot().is_empty());

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_status_snapshot_rejects_older_updates() {
    let (dir, bridge, terminal_id, _watcher) = watcher_fixture("terminal-status-order");
    let latest = TerminalStatusEvent {
        terminal_id: terminal_id.clone(),
        terminal_instance_id: Some("terminal-instance-1".to_string()),
        project_id: Some("project-1".to_string()),
        worktree_id: Some("worktree-1".to_string()),
        state: TerminalStatusState::Completed,
        updated_at: 20.0,
        source: "terminal-progress-osc".to_string(),
    };
    let mut older = latest.clone();
    older.state = TerminalStatusState::Working;
    older.updated_at = 10.0;

    bridge.submit_terminal_status(latest.clone()).unwrap();
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Completed);
    bridge.submit_terminal_status(older).unwrap();
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);

    assert_eq!(bridge.terminal_statuses_snapshot(), vec![latest]);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_status_snapshot_rejects_older_idle_clear() {
    let (dir, bridge, terminal_id, _watcher) = watcher_fixture("terminal-status-idle-order");
    let working = TerminalStatusEvent {
        terminal_id: terminal_id.clone(),
        terminal_instance_id: Some("terminal-instance-1".to_string()),
        project_id: Some("project-1".to_string()),
        worktree_id: Some("worktree-1".to_string()),
        state: TerminalStatusState::Working,
        updated_at: 20.0,
        source: "terminal-progress-osc".to_string(),
    };
    let mut older_idle = working.clone();
    older_idle.state = TerminalStatusState::Idle;
    older_idle.updated_at = 10.0;
    older_idle.source = "terminal-command-osc".to_string();

    bridge.submit_terminal_status(working.clone()).unwrap();
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    bridge.submit_terminal_status(older_idle).unwrap();
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);

    assert_eq!(bridge.terminal_statuses_snapshot(), vec![working]);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_command_osc_does_not_replace_ai_status_snapshot() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-status-command");

    push_output(&mut watcher, &terminal_id, b"\x1b]9;4;0\x07");
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Completed);

    push_output(
        &mut watcher,
        &terminal_id,
        b"\x1b]133;C\x07\x1b]133;D;0\x07\x1b]133;A\x07",
    );
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);

    let statuses = bridge.terminal_statuses_snapshot();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].terminal_id, terminal_id);
    assert_eq!(statuses[0].state, TerminalStatusState::Completed);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_notification_osc_emits_waiting_status() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-notification");

    push_output(
        &mut watcher,
        &terminal_id,
        b"\x1b]9;Approval requested: npm install\x07",
    );

    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Waiting);
    assert_eq!(status.source, "terminal-notification-osc");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_notification_osc_survives_chunk_split() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-split");

    // Split beyond the old 32-byte tail so the prefix must survive the read gap.
    let sequence = b"\x1b]9;Approval requested: allow codex to run cargo build --release\x07";
    let (first, second) = sequence.split_at(48);
    for chunk in [first, second] {
        push_output(&mut watcher, &terminal_id, chunk);
    }

    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Waiting);
    assert_eq!(status.source, "terminal-notification-osc");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn oversized_unterminated_osc_is_dropped_and_parser_recovers() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-oversized");

    let mut oversized = b"\x1b]9;".to_vec();
    oversized.extend(std::iter::repeat_n(b'x', 2048));
    push_output(&mut watcher, &terminal_id, &oversized);
    push_output(&mut watcher, &terminal_id, b"\x1b]9;4;3\x07");

    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    assert_eq!(status.source, "terminal-progress-osc");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_command_osc_drives_working_then_clears() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-command");

    // A (prompt) is ignored, C starts the command, D;exit ends it.
    push_output(&mut watcher, &terminal_id, b"\x1b]133;A\x07\x1b]133;C\x07");
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    assert_eq!(status.source, "terminal-command-osc");

    push_output(
        &mut watcher,
        &terminal_id,
        b"\x1b]133;D;0\x07\x1b]133;A\x07",
    );
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);
    assert_eq!(status.source, "terminal-command-osc");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn shell_prompt_clears_stale_ai_working_without_command_finish() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-prompt-clear");

    push_output(&mut watcher, &terminal_id, b"\x1b]9;4;3\x07");
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);

    push_output(&mut watcher, &terminal_id, b"\x1b]133;A\x07");
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);
    assert_eq!(status.source, "terminal-command-osc");
    assert!(bridge.terminal_statuses_snapshot().is_empty());

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_exit_clears_stale_title_working() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-exit-clear");

    push_output(&mut watcher, &terminal_id, "\x1b]0;⠋ | Data\x07".as_bytes());
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);

    push_exit(&mut watcher, &terminal_id);
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);
    assert_eq!(status.source, "terminal-lifecycle");
    assert!(bridge.terminal_statuses_snapshot().is_empty());

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_command_osc_survives_chunk_split() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-command-split");

    // Split inside the "133;" prefix so the tail must carry the partial OSC.
    for chunk in [b"\x1b]13".as_slice(), b"3;C\x07".as_slice()] {
        push_output(&mut watcher, &terminal_id, chunk);
    }

    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    assert_eq!(status.source, "terminal-command-osc");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn terminal_title_spinner_drives_turn_level_status() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-title");

    // Plain startup title emits nothing; the braille spinner starts the turn.
    push_output(&mut watcher, &terminal_id, "\x1b]0;Data\x07".as_bytes());
    push_output(
        &mut watcher,
        &terminal_id,
        "\x1b]0;⠋ | Data\x07\x1b]0;⠙ | Data\x07".as_bytes(),
    );
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    assert_eq!(status.source, "terminal-title-osc");
    assert!(bridge.drain_supervisor_events().is_empty());

    // Repeated spinner frames are rendering updates, not lifecycle changes.
    push_output(
        &mut watcher,
        &terminal_id,
        "\x1b]0;⠹ | Data\x07\x1b]0;⠸ | Data\x07".as_bytes(),
    );
    assert!(bridge.drain_supervisor_events().is_empty());

    // Blocked on approval: both blink phases map to one Waiting.
    push_output(
        &mut watcher,
        &terminal_id,
        "\x1b]0;[ ! ] Action Required | Data\x07\x1b]0;[ . ] Action Required | Data\x07".as_bytes(),
    );
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Waiting);
    assert_eq!(status.source, "terminal-title-osc");

    // Approved: spinner returns. A plain title later withdraws the hint.
    push_output(&mut watcher, &terminal_id, "\x1b]0;⠹ | Data\x07".as_bytes());
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);
    push_output(&mut watcher, &terminal_id, "\x1b]0;Data\x07".as_bytes());
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);
    assert_eq!(status.source, "terminal-title-osc");

    // Reordered title items: the spinner counts anywhere, not just leading.
    push_output(&mut watcher, &terminal_id, "\x1b]0;Data | ⠼\x07".as_bytes());
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Working);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn dismissed_action_required_title_clears_instead_of_completing() {
    let (dir, bridge, terminal_id, mut watcher) = watcher_fixture("terminal-osc-title-dismiss");

    push_output(
        &mut watcher,
        &terminal_id,
        "\x1b]0;[ ! ] Action Required | Data\x07".as_bytes(),
    );
    wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Waiting);

    push_output(&mut watcher, &terminal_id, "\x1b]0;Data\x07".as_bytes());
    let status = wait_for_terminal_status(&bridge, &terminal_id, TerminalStatusState::Idle);
    assert_eq!(status.source, "terminal-title-osc");

    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn terminal_output_refreshes_kiro_screen_signal_without_poll() {
    let dir = std::env::temp_dir().join(format!(
        "codux-kiro-terminal-screen-signal-{}",
        Uuid::new_v4()
    ));
    let bridge = Arc::new(AIRuntimeBridge::with_paths(
        dir.join("root"),
        dir.join("temp"),
        dir.join("home"),
    ));
    bridge.ensure_started().expect("runtime should start");
    let terminal_id = format!("test-kiro-terminal-{}", Uuid::new_v4());
    let binding = AIRuntimeTerminalBinding {
        root_project_id: Some("project-1".to_string()),
        worktree_id: Some("project-1".to_string()),
        terminal_id: terminal_id.clone(),
        project_id: "project-1".to_string(),
        slot_id: "slot-1".to_string(),
        title: "Kiro".to_string(),
        cwd: "/tmp/project".to_string(),
        tool: Some("kiro".to_string()),
        is_active: false,
        session_key: Some("kiro-session-1".to_string()),
        terminal_instance_id: Some("terminal-instance-1".to_string()),
    };
    bridge.registry().upsert(binding.clone());
    let screen = Arc::new(parking_lot::Mutex::new(HeadlessTerminalScreen::new(
        80, 24, 100,
    )));
    bridge
        .registry()
        .register_screen(&terminal_id, Arc::downgrade(&screen));
    let mut watcher = AIRuntimeTerminalOutputWatcher::new(binding.clone(), Arc::clone(&bridge));
    bridge
        .submit_hook_event(AIHookEventPayload {
            kind: "sessionStarted".to_string(),
            terminal_id: terminal_id.clone(),
            terminal_instance_id: binding.terminal_instance_id.clone(),
            project_id: "project-1".to_string(),
            project_name: "Codux".to_string(),
            project_path: Some("/tmp/project".to_string()),
            session_title: "Kiro".to_string(),
            tool: "kiro".to_string(),
            ai_session_id: Some("kiro-session-1".to_string()),
            model: None,
            input_tokens: None,
            output_tokens: None,
            cached_input_tokens: None,
            total_tokens: None,
            updated_at: now_seconds(),
            metadata: None,
        })
        .expect("session hook should submit");
    wait_for_session_state(&bridge, &terminal_id, "idle", Duration::from_secs(2));

    let output = "kiro_default · auto\nKiro is working · Type to steer · Ctrl+S to queue";
    screen.lock().process(output.as_bytes());
    watcher.handle_terminal_event(&TerminalEvent::Output {
        session_id: terminal_id.clone(),
        text: output.to_string(),
        bytes: output.as_bytes().to_vec(),
        buffer_length: output.chars().count(),
        buffer_end: output.chars().count(),
    });

    wait_for_session_state(&bridge, &terminal_id, "responding", Duration::from_secs(2));

    let _ = std::fs::remove_dir_all(dir);
}
