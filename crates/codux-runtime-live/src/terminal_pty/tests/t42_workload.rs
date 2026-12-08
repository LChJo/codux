use super::*;
use codux_terminal_core::VtBackendKind;

fn backend_cases() -> Vec<VtBackendKind> {
    if std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_some() {
        assert_eq!(VtBackendKind::Ghostty.unavailable_reason(), None);
        vec![VtBackendKind::Alacritty, VtBackendKind::Ghostty]
    } else {
        vec![VtBackendKind::Alacritty]
    }
}

struct Cleanup<'a>(&'a TerminalManager, String);
impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        let _ = self
            .0
            .kill_and_wait_if_present(&self.1, Duration::from_secs(5));
    }
}

#[test]
fn t42_windows_lease_expiry_preserves_live_host() {
    for backend in backend_cases() {
        let manager = TerminalManager::new();
        let (session, rx) = manager
            .attach_or_create_with_context(
                TerminalPtyConfig {
                    vt_backend: backend,
                    shell: Some(std::env::var("COMSPEC").unwrap()),
                    cols: Some(80),
                    rows: Some(24),
                    scrollback_lines: Some(500),
                    ..Default::default()
                },
                None,
                Arc::new(|_| true),
            )
            .unwrap();
        let id = session.id().to_owned();
        let _cleanup = Cleanup(&manager, id.clone());
        assert_eq!(manager.vt_backend_reports(), vec![(backend, None)]);
        let claimed = manager.claim_viewport(&id, "remote:t42-first").unwrap();
        let expired = manager
            .expire_viewport_lease_for_test(&id)
            .unwrap()
            .unwrap();
        assert_eq!(expired.owner, "desktop");
        assert!(expired.generation > claimed.generation);
        let next = manager.claim_viewport(&id, "remote:t42-next").unwrap();
        assert!(next.generation > expired.generation);
        manager.write(&id, b"echo T42-^LEASE-LIVE\r").unwrap();
        assert!(
            recv_until_contains(&rx, "T42-LEASE-LIVE", Duration::from_secs(10))
                .contains("T42-LEASE-LIVE")
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while !session
            .screen_snapshot()
            .cells
            .iter()
            .map(|cell| cell.text.as_str())
            .collect::<String>()
            .contains("T42-LEASE-LIVE")
        {
            assert!(
                Instant::now() < deadline,
                "live marker missing from host cells"
            );
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(
            manager.viewport_state(&id).unwrap().owner,
            "remote:t42-next"
        );
        assert_eq!(manager.vt_backend_reports(), vec![(backend, None)]);
        println!("T42 {backend:?} lease expiry and live handoff PASS");
    }
}

#[test]
#[ignore = "explicit offline run with installed Claude Code and Codex executable paths"]
fn t42_windows_installed_cli_help() {
    for (tool, path_var) in [
        ("claude", "CODUX_T42_CLAUDE_EXE"),
        ("codex", "CODUX_T42_CODEX_EXE"),
    ] {
        let exe = std::env::var(path_var).expect("installed local CLI executable required");
        assert!(Path::new(&exe).is_file());
        for backend in backend_cases() {
            let manager = TerminalManager::new();
            let (events_tx, events_rx) = flume::unbounded();
            let (session, rx) = manager
                .attach_or_create_with_context(
                    TerminalPtyConfig {
                        vt_backend: backend,
                        shell: Some(exe.clone()),
                        command: Some("--help".into()),
                        cols: Some(120),
                        rows: Some(200),
                        scrollback_lines: Some(500),
                        env: Some(
                            [
                                ("TERM_PROGRAM".into(), "ghostty".into()),
                                ("DISABLE_AUTOUPDATER".into(), "1".into()),
                                ("DISABLE_TELEMETRY".into(), "1".into()),
                                (
                                    "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC".into(),
                                    "1".into(),
                                ),
                            ]
                            .into(),
                        ),
                        ..Default::default()
                    },
                    None,
                    Arc::new(move |event| events_tx.send(event).is_ok()),
                )
                .unwrap();
            let _cleanup = Cleanup(&manager, session.id().to_owned());
            assert_eq!(session.screen.lock().backend_kind(), backend);
            assert_eq!(session.screen.lock().backend_fallback_reason(), None);
            let raw = recv_until_contains(&rx, "Usage:", Duration::from_secs(20));
            assert!(raw.contains("Usage:"), "{tool} help did not reach PTY");
            let deadline = Instant::now() + Duration::from_secs(20);
            loop {
                let event = events_rx
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .expect("CLI exit event");
                if let TerminalEvent::Exit { exit_code, .. } = event {
                    assert_eq!(exit_code, Some(0), "{tool} --help exit");
                    break;
                }
            }
            let screen = session.screen_snapshot();
            assert!(
                screen
                    .cells
                    .iter()
                    .map(|cell| cell.text.as_str())
                    .collect::<String>()
                    .contains("Usage:"),
                "{tool} help missing from VT cells"
            );
            println!("T42 {backend:?} {tool} --help PASS exit=0; TERM_PROGRAM=ghostty");
        }
    }
}
