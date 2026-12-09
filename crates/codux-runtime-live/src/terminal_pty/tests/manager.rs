use super::*;

#[test]
fn baseline_restores_parsed_history_after_many_in_place_redraws() {
    let manager = TerminalManager::new();
    let (session, _) = manager
        .attach_or_create_with_context(
            TerminalPtyConfig {
                shell: Some(
                    if cfg!(windows) {
                        "powershell.exe"
                    } else {
                        "/bin/sh"
                    }
                    .into(),
                ),
                command: Some(
                    if cfg!(windows) {
                        "Start-Sleep -Seconds 30"
                    } else {
                        "sleep 30"
                    }
                    .into(),
                ),
                ..Default::default()
            },
            None,
            Arc::new(|_| true),
        )
        .unwrap();
    manager
        .kill_and_wait(session.id(), Duration::from_secs(5))
        .unwrap();
    {
        let _commit = session.output_commit.lock();
        *session.history.lock() = RingHistory::new(128 * 1024);
        *session.screen.lock() = HeadlessTerminalScreen::new(40, 8, 200);
        let history: String = (0..80)
            .map(|index| format!("history-{index:03}\r\n"))
            .collect();
        session.history.lock().push_text(&history);
        session.screen.lock().process(history.as_bytes());
        for index in 0..500 {
            let redraw = format!("\x1b[1;1Hprogress-{index:03}");
            session.history.lock().push_text(&redraw);
            session.screen.lock().process(redraw.as_bytes());
        }
    }
    let baseline = session.baseline_snapshot(2048, Some(8));
    assert!(baseline.data.chars().count() <= 2048);
    assert!(
        baseline.data.contains("history-005"),
        "baseline must export parsed history instead of a redraw-only raw tail"
    );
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
    assert_eq!(
        current,
        restored.screen_snapshot(),
        "raw overlap is covered by the compact baseline watermark"
    );
    restored.append_live(
        "prefixNEW",
        Some(baseline.buffer_length + 3),
        Some(baseline.buffer_end + 3),
        Some(3),
    );
    assert!(restored.content().ends_with("NEW"));
    assert!(restored.screen_snapshot().data.contains("progress-499NEW"));

    // Alternate-screen replay remains the legacy raw tail plus its current
    // screen keyframe; exporting must never temporarily swap the host buffers.
    {
        let _commit = session.output_commit.lock();
        let alternate = "\x1b[?1049h\x1b[HALT_UI";
        session.history.lock().push_text(alternate);
        session.screen.lock().process(alternate.as_bytes());
    }
    let before = session.screen_snapshot();
    let alternate = session.baseline_snapshot(2048, Some(8));
    assert!(alternate.screen.input_mode.alternate_screen);
    assert_eq!(alternate.data, session.history.lock().snapshot_tail(2048).0);
    assert_eq!(before, session.screen_snapshot());
}

#[cfg(windows)]
#[test]
fn terminal_instance_identity_fixture() {
    if std::env::var_os("CODUX_TEST_TERMINAL_INSTANCE_FIXTURE").is_none() {
        return;
    }
    let instance = std::env::var("DMUX_SESSION_INSTANCE_ID").unwrap();
    // Write directly to the PTY, bypassing libtest's output capture.
    writeln!(std::io::stdout(), "INSTANCE={instance}").unwrap();
    std::thread::sleep(Duration::from_secs(30));
}

#[cfg(windows)]
#[test]
fn terminal_backend_environment_fixture() {
    if std::env::var_os("CODUX_TEST_BACKEND_ENV_FIXTURE").is_none() {
        return;
    }
    let vars = [
        "TERM",
        "COLORTERM",
        "CODUX_GPUI",
        "TERM_PROGRAM",
        "CODUX_VT_BACKEND",
        "TERM_PROGRAM_VERSION",
        "KITTY_WINDOW_ID",
    ];
    let values = vars.map(|key| std::env::var(key).unwrap_or_default());
    writeln!(std::io::stdout(), "BACKEND_ENV={}|END", values.join("|")).unwrap();
    std::thread::sleep(Duration::from_secs(30));
}

#[test]
fn terminal_process_declares_actual_backend_environment() {
    use codux_terminal_core::VtBackendKind;
    let manager = TerminalManager::new();
    for requested in [VtBackendKind::Alacritty, VtBackendKind::Ghostty] {
        let mut config = TerminalPtyConfig {
            vt_backend: requested,
            terminal_id: Some(format!("vt-env-{}", Uuid::new_v4())),
            cwd: Some(std::env::temp_dir().to_string_lossy().into_owned()),
            env: Some(HashMap::from([
                ("TERM_PROGRAM".into(), "stale".into()),
                ("TERM_PROGRAM_VERSION".into(), "99.0".into()),
                ("CODUX_VT_BACKEND".into(), "stale".into()),
                ("CODUX_TEST_BACKEND_ENV_FIXTURE".into(), "1".into()),
            ])),
            ..Default::default()
        };
        #[cfg(windows)]
        {
            config.shell = Some(
                std::env::current_exe()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
            config.command =
                Some("terminal_pty::tests::manager::terminal_backend_environment_fixture".into());
        }
        #[cfg(not(windows))]
        {
            config.shell = Some("/bin/sh".into());
            config.command = Some(
                "printf 'BACKEND_ENV=%s|%s|%s|%s|%s|%s|%s|END\\n' \"$TERM\" \"$COLORTERM\" \"$CODUX_GPUI\" \"$TERM_PROGRAM\" \"$CODUX_VT_BACKEND\" \"${TERM_PROGRAM_VERSION:-}\" \"$KITTY_WINDOW_ID\"; sleep 30".into(),
            );
        }
        let (session, output) = manager
            .attach_or_create_with_context(config, None, Arc::new(|_| true))
            .unwrap();
        let actual = session.screen.lock().backend_kind();
        let name = match actual {
            VtBackendKind::Alacritty => "alacritty",
            VtBackendKind::Ghostty => "ghostty",
        };
        // The child sees the real engine name and the Kitty graphics
        // advertisement, and no stale program version.
        let expected = format!("BACKEND_ENV=xterm-256color|truecolor|1|{name}|{name}||1|END");
        let text = recv_until_contains(&output, &expected, Duration::from_secs(8));
        manager.kill_and_wait(session.id(), Duration::from_secs(3)).unwrap();
        assert!(
            text.contains(&expected),
            "requested={requested:?}, actual={actual:?}, output={text:?}"
        );
        if requested == VtBackendKind::Alacritty {
            assert_eq!(actual, VtBackendKind::Alacritty);
        } else if std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_some() {
            assert_eq!(actual, VtBackendKind::Ghostty);
        } else if std::env::var_os("CODUX_T42_EXPECT_MISSING_DLL").is_some() {
            assert_eq!(actual, VtBackendKind::Alacritty);
        }
        println!("requested={requested:?}, actual={actual:?}: {expected}");
    }
}

#[test]
fn terminal_process_and_runtime_binding_share_one_generated_instance_identity() {
    let manager = TerminalManager::new();
    let mut config = TerminalPtyConfig {
        terminal_id: Some(format!("identity-{}", Uuid::new_v4())),
        cwd: Some(std::env::temp_dir().to_string_lossy().into_owned()),
        ..Default::default()
    };
    #[cfg(windows)]
    {
        // The process only needs to report its environment. Avoid the
        // interactive PowerShell startup and the runner's user profile.
        config.shell = Some(
            std::env::current_exe()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        config.command =
            Some("terminal_pty::tests::manager::terminal_instance_identity_fixture".into());
        config.env = Some([("CODUX_TEST_TERMINAL_INSTANCE_FIXTURE".into(), "1".into())].into());
    }
    #[cfg(not(windows))]
    {
        config.shell = Some("/bin/sh".into());
        config.command =
            Some("printf 'INSTANCE=%s\\n' \"$DMUX_SESSION_INSTANCE_ID\"; sleep 30".into());
    }
    let (session, output) = manager
        .attach_or_create_with_context(config, None, Arc::new(|_| true))
        .unwrap();
    let expected = format!(
        "INSTANCE={}",
        session.ai_runtime_binding().terminal_instance_id.unwrap()
    );
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut text = String::new();
    while Instant::now() < deadline && !text.contains(&expected) {
        if let Ok(bytes) = output.recv_timeout(Duration::from_millis(100)) {
            text.push_str(&String::from_utf8_lossy(&bytes));
        }
    }
    manager
        .kill_and_wait(session.id(), Duration::from_secs(3))
        .unwrap();
    assert!(
        text.contains(&expected),
        "runtime binding and actual process must use the same instance: expected={expected}; output={text:?}"
    );
}

#[cfg(windows)]
#[test]
fn vt_backend_creation_and_identity_reuse() {
    use codux_terminal_core::VtBackendKind;
    let manager = TerminalManager::new();
    let mut config = TerminalPtyConfig {
        terminal_id: Some(format!("vt-reuse-{}", Uuid::new_v4())),
        cwd: Some(std::env::temp_dir().to_string_lossy().into_owned()),
        shell: Some(std::env::current_exe().unwrap().to_string_lossy().into_owned()),
        command: Some("terminal_pty::tests::manager::terminal_instance_identity_fixture".into()),
        env: Some([("CODUX_TEST_TERMINAL_INSTANCE_FIXTURE".into(), "1".into())].into()),
        ..Default::default()
    };
    let emit: EventSink = Arc::new(|_| true);
    let (first, _) = manager
        .attach_or_create_with_context(config.clone(), None, emit.clone())
        .unwrap();
    assert_eq!(first.screen.lock().backend_fallback_reason(), None);
    config.vt_backend = VtBackendKind::Ghostty;
    let (reused, _) = manager
        .attach_or_create_with_context(config.clone(), None, emit.clone())
        .unwrap();
    assert!(Arc::ptr_eq(&first, &reused));
    assert_eq!(reused.screen.lock().backend_fallback_reason(), None);
    config.terminal_id = Some(format!("vt-new-{}", Uuid::new_v4()));
    let (fresh, output) = manager
        .attach_or_create_with_context(config, None, emit)
        .unwrap();
    let expected = if std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_some() {
        (VtBackendKind::Ghostty, None)
    } else {
        let reason = if std::env::var_os("CODUX_T42_EXPECT_MISSING_DLL").is_some() {
            "ghostty-init-failed: native library unavailable"
        } else {
            "backend-unavailable"
        };
        (VtBackendKind::Alacritty, Some(reason))
    };
    assert_eq!(fresh.screen.lock().backend_kind(), expected.0);
    assert_eq!(fresh.screen.lock().backend_fallback_reason().as_deref(), expected.1);
    let expected = format!(
        "INSTANCE={}",
        fresh.ai_runtime_binding().terminal_instance_id.unwrap()
    );
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut text = String::new();
    while Instant::now() < deadline && !text.contains(&expected) {
        if let Ok(bytes) = output.recv_timeout(Duration::from_millis(100)) {
            text.push_str(&String::from_utf8_lossy(&bytes));
        }
    }
    manager.kill_and_wait(fresh.id(), Duration::from_secs(3)).unwrap();
    manager.kill_and_wait(first.id(), Duration::from_secs(3)).unwrap();
    assert!(text.contains(&expected), "fresh PTY output: {text:?}");
}

#[cfg(windows)]
#[test]
fn vt_backend_reattach_retains_host_and_viewport() {
    use codux_terminal_core::VtBackendKind;

    let manager = TerminalManager::new();
    let mut config = TerminalPtyConfig {
        terminal_id: Some(format!("vt-reattach-{}", Uuid::new_v4())),
        cwd: Some(std::env::temp_dir().to_string_lossy().into_owned()),
        shell: Some(std::env::current_exe().unwrap().to_string_lossy().into_owned()),
        command: Some("terminal_pty::tests::manager::terminal_instance_identity_fixture".into()),
        env: Some([("CODUX_TEST_TERMINAL_INSTANCE_FIXTURE".into(), "1".into())].into()),
        cols: Some(100),
        rows: Some(24),
        ..Default::default()
    };
    let emit: EventSink = Arc::new(|_| true);
    let (host, rx) = manager
        .attach_or_create_with_context(config.clone(), None, emit.clone())
        .unwrap();
    let id = host.id().to_string();
    let instance = host.ai_runtime_binding().terminal_instance_id.unwrap();
    let marker = format!("INSTANCE={instance}");
    assert!(recv_until_contains(&rx, &marker, Duration::from_secs(8)).contains(&marker));
    let claimed = manager.claim_viewport(&id, "remote:t36-fixture").unwrap();
    assert_eq!(claimed.owner, "remote:t36-fixture");
    let baseline = host.baseline_snapshot(4096, Some(24));
    let before = host.screen_snapshot();
    config.vt_backend = VtBackendKind::Ghostty;
    let (reattached, replay) = manager
        .attach_or_create_with_context(config, None, emit)
        .unwrap();
    assert!(recv_until_contains(&replay, &marker, Duration::from_secs(3)).contains(&marker));
    assert!(Arc::ptr_eq(&host, &reattached));
    assert_eq!(reattached.ai_runtime_binding().terminal_instance_id.as_deref(), Some(instance.as_str()));
    assert_eq!(reattached.screen.lock().backend_kind(), VtBackendKind::Alacritty);
    assert_eq!(reattached.screen.lock().backend_fallback_reason(), None);
    assert_eq!(reattached.screen_snapshot(), before);
    assert_eq!(manager.viewport_state(&id).unwrap().owner, claimed.owner);

    let mut client = codux_terminal_core::RemotePtySession::<String>::new(4096);
    client.resize_screen(100, 24);
    client.replace_from_baseline(
        &baseline.data,
        Some(&baseline.screen.data),
        Some(&baseline.screen.wrapped_rows),
        Some(baseline.buffer_length),
        Some(baseline.buffer_end),
        Some(1),
    );
    assert!(client.screen_snapshot().data.contains(&marker));
    manager.release_viewport(&id, "remote:t36-fixture").unwrap();
    manager.kill_and_wait(&id, Duration::from_secs(3)).unwrap();
}

#[cfg(unix)]
#[test]
fn terminal_manager_reuses_session_and_broadcasts_to_subscribers() {
    let manager = TerminalManager::new();
    let emit: EventSink = Arc::new(|_| true);
    let config = TerminalPtyConfig {
        terminal_id: Some(format!("test-terminal-{}", Uuid::new_v4())),
        shell: Some("/bin/cat".to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };

    let (first_session, first_rx) = manager
        .attach_or_create_with_context(config.clone(), None, emit.clone())
        .expect("terminal should start");
    first_session
        .write(b"first-shared-output\n")
        .expect("write should succeed");
    assert!(
        recv_until_contains(&first_rx, "first-shared-output", Duration::from_secs(2))
            .contains("first-shared-output")
    );

    let (second_session, second_rx) = manager
        .attach_or_create_with_context(config, None, emit)
        .expect("terminal should attach");
    assert!(Arc::ptr_eq(&first_session, &second_session));

    first_session
        .write(b"second-shared-output\n")
        .expect("write should succeed");
    assert!(
        recv_until_contains(&first_rx, "second-shared-output", Duration::from_secs(2))
            .contains("second-shared-output")
    );
    assert!(
        recv_until_contains(&second_rx, "second-shared-output", Duration::from_secs(2))
            .contains("second-shared-output")
    );

    let _ = first_session.kill();
}
#[cfg(unix)]
#[test]
fn reattach_appends_keyframe_only_for_alt_screen_session() {
    let manager = TerminalManager::new();
    let emit: EventSink = Arc::new(|_| true);
    let config = TerminalPtyConfig {
        terminal_id: Some(format!("test-altscreen-{}", Uuid::new_v4())),
        shell: Some("/bin/cat".to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };

    let (session, first_rx) = manager
        .attach_or_create_with_context(config.clone(), None, emit.clone())
        .expect("terminal should start");

    // Normal screen: a re-attach replays only the raw history; it never
    // appends the keyframe (identified by its cursor-hide repaint prefix).
    session
        .write(b"normal-line\n")
        .expect("write should succeed");
    assert!(
        recv_until_contains(&first_rx, "normal-line", Duration::from_secs(2))
            .contains("normal-line")
    );
    let (_normal_session, normal_rx) = manager
        .attach_or_create_with_context(config.clone(), None, emit.clone())
        .expect("terminal should attach");
    let normal_replay = recv_until_contains(&normal_rx, "normal-line", Duration::from_secs(2));
    assert!(normal_replay.contains("normal-line"));
    assert!(!normal_replay.contains("\x1b[?25l"));

    // Enter the alternate screen and let it apply to the live screen.
    session
        .write(b"\x1b[?1049h\x1b[2J\x1b[HALT_SCREEN_MARKER\n")
        .expect("write should succeed");
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline && !session.screen_snapshot().input_mode.alternate_screen {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(session.screen_snapshot().input_mode.alternate_screen);

    // Alt screen: the re-attach replay now carries the live keyframe, so the
    // current screen and its alt-screen mode are reconstructed even though
    // the alternate buffer never reached the raw history.
    let (_alt_session, alt_rx) = manager
        .attach_or_create_with_context(config, None, emit)
        .expect("terminal should attach");
    let alt_replay = recv_until_contains(&alt_rx, "\x1b[?25l", Duration::from_secs(2));
    assert!(alt_replay.contains("\x1b[?25l"));
    assert!(alt_replay.contains("\x1b[?1049h"));

    let _ = session.kill();
}
#[cfg(unix)]
#[test]
fn terminal_manager_ensures_session_before_ui_attach() {
    let manager = TerminalManager::new();
    let terminal_id = format!("test-prewarm-terminal-{}", Uuid::new_v4());
    let config = TerminalPtyConfig {
        terminal_id: Some(terminal_id.clone()),
        shell: Some("/bin/cat".to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };

    let ensured_id = manager
        .ensure_session_with_context(config.clone(), None)
        .expect("terminal should prewarm");
    assert_eq!(ensured_id, terminal_id);

    let emit: EventSink = Arc::new(|_| true);
    let (session, rx) = manager
        .attach_or_create_with_context(config, None, emit)
        .expect("terminal should attach");
    assert_eq!(session.id(), ensured_id);
    session
        .write(b"prewarm-shared-output\n")
        .expect("write should succeed");
    assert!(
        recv_until_contains(&rx, "prewarm-shared-output", Duration::from_secs(2))
            .contains("prewarm-shared-output")
    );

    let _ = session.kill();
}

#[cfg(unix)]
#[test]
fn terminal_manager_kill_and_wait_waits_for_exit() {
    let manager = TerminalManager::new();
    let terminal_id = format!("test-kill-wait-terminal-{}", Uuid::new_v4());
    let config = TerminalPtyConfig {
        terminal_id: Some(terminal_id.clone()),
        shell: Some("/bin/cat".to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };

    manager
        .ensure_session_with_context(config, None)
        .expect("terminal should start");
    manager
        .kill_and_wait(&terminal_id, Duration::from_secs(2))
        .expect("terminal should exit after kill");

    assert!(
        manager.session(&terminal_id).is_err(),
        "killed session should be removed from the manager"
    );
}

#[cfg(windows)]
#[test]
fn terminal_manager_kill_and_wait_releases_spawn_cwd() {
    let manager = TerminalManager::new();
    let terminal_id = format!("test-kill-cwd-terminal-{}", Uuid::new_v4());
    let cwd = std::env::temp_dir().join(format!("codux-pty-cwd-{}", Uuid::new_v4()));
    fs::create_dir_all(&cwd).expect("create cwd");
    let config = TerminalPtyConfig {
        terminal_id: Some(terminal_id.clone()),
        cwd: Some(cwd.display().to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };

    manager
        .ensure_session_with_context(config, None)
        .expect("terminal should start in cwd");
    manager
        .kill_and_wait(&terminal_id, Duration::from_secs(5))
        .expect("terminal should exit after kill");

    fs::remove_dir_all(&cwd).expect("spawn cwd should be removable after terminal exit");
}

#[cfg(unix)]
#[test]
fn terminal_manager_replaces_same_terminal_id_when_identity_changes() {
    let manager = TerminalManager::new();
    let emit: EventSink = Arc::new(|_| true);
    let terminal_id = format!("test-scoped-terminal-{}", Uuid::new_v4());
    let first_cwd = std::env::temp_dir().join(format!("codux-pty-first-{}", Uuid::new_v4()));
    let second_cwd = std::env::temp_dir().join(format!("codux-pty-second-{}", Uuid::new_v4()));
    fs::create_dir_all(&first_cwd).unwrap();
    fs::create_dir_all(&second_cwd).unwrap();

    let first_config = TerminalPtyConfig {
        terminal_id: Some(terminal_id.clone()),
        shell: Some("/bin/cat".to_string()),
        cwd: Some(first_cwd.display().to_string()),
        project_id: Some("worktree-a".to_string()),
        session_key: Some(format!("gpui:worktree-a:{terminal_id}")),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };
    let second_config = TerminalPtyConfig {
        cwd: Some(second_cwd.display().to_string()),
        project_id: Some("worktree-b".to_string()),
        session_key: Some(format!("gpui:worktree-b:{terminal_id}")),
        ..first_config.clone()
    };

    let (first_session, _) = manager
        .attach_or_create_with_context(first_config, None, emit.clone())
        .expect("first terminal should start");
    assert_eq!(first_session.info().cwd, first_cwd.display().to_string());
    assert_eq!(first_session.info().project_id, "worktree-a");

    let (second_session, _) = manager
        .attach_or_create_with_context(second_config, None, emit)
        .expect("second terminal should replace incompatible session");
    assert!(!Arc::ptr_eq(&first_session, &second_session));
    assert_eq!(second_session.id(), terminal_id);
    assert_eq!(second_session.info().cwd, second_cwd.display().to_string());
    assert_eq!(second_session.info().project_id, "worktree-b");

    let _ = second_session.kill();
    let _ = fs::remove_dir_all(first_cwd);
    let _ = fs::remove_dir_all(second_cwd);
}

#[cfg(unix)]
#[test]
fn terminal_manager_uses_context_session_cwd_for_identity() {
    let manager = TerminalManager::new();
    let emit: EventSink = Arc::new(|_| true);
    let terminal_id = format!("test-context-cwd-terminal-{}", Uuid::new_v4());
    let project_cwd = std::env::temp_dir().join(format!("codux-project-{}", Uuid::new_v4()));
    let worktree_cwd = std::env::temp_dir().join(format!("codux-worktree-{}", Uuid::new_v4()));
    fs::create_dir_all(&project_cwd).unwrap();
    fs::create_dir_all(&worktree_cwd).unwrap();
    let context = TerminalLaunchContext {
        root_project_id: "project-1".to_string(),
        root_project_path: project_cwd.clone(),
        project_id: "worktree-context".to_string(),
        project_name: "Context Worktree".to_string(),
        project_path: project_cwd.clone(),
        support_dir: std::env::temp_dir(),
        runtime_root: std::env::temp_dir(),
        terminal_id: Some(terminal_id.clone()),
        slot_id: None,
        session_key: Some(format!("gpui:worktree-context:{terminal_id}")),
        session_title: None,
        session_cwd: Some(worktree_cwd.clone()),
        session_instance_id: None,
        memory_workspace_root: None,
        memory_prompt_file: None,
        memory_index_file: None,
        runtime_target: Default::default(),
        environment_variables: Default::default(),
    };
    let config = TerminalPtyConfig {
        terminal_id: Some(terminal_id),
        shell: Some("/bin/cat".to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };

    let (session, _) = manager
        .attach_or_create_with_context(config, Some(&context), emit)
        .expect("terminal should use context session cwd");

    assert_eq!(session.info().cwd, worktree_cwd.display().to_string());
    assert_eq!(session.info().project_id, "worktree-context");

    let _ = session.kill();
    let _ = fs::remove_dir_all(project_cwd);
    let _ = fs::remove_dir_all(worktree_cwd);
}

#[test]
fn terminal_event_subscribers_are_pruned_when_sink_is_closed() {
    let subscribers: Arc<parking_lot::Mutex<Vec<EventSubscriber>>> =
        Arc::new(parking_lot::Mutex::new(Vec::new()));
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    subscribers
        .lock()
        .push(EventSubscriber::anonymous(Arc::new(move |_| {
            tx.send(()).is_ok()
        })));

    emit_terminal_event(
        &subscribers,
        TerminalEvent::Exit {
            session_id: "session-a".to_string(),
            exit_code: None,
        },
    );
    assert_eq!(subscribers.lock().len(), 1);
    drop(rx);

    emit_terminal_event(
        &subscribers,
        TerminalEvent::Exit {
            session_id: "session-a".to_string(),
            exit_code: None,
        },
    );
    assert!(subscribers.lock().is_empty());
}

#[cfg(unix)]
#[test]
fn exit_event_observes_session_as_exited() {
    let manager = Arc::new(TerminalManager::new());
    let (tx, rx) = std::sync::mpsc::channel();
    let manager_for_event = Arc::clone(&manager);
    let session_id = manager
        .create(
            TerminalPtyConfig {
                command: Some("exit 0".to_string()),
                ..Default::default()
            },
            move |event| {
                if matches!(event, TerminalEvent::Exit { .. }) {
                    let _ = tx.send(manager_for_event.list());
                }
            },
        )
        .expect("create terminal");

    let terminals = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("exit event");
    let terminal = terminals
        .into_iter()
        .find(|terminal| terminal.id == session_id)
        .expect("exited terminal remains queryable");
    assert_eq!(terminal.status, "exited");
    assert!(!terminal.is_running);
}

#[cfg(unix)]
#[test]
fn terminal_manager_recreates_exited_session_with_same_id() {
    let manager = TerminalManager::new();
    let terminal_id = format!("test-restart-terminal-{}", Uuid::new_v4());
    let first = manager
        .attach_or_create_with_context(
            TerminalPtyConfig {
                terminal_id: Some(terminal_id.clone()),
                shell: Some("/bin/sh".to_string()),
                command: Some("exit 0".to_string()),
                ..Default::default()
            },
            None,
            Arc::new(|_| true),
        )
        .expect("first terminal should start")
        .0;

    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline && !first.has_exited() {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(first.has_exited());

    let second = manager
        .attach_or_create_with_context(
            TerminalPtyConfig {
                terminal_id: Some(terminal_id.clone()),
                shell: Some("/bin/cat".to_string()),
                ..Default::default()
            },
            None,
            Arc::new(|_| true),
        )
        .expect("exited terminal should restart")
        .0;

    assert_eq!(second.id(), terminal_id);
    assert!(!Arc::ptr_eq(&first, &second));
    assert!(second.info().is_running);
    let _ = second.kill();
}

#[test]
fn keyed_terminal_event_subscribers_replace_stale_sinks() {
    let subscribers: Arc<parking_lot::Mutex<Vec<EventSubscriber>>> =
        Arc::new(parking_lot::Mutex::new(Vec::new()));
    let anonymous_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let stale_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let latest_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let other_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    {
        let anonymous_hits = anonymous_hits.clone();
        subscribers
            .lock()
            .push(EventSubscriber::anonymous(Arc::new(move |_| {
                anonymous_hits.fetch_add(1, Ordering::SeqCst);
                true
            })));
    }
    {
        let stale_hits = stale_hits.clone();
        insert_keyed_event_subscriber(
            &subscribers,
            "remote-terminal:session-1".to_string(),
            Arc::new(move |_| {
                stale_hits.fetch_add(1, Ordering::SeqCst);
                true
            }),
        );
    }
    {
        let latest_hits = latest_hits.clone();
        insert_keyed_event_subscriber(
            &subscribers,
            "remote-terminal:session-1".to_string(),
            Arc::new(move |_| {
                latest_hits.fetch_add(1, Ordering::SeqCst);
                true
            }),
        );
    }
    {
        let other_hits = other_hits.clone();
        insert_keyed_event_subscriber(
            &subscribers,
            "remote-terminal:session-2".to_string(),
            Arc::new(move |_| {
                other_hits.fetch_add(1, Ordering::SeqCst);
                true
            }),
        );
    }

    emit_terminal_event(
        &subscribers,
        TerminalEvent::Output {
            session_id: "session-1".to_string(),
            text: "hello".to_string(),
            bytes: b"hello".to_vec(),
            buffer_length: 5,
            buffer_end: 5,
        },
    );

    assert_eq!(anonymous_hits.load(Ordering::SeqCst), 1);
    assert_eq!(stale_hits.load(Ordering::SeqCst), 0);
    assert_eq!(latest_hits.load(Ordering::SeqCst), 1);
    assert_eq!(other_hits.load(Ordering::SeqCst), 1);
    assert_eq!(subscribers.lock().len(), 3);
}

#[cfg(unix)]
#[test]
fn terminal_manager_registers_ai_runtime_terminal_lifecycle() {
    let dir = std::env::temp_dir().join(format!("codux-terminal-bridge-{}", Uuid::new_v4()));
    let bridge = Arc::new(AIRuntimeBridge::with_paths(
        dir.join("root"),
        dir.join("temp"),
        dir.join("home"),
    ));
    let manager = TerminalManager::with_ai_runtime(Arc::clone(&bridge));
    let terminal_id = format!("test-ai-terminal-{}", Uuid::new_v4());
    let config = TerminalPtyConfig {
        terminal_id: Some(terminal_id.clone()),
        root_project_id: Some("project-1".to_string()),
        project_id: Some("worktree-1".to_string()),
        worktree_id: Some("worktree-1".to_string()),
        slot_id: Some("slot-1".to_string()),
        session_key: Some("session-key-1".to_string()),
        title: Some("Codex".to_string()),
        tool: Some("codex".to_string()),
        shell: Some("/bin/cat".to_string()),
        cols: Some(80),
        rows: Some(24),
        scrollback_lines: Some(100),
        ..Default::default()
    };
    let emit: EventSink = Arc::new(|_| true);

    let (session, _) = manager
        .attach_or_create_with_context(config, None, emit)
        .expect("terminal should start");

    let terminals = bridge.registry().snapshot();
    assert_eq!(terminals.len(), 1);
    assert_eq!(terminals[0].terminal_id, terminal_id);
    assert_eq!(terminals[0].project_id, "worktree-1");
    assert_eq!(terminals[0].slot_id, "slot-1");
    assert_eq!(terminals[0].tool.as_deref(), Some("codex"));

    manager.kill(session.id()).expect("terminal should stop");
    assert!(bridge.registry().snapshot().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
