use super::super::*;

#[derive(Default)]
struct HostedTestController {
    actions: std::sync::Mutex<Vec<String>>,
    terminals: Vec<String>,
    reject_input: bool,
    frames: std::sync::Mutex<Option<codux_runtime::runtime_terminal::RuntimeTerminalFrameForwarder>>,
    create_seed: std::sync::Mutex<Option<RuntimeTerminalOutput>>,
    recovery_seed: std::sync::Mutex<Option<RuntimeTerminalOutput>>,
}

impl HostedTestController {
    fn with_terminals(terminals: &[&str]) -> Self {
        Self {
            actions: std::sync::Mutex::new(Vec::new()),
            terminals: terminals.iter().map(|value| value.to_string()).collect(),
            reject_input: false,
            ..Default::default()
        }
    }

    fn record(&self, action: impl Into<String>) {
        self.actions.lock().unwrap().push(action.into());
    }
}

impl RuntimeTerminalController for HostedTestController {
    fn open_terminal(&self, config: &TerminalPtyConfig) -> Result<String, String> {
        let session_id = config
            .terminal_id
            .clone()
            .ok_or_else(|| "terminal id missing".to_string())?;
        self.record(format!("open:{session_id}"));
        if let Some(seed) = self.create_seed.lock().unwrap().take() {
            self.frames.lock().unwrap().as_ref().unwrap()(seed);
        }
        Ok(session_id)
    }

    fn list_terminals(&self) -> Result<serde_json::Value, String> {
        self.record("list");
        Ok(serde_json::json!({
            "terminals": self
                .terminals
                .iter()
                .map(|id| serde_json::json!({ "id": id }))
                .collect::<Vec<_>>()
        }))
    }

    fn terminal_input(&self, _session_id: &str, _bytes: &[u8]) -> bool {
        !self.reject_input
    }

    fn terminal_resize(&self, _session_id: &str, _cols: u16, _rows: u16) -> bool {
        true
    }

    fn close_terminal(&self, _session_id: &str) -> Result<(), String> {
        Ok(())
    }

    fn close_terminal_fire(&self, _session_id: &str) -> bool {
        true
    }

    fn register_terminal_output(
        &self,
        session_id: &str,
        _forwarder: codux_runtime::runtime_terminal::RuntimeTerminalOutputForwarder,
    ) {
        self.record(format!("output:{session_id}"));
    }

    fn unregister_terminal_output(&self, _session_id: &str) {}

    fn register_terminal_frames(
        &self,
        session_id: &str,
        forwarder: codux_runtime::runtime_terminal::RuntimeTerminalFrameForwarder,
    ) {
        self.record(format!("output:{session_id}"));
        *self.frames.lock().unwrap() = Some(forwarder);
    }

    fn register_terminal_recovery(
        &self,
        session_id: &str,
        forwarder: codux_runtime::runtime_terminal::RuntimeTerminalFrameForwarder,
    ) {
        self.record(format!("recovery:{session_id}"));
        if let Some(seed) = self.recovery_seed.lock().unwrap().take() {
            forwarder(seed);
        }
        *self.frames.lock().unwrap() = Some(forwarder);
    }

    fn register_terminal_events(
        &self,
        session_id: &str,
        _forwarder: codux_runtime::runtime_terminal::RuntimeTerminalEventForwarder,
    ) {
        self.record(format!("events:{session_id}"));
    }
}

#[test]
fn hosted_new_pane_preserves_live_marker_when_next_frame_erases_at_host_cursor() {
    use codux_runtime::runtime_terminal::RuntimeTerminalBaseline;
    let mut host = HeadlessTerminalScreen::new(20, 4, 100);
    host.process_replay(b"BASE\r\nGAP\r\n\r\nLIVE\x1b[3;1H");
    let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
    let history = history.unwrap().into_bytes();
    let controller = Arc::new(HostedTestController {
        create_seed: std::sync::Mutex::new(Some(RuntimeTerminalOutput {
            bytes: history.clone(), replay: true, baseline: None, recovery_ack: None,
        })),
        recovery_seed: std::sync::Mutex::new(Some(RuntimeTerminalOutput {
            bytes: history.clone(), replay: true,
            baseline: Some(Ok(RuntimeTerminalBaseline {
                history_proof: Some(codux_runtime::runtime_terminal::TerminalHistoryProof {
                    version: 1, session_id: "terminal-1".into(), session_instance_id: "instance".into(),
                    request_id: "req".into(), baseline_id: "baseline".into(),
                    cols: key.cols, rows: key.rows, margin_rows: 0, margin_rows_below: 0,
                    buffer_end: 27, buffer_length: std::str::from_utf8(&history).unwrap().chars().count(),
                    output_seq: 1, primary_origin_complete: true,
                    line_limit_truncated: Some(false), char_limit_truncated: Some(false),
                    history_scope: Default::default(),
                }),
                screen_data: key.data, wrapped_rows: key.wrapped_rows, buffer_end: 27, has_previous: false,
            })),
            recovery_ack: None,
        })),
        ..Default::default()
    });
    let config = TerminalPtyConfig { terminal_id: Some("terminal-1".into()), ..Default::default() };
    let (binding, _) = TerminalSessionBinding::pending(config.clone());
    let (output_tx, rx) = flume::unbounded();
    let (_, layout_rx) = mpsc::channel();
    let pending = PendingTerminalAttach {
        existing_only: false,
        joined: false,
        session: binding,
        output_tx,
        session_event_tx: flume::unbounded().0,
        session_event_wake_tx: flume::unbounded().0,
        terminal_id: config.terminal_id.clone(),
        initial_layout_rx: layout_rx,
    };
    let mut preference = terminal_config();
    preference.cols = 20;
    preference.rows = 4;
    assert_eq!(TerminalPane::attach_pending_session_hosted(controller.clone(), config, preference, pending).unwrap(), "terminal-1");
    let mut model = TerminalModel::new_for_test(20, 4, 100);
    let apply_frame = |model: &mut TerminalModel, frame: RuntimeTerminalOutput| {
        if let Some(baseline) = frame.baseline {
            model.apply_verified_hosted_baseline(&frame.bytes, &baseline.unwrap()).unwrap();
        } else {
            model.process_output_data(&frame.bytes, frame.replay);
        }
    };
    for frame in rx.try_iter() { apply_frame(&mut model, frame); }
    let before = model.handle.screen.lock().snapshot();
    assert!(before.data.contains("LIVE"));
    let live = b"\x1b[2KAFTER";
    host.process_replay(live);
    controller.frames.lock().unwrap().as_ref().unwrap()(RuntimeTerminalOutput {
        bytes: live.to_vec(), replay: false, baseline: None, recovery_ack: None,
    });
    for frame in rx.try_iter() { apply_frame(&mut model, frame); }
    let actual = model.handle.screen.lock().snapshot();
    let expected = host.snapshot();
    assert!(actual.data.contains("LIVE"), "LIVE disappeared after cursor-relative live erase");
    assert_eq!(actual.cells, expected.cells);
    assert_eq!(actual.cursor, expected.cursor);
    assert_eq!(actual.wrapped_rows, expected.wrapped_rows);
    assert!(model.written_bytes_for_test().is_empty());
}

#[test]
fn favorite_commands_hosted_writer_failure_is_reported() {
    let config = TerminalPtyConfig::default();
    let (binding, _) = TerminalSessionBinding::pending(config.clone());
    binding.attach_hosted(
        Arc::new(HostedTestController {
            reject_input: true,
            ..Default::default()
        }),
        "closed-target".into(),
        flume::unbounded().0,
        flume::unbounded().0,
        flume::unbounded().0,
        config,
    );
    assert!(binding.write(b"command").is_err());
}

#[test]
fn pending_terminal_binding_matches_requested_config_before_attach() {
    let config = terminal_pty_config_with_view(
        TerminalPtyConfig {
            cwd: Some("/tmp/project".to_string()),
            project_id: Some("project-1".to_string()),
            terminal_id: Some("terminal-1".to_string()),
            session_key: Some("gpui:project-1:terminal-1".to_string()),
            ..Default::default()
        },
        &terminal_config(),
    );

    let (binding, _initial_layout_rx) = TerminalSessionBinding::pending(config.clone());

    assert!(binding.matches_pty_config(&config));

    let mut different_terminal = config;
    different_terminal.terminal_id = Some("terminal-2".to_string());
    assert!(!binding.matches_pty_config(&different_terminal));
}

#[test]
fn pending_terminal_binding_rejects_different_runtime_target() {
    let config = TerminalPtyConfig {
        cwd: Some("/tmp/project".to_string()),
        project_id: Some("project-1".to_string()),
        terminal_id: Some("terminal-1".to_string()),
        session_key: Some("gpui:project-1:terminal-1".to_string()),
        ..Default::default()
    };
    let (binding, _initial_layout_rx) = TerminalSessionBinding::pending(config.clone());
    let mut wsl_config = config;
    wsl_config.runtime_target = ProjectRuntimeTarget::Wsl {
        distribution: "Ubuntu-24.04".to_string(),
    };

    assert!(!binding.matches_pty_config(&wsl_config));
}

#[test]
fn hosted_terminal_binding_rejects_different_distribution() {
    let config = TerminalPtyConfig {
        terminal_id: Some("terminal-1".to_string()),
        runtime_target: ProjectRuntimeTarget::Wsl {
            distribution: "Ubuntu-24.04".to_string(),
        },
        ..Default::default()
    };
    let (binding, _initial_layout_rx) = TerminalSessionBinding::pending(config.clone());
    binding.attach_hosted(
        Arc::new(HostedTestController::default()),
        "terminal-1".to_string(),
        flume::unbounded().0,
        flume::unbounded().0,
        flume::unbounded().0,
        config.clone(),
    );
    let mut other_distribution = config;
    other_distribution.runtime_target = ProjectRuntimeTarget::Wsl {
        distribution: "Debian".to_string(),
    };

    assert!(!binding.matches_pty_config(&other_distribution));
}

#[test]
fn hosted_restore_recreates_missing_session_after_registering_forwarders() {
    let controller = HostedTestController::default();
    let config = TerminalPtyConfig {
        terminal_id: Some("terminal-1".to_string()),
        ..Default::default()
    };
    let (output_tx, _) = flume::unbounded();
    let (event_tx, _) = flume::unbounded();
    let (wake_tx, _) = flume::unbounded();

    let session_id = restore_hosted_session(
        &controller,
        "terminal-1",
        &config,
        &output_tx,
        &event_tx,
        &wake_tx,
    )
    .unwrap();

    assert_eq!(session_id, "terminal-1");
    assert_eq!(
        *controller.actions.lock().unwrap(),
        [
            "list",
            "output:terminal-1",
            "events:terminal-1",
            "open:terminal-1"
        ]
    );
}

#[test]
fn paired_reconnect_does_not_restart_a_dormant_shell() {
    let controller = HostedTestController::default();
    let config = TerminalPtyConfig {
        terminal_id: Some("terminal-1".into()),
        runtime_target: ProjectRuntimeTarget::Remote {
            device_id: "b".into(),
        },
        ..Default::default()
    };
    let result = restore_hosted_session(
        &controller,
        "terminal-1",
        &config,
        &flume::unbounded().0,
        &flume::unbounded().0,
        &flume::unbounded().0,
    );
    assert!(result.is_err());
    assert_eq!(*controller.actions.lock().unwrap(), ["list"]);
}

#[test]
fn hosted_restore_reuses_existing_session_without_reopening() {
    let controller = HostedTestController::with_terminals(&["terminal-1"]);
    let config = TerminalPtyConfig {
        terminal_id: Some("terminal-1".to_string()),
        ..Default::default()
    };
    let (output_tx, _) = flume::unbounded();
    let (event_tx, _) = flume::unbounded();
    let (wake_tx, _) = flume::unbounded();

    let session_id = restore_hosted_session(
        &controller,
        "terminal-1",
        &config,
        &output_tx,
        &event_tx,
        &wake_tx,
    )
    .unwrap();

    assert_eq!(session_id, "terminal-1");
    assert_eq!(*controller.actions.lock().unwrap(), ["list"]);
}

#[test]
fn reconnect_event_clears_terminal_failure_state() {
    let mut model = TerminalModel::new_for_test(80, 24, 100);

    assert!(model.apply_ui_event(TerminalUiEvent::Exit));
    assert!(model.apply_ui_event(TerminalUiEvent::Error("runtime exited".to_string())));
    assert!(model.exited);
    assert!(model.title.is_some());

    assert!(model.apply_ui_event(TerminalUiEvent::Reconnected));
    assert!(!model.exited);
    assert!(model.title.is_none());
}

#[test]
fn reconnect_event_does_not_hide_failed_hosted_recovery() {
    let mut model = TerminalModel::new_for_test(80, 24, 100);
    model.hosted_recovery_failed = true;
    model.title = Some("Terminal recovery: missing baseline".into());
    assert!(model.apply_ui_event(TerminalUiEvent::Reconnected));
    assert_eq!(model.osc_title().as_deref(), Some("Terminal recovery: missing baseline"));
}
