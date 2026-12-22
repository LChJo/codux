use super::*;

#[cfg(windows)]
#[test]
fn t41_host_baseline_and_viewport_handoff() {
    use codux_terminal_core::{HeadlessTerminalScreen, VtBackendKind};
    use std::time::{Duration, Instant};

    for requested in [VtBackendKind::Alacritty, VtBackendKind::Ghostty] {
        let unavailable = requested.unavailable_reason();
        if std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_some() {
            assert_eq!(unavailable, None);
        }
        let expected = if unavailable.is_none() { requested } else { VtBackendKind::Alacritty };
        let support_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/t41-matrix")
            .join(format!("host-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&support_dir).unwrap();
        write_paired_remote_settings(&support_dir);
        let terminals = Arc::new(TerminalManager::new());
        let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
            support_dir.clone(), Default::default(), terminals.clone(),
        ));
        let transport = Arc::new(CapturingTransport::default());
        *runtime.transport.lock().unwrap() = Some(transport.clone());
        let shell = std::env::var("COMSPEC").unwrap();
        let id = terminals.create(TerminalPtyConfig {
            vt_backend: requested, shell: Some(shell),
            cwd: Some(support_dir.to_string_lossy().into_owned()),
            cols: Some(80), rows: Some(24), scrollback_lines: Some(500),
            session_instance_id: Some(uuid::Uuid::new_v4().to_string()),
            support_dir: Some(support_dir.clone()),
            env: Some([("CODUX_T41_LIVE_SUFFIX".into(), "LIVE".into())].into()),
            ..Default::default()
        }, |_| {}).unwrap();
        struct Cleanup(Arc<TerminalManager>, String);
        impl Drop for Cleanup {
            fn drop(&mut self) { let _ = self.0.kill_and_wait(&self.1, Duration::from_secs(5)); }
        }
        let _cleanup = Cleanup(terminals.clone(), id.clone());
        assert_eq!(terminals.vt_backend_reports()[0].0, expected);
        terminals.write(&id, b"echo T41-^HOST-BASE\r").unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !terminals.screen_snapshot(&id).unwrap().data.contains("T41-HOST-BASE") {
            assert!(Instant::now() < deadline, "real PTY output did not arrive");
            std::thread::sleep(Duration::from_millis(25));
        }
        runtime.send_terminal_buffer(&id, Some("phone-a"), 0,
            buffer_options(200000, Some("t41-baseline"), true));
        let (_, bytes) = transport.wait_for_message(|(_, bytes)| {
            let value: Value = serde_json::from_slice(bytes).unwrap();
            value["type"] == REMOTE_TERMINAL_OUTPUT && value["payload"]["requestId"] == "t41-baseline"
        }).unwrap();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        let payload = &value["payload"];
        assert_eq!(payload["historyProof"]["primaryOriginComplete"], expected == VtBackendKind::Alacritty);
        if expected == VtBackendKind::Alacritty {
            assert_ne!(payload["baselineFailed"], true);
            assert!(payload["screenData"].as_str().unwrap().contains("T41-HOST-BASE"));
        } else {
            // A backend that cannot prove the retained origin still has an
            // exact current grid, so it ships the screen alone.
            assert_ne!(payload["baselineFailed"], true);
            assert_eq!(payload["historyScope"], "screen");
            assert_eq!(payload["data"], "");
            assert_eq!(payload["bufferLength"], 0);
            assert!(payload["screenData"].as_str().unwrap().contains("T41-HOST-BASE"));
        }
        println!("T41 real host {expected:?} wire baseline origin={} scope={} failed={}", payload["historyProof"]["primaryOriginComplete"], payload["historyScope"], payload["baselineFailed"]);

        let initial = terminals.viewport_state(&id).unwrap();
        let envelope = |kind: &str, payload: Value| RemoteEnvelope {
            route: None,
            kind: kind.into(),
            device_id: Some("phone-a".into()),
            session_id: Some(id.clone()),
            request_id: None,
            seq: None,
            payload,
        };
        runtime.handle_terminal_viewport_claim(&envelope("terminal.viewport.claim", json!({})));
        let claimed = terminals.viewport_state(&id).unwrap();
        assert_eq!(claimed.owner, "remote:phone-a");
        assert!(claimed.generation > initial.generation);
        transport.take_messages();
        runtime.handle_terminal_input(&envelope("terminal.input", json!({"data":"echo T41-HOST-%CODUX_T41_LIVE_SUFFIX%\r"})));
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut live = String::new();
        let mut viewer = HeadlessTerminalScreen::new_with_backend(expected, 80, 24, 500, None);
        assert_eq!(viewer.backend_kind(), expected);
        let visible = |viewer: &mut HeadlessTerminalScreen| {
            viewer.snapshot().cells.iter().map(|cell| cell.text.as_str()).collect::<String>()
        };
        let mut seq = 0;
        let mut end = 0;
        while !visible(&mut viewer).contains("T41-HOST-LIVE") {
            for (device, bytes) in transport.take_messages() {
                let value: Value = serde_json::from_slice(&bytes).unwrap();
                let payload = &value["payload"];
                if device.as_deref() == Some("phone-a") && value["type"] == REMOTE_TERMINAL_OUTPUT
                    && payload["buffer"] != true {
                    let next_seq = payload["outputSeq"].as_u64().unwrap();
                    let next_end = payload["bufferEnd"].as_u64().unwrap();
                    assert!(next_seq > seq && next_end >= end);
                    seq = next_seq;
                    end = next_end;
                    let data = payload["data"].as_str().unwrap();
                    live.push_str(data);
                    viewer.process_replay(data.as_bytes());
                }
            }
            assert!(Instant::now() < deadline, "host did not forward real live output");
            std::thread::sleep(Duration::from_millis(25));
        }
        // ConPTY includes the expanded command in an OSC title; only visible cells count as output.
        assert_eq!(visible(&mut viewer).matches("T41-HOST-LIVE").count(), 1, "live stream: {live:?}");
        assert_eq!(terminals.screen_snapshot(&id).unwrap().cells.iter().map(|cell| cell.text.as_str()).collect::<String>().matches("T41-HOST-LIVE").count(), 1);
        println!("T41 real host {expected:?} live wire PASS outputSeq={seq} bufferEnd={end}");
        transport.take_messages();
        runtime.handle_terminal_viewport_resize(&envelope("terminal.viewport.resize", json!({"cols":60,"rows":20})));
        let resized = terminals.viewport_state(&id).unwrap();
        assert_eq!((resized.cols, resized.rows), (60, 20));
        assert!(resized.generation > claimed.generation);
        let messages: Vec<Value> = transport.take_messages().into_iter().map(|(_, bytes)| serde_json::from_slice(&bytes).unwrap()).collect();
        assert!(messages.iter().any(|value| value["type"] == REMOTE_TERMINAL_VIEWPORT_STATE
            && value["payload"]["owner"] == "remote:phone-a"
            && value["payload"]["generation"] == resized.generation));
        assert!(!messages.iter().any(|value| value["type"] == REMOTE_TERMINAL_OUTPUT
            && value["payload"].get("screenData").is_some()));
        assert!(terminals.resize_viewport(&id, "desktop", 80, 24).unwrap().is_none());
        let released = terminals.release_viewport(&id, "remote:phone-a").unwrap().unwrap();
        assert_eq!(released.owner, "desktop");
        assert!(released.generation > resized.generation);
        assert_eq!(terminals.vt_backend_reports()[0].0, expected);
        println!("T41 real host {expected:?} handoff PASS generation {} -> {} -> {} -> {}", initial.generation, claimed.generation, resized.generation, released.generation);
    }
}

#[cfg(unix)]
#[test]
fn terminal_baseline_viewport_does_not_steal_from_other_owner() {
    let support_dir = temp_support_dir("codux-remote-terminal-baseline-no-steal");
    write_paired_remote_settings(&support_dir);
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let transport = Arc::new(CapturingTransport::default());
    if let Ok(mut current) = runtime.transport.lock() {
        *current = Some(transport.clone());
    }
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf 'desktop owned'".to_string()),
                cwd: Some(support_dir.to_string_lossy().to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");
    terminals
        .claim_viewport(&session_id, "desktop")
        .expect("desktop owns viewport");

    runtime.send_terminal_buffer(
        &session_id,
        Some("phone-a"),
        0,
        viewport_buffer_options(128, Some("request-1"), true, 72, 18),
    );

    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_eq!(state.owner, "desktop");
    assert_eq!(state.cols, 100);
    assert_eq!(state.rows, 32);

    let (_, data) = transport
        .wait_for_message(|(_, data)| {
            let Ok(text) = std::str::from_utf8(data) else {
                return false;
            };
            let Ok(envelope) = runtime.service().parse_incoming_envelope(text) else {
                return false;
            };
            envelope.kind == REMOTE_TERMINAL_OUTPUT
                && envelope.payload.get("buffer").and_then(Value::as_bool) == Some(true)
        })
        .expect("terminal baseline");
    let text = String::from_utf8(data).expect("utf8 transport");
    let envelope = runtime
        .service()
        .parse_incoming_envelope(&text)
        .expect("parse outgoing envelope");
    // The non-owner still gets a host-grid keyframe (viewers render the owner's
    // grid 1:1); it just must not steal the lease or resize the PTY.
    assert!(
        envelope
            .payload
            .get("screenData")
            .and_then(Value::as_str)
            .is_some_and(|data| !data.is_empty())
    );

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn session_terminal_baseline_auto_claims_and_targets_only_subscribed_split() {
    let support_dir = temp_support_dir("codux-remote-project-baseline-active-viewport");
    write_paired_remote_settings(&support_dir);
    let project_dir = support_dir.join("project-a");
    fs::create_dir_all(&project_dir).expect("create project dir");
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let transport = Arc::new(CapturingTransport::default());
    if let Ok(mut current) = runtime.transport.lock() {
        *current = Some(transport.clone());
    }
    let session_a = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf '\\033[2J\\033[Hactive split'; sleep 30".to_string()),
                cwd: Some(project_dir.to_string_lossy().to_string()),
                project_id: Some("project-a".to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal a");
    let session_b = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf '\\033[2J\\033[Hbackground split'; sleep 30".to_string()),
                cwd: Some(project_dir.to_string_lossy().to_string()),
                project_id: Some("project-a".to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal b");

    for _ in 0..20 {
        let ready_a = terminals
            .screen_snapshot(&session_a)
            .map(|snapshot| snapshot.data.contains("active split"))
            .unwrap_or(false);
        let ready_b = terminals
            .screen_snapshot(&session_b)
            .map(|snapshot| snapshot.data.contains("background split"))
            .unwrap_or(false);
        if ready_a && ready_b {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    transport.take_messages();
    runtime.handle_resource_subscribe(&RemoteEnvelope {
        route: None,
        kind: REMOTE_RESOURCE_SUBSCRIBE.to_string(),
        device_id: Some("phone-a".to_string()),
        session_id: Some(session_a.clone()),
        request_id: None,
        seq: None,
        payload: json!({
            "resource": REMOTE_RESOURCE_TERMINALS,
            "baseline": true,
            "viewportCols": 72,
            "viewportRows": 18,
            "requestId": "active-request",
            "historyProofVersion": 1,
        }),
    });

    let mut active_baseline = None;
    let mut background_baseline = None;
    for _ in 0..40 {
        for (device_id, data) in transport.take_messages() {
            if device_id.as_deref() != Some("phone-a") {
                continue;
            }
            let text = String::from_utf8(data).expect("utf8 transport");
            let envelope = runtime
                .service()
                .parse_incoming_envelope(&text)
                .expect("parse outgoing envelope");
            if envelope.kind != REMOTE_TERMINAL_OUTPUT
                || envelope.payload.get("buffer").and_then(Value::as_bool) != Some(true)
            {
                continue;
            }
            if envelope.session_id.as_deref() == Some(session_a.as_str()) {
                active_baseline = Some(envelope.payload);
            } else if envelope.session_id.as_deref() == Some(session_b.as_str()) {
                background_baseline = Some(envelope.payload);
            }
        }
        if active_baseline.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }

    let active_baseline = active_baseline.expect("active split receives a correlated response");
    assert_eq!(active_baseline["requestId"], "active-request");
    // The request claimed and resized the viewport first, which makes the
    // retained history unprovable; the exact current grid still ships.
    assert_ne!(active_baseline["baselineFailed"], true);
    assert_eq!(active_baseline["historyScope"], "screen");
    assert_eq!(active_baseline["data"], "");
    assert!(
        active_baseline["screenData"].as_str().is_some_and(|screen| screen.contains("active split")),
        "the active split keeps its current screen",
    );
    let projected = runtime.terminal_buffer_window(&session_a, 0,
        viewport_buffer_options(200000, Some("projection"), true, 72, 18)).unwrap();
    assert!(
        projected.screen_data.as_deref().is_some_and(|screen_data| screen_data.contains("active split")),
        "active split retains a target-viewport keyframe projection"
    );
    assert!(background_baseline.is_none());
    let active_state = terminals
        .viewport_state(&session_a)
        .expect("active viewport state");
    let background_state = terminals
        .viewport_state(&session_b)
        .expect("background viewport state");
    assert_eq!(active_state.owner, "remote:phone-a");
    assert_eq!(active_state.cols, 72);
    assert_eq!(active_state.rows, 18);
    assert_eq!(background_state.cols, 100);
    assert_eq!(background_state.rows, 32);

    terminals
        .kill_and_wait(&session_a, Duration::from_secs(2))
        .expect("stop terminal a");
    terminals
        .kill_and_wait(&session_b, Duration::from_secs(2))
        .expect("stop terminal b");

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn viewport_state_marks_stale_output_per_viewer() {
    let support_dir = temp_support_dir("codux-remote-viewport-state-per-viewer-stale");
    let project_dir = support_dir.join("project-a");
    fs::create_dir_all(&project_dir).expect("create project dir");
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let transport = Arc::new(CapturingTransport::default());
    if let Ok(mut current) = runtime.transport.lock() {
        *current = Some(transport.clone());
    }
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf ready".to_string()),
                cwd: Some(project_dir.to_string_lossy().to_string()),
                project_id: Some("project-a".to_string()),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");

    runtime.register_terminal_viewer(&session_id, Some("phone-a"));
    runtime.register_terminal_viewer(&session_id, Some("phone-b"));
    runtime.record_terminal_output_ack(&session_id, Some("phone-a"), Some(20));
    runtime.record_terminal_output_ack(&session_id, Some("phone-b"), Some(11));
    if let Ok(mut sequences) = runtime.terminal_output_seq_by_session.lock() {
        sequences.insert(session_id.clone(), 20);
    }
    transport.take_messages();
    runtime.handle_terminal_event(TerminalEvent::Viewport {
        session_id: session_id.clone(),
        owner: "desktop".to_string(),
        cols: 100,
        rows: 32,
        generation: 1,
    });

    let mut stale_by_device = HashMap::new();
    for (device_id, data) in transport.take_messages() {
        let text = String::from_utf8(data).expect("utf8 transport");
        let envelope = runtime
            .service()
            .parse_incoming_envelope(&text)
            .expect("parse outgoing envelope");
        if envelope.kind == REMOTE_TERMINAL_VIEWPORT_STATE {
            stale_by_device.insert(
                device_id.expect("device id"),
                envelope.payload["staleOutput"].as_bool().unwrap_or(false),
            );
        }
    }

    assert_eq!(stale_by_device.get("phone-a"), Some(&false));
    assert_eq!(stale_by_device.get("phone-b"), Some(&true));

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn terminal_viewport_auto_claim_respects_explicit_desktop_owner() {
    let support_dir = temp_support_dir("codux-remote-terminal-viewport-owner");
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf ready".to_string()),
                cwd: Some(support_dir.to_string_lossy().to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");

    runtime.handle_terminal_viewport_claim(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.claim".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({ "intent": "auto" }),
    });
    runtime.handle_terminal_viewport_resize(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.resize".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({
            "cols": 72,
            "rows": 18,
        }),
    });

    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_eq!(state.owner, "remote:device-1");
    assert_eq!(state.cols, 72);
    assert_eq!(state.rows, 18);

    terminals
        .claim_viewport(&session_id, "desktop")
        .expect("desktop claim");
    let accepted = terminals
        .resize_viewport(&session_id, "desktop", 100, 32)
        .expect("desktop resize")
        .expect("accepted desktop resize");
    assert_eq!(accepted.owner, "desktop");
    assert_eq!(accepted.cols, 100);
    assert_eq!(accepted.rows, 32);

    runtime.handle_terminal_viewport_resize(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.resize".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({
            "cols": 72,
            "rows": 18,
        }),
    });
    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_eq!(state.owner, "desktop");
    assert_eq!(state.cols, 100);
    assert_eq!(state.rows, 32);

    runtime.handle_terminal_viewport_claim(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.claim".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({ "intent": "auto" }),
    });
    assert_eq!(
        terminals
            .viewport_state(&session_id)
            .expect("viewport state after automatic claim")
            .owner,
        "desktop"
    );

    runtime.handle_terminal_viewport_claim(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.claim".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({ "intent": "force" }),
    });
    runtime.handle_terminal_viewport_resize(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.resize".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({
            "cols": 72,
            "rows": 18,
        }),
    });
    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state after forced claim");
    assert_eq!(state.owner, "remote:device-1");
    assert_eq!(state.cols, 72);
    assert_eq!(state.rows, 18);

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn terminal_viewport_resize_pushes_state_without_screen_keyframe() {
    let support_dir = temp_support_dir("codux-remote-terminal-viewport-keyframe");
    write_paired_remote_settings(&support_dir);
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let transport = Arc::new(CapturingTransport::default());
    if let Ok(mut current) = runtime.transport.lock() {
        *current = Some(transport.clone());
    }
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf ready".to_string()),
                cwd: Some(support_dir.to_string_lossy().to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");

    for _ in 0..20 {
        if terminals
            .screen_snapshot(&session_id)
            .map(|snapshot| snapshot.data.contains("ready"))
            .unwrap_or(false)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }

    transport.take_messages();
    runtime.handle_terminal_viewport_claim(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.claim".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({}),
    });
    transport.take_messages();
    runtime.handle_terminal_viewport_resize(&RemoteEnvelope {
        route: None,
        kind: "terminal.viewport.resize".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({
            "cols": 72,
            "rows": 18,
        }),
    });

    let mut saw_state = false;
    let mut keyframe = None;
    for (device_id, data) in transport.take_messages() {
        let text = String::from_utf8(data).expect("utf8 transport");
        let envelope = runtime
            .service()
            .parse_incoming_envelope(&text)
            .expect("parse outgoing envelope");
        match envelope.kind.as_str() {
            REMOTE_TERMINAL_VIEWPORT_STATE
                if device_id.as_deref() == Some("device-1")
                    && envelope.session_id.as_deref() == Some(&session_id) =>
            {
                saw_state = true
            }
            REMOTE_TERMINAL_OUTPUT => {
                if device_id.as_deref() == Some("device-1")
                    && envelope.session_id.as_deref() == Some(&session_id)
                {
                    keyframe = Some(envelope.payload);
                }
            }
            _ => {}
        }
    }

    assert!(saw_state, "resize must still push viewport state");
    // No screen keyframe: the desktop emulator handles resize via the shell's
    // own repaint in the live byte stream (like a local terminal). Pushing a
    // whole-screen keyframe duplicated the screen on every resize event.
    assert!(
        keyframe.is_none(),
        "resize must not push a screen keyframe (it duplicated on resize)"
    );

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn terminal_input_reclaims_viewport_after_lease_expired_to_host() {
    let support_dir = temp_support_dir("codux-remote-terminal-input-reclaim");
    write_paired_remote_settings(&support_dir);
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    if let Ok(mut current) = runtime.transport.lock() {
        *current = Some(Arc::new(CapturingTransport::default()));
    }
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("cat".to_string()),
                cwd: Some(support_dir.to_string_lossy().to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");
    terminals
        .claim_viewport(&session_id, "remote:device-1")
        .expect("remote claim");
    let expired = terminals
        .expire_viewport_lease_for_test(&session_id)
        .expect("expire viewport lease")
        .expect("expired viewport state");
    assert_eq!(expired.owner, "desktop");

    // Nobody is driving: the first remote input re-claims and is accepted.
    runtime.handle_terminal_input(&RemoteEnvelope {
        route: None,
        kind: "terminal.input".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({ "data": "x" }),
    });
    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_eq!(state.owner, "remote:device-1");

    // A different device is still rejected while the lease is live.
    runtime.handle_terminal_input(&RemoteEnvelope {
        route: None,
        kind: "terminal.input".to_string(),
        device_id: Some("device-2".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({ "data": "y" }),
    });
    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_eq!(state.owner, "remote:device-1");

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn terminal_resize_without_owner_claims_remote_viewport_for_compatibility() {
    let support_dir = temp_support_dir("codux-remote-terminal-resize-without-owner");
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf ready".to_string()),
                cwd: Some(support_dir.to_string_lossy().to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");

    runtime.handle_terminal_resize(&RemoteEnvelope {
        route: None,
        kind: "terminal.resize".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({
            "cols": 80,
            "rows": 24,
        }),
    });

    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_eq!(state.owner, "remote:device-1");
    assert_eq!(state.cols, 80);
    assert_eq!(state.rows, 24);

    fs::remove_dir_all(support_dir).ok();
}

#[cfg(unix)]
#[test]
fn terminal_resize_without_dimensions_is_rejected() {
    let support_dir = temp_support_dir("codux-remote-terminal-resize-reject");
    let terminals = Arc::new(TerminalManager::new());
    let runtime = Arc::new(RemoteHostRuntime::new_with_ai_history_and_terminals(
        support_dir.clone(),
        Default::default(),
        Arc::clone(&terminals),
    ));
    let transport = Arc::new(CapturingTransport::default());
    if let Ok(mut current) = runtime.transport.lock() {
        *current = Some(transport.clone());
    }
    let session_id = terminals
        .create(
            TerminalPtyConfig {
                shell: Some("sh".to_string()),
                command: Some("printf ready".to_string()),
                cwd: Some(support_dir.to_string_lossy().to_string()),
                cols: Some(100),
                rows: Some(32),
                ..Default::default()
            },
            |_| {},
        )
        .expect("create terminal");

    runtime.handle_terminal_resize(&RemoteEnvelope {
        route: None,
        kind: "terminal.resize".to_string(),
        device_id: Some("device-1".to_string()),
        session_id: Some(session_id.clone()),
        request_id: None,
        seq: None,
        payload: json!({}),
    });

    let messages = transport.take_messages();
    assert_eq!(messages.len(), 1);
    let envelope: RemoteEnvelope = serde_json::from_slice(&messages[0].1).expect("error envelope");
    assert_eq!(envelope.kind, REMOTE_ERROR);
    assert_eq!(
        envelope.payload["message"],
        "terminal.resize requires positive cols."
    );
    let state = terminals
        .viewport_state(&session_id)
        .expect("viewport state");
    assert_ne!(state.owner, "remote:device-1");

    fs::remove_dir_all(support_dir).ok();
}
