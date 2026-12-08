use super::*;
use std::{fs, path::PathBuf, process::Command, thread};

#[test]
fn terminal_vt_backend_event_does_not_hide_pending_general_update() {
    use crate::app::app_events::SettingsUpdateEvent;
    let event = SettingsUpdateEvent {
        revision: 5,
        general_revision: 3,
        terminal_vt_backend_revision: 5,
        statistics_revision: 4,
    };
    assert!(event.is_terminal_vt_backend_only_since(3));
    assert!(!event.is_terminal_vt_backend_only_since(2));
    assert!(!event.is_terminal_vt_backend_only_since(5));
}

// GPUI's Windows headless event loop exits its process on quit, so run it in an
// isolated copy of this test binary and require an explicit completion receipt.
#[test]
fn terminal_vt_backend_action_headless() {
    const ROOT_ENV: &str = "CODUX_T32_HEADLESS_TEST_ROOT";
    if let Some(root) = std::env::var_os(ROOT_ENV) {
        run_headless(PathBuf::from(root));
        return;
    }

    let root = std::env::temp_dir().join(format!("codux-vt-action-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&root).unwrap();
    fs::create_dir(root.join("home")).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "app::settings_actions::tests::terminal_vt_backend_action_headless",
            "--nocapture",
        ])
        .env(ROOT_ENV, &root)
        .env("HOME", root.join("home"))
        .env("USERPROFILE", root.join("home"))
        .env("APPDATA", root.join("appdata"))
        .env("LOCALAPPDATA", root.join("localappdata"))
        .env("TEMP", &root)
        .env("TMP", &root)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(90);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "headless settings action timed out; fixture: {}",
                root.display()
            );
        }
        thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "headless child failed: {status}");
    assert_eq!(
        fs::read_to_string(root.join("completed")).unwrap(),
        "success, failure, existing pane and PTY verified"
    );
}

fn run_headless(root: PathBuf) {
    let support = root.join("support");
    fs::create_dir_all(&support).unwrap();
    let path = support.join("settings.json");
    fs::write(
        &path,
        r#"{"terminalFontSize":"18","terminalVtBackend":"alacritty"}"#,
    )
    .unwrap();
    let service = RuntimeService::new(support.clone());
    let runtime = RuntimeInventory::load();
    let state = service.reload_state();
    let manager = service.terminal_manager();
    let terminal_id = format!("vt-action-{}", uuid::Uuid::new_v4());
    let instance_id = uuid::Uuid::new_v4().to_string();

    gpui_platform::headless()
        .with_quit_mode(gpui::QuitMode::Explicit)
        .run(move |cx| {
            let mut main = CoduxApp::new_settings_window_from_state(
                state.clone(),
                runtime.clone(),
                service.clone(),
            );
            main.window_mode = AppWindowMode::Main;
            let mut config = main.terminal_config_from_settings();
            // Any call to apply_terminal_text_settings would overwrite this value.
            config.font_size = px(27.0);
            let pane = TerminalPane::spawn_with_pty_config(
                cx,
                manager.clone(),
                TerminalPtyConfig {
                    cwd: Some(support.to_string_lossy().into_owned()),
                    shell: Some("cmd.exe".into()),
                    terminal_id: Some(terminal_id.clone()),
                    session_instance_id: Some(instance_id.clone()),
                    support_dir: Some(support),
                    ..Default::default()
                },
                config,
            )
            .unwrap();
            main.terminals.push(TerminalTab {
                id: 1,
                label: "test terminal".into(),
                terminal_id: Some(terminal_id.clone()),
                panes: vec![TerminalPaneSlot {
                    title: "test pane".into(),
                    terminal_id: Some(terminal_id.clone()),
                    pane: Some(pane.clone()),
                    restored_output_bytes: 0,
                    restored_output_tail: String::new(),
                }],
            });
            let main = cx.new(|_| main);
            let settings = cx
                .new(|_| CoduxApp::new_settings_window_from_state(state, runtime, service.clone()));
            cx.spawn(async move |cx| {
                let timer = cx.background_executor().clone();
                let deadline = Instant::now() + Duration::from_secs(10);
                while !manager.snapshot(&terminal_id).unwrap().contains('>') {
                    assert!(Instant::now() < deadline, "PTY prompt did not arrive");
                    timer.timer(Duration::from_millis(20)).await;
                }
                pane.send_text("echo codux-vt-action-sentinel\r").unwrap();
                let deadline = Instant::now() + Duration::from_secs(10);
                while manager
                    .snapshot(&terminal_id)
                    .unwrap()
                    .matches("codux-vt-action-sentinel")
                    .count()
                    < 2
                {
                    assert!(Instant::now() < deadline, "PTY output did not arrive");
                    timer.timer(Duration::from_millis(20)).await;
                }
                timer.timer(Duration::from_millis(250)).await;
                let screen = manager.screen_snapshot(&terminal_id).unwrap();
                let session = manager
                    .list()
                    .into_iter()
                    .find(|s| s.id == terminal_id)
                    .unwrap();
                assert!(session.is_running);
                assert_eq!(manager.vt_backend_reports(), vec![(codux_terminal_core::VtBackendKind::Alacritty, None)]);

                for (input, expected) in [
                    ("  GhOsTtY ", "ghostty"),
                    ("unknown", "alacritty"),
                    ("ghostty", "ghostty"),
                ] {
                    settings.update(cx, |app, cx| {
                        app.set_terminal_vt_backend(input.into(), cx);
                        assert_eq!(app.status_message, "saving terminal VT backend preference");
                    });
                    let deadline = Instant::now() + Duration::from_secs(10);
                    loop {
                        let done = cx.update(|cx| {
                            settings.read(cx).status_message
                                == format!("terminal VT backend preference saved: {expected}")
                        });
                        if done {
                            break;
                        }
                        assert!(Instant::now() < deadline, "save feedback did not arrive");
                        timer.timer(Duration::from_millis(10)).await;
                    }
                    cx.update(|cx| {
                        assert_eq!(
                            settings.read(cx).state.settings.terminal_vt_backend,
                            expected
                        );
                        main.update(cx, |app, cx| assert!(app.apply_settings_update_event(cx)));
                        assert_eq!(main.read(cx).state.settings.terminal_vt_backend, expected);
                        let current = main.read(cx).terminals[0].panes[0].pane.as_ref().unwrap();
                        assert_eq!(current.view.entity_id(), pane.view.entity_id());
                        assert_eq!(
                            current.terminal_instance_id().as_deref(),
                            Some(instance_id.as_str())
                        );
                        assert_eq!(current.view.read(cx).config().font_size, px(27.0));
                    });
                    cx.update(|cx| {
                        use codux_terminal_core::VtBackendKind;
                        let kind = if expected == "ghostty" {
                            VtBackendKind::Ghostty
                        } else {
                            VtBackendKind::Alacritty
                        };
                        let config = main.read(cx).terminal_config_from_settings();
                        assert_eq!(config.vt_backend, kind);
                        // A registered pane reused during project restore keeps its creation preference.
                        let mut refreshed = config.clone();
                        refreshed.font_size = px(27.0);
                        crate::app::terminal_state::refresh_terminal_pane_config(&pane, &refreshed, cx);
                        assert_eq!(pane.view.read(cx).config().vt_backend, VtBackendKind::Alacritty);
                        assert_eq!(pane.view.read(cx).vt_backend_report(cx), (VtBackendKind::Alacritty, None));
                        let new_id = format!("vt-new-{}", uuid::Uuid::new_v4());
                        let pty = TerminalPtyConfig {
                            cwd: Some(root.to_string_lossy().into_owned()),
                            shell: Some("cmd.exe".into()),
                            terminal_id: Some(new_id.clone()),
                            support_dir: Some(root.join("support")),
                            ..Default::default()
                        };
                        let new_pane = TerminalPane::spawn_with_pty_config(
                            cx, manager.clone(), pty, config.clone(),
                        )
                        .unwrap();
                        let report = crate::app::vt_backend_test_support::expected_backend(kind);
                        assert_eq!(
                            new_pane.view.read(cx).vt_backend_report(cx),
                            report
                        );
                        assert_eq!(
                            pane.view.read(cx).vt_backend_report(cx),
                            (VtBackendKind::Alacritty, None)
                        );
                        assert_eq!(pane.view.read(cx).config().vt_backend, VtBackendKind::Alacritty);
                        let reports = manager.vt_backend_reports();
                        assert_eq!(reports.len(), 2);
                        assert!(reports.contains(&report));
                        assert!(reports.contains(&(VtBackendKind::Alacritty, None)));
                        // A hosted pane still constructs its renderer locally, without
                        // attaching to or launching a remote host.
                        let (hosted, _pending) = TerminalPane::pending_with_pty_config(
                            cx,
                            TerminalPtyConfig {
                                runtime_target: codux_runtime::project_store::ProjectRuntimeTarget::Remote {
                                    device_id: "isolated-test-host".into(),
                                },
                                ..Default::default()
                            },
                            config,
                        );
                        assert_eq!(
                            hosted.view.read(cx).vt_backend_report(cx),
                            report
                        );
                        // Exercise the production pending model constructor with existing in-memory history.
                        let tail = "T36-RESTORE\x1b[6n";
                        let restored_config = main.read(cx).terminal_config_from_settings();
                        let (restored, _attach) = TerminalPane::pending_with_restored_output(
                            cx,
                            TerminalPtyConfig::default(),
                            restored_config,
                            Some(codux_runtime::terminal_pty::TerminalOutputSnapshot {
                                bytes: tail.len(),
                                tail: tail.to_string(),
                            }),
                        );
                        assert_eq!(
                            restored.view.read(cx).vt_backend_report(cx),
                            report
                        );
                        let replay = restored.view.read(cx).screen_snapshot_for_test(cx);
                        let text: String = replay.cells.iter().map(|cell| cell.text.as_str()).collect();
                        assert_eq!(text.matches("T36-RESTORE").count(), 1);
                        restored.assert_pending_no_input_for_test();
                        assert_eq!(manager.screen_snapshot(&terminal_id).unwrap(), screen);
                        println!("T3.6 restored screen preference={kind:?}, report={report:?}, one replay marker, zero pending input, existing host unchanged");
                        println!("T3.4 preference={kind:?}, report={report:?}; existing pane unchanged; new local host and local/hosted render screens verified");
                        manager.kill_and_wait(&new_id, Duration::from_secs(3)).unwrap();
                    });
                    let raw: serde_json::Value =
                        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                    assert_eq!(raw["terminalVtBackend"], expected);
                    assert_eq!(service.reload_settings().terminal_vt_backend, expected);
                    assert_eq!(manager.screen_snapshot(&terminal_id).unwrap(), screen);
                }

                let revision = current_settings_update_event().revision;
                fs::rename(&path, path.with_file_name("saved-settings.json")).unwrap();
                fs::create_dir(&path).unwrap();
                settings.update(cx, |app, cx| {
                    app.set_terminal_vt_backend("alacritty".into(), cx)
                });
                let deadline = Instant::now() + Duration::from_secs(10);
                loop {
                    if cx.update(|cx| {
                        settings
                            .read(cx)
                            .status_message
                            .starts_with("failed to save settings: ")
                    }) {
                        break;
                    }
                    assert!(Instant::now() < deadline, "failure feedback did not arrive");
                    timer.timer(Duration::from_millis(10)).await;
                }
                cx.update(|cx| {
                    assert_eq!(
                        settings.read(cx).state.settings.terminal_vt_backend,
                        "ghostty"
                    );
                    main.update(cx, |app, cx| assert!(!app.apply_settings_update_event(cx)));
                    assert_eq!(main.read(cx).state.settings.terminal_vt_backend, "ghostty");
                    let current = main.read(cx).terminals[0].panes[0].pane.as_ref().unwrap();
                    assert_eq!(current.view.entity_id(), pane.view.entity_id());
                    assert_eq!(
                        current.terminal_instance_id().as_deref(),
                        Some(instance_id.as_str())
                    );
                    assert_eq!(current.view.read(cx).config().font_size, px(27.0));
                });
                assert_eq!(current_settings_update_event().revision, revision);
                assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                let saved: serde_json::Value = serde_json::from_slice(
                    &fs::read(path.with_file_name("saved-settings.json")).unwrap(),
                )
                .unwrap();
                assert_eq!(saved["terminalVtBackend"], "ghostty");
                assert_eq!(manager.screen_snapshot(&terminal_id).unwrap(), screen);
                let after = manager
                    .list()
                    .into_iter()
                    .find(|s| s.id == terminal_id)
                    .unwrap();
                assert!(after.is_running);
                assert_eq!(manager.vt_backend_reports(), vec![(codux_terminal_core::VtBackendKind::Alacritty, None)]);
                assert_eq!(after.created_at, session.created_at);
                assert_eq!((after.cols, after.rows), (session.cols, session.rows));
                manager.kill(&terminal_id).unwrap();
                fs::write(
                    root.join("completed"),
                    "success, failure, existing pane and PTY verified",
                )
                .unwrap();
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
}
