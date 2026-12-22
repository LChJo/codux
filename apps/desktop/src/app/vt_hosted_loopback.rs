use super::*;
use codux_runtime::{
    project_store::ProjectStore,
    remote::{RemoteController, RemoteControllerTarget, RemoteHostRuntime},
    runtime_terminal::RuntimeTerminalController,
    settings::SettingsService,
};
use codux_terminal_core::VtBackendKind;
use gpui::{Entity, QuitMode};
use gpui_component::Root;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{fs, path::PathBuf};

const SESSION: &str = "t36-hosted-session";
const BASE: &str = "T36-HOSTED-BASE";
const GAP: &str = "T36-HOSTED-GAP";
const LIVE: &str = "T36-HOSTED-LIVE";
const AFTER: &str = "T36-HOSTED-AFTER";
const BOUNDARY: &str = "T36-HOSTED-BOUNDARY";
const ALT: &str = "T36-HOSTED-ALT";
const UNICODE_SEED_COMMAND: &[u8] = b"\"%SystemRoot%\\System32\\WindowsPowerShell\\v1.0\\powershell.exe\" -NoLogo -NoProfile -NonInteractive -Command \"Get-Content -Encoding UTF8 ret-seed.txt | ForEach-Object { Write-Host $_ }\"\r";
const UNICODE_GAP_COMMAND: &[u8] = b"\"%SystemRoot%\\System32\\WindowsPowerShell\\v1.0\\powershell.exe\" -NoLogo -NoProfile -NonInteractive -Command \"Get-Content -Encoding UTF8 ret-gap.txt | ForEach-Object { Write-Host $_ }\"\r";

struct PaneFixture {
    pane: Entity<TerminalView>,
}

impl Render for PaneFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.pane.clone())
    }
}

fn connect(target: &RemoteControllerTarget) -> Arc<RemoteController> {
    Arc::new(
        codux_runtime::async_runtime::block_on(RemoteController::connect_smoke_loopback(
            target,
            Arc::new(|_, state| {
                println!("controller state={state}");
            }),
        ))
        .unwrap(),
    )
}

pub(super) fn screen(pane: &TerminalPane, cx: &App) -> String {
    // Count each retained row once, including scrollback. Viewport-only counts
    // can drop a marker as subsequent real PTY output scrolls it out of view.
    let view = pane.view.read(cx);
    let bottom = view.screen_at_offset_for_test(0, cx);
    let history = bottom.total_lines.saturating_sub(bottom.rows);
    let mut text = String::new();
    for top in (0..history).step_by(bottom.rows.max(1)) {
        let snapshot = view.screen_at_offset_for_test(history - top, cx);
        let rows = bottom.rows.min(history - top) as i32;
        for cell in snapshot.cells.iter().filter(|cell| cell.row < rows) {
            text.push_str(&cell.text);
        }
    }
    for cell in &bottom.cells {
        text.push_str(&cell.text);
    }
    text
}

#[test]
fn hosted_loopback_reconnect() {
    // The observer launches only this test with a clean environment.
    let root = PathBuf::from(
        std::env::var_os("CODUX_T36_HOSTED_ROOT").expect("isolated observer required"),
    );
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("target");
    assert_eq!(root.parent(), Some(target.as_path()));
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("t36-hosted-")
    );
    assert!(codux_runtime::runtime_paths::app_support_dir().starts_with(&root));
    assert!(codux_runtime::runtime_paths::runtime_temp_dir().starts_with(&root));
    let host_support = root.join("host");
    let client_support = root.join("client");
    let project = root.join("project");
    let cmd = PathBuf::from(std::env::var_os("COMSPEC").unwrap());
    assert!(cmd.is_file());
    for path in [&host_support, &client_support, &project] {
        fs::create_dir_all(path).unwrap();
    }
    // Synthetic fixture-only pairing record; production authorization still validates it.
    let token = uuid::Uuid::new_v4().to_string();
    fs::write(host_support.join("settings.json"), serde_json::to_vec(&serde_json::json!({
        "terminalVtBackend": "alacritty", "terminalShell": cmd, "wslEnabled": false,
        "remote": {"isEnabled": true, "hostID": "t36-host", "hostToken": "fixture-host",
            "cachedDevices": [{"id":"t36-device","hostId":"t36-host","deviceToken":token,"name":"isolated"}]}
    })).unwrap()).unwrap();
    fs::write(
        client_support.join("settings.json"),
        br#"{"terminalVtBackend":"alacritty","remote":{"isEnabled":false}}"#,
    )
    .unwrap();
    let project_id = ProjectStore::new(host_support.clone())
        .create_or_select_project("T36 hosted", project.to_str().unwrap())
        .unwrap();
    codux_runtime::config::flush_all_config_writes();
    let host = Arc::new(RemoteHostRuntime::new_smoke_loopback(host_support));
    let manager = host.terminal_manager();
    host.start();
    let deadline = Instant::now() + Duration::from_secs(15);
    let ticket = loop {
        if let Some(ticket) = host.smoke_loopback_ticket() {
            break ticket;
        }
        assert!(
            Instant::now() < deadline,
            "host did not start: {:?}",
            host.snapshot()
        );
        std::thread::sleep(Duration::from_millis(30));
    };
    let target = RemoteControllerTarget {
        host_id: "t36-host".into(),
        device_id: "t36-device".into(),
        device_token: token,
        relay_url: String::new(),
        node_id: String::new(),
        ticket,
        relay_authentication: String::new(),
    };
    let controller = connect(&target);
    let pty = TerminalPtyConfig {
        cwd: Some(project.to_string_lossy().into_owned()),
        root_project_id: Some(project_id.clone()),
        worktree_id: Some(project_id),
        terminal_id: Some(SESSION.into()),
        runtime_target: codux_runtime::project_store::ProjectRuntimeTarget::Remote {
            device_id: "t36-host".into(),
        },
        ..Default::default()
    };
    let settings = SettingsService::new(client_support.clone());
    assert_eq!(settings.summary().terminal_vt_backend, "alacritty");
    let observations = Arc::new(std::sync::Mutex::new(Vec::<(&'static str, bool)>::new()));
    let completed = observations.clone();
    gpui_platform::application().with_assets(crate::assets::CoduxAssets)
        .with_quit_mode(QuitMode::Explicit).run(move |cx| {
        gpui_component::init(cx);
        let config = terminal_config_for_settings(&settings.summary(), gpui::WindowAppearance::Light);
        let (pane, pending) = TerminalPane::pending_with_pty_config(cx, pty.clone(), config.clone());
        let fixture = cx.new(|_| PaneFixture { pane: pane.view.clone() });
        let bounds = Bounds::centered(None, size(px(1000.), px(500.)), cx);
        let window = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)), focus: false, show: true, ..Default::default()
        }, |window, cx| {
            window.set_window_title("Codux T3.6 isolated hosted loopback");
            cx.new(|cx| Root::new(fixture.clone(), window, cx))
        }).unwrap();
        let window: gpui::AnyWindowHandle = window.into();
        cx.spawn(async move |cx| {
            let timer = cx.background_executor().clone();
            window.update(cx, |_, w, _| {
                let RawWindowHandle::Win32(raw) = w.window_handle().unwrap().as_raw() else { panic!("not Win32"); };
                let hwnd = raw.hwnd.get() as windows_sys::Win32::Foundation::HWND;
                assert_ne!(unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) }, 0);
                println!("native HWND={hwnd:?}");
            }).unwrap();
            let remote: Arc<dyn RuntimeTerminalController> = controller.clone();
            let pty_a = pty.clone();
            let id = cx.background_executor().spawn(async move {
                TerminalPane::attach_pending_session_hosted(remote, pty_a, config, pending).unwrap()
            }).await;
            assert_eq!(id, SESSION);
            let deadline = Instant::now() + Duration::from_secs(12);
            while !manager.snapshot(&id).is_ok_and(|s| s.contains('>')) {
                assert!(Instant::now() < deadline, "shell prompt");
                timer.timer(Duration::from_millis(50)).await;
            }
            pane.send_text("for /L %i in (1,1,70) do @echo T36-HIST-%i\r").unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if cx.update(|cx| screen(&pane,cx).contains("T36-HIST-70")) { break; }
                assert!(Instant::now() < deadline, "initial real scrollback");
                timer.timer(Duration::from_millis(50)).await;
            }
            let nonce = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
            pane.send_text(&format!("set T36_NONCE={nonce}\recho T36-HOSTED-^BASE\r")).unwrap();
            let deadline = Instant::now() + Duration::from_secs(12);
            loop {
                let count = cx.update(|cx| screen(&pane,cx).matches(BASE).count());
                if count == 1 { break; }
                assert!(Instant::now() < deadline, "initial pane marker count={count}");
                timer.timer(Duration::from_millis(50)).await;
            }
            let old_screen = cx.update(|cx| {
                assert_eq!(pane.view.read(cx).vt_backend_report(cx), (VtBackendKind::Alacritty, None));
                pane.view.read(cx).screen_identity_for_test(cx)
            });
            let initial = manager.list().into_iter().find(|s| s.id == id).unwrap();
            let initial_viewport = manager.viewport_state(&id).unwrap();
            assert_eq!(manager.vt_backend_reports(), vec![(VtBackendKind::Alacritty,None)]);
            println!("initial session={id} created_at={} screen={old_screen:#x} BASE=1 viewport={initial_viewport:?}", initial.created_at);
            let (history_before, anchor_before) = cx.update(|cx| {
                let view = pane.view.read(cx);
                let bottom = view.screen_snapshot_for_test(cx);
                let history = bottom.total_lines - bottom.rows;
                assert!(history > bottom.rows, "fixture needs historical rows");
                let earliest = view.screen_at_offset_for_test(history, cx);
                view.scroll_to_offset_for_test(history, cx);
                (earliest, view.screen_snapshot_for_test(cx))
            });
            codux_runtime::async_runtime::block_on(controller.shutdown());
            let deadline = Instant::now() + Duration::from_secs(10);
            while host.snapshot().online_devices != 0 {
                assert!(Instant::now() < deadline, "host did not observe disconnect");
                timer.timer(Duration::from_millis(50)).await;
            }
            manager.write(&id, b"echo T36-HOSTED-^GAP\r").unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while !manager.snapshot(&id).unwrap().contains(GAP) {
                assert!(Instant::now() < deadline, "host gap marker");
                timer.timer(Duration::from_millis(50)).await;
            }
            assert_eq!(cx.update(|cx| screen(&pane,cx).matches(GAP).count()), 0);
            settings.set_terminal_vt_backend("ghostty").unwrap();
            assert_eq!(settings.summary().terminal_vt_backend,"ghostty");
            let next = connect(&target);
            assert!(pane.rebind_hosted_controller(next.clone()));
            manager.write(&id, b"echo T36-HOSTED-^BOUNDARY\r").unwrap();
            // An output marker from the previously disconnected shell is the baseline oracle.
            let deadline = Instant::now() + Duration::from_secs(8);
            while Instant::now() < deadline {
                if cx.update(|cx| pane.view.read(cx).screen_at_offset_for_test(0,cx).cells.iter().map(|cell| cell.text.as_str()).collect::<String>().contains(GAP)) { break; }
                timer.timer(Duration::from_millis(50)).await;
            }
            let (history_preserved, anchor_preserved) = cx.update(|cx| {
                let view = pane.view.read(cx);
                let anchor_after = view.screen_snapshot_for_test(cx);
                let history = anchor_after.total_lines - anchor_after.rows;
                let earliest = view.screen_at_offset_for_test(history, cx);
                let history_preserved = history >= history_before.display_offset
                    && earliest.cells == history_before.cells;
                let anchor_preserved = anchor_after.display_offset > 0
                    && anchor_after.cells == anchor_before.cells;
                println!("history before={} after={} anchor before={} after={} preserved={history_preserved}/{anchor_preserved}", history_before.display_offset, history, anchor_before.display_offset, anchor_after.display_offset);
                view.scroll_to_offset_for_test(0, cx);
                (history_preserved, anchor_preserved)
            });
            let rebound = cx.update(|cx| {
                assert_eq!(pane.view.read(cx).screen_identity_for_test(cx), old_screen);
                assert_eq!(pane.view.read(cx).vt_backend_report(cx), (VtBackendKind::Alacritty,None));
                println!("rebound screen={old_screen:#x} engine=Alacritty fallback=none");
                screen(&pane,cx)
            });
            println!("rebound BASE={} GAP={}", rebound.matches(BASE).count(), rebound.matches(GAP).count());
            let expected_live = format!("{LIVE}-{nonce}");
            pane.send_text("echo T36-HOSTED-^LIVE-%T36_NONCE%\r").unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            while Instant::now() < deadline {
                if cx.update(|cx| screen(&pane,cx).contains(&expected_live)) { break; }
                timer.timer(Duration::from_millis(50)).await;
            }
            let old_text = cx.update(|cx| screen(&pane,cx));
            println!("rebind live={} nonce={} host_nonce={}",old_text.matches(LIVE).count(),old_text.contains(&expected_live), manager.snapshot(&id).unwrap().contains(&expected_live));
            let boundary_host: String = manager.screen_snapshot(&id).unwrap().cells.iter().map(|cell| cell.text.as_str()).collect();
            let boundary_once = old_text.matches(BOUNDARY).count() == 1
                && boundary_host.matches(BOUNDARY).count() == 1;
            println!("rebind boundary count={} host screen={}", old_text.matches(BOUNDARY).count(), boundary_host.matches(BOUNDARY).count());
            let rebound_viewport = manager.viewport_state(&id).unwrap();
            println!("rebound viewport={rebound_viewport:?}");
            let preference = terminal_config_for_settings(&settings.summary(), gpui::WindowAppearance::Light);
            let (new_pane,new_pending) = cx.update(|cx| TerminalPane::pending_with_pty_config(cx,pty.clone(),preference.clone()));
            window.update(cx, |_, w, cx| {
                fixture.update(cx, |fixture, cx| {
                    fixture.pane = new_pane.view.clone();
                    cx.notify();
                });
                w.refresh();
            }).unwrap();
            let next_remote: Arc<dyn RuntimeTerminalController> = next.clone();
            let mut other_config = pty.clone();
            other_config.terminal_id = Some("t36-hosted-other".into());
            let reattach_id = cx.background_executor().spawn(async move {
                TerminalPane::attach_pending_session_hosted(next_remote,pty,preference,new_pending).unwrap()
            }).await;
            assert_eq!(reattach_id,id);
            let deadline = Instant::now() + Duration::from_secs(8);
            while Instant::now() < deadline {
                if cx.update(|cx| screen(&new_pane,cx).contains(GAP)) { break; }
                timer.timer(Duration::from_millis(50)).await;
            }
            let new_text = cx.update(|cx| {
                assert_eq!(new_pane.view.read(cx).vt_backend_report(cx),(VtBackendKind::Alacritty,Some("backend-unavailable".into())));
                assert_ne!(new_pane.view.read(cx).screen_identity_for_test(cx),old_screen);
                println!("new client preference=ghostty engine=Alacritty fallback=backend-unavailable");
                screen(&new_pane,cx)
            });
            println!("reattach BASE={} GAP={} LIVE={}",new_text.matches(BASE).count(),new_text.matches(GAP).count(),new_text.matches(LIVE).count());
            let record_reattach = |stage: &str, cx: &App| {
                let view = new_pane.view.read(cx);
                let host_baseline = manager.baseline_snapshot(&id, 200_000, None).unwrap();
                fs::write(root.join(format!("reattach-{stage}.json")), serde_json::to_vec(&serde_json::json!({
                    "pane": view.screen_at_offset_for_test(0, cx),
                    "pane_primary": view.primary_history_for_test(cx),
                    "pane_text": screen(&new_pane, cx),
                    "host_screen": host_baseline.screen,
                    "host_data": host_baseline.data,
                    "host_buffer_end": host_baseline.buffer_end,
                    "host_raw": manager.snapshot(&id).unwrap(),
                    "viewport": format!("{:?}", manager.viewport_state(&id).unwrap()),
                })).unwrap()).unwrap();
            };
            cx.update(|cx| record_reattach("before-after", cx));
            let expected_after = format!("{AFTER}-{nonce}");
            new_pane.send_text("echo T36-HOSTED-^AFTER-%T36_NONCE%\r").unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            while Instant::now() < deadline {
                if cx.update(|cx| screen(&new_pane,cx).contains(&expected_after)) { break; }
                timer.timer(Duration::from_millis(50)).await;
            }
            let after_text = cx.update(|cx| screen(&new_pane,cx));
            cx.update(|cx| record_reattach("after-after", cx));
            println!("reattach live AFTER={} same shell={} host_nonce={}",after_text.matches(AFTER).count(),after_text.contains(&expected_after), manager.snapshot(&id).unwrap().contains(&expected_after));
            let current = manager.list();
            assert_eq!(current.len(),1);
            assert_eq!(current[0].id,id);
            assert_eq!(current[0].created_at,initial.created_at);
            assert!(current[0].is_running);
            assert_eq!(manager.vt_backend_reports(),vec![(VtBackendKind::Alacritty,None)]);
            println!("reattach full-buffer after BASE={} GAP={} LIVE={}", after_text.matches(BASE).count(), after_text.matches(GAP).count(), after_text.matches(LIVE).count());
            let reattached_viewport = manager.viewport_state(&id).unwrap();
            println!("reattached viewport={reattached_viewport:?}; host created_at={} engine=Alacritty; new screen identity={:#x}", current[0].created_at, cx.update(|cx| new_pane.view.read(cx).screen_identity_for_test(cx)));
            // A second real PTY is an independent output source for the demux check.
            let other_output = Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
            let output = other_output.clone();
            next.register_terminal_output("t36-hosted-other",Box::new(move |bytes| {
                output.lock().unwrap().extend(bytes);
            }));
            let other_id = next.open_terminal(&other_config).unwrap();
            assert_eq!(other_id,"t36-hosted-other");
            let deadline = Instant::now() + Duration::from_secs(8);
            while !manager.snapshot(&other_id).is_ok_and(|s| s.contains('>')) {
                assert!(Instant::now() < deadline,"second shell prompt");
                timer.timer(Duration::from_millis(50)).await;
            }
            assert!(next.terminal_input(&other_id,"echo T36-HOSTED-^OTHER\r"));
            let deadline = Instant::now() + Duration::from_secs(8);
            let other_received = loop {
                if String::from_utf8_lossy(&other_output.lock().unwrap()).contains("T36-HOSTED-OTHER") { break true; }
                if Instant::now() >= deadline { break false; }
                timer.timer(Duration::from_millis(50)).await;
            };
            timer.timer(Duration::from_millis(150)).await;
            let other_leaked = cx.update(|cx| screen(&new_pane,cx).contains("T36-HOSTED-OTHER") || screen(&pane,cx).contains("T36-HOSTED-OTHER"));
            println!("other session marker received={other_received} leaked={other_leaked}");
            // The fixture's own cmd emits actual VT output, rather than injecting
            // synthetic history into the controller or pane.
            fs::write(project.join("t36-alt.cmd"), b"@echo off\r\necho \x1b[?1049hT36-HOSTED-ALT\r\necho \x1b[?996n\r\npause >nul\r\necho T36-ALT-GAP\r\npause >nul\r\necho \x1b[?1049l\r\n").unwrap();
            assert!(next.terminal_input(&other_id, "t36-alt.cmd\r"));
            let deadline = Instant::now() + Duration::from_secs(5);
            let (alt_host, query_host) = loop {
                let snapshot = manager.screen_snapshot(&other_id).unwrap();
                let raw = manager.snapshot(&other_id).unwrap();
                let alt = snapshot.input_mode.alternate_screen && raw.contains(ALT);
                let query = raw.contains("\x1b[?996n");
                if (alt && query) || Instant::now() >= deadline { break (alt, query); }
                timer.timer(Duration::from_millis(50)).await;
            };
            let input_before = manager.input_snapshot(&other_id).unwrap().bytes;
            let alt_config = terminal_config_for_settings(&settings.summary(), gpui::WindowAppearance::Light);
            let (alt_pane, alt_pending) = cx.update(|cx| TerminalPane::pending_with_pty_config(cx, other_config.clone(), alt_config.clone()));
            window.update(cx, |_, w, cx| {
                fixture.update(cx, |fixture, cx| {
                    fixture.pane = alt_pane.view.clone();
                    cx.notify();
                });
                w.refresh();
            }).unwrap();
            let alt_controller: Arc<dyn RuntimeTerminalController> = next.clone();
            let alt_setup = other_config.clone();
            let alt_id = cx.background_executor().spawn(async move {
                TerminalPane::attach_pending_session_hosted(alt_controller, alt_setup, alt_config, alt_pending).unwrap()
            }).await;
            assert_eq!(alt_id, other_id);
            let deadline = Instant::now() + Duration::from_secs(5);
            let alt_replay = loop {
                let screen = cx.update(|cx| alt_pane.view.read(cx).screen_snapshot_for_test(cx));
                let text: String = screen.cells.iter().map(|cell| cell.text.as_str()).collect();
                if screen.input_mode.alternate_screen && text.matches(ALT).count() == 1 { break true; }
                if Instant::now() >= deadline { break false; }
                timer.timer(Duration::from_millis(50)).await;
            };
            timer.timer(Duration::from_millis(300)).await;
            let input_after = manager.input_snapshot(&other_id).unwrap().bytes;
            let replay_no_input = query_host && input_before == input_after;
            println!("alt host={alt_host} historical color query in host raw={query_host} client alt={alt_replay} PTY input before={input_before} after={input_after}");
            codux_runtime::config::flush_all_config_writes();
            let saved:serde_json::Value = serde_json::from_slice(&fs::read(client_support.join("settings.json")).unwrap()).unwrap();
            assert_eq!(saved["terminalVtBackend"],"ghostty");
            println!("client settings readback terminalVtBackend=ghostty");
            new_pane.close_hosted_session().unwrap();
            let deadline = Instant::now() + Duration::from_secs(15);
            while manager.list().iter().any(|session| session.id == id && session.is_running) {
                assert!(Instant::now() < deadline, "normal fixture PTY did not close");
                timer.timer(Duration::from_millis(50)).await;
            }
            // The close handler completes its lifecycle before the next disconnect.
            next.list_terminals().unwrap();
            let alt_identity = cx.update(|cx| alt_pane.view.read(cx).screen_identity_for_test(cx));
            let alt_session = manager.list().into_iter().find(|session| session.id == other_id).unwrap();
            codux_runtime::async_runtime::block_on(next.shutdown());
            let deadline = Instant::now() + Duration::from_secs(10);
            while host.snapshot().online_devices != 0 {
                assert!(Instant::now() < deadline, "host did not observe alt disconnect");
                timer.timer(Duration::from_millis(50)).await;
            }
            manager.write(&other_id, b"x").unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            while !manager.snapshot(&other_id).unwrap().contains("T36-ALT-GAP") {
                assert!(Instant::now() < deadline, "host alternate gap");
                timer.timer(Duration::from_millis(50)).await;
            }
            let alt_input_before = manager.input_snapshot(&other_id).unwrap().bytes;
            let final_controller = connect(&target);
            assert!(alt_pane.rebind_hosted_controller(final_controller.clone()));
            let deadline = Instant::now() + Duration::from_secs(8);
            let alt_rebound = loop {
                let (snapshot, identity, engine) = cx.update(|cx| {
                    let view = alt_pane.view.read(cx);
                    (view.screen_snapshot_for_test(cx), view.screen_identity_for_test(cx), view.vt_backend_report(cx))
                });
                let text: String = snapshot.cells.iter().map(|cell| cell.text.as_str()).collect();
                if snapshot.input_mode.alternate_screen && text.matches(ALT).count() == 1
                    && text.matches("T36-ALT-GAP").count() == 1 && identity == alt_identity
                    && engine == (VtBackendKind::Alacritty, Some("backend-unavailable".into())) {
                    break true;
                }
                if Instant::now() >= deadline { break false; }
                timer.timer(Duration::from_millis(50)).await;
            };
            timer.timer(Duration::from_millis(300)).await;
            let alt_input_after = manager.input_snapshot(&other_id).unwrap().bytes;
            let alt_same_session = manager.list().into_iter().find(|session| session.id == other_id).unwrap().created_at == alt_session.created_at;
            println!("old alt rebind={alt_rebound} same_session={alt_same_session} input={alt_input_before}->{alt_input_after}");
            // Return online once, establish primary history/reading position, then
            // enter a second alternate screen and return while disconnected.
            manager.write(&other_id, b"x").unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            loop {
                if cx.update(|cx| !alt_pane.view.read(cx).screen_snapshot_for_test(cx).input_mode.alternate_screen) { break; }
                assert!(Instant::now() < deadline, "online return from first alternate screen");
                timer.timer(Duration::from_millis(30)).await;
            }
            let return_nonce = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
            alt_pane.send_text(&format!("set T36_RETURN_NONCE={return_nonce}\rfor /L %i in (1,1,70) do @echo T36-RETURN-HIST-%i\recho T36-RETURN-^BASE\r")).unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if cx.update(|cx| screen(&alt_pane,cx).matches("T36-RETURN-BASE").count() == 1) { break; }
                assert!(Instant::now() < deadline, "primary history and base");
                timer.timer(Duration::from_millis(30)).await;
            }
            let hidden_anchor = cx.update(|cx| {
                let view = alt_pane.view.read(cx);
                let snapshot = view.screen_snapshot_for_test(cx);
                let history = snapshot.total_lines - snapshot.rows;
                assert!(history > snapshot.rows);
                view.scroll_to_offset_for_test(history, cx);
                view.screen_snapshot_for_test(cx)
            });
            fs::write(project.join("t36-return.cmd"), b"@echo off\r\necho \x1b[?1049hT36-RETURN-ALT\r\npause >nul\r\necho \x1b[?1049lT36-RETURN-GAP\r\n").unwrap();
            // Write via the actual host PTY so local keyboard scrolling does
            // not reset the reading anchor before the alternate transition.
            manager.write(&other_id, b"t36-return.cmd\r").unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            let hidden_before = loop {
                let snap = cx.update(|cx| alt_pane.view.read(cx).screen_snapshot_for_test(cx));
                if snap.input_mode.alternate_screen && snap.cells.iter().map(|c| c.text.as_str()).collect::<String>().contains("T36-RETURN-ALT") { break snap; }
                assert!(Instant::now() < deadline, "second alternate screen");
                timer.timer(Duration::from_millis(30)).await;
            };
            let return_viewport = manager.viewport_state(&other_id).unwrap();
            codux_runtime::async_runtime::block_on(final_controller.shutdown());
            let deadline = Instant::now() + Duration::from_secs(10);
            while host.snapshot().online_devices != 0 {
                assert!(Instant::now() < deadline, "host did not observe hidden-primary disconnect");
                timer.timer(Duration::from_millis(30)).await;
            }
            manager.write(&other_id, b"x").unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            while manager.screen_snapshot(&other_id).unwrap().input_mode.alternate_screen ||
                !manager.snapshot(&other_id).unwrap().contains("T36-RETURN-GAP") {
                assert!(Instant::now() < deadline, "host normal return while offline");
                timer.timer(Duration::from_millis(30)).await;
            }
            cx.update(|cx| {
                alt_pane.view.clone().update(cx, |view, cx| view.truncate_next_recovery_for_test(cx));
            });
            let return_input_before = manager.input_snapshot(&other_id).unwrap().bytes;
            let retry_controller = connect(&target);
            assert!(alt_pane.rebind_hosted_controller(retry_controller.clone()));
            manager.write(&other_id, b"echo T36-RETURN-^BOUNDARY\r").unwrap();
            let deadline = Instant::now() + Duration::from_secs(12);
            let mut failure_visible = false;
            let mut failure_preserved = false;
            let mut returned = false;
            loop {
                let (snap, failure, text) = cx.update(|cx| {
                    let view = alt_pane.view.read(cx);
                    (view.screen_snapshot_for_test(cx), view.recovery_failure_for_test(cx), screen(&alt_pane,cx))
                });
                if let Some(message) = failure.as_ref() {
                    failure_visible |= message.contains("hidden primary scrollback prefix");
                    failure_preserved |= snap == hidden_before;
                }
                if !snap.input_mode.alternate_screen && failure.is_none() &&
                    text.matches("T36-RETURN-GAP").count() == 1 &&
                    text.matches("T36-RETURN-BOUNDARY").count() == 1 {
                    returned = true;
                    break;
                }
                if Instant::now() >= deadline { break; }
                timer.timer(Duration::from_millis(20)).await;
            }
            let return_anchor = cx.update(|cx| alt_pane.view.read(cx).screen_snapshot_for_test(cx));
            let return_anchor_ok = return_anchor.cells == hidden_anchor.cells &&
                return_anchor.wrapped_rows == hidden_anchor.wrapped_rows &&
                return_anchor.display_offset == hidden_anchor.display_offset + return_anchor.total_lines.saturating_sub(hidden_anchor.total_lines);
            let input_before_retry_live = manager.input_snapshot(&other_id).unwrap().bytes;
            // The sole known input between the snapshots is the fixture's own
            // boundary command; allow no extra historical query responses.
            let boundary_input = b"echo T36-RETURN-^BOUNDARY\r".len();
            let retry_no_reply = input_before_retry_live == return_input_before + boundary_input;
            assert!(retry_controller.terminal_input(&other_id, "echo T36-RETURN-^LIVE-%T36_RETURN_NONCE%\r"));
            let deadline = Instant::now() + Duration::from_secs(8);
            let returned_text = loop {
                let text = cx.update(|cx| screen(&alt_pane,cx));
                if text.contains(&format!("T36-RETURN-LIVE-{return_nonce}")) || Instant::now() >= deadline { break text; }
                timer.timer(Duration::from_millis(30)).await;
            };
            let return_identity = cx.update(|cx| {
                let view = alt_pane.view.read(cx);
                view.screen_identity_for_test(cx) == alt_identity &&
                    view.vt_backend_report(cx) == (VtBackendKind::Alacritty, Some("backend-unavailable".into()))
            });
            let return_session = manager.list().into_iter().find(|session| session.id == other_id).unwrap();
            let after_return_viewport = manager.viewport_state(&other_id).unwrap();
            let return_same_viewport = return_viewport.owner == after_return_viewport.owner &&
                return_viewport.cols == after_return_viewport.cols && return_viewport.rows == after_return_viewport.rows &&
                return_viewport.generation == after_return_viewport.generation;
            println!("hidden primary returned={returned} failure_visible={failure_visible} failure_preserved={failure_preserved} anchor={return_anchor_ok} input={return_input_before}->{input_before_retry_live} history={} -> {}", hidden_anchor.total_lines, return_anchor.total_lines);
            let return_config = terminal_config_for_settings(&settings.summary(), gpui::WindowAppearance::Light);
            let (return_pane, return_pending) = cx.update(|cx|
                TerminalPane::pending_with_pty_config(cx, other_config.clone(), return_config.clone()));
            window.update(cx, |_, w, cx| {
                fixture.update(cx, |fixture, cx| {
                    fixture.pane = return_pane.view.clone();
                    cx.notify();
                });
                w.refresh();
            }).unwrap();
            let return_remote: Arc<dyn RuntimeTerminalController> = retry_controller.clone();
            let retention_config = other_config.clone();
            let return_id = cx.background_executor().spawn(async move {
                TerminalPane::attach_pending_session_hosted(return_remote, other_config, return_config, return_pending).unwrap()
            }).await;
            let deadline = Instant::now() + Duration::from_secs(8);
            let return_reattached = loop {
                let (text, new_identity, engine) = cx.update(|cx| {
                    let view = return_pane.view.read(cx);
                    (screen(&return_pane,cx), view.screen_identity_for_test(cx), view.vt_backend_report(cx))
                });
                if ["T36-RETURN-BASE", "T36-RETURN-GAP", "T36-RETURN-BOUNDARY", "T36-RETURN-LIVE"].iter().all(|marker| text.matches(marker).count() == 1) {
                    break return_id == other_id && new_identity != alt_identity &&
                        engine == (VtBackendKind::Alacritty, Some("backend-unavailable".into())) &&
                        text.contains(&format!("T36-RETURN-LIVE-{return_nonce}"));
                }
                if Instant::now() >= deadline { break false; }
                timer.timer(Duration::from_millis(30)).await;
            };
            let return_replay_no_input = manager.input_snapshot(&other_id).unwrap().bytes == input_before_retry_live + "echo T36-RETURN-^LIVE-%T36_RETURN_NONCE%\r".len();
            let return_isolated = cx.update(|cx| {
                !screen(&pane,cx).contains("T36-RETURN-") && !screen(&new_pane,cx).contains("T36-RETURN-")
            });
            let saved: serde_json::Value = serde_json::from_slice(&fs::read(client_support.join("settings.json")).unwrap()).unwrap();
            let return_preference = saved["terminalVtBackend"] == "ghostty" &&
                settings.summary().terminal_vt_backend == "ghostty" &&
                manager.list().into_iter().find(|session| session.id == other_id).unwrap().created_at == return_session.created_at;
            let final_controller = if let Ok(case) = std::env::var("CODUX_T36_RETENTION") {
                // Generate all fixture output in the real shell, including the
                // deliberately indistinguishable repeat rows.
                let mut active = retry_controller;
                let mut probe = return_pane;
                let cols = manager.screen_snapshot(&other_id).unwrap().cols;
                let repeated = "RPT\r\n";
                if case == "line" {
                    codux_runtime::async_runtime::block_on(active.shutdown());
                    let deadline = Instant::now() + Duration::from_secs(10);
                    while host.snapshot().online_devices != 0 {
                        assert!(Instant::now() < deadline);
                        timer.timer(Duration::from_millis(30)).await;
                    }
                    fs::write(project.join("ret-seed.txt"), repeated.repeat(600) + "T36-RET-BASE\r\n").unwrap();
                    manager.write(&other_id, b"type ret-seed.txt\r").unwrap();
                    let deadline = Instant::now() + Duration::from_secs(20);
                    while !manager.snapshot(&other_id).unwrap().contains("T36-RET-BASE") {
                        assert!(Instant::now() < deadline, "repeat seed");
                        timer.timer(Duration::from_millis(30)).await;
                    }
                    active = connect(&target);
                    let preference = terminal_config_for_settings(&settings.summary(), gpui::WindowAppearance::Light);
                    let (fresh, pending) = cx.update(|cx| TerminalPane::pending_with_pty_config(cx, retention_config.clone(), preference.clone()));
                    window.update(cx, |_, w, cx| {
                        fixture.update(cx, |fixture, cx| { fixture.pane = fresh.view.clone(); cx.notify(); });
                        w.refresh();
                    }).unwrap();
                    let remote: Arc<dyn RuntimeTerminalController> = active.clone();
                    let config = retention_config.clone();
                    assert_eq!(cx.background_executor().spawn(async move {
                        TerminalPane::attach_pending_session_hosted(remote, config, preference, pending).unwrap()
                    }).await, other_id);
                    probe = fresh;
                } else if case == "unicode" {
                    let row = "\x1b[31m界\x1b[32m語".repeat(cols / 4 + 2) + "\x1b[0m\r\n";
                    fs::write(project.join("ret-seed.txt"), row.repeat(30) + "T36-RET-BASE\r\n").unwrap();
                    // Decode the UTF-8 file before writing complete Unicode lines
                    // to the native console.
                    manager.write(&other_id, UNICODE_SEED_COMMAND).unwrap();
                } else {
                    assert_eq!(case, "alt");
                    cx.update(|cx| { let view = probe.view.read(cx); let snap = view.screen_snapshot_for_test(cx); view.scroll_to_offset_for_test(snap.total_lines - snap.rows,cx); });
                    fs::write(project.join("ret-alt.cmd"), b"@echo off\r\necho \x1b[?1049hT36-RET-BASE\r\npause >nul\r\ntype ret-gap.txt\r\necho \x1b[?996n\r\necho T36-RET-GAP\r\npause >nul\r\necho T36-RET-BOUNDARY\r\npause >nul\r\necho T36-RET-LIVE-%T36_RETURN_NONCE%\r\npause >nul\r\necho \x1b[?1049l\r\n").unwrap();
                    manager.write(&other_id, b"ret-alt.cmd\r").unwrap();
                }
                let deadline = Instant::now() + Duration::from_secs(20);
                while !cx.update(|cx| screen(&probe,cx).contains("T36-RET-BASE")) {
                    assert!(Instant::now() < deadline, "probe seed not rendered");
                    timer.timer(Duration::from_millis(30)).await;
                }
                timer.timer(Duration::from_millis(300)).await;
                let (before, before_bottom, before_text, identity, engine, old_primary) = cx.update(|cx| {
                    let view = probe.view.read(cx);
                    let bottom = view.screen_at_offset_for_test(0,cx);
                    view.scroll_to_offset_for_test(bottom.total_lines - bottom.rows,cx);
                    (view.screen_snapshot_for_test(cx), bottom, screen(&probe,cx), view.screen_identity_for_test(cx), view.vt_backend_report(cx), view.primary_history_for_test(cx))
                });
                let before_host = manager.baseline_snapshot(&other_id, 4_000_000, None).unwrap();
                let viewport = manager.viewport_state(&other_id).unwrap();
                let session = manager.list().into_iter().find(|s| s.id == other_id).unwrap();
                println!("retention case={case} seed lines={} anchor={} host end={} cols={cols} viewport={viewport:?}", before.total_lines,before.display_offset,before_host.buffer_end);
                if case == "line" {
                    assert!(before.display_offset > 0 && before_text.contains("RPT"));
                }
                if case == "unicode" {
                    assert!(before_text.contains("界"), "UTF-8 actual PTY seed");
                }
                codux_runtime::async_runtime::block_on(active.shutdown());
                let deadline = Instant::now() + Duration::from_secs(10);
                while host.snapshot().online_devices != 0 {
                    assert!(Instant::now() < deadline);
                    timer.timer(Duration::from_millis(30)).await;
                }
                let idle = manager.screen_snapshot(&other_id).unwrap();
                // Exercise the existing active-viewer retention limit in
                // isolation; no larger host retention setting is introduced.
                manager.restore_remote_screen_scrollback(&other_id);
                let (generated, logical_rows) = match case.as_str() {
                    "line" => (repeated.repeat(2100) + "T36-RET-GAP\r\n",2100),
                    "unicode" => {
                        let row = "\x1b[31m界\x1b[32m語".repeat(cols / 4 + 2) + "\x1b[0m\r\n";
                        (row.repeat(800) + "T36-RET-GAP\r\n",800)
                    }
                    _ => (("A".repeat(88) + "\r\n").repeat(2500),2500),
                };
                fs::write(project.join("ret-gap.txt"), generated.as_bytes()).unwrap();
                let gap_input: &[u8] = match case.as_str() {
                    "alt" => b"x",
                    "unicode" => UNICODE_GAP_COMMAND,
                    _ => b"type ret-gap.txt\r",
                };
                manager.write(&other_id, gap_input).unwrap();
                let deadline = Instant::now() + Duration::from_secs(45);
                while !manager.screen_snapshot(&other_id).unwrap().cells.iter().map(|c| c.text.as_str()).collect::<String>().contains("T36-RET-GAP") {
                    assert!(Instant::now() < deadline, "host generation did not finish");
                    timer.timer(Duration::from_millis(50)).await;
                }
                timer.timer(Duration::from_millis(400)).await;
                let pre_reflow = manager.screen_snapshot(&other_id).unwrap();
                let pre_reflow_viewport = manager.viewport_state(&other_id).unwrap();
                let reflow = if case == "unicode" {
                    fs::write(root.join("retention-reflow-before.json"),serde_json::to_vec(&pre_reflow).unwrap()).unwrap();
                    let wider = manager.resize_viewport(&other_id, &viewport.owner, viewport.cols + 20, viewport.rows).unwrap().unwrap();
                    let widened = manager.screen_snapshot(&other_id).unwrap();
                    let restored = manager.resize_viewport(&other_id, &viewport.owner, viewport.cols, viewport.rows).unwrap().unwrap();
                    timer.timer(Duration::from_millis(500)).await;
                    let normal = manager.screen_snapshot(&other_id).unwrap();
                    fs::write(root.join("retention-reflow-widened.json"),serde_json::to_vec(&widened).unwrap()).unwrap();
                    fs::write(root.join("retention-reflow-restored.json"),serde_json::to_vec(&normal).unwrap()).unwrap();
                    Some(serde_json::json!({"before_cols":pre_reflow.cols,"wider_cols":widened.cols,"restored_cols":normal.cols,
                        "before_lines":pre_reflow.total_lines,"wider_lines":widened.total_lines,"restored_lines":normal.total_lines,
                        "before_generation":pre_reflow_viewport.generation,"wider_generation":wider.generation,"restored_generation":restored.generation,
                        "reflowed":pre_reflow.total_lines != widened.total_lines && widened.cols == pre_reflow.cols + 20 && normal.cols == pre_reflow.cols}))
                } else { None };
                let expected_viewport = manager.viewport_state(&other_id).unwrap();
                let host_snap = manager.screen_snapshot(&other_id).unwrap();
                let raw = manager.snapshot(&other_id).unwrap();
                let wide = manager.baseline_snapshot(&other_id, 4_000_000, None).unwrap();
                let capped = manager.baseline_snapshot(&other_id, 200_000, None).unwrap();
                fs::write(root.join("retention-host-wide.txt"), &wide.data).unwrap();
                fs::write(root.join("retention-host-capped.txt"), &capped.data).unwrap();
                fs::write(root.join("retention-host-raw.txt"), &raw).unwrap();
                fs::write(root.join("retention-before.json"), serde_json::to_vec(&before).unwrap()).unwrap();
                fs::write(root.join("retention-bottom-before.json"), serde_json::to_vec(&before_bottom).unwrap()).unwrap();
                fs::write(root.join("retention-primary-before.json"), serde_json::to_vec(&old_primary).unwrap()).unwrap();
                fs::write(root.join("retention-before-text.txt"), &before_text).unwrap();
                let input_before = manager.input_snapshot(&other_id).unwrap().bytes;
                let next = connect(&target);
                assert!(probe.rebind_hosted_controller(next.clone()));
                let boundary = if case == "alt" { "x" } else { "echo T36-RET-^BOUNDARY\r" };
                manager.write(&other_id,boundary.as_bytes()).unwrap();
                let deadline = Instant::now() + Duration::from_secs(23);
                let mut errors = Vec::new();
                let mut accepted = false;
                let mut untouched = true;
                while Instant::now() < deadline {
                    let (snap, bottom, primary, failure, text) = cx.update(|cx| {
                        let view = probe.view.read(cx);
                        (view.screen_snapshot_for_test(cx),view.screen_at_offset_for_test(0,cx),view.primary_history_for_test(cx),view.recovery_failure_for_test(cx),screen(&probe,cx))
                    });
                    if let Some(error) = failure {
                        if errors.last() != Some(&error) { println!("retention failure={error}"); errors.push(error); }
                        untouched &= snap == before && bottom == before_bottom && primary == old_primary && text == before_text;
                    } else if text.contains("T36-RET-GAP") {
                        accepted = true;
                        break;
                    }
                    // A rejected candidate is retried once, then live remains held.
                    if !errors.is_empty() && Instant::now() + Duration::from_secs(19) > deadline { break; }
                    timer.timer(Duration::from_millis(100)).await;
                }
                let live = if case == "alt" { "x" } else { "echo T36-RET-^LIVE-%T36_RETURN_NONCE%\r" };
                manager.write(&other_id,live.as_bytes()).unwrap();
                let expected_nonce = format!("T36-RET-LIVE-{return_nonce}");
                let deadline = Instant::now() + Duration::from_secs(8);
                while !manager.snapshot(&other_id).unwrap().contains(&expected_nonce) {
                    assert!(Instant::now() < deadline, "same actual shell nonce after recovery");
                    timer.timer(Duration::from_millis(50)).await;
                }
                timer.timer(Duration::from_millis(500)).await;
                let input_after = manager.input_snapshot(&other_id).unwrap().bytes;
                let (after, after_bottom, after_text, same_model, visible_failure, new_primary) = cx.update(|cx| {
                    let view = probe.view.read(cx);
                    (view.screen_snapshot_for_test(cx), view.screen_at_offset_for_test(0,cx), screen(&probe,cx), view.screen_identity_for_test(cx)==identity && view.vt_backend_report(cx)==engine, view.recovery_failure_for_test(cx), view.primary_history_for_test(cx))
                });
                fs::write(root.join("retention-after.json"), serde_json::to_vec(&after).unwrap()).unwrap();
                fs::write(root.join("retention-bottom-after.json"), serde_json::to_vec(&after_bottom).unwrap()).unwrap();
                fs::write(root.join("retention-primary-after.json"), serde_json::to_vec(&new_primary).unwrap()).unwrap();
                fs::write(root.join("retention-after-text.txt"), &after_text).unwrap();
                let viewport_after = manager.viewport_state(&other_id).unwrap();
                let same_session = manager.list().into_iter().find(|s| s.id == other_id).unwrap().created_at == session.created_at;
                let same_viewport = expected_viewport.owner == viewport_after.owner && expected_viewport.generation == viewport_after.generation && expected_viewport.cols == viewport_after.cols && expected_viewport.rows == viewport_after.rows;
                let line_hit = host_snap.total_lines >= 2000 && logical_rows > 2000;
                let char_hit = wide.data.chars().count() > 200_000 && capped.data.chars().count() <= 200_000;
                let raw_hit = host_snap.input_mode.alternate_screen && capped.data.chars().count() < capped.buffer_end;
                let reached = match case.as_str() { "line" => line_hit, "unicode" => char_hit && host_snap.total_lines < 2000 && reflow.as_ref().is_some_and(|r| r["reflowed"] == true), _ => raw_hit };
                let no_reply = input_after == input_before + boundary.len() + live.len();
                let primary_unchanged = old_primary.is_some() && old_primary == new_primary;
                let bottom_unchanged = before_bottom == after_bottom;
                let query_observed = raw.contains("\x1b[?996n");
                let identity_ok = same_model && same_session && same_viewport && settings.summary().terminal_vt_backend == "ghostty";
                let rejected = visible_failure.is_some() && untouched && before == after && before_text==after_text && primary_unchanged && bottom_unchanged && !accepted && !after_text.contains(&expected_nonce);
                // A paired alternate keyframe can now carry an independent
                // compact primary. Raw replay remains forbidden. Compare the
                // live grid and its hidden scrollback with independent samples.
                let final_host=manager.screen_snapshot(&other_id).unwrap();
                let primary=manager.paired_baseline_snapshot(&other_id,200_000).unwrap();
                fs::write(root.join("retention-host-primary.txt"),&primary.data).unwrap();
                fs::write(root.join("retention-host-final.json"),serde_json::to_vec(&final_host).unwrap()).unwrap();
                let paired_alt=case=="alt" && accepted && errors.is_empty() && visible_failure.is_none()
                    && primary_unchanged && query_observed && final_host.input_mode.alternate_screen
                    && after_bottom.input_mode==final_host.input_mode && after_bottom.cells==final_host.cells
                    && after_bottom.wrapped_rows==final_host.wrapped_rows
                    && after_text.matches("T36-RET-GAP").count()==1
                    && after_text.matches("T36-RET-BOUNDARY").count()==1
                    && after_text.matches(&expected_nonce).count()==1;
                let outcome = if paired_alt {"verified-primary-and-alternate"} else if accepted { "accepted-truncated" } else if rejected { "rejected-unchanged" } else { "indeterminate" };
                let generation = serde_json::json!({
                    "generated_bytes":generated.len(),"generated_chars":generated.chars().count(),"logical_rows":logical_rows,
                    "idle_lines":idle.total_lines,"host_lines":host_snap.total_lines,"host_rows":host_snap.rows,
                    "host_raw_chars":raw.chars().count(),"host_raw_bytes":raw.len(),"wide_chars":wide.data.chars().count(),
                    "capped_chars":capped.data.chars().count(),"offset":capped.offset,"buffer_length":capped.buffer_length,
                    "buffer_end_before":before_host.buffer_end,"buffer_end":capped.buffer_end,
                    "line_hit":line_hit,"char_hit":char_hit,"raw_hit":raw_hit,"reflow":reflow
                });
                let history = serde_json::json!({
                    "before_lines":before.total_lines,"after_lines":after.total_lines,"before_anchor":before.display_offset,"after_anchor":after.display_offset,
                    "before_base":before_text.matches("T36-RET-BASE").count(),"after_base":after_text.matches("T36-RET-BASE").count(),
                    "after_gap":after_text.matches("T36-RET-GAP").count(),"after_boundary":after_text.matches("T36-RET-BOUNDARY").count(),"after_live":after_text.matches(&expected_nonce).count(),
                    "before_wrapped":before.wrapped_rows,"host_wrapped":host_snap.wrapped_rows,"after_wrapped":after.wrapped_rows
                });
                let result = serde_json::json!({
                    "case":case,"fixture_ok":reached && (accepted || visible_failure.is_some()) && (case != "alt" || query_observed),
                    "safe":(rejected || paired_alt) && no_reply && identity_ok,
                    "outcome":outcome,"accepted":accepted,"failure":visible_failure,"errors":errors,
                    "untouched":untouched,"identity_ok":identity_ok,"same_model":same_model,"same_session":same_session,"same_viewport":same_viewport,
                    "input_before":input_before,"input_after":input_after,"expected_input":boundary.len()+live.len(),"no_reply":no_reply,"primary_unchanged":primary_unchanged,"bottom_unchanged":bottom_unchanged,"query_observed":query_observed,
                    "generation":generation,"history":history,"shell_nonce":expected_nonce
                });
                println!("retention result={result}");
                fs::write(root.join("retention.json"), serde_json::to_vec_pretty(&result).unwrap()).unwrap();
                next
            } else {
                retry_controller
            };
            final_controller.close_terminal(&other_id).unwrap();
            final_controller.unregister_terminal_output(&other_id);
            let deadline = Instant::now() + Duration::from_secs(10);
            while manager.list().iter().any(|session| session.is_running) {
                assert!(Instant::now() < deadline, "fixture PTY still running");
                timer.timer(Duration::from_millis(50)).await;
            }
            codux_runtime::async_runtime::block_on(final_controller.shutdown());
            host.shutdown();
            println!("controlled shutdown: no running fixture PTY");
            // GPUI may terminate the process on quit. The observer reads the
            // complete assertion record written after controlled PTY shutdown.
            *completed.lock().unwrap() = vec![
                ("reattach baseline BASE",new_text.matches(BASE).count()==1),
                ("reattach baseline GAP",new_text.matches(GAP).count()==1),
                ("reattach baseline LIVE",new_text.matches(LIVE).count()==1),
                ("reattach baseline remains unique after live",after_text.matches(BASE).count()==1 && after_text.matches(GAP).count()==1 && after_text.matches(LIVE).count()==1),
                ("reattach live",after_text.matches(AFTER).count()==1),
                ("reattach same shell nonce",after_text.contains(&expected_after)),
                ("rebind live",old_text.matches(LIVE).count()==1),
                ("rebind same shell nonce",old_text.contains(&expected_live)),
                ("no duplicate baseline",rebound.matches(BASE).count()==1),
                ("same viewport owner after rebind/reattach",
                    [&rebound_viewport, &reattached_viewport].iter().all(|state|
                        state.owner == initial_viewport.owner &&
                        state.cols == initial_viewport.cols &&
                        state.rows == initial_viewport.rows &&
                        state.generation == initial_viewport.generation)),
                ("separate PTY output isolated",other_received && !other_leaked),
                ("rebind must recover disconnected output",rebound.matches(GAP).count()==1),
                ("rebind boundary once",boundary_once && new_text.matches(BOUNDARY).count()==1),
                ("real PTY alternate screen reattach",alt_host && alt_replay),
                ("historical query from real PTY does not write input",replay_no_input),
                ("rebind retains existing scrollback", history_preserved),
                ("rebind restores reading anchor", anchor_preserved),
                ("old alternate pane rebind", alt_rebound && alt_same_session),
                ("old alternate replay does not write input", alt_input_before == alt_input_after),
                ("old full-buffer markers once after live", [BASE, GAP, LIVE, BOUNDARY].iter().all(|marker| old_text.matches(marker).count() == 1)),
                ("hidden primary returns to normal after offline", returned),
                ("rejected baseline visible and untouched", failure_visible && failure_preserved),
                ("retry preserves hidden reading anchor", return_anchor_ok),
                ("retry full-buffer markers once", ["T36-RETURN-BASE", "T36-RETURN-GAP", "T36-RETURN-BOUNDARY", "T36-RETURN-LIVE"].iter().all(|marker| returned_text.matches(marker).count() == 1)),
                ("retry same shell screen engine viewport", return_identity && return_session.created_at == alt_session.created_at && return_same_viewport && returned_text.contains(&format!("T36-RETURN-LIVE-{return_nonce}"))),
                ("retry historical replay does not write input", retry_no_reply),
                ("retry new pane reattach baseline once and no PTY replay input", return_reattached && return_replay_no_input),
                ("retry no leak and preference retained", return_isolated && return_preference),
            ];
            let checked = completed.lock().unwrap();
            for (name, passed) in checked.iter() { println!("assertion {name}: {passed}"); }
            fs::write(root.join("checks.json"), serde_json::to_vec(&*checked).unwrap()).unwrap();
            drop(checked);
            cx.update(|cx| cx.quit());
        }).detach();
    });
    let checked = observations.lock().unwrap();
    assert_eq!(checked.len(), 28, "fixture did not complete");
    for (name, passed) in checked.iter() {
        println!("assertion {name}: {passed}");
    }
    let failed: Vec<_> = checked
        .iter()
        .filter(|(_, passed)| !passed)
        .map(|(name, _)| *name)
        .collect();
    assert!(
        failed.is_empty(),
        "failed hosted lifecycle checks: {failed:?}"
    );
}
