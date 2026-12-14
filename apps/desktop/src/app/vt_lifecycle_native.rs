use super::*;
use super::vt_backend_test_support::{EXPECT_CAPABILITY, expected_backend};
use codux_runtime::project_store::ProjectStore;
use codux_terminal_core::VtBackendKind;
use gpui::{Bounds, QuitMode, WindowBounds, WindowOptions, size};
use gpui_component::Root;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
};

const CHILD: &str = "CODUX_T36_NATIVE_CHILD";
const ROOT: &str = "CODUX_T36_NATIVE_ROOT";
const MARKER: &str = "T36-DISK-MARKER";

// Drive the same runtime event path as an agent without requiring credentials
// or reaching a provider from the isolated child process.
fn announce_session(service: &RuntimeService, id: &str, tool: &str, session: &str) {
    let bridge = service.ai_runtime_bridge();
    let terminal = bridge.registry().snapshot().into_iter().find(|t| t.terminal_id == id).unwrap();
    bridge.submit_hook_event(serde_json::from_value(serde_json::json!({
        "kind": "sessionStarted", "terminalID": id, "terminalInstanceID": terminal.terminal_instance_id,
        "projectID": terminal.project_id, "projectName": "T36 A", "projectPath": terminal.cwd,
        "sessionTitle": "Fixture", "tool": tool, "aiSessionID": session,
        "updatedAt": chrono::Utc::now().timestamp_millis() as f64 / 1000.0
    })).unwrap()).unwrap();
}

#[test]
fn terminal_vt_lifecycle_native() {
    if let Some(phase) = std::env::var_os(CHILD) {
        run_child(
            PathBuf::from(std::env::var_os(ROOT).unwrap()),
            phase == "restore",
        );
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("target")
        .join(format!("t36-native-{}", uuid::Uuid::new_v4()));
    for dir in [
        "home",
        "appdata",
        "localappdata",
        "tmp",
        "project-a",
        "project-b",
        "programdata",
        "public",
    ] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    println!("fixture={}", root.display());
    // Keep worktree discovery inside the fixture even when the test binary
    // lives under the Codux checkout.
    for project in ["project-a", "project-b"] {
        assert!(Command::new("git").args(["init", "--quiet"])
            .current_dir(root.join(project)).status().unwrap().success());
    }
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
    let cmd = system.join("System32").join("cmd.exe");
    for hive in ["HKCU", "HKLM"] {
        let query = Command::new(system.join("System32").join("reg.exe"))
            .args([
                "query",
                &format!(r"{hive}\Software\Microsoft\Command Processor"),
                "/v",
                "AutoRun",
                "/reg:64",
            ])
            .output()
            .unwrap();
        assert!(
            !query.status.success()
                && String::from_utf8_lossy(&query.stderr)
                    .contains("unable to find the specified registry key or value"),
            "cannot establish cmd AutoRun absence"
        );
    }
    let support = root
        .join("appdata")
        .join(codux_runtime::runtime_paths::app_display_name());
    fs::create_dir_all(&support).unwrap();
    fs::write(support.join("settings.json"), serde_json::to_vec(&serde_json::json!({
        "terminalVtBackend": "alacritty", "terminalShell": cmd,
        "language": "english", "update": {"enabled": false},
        "remote": {"isEnabled": false}, "wslEnabled": false,
        "pet": {"enabled": false}, "memory": {"automaticInjectionEnabled": false, "automaticExtractionEnabled": false}
    })).unwrap()).unwrap();
    for phase in ["create", "restore"] {
        let log = fs::File::create(root.join(format!("{phase}.log"))).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "app::vt_lifecycle_native::terminal_vt_lifecycle_native",
                "--nocapture",
            ])
            .env_clear()
            .envs([EXPECT_CAPABILITY, "CODUX_T26_EXPECT_GHOSTTY"].into_iter().filter_map(|key| std::env::var_os(key).map(|value| (key, value))))
            .env(CHILD, phase)
            .env(ROOT, &root)
            .env("SystemRoot", &system)
            .env("WINDIR", &system)
            .env(
                "SystemDrive",
                system.components().next().unwrap().as_os_str(),
            )
            .env("ProgramData", root.join("programdata"))
            .env("ALLUSERSPROFILE", root.join("programdata"))
            .env("PUBLIC", root.join("public"))
            .env("OS", "Windows_NT")
            .env("PATHEXT", ".COM;.EXE;.BAT;.CMD")
            .env("USERNAME", "T36")
            .env("PROCESSOR_ARCHITECTURE", "AMD64")
            .env("COMSPEC", &cmd)
            .env("PATH", system.join("System32"))
            .env("HOME", root.join("home"))
            .env("USERPROFILE", root.join("home"))
            .env("APPDATA", root.join("appdata"))
            .env("LOCALAPPDATA", root.join("localappdata"))
            .env("TEMP", root.join("tmp"))
            .env("TMP", root.join("tmp"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", root.join("empty-gitconfig"))
            .env("GIT_TERMINAL_PROMPT", "0")
            .current_dir(root.join("project-a"))
            .stdout(Stdio::from(log.try_clone().unwrap()))
            .stderr(Stdio::from(log))
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(90);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!(
                    "{phase} timed out; fixture {}\n{}",
                    root.display(),
                    fs::read_to_string(root.join(format!("{phase}.log"))).unwrap()
                );
            }
            thread::sleep(Duration::from_millis(30));
        };
        println!(
            "{phase} exit={status}\n{}",
            fs::read_to_string(root.join(format!("{phase}.log"))).unwrap()
        );
        assert!(status.success());
        assert!(root.join(format!("{phase}.completed")).is_file());
    }
    let count: usize = fs::read_to_string(root.join("replay-count"))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(count, 0, "unexpected cross-process output history");
    println!(
        "cross-process layout-only recovery: old output marker count={count}; nonempty in-memory replay is checked separately"
    );
}

struct FixtureView {
    app: gpui::Entity<CoduxApp>,
}
impl Render for FixtureView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panes: Vec<_> = self
            .app
            .read(cx)
            .terminals
            .iter()
            .flat_map(|tab| tab.panes.iter())
            .filter_map(|slot| slot.pane.as_ref())
            .map(|pane| pane.view.clone())
            .collect();
        div().size_full().flex().children(
            panes
                .into_iter()
                .map(|pane| div().flex_1().h_full().min_w_0().child(pane)),
        )
    }
}

fn run_child(root: PathBuf, restoring: bool) {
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
            .starts_with("t36-native-")
    );
    let support = codux_runtime::runtime_paths::app_support_dir();
    assert_eq!(
        support,
        root.join("appdata")
            .join(codux_runtime::runtime_paths::app_display_name())
    );
    assert!(codux_runtime::runtime_paths::runtime_temp_dir().starts_with(root.join("tmp")));
    assert!(codux_runtime::runtime_paths::runtime_log_path().starts_with(&support));
    assert!(codux_runtime::runtime_paths::runtime_root_dir().starts_with(root.join("tmp")));
    assert!(codux_runtime::runtime_paths::runtime_support_dir().starts_with(&support));
    let raw: serde_json::Value =
        serde_json::from_slice(&fs::read(support.join("settings.json")).unwrap()).unwrap();
    assert_eq!(raw["update"]["enabled"], false);
    assert_eq!(raw["remote"]["isEnabled"], false);
    assert_eq!(raw["wslEnabled"], false);
    println!(
        "isolated support={} temp={} update/remote/WSL disabled",
        support.display(),
        root.join("tmp").display()
    );
    let store = ProjectStore::new(support.clone());
    let (a, b): (String, String) = if restoring {
        serde_json::from_slice(&fs::read(root.join("projects.json")).unwrap()).unwrap()
    } else {
        let b = store
            .create_or_select_project("T36 B", root.join("project-b").to_str().unwrap())
            .unwrap();
        let a = store
            .create_or_select_project("T36 A", root.join("project-a").to_str().unwrap())
            .unwrap();
        codux_runtime::config::flush_all_config_writes();
        fs::write(
            root.join("projects.json"),
            serde_json::to_vec(&(&a, &b)).unwrap(),
        )
        .unwrap();
        (a, b)
    };
    let service = RuntimeService::new(support.clone());
    let mut state = service.reload_state();
    assert!(!state.update.enabled && !state.remote.enabled);
    assert!(
        state
            .projects
            .iter()
            .all(|p| !p.runtime_target.is_hosted() && PathBuf::from(&p.path).starts_with(&root))
    );
    assert!(state.ssh.profiles.is_empty());
    assert_eq!(state.selected_project.as_ref().unwrap().id, a);
    let runtime = RuntimeInventory::load();
    let manager = service.terminal_manager();
    let key = ai_runtime_status::current_terminal_layout_storage_key(&state).unwrap();
    let owner = ai_runtime_status::terminal_layout_owner_id(&state).unwrap();
    let (layout, runtime_state) = terminal_state::prepare_boot_terminal_state(
        &service,
        Some((&support, &a)),
        Some(&key),
        Some(&owner),
        state.terminal_layout.clone(),
        &state.settings.language,
    );
    state.terminal_layout = layout;
    state.terminal_runtime = runtime_state;
    println!(
        "startup pid={} restore={restoring} key={key} layout={}",
        std::process::id(),
        serde_json::to_string(&state.terminal_layout).unwrap()
    );
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    gpui_platform::application().with_assets(crate::assets::CoduxAssets)
        .with_quit_mode(QuitMode::Explicit).run(move |cx| {
        gpui_component::init(cx);
        theme::apply_component_theme(&state.settings.theme, &state.settings.theme_color, None, cx);
        let mut app = CoduxApp::new_settings_window_from_state(state, runtime, service.clone());
        app.window_mode = AppWindowMode::Main;
        app.terminal_resume = terminal_resume::TerminalResumeState::load(&support);
        app.terminal_manager = manager.clone();
        service.set_terminal_query_colors(app.terminal_config_from_settings().colors.query_colors());
        let plan = terminal_restore_plan_for_language(&app.state.terminal_layout, &app.state.terminal_runtime, "english", None);
        let launch = app.current_terminal_launch_context().unwrap();
        let (tabs, active, next) = spawn_terminal_tabs(SpawnTerminalTabsInput {
            plan: &plan,
            terminal_manager: manager.clone(),
            launch_context: Some(&launch),
            base_pty_config: &launch.to_config(),
            terminal_config: app.terminal_config_from_settings(),
            terminal_pane_registry: &HashMap::new(),
            pending_out: None,
        }, cx).unwrap();
        app.terminals = tabs; app.active_terminal_id = active; app.next_terminal_index = next;
        let app = cx.new(|_| app);
        let bounds = Bounds::centered(None, size(px(1000.), px(500.)), cx);
        let window = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)), focus: false, show: true, ..Default::default()
        }, |window, cx| {
            window.set_window_title("Codux T3.6 isolated lifecycle");
            let fixture = cx.new(|cx| {
                cx.observe(&app, |_, _, cx| cx.notify()).detach();
                FixtureView { app: app.clone() }
            });
            cx.new(|cx| Root::new(fixture, window, cx))
        }).unwrap();
        let window: gpui::AnyWindowHandle = window.into();
        cx.spawn(async move |cx| {
            let timer = cx.background_executor().clone();
            timer.timer(Duration::from_millis(500)).await;
            window.update(cx, |_, w, _| {
                let RawWindowHandle::Win32(raw) = w.window_handle().unwrap().as_raw() else { panic!("not Win32"); };
                let hwnd = raw.hwnd.get() as windows_sys::Win32::Foundation::HWND;
                assert_ne!(unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) }, 0);
                println!("native HWND={hwnd:?}");
            }).unwrap();
            let slots = |app: &CoduxApp| app.main_terminal().unwrap().panes.iter().map(|s| s.terminal_id.clone().unwrap()).collect::<Vec<_>>();
            if restoring {
                let expected: Vec<String> = serde_json::from_slice(&fs::read(root.join("layout-ids.json")).unwrap()).unwrap();
                cx.update(|cx| {
                    let app = app.read(cx);
                    assert_eq!(slots(app), expected);
                    let expected_layout: serde_json::Value = serde_json::from_slice(&fs::read(root.join("layout.json")).unwrap()).unwrap();
                    assert_eq!(serde_json::to_value(&app.state.terminal_layout).unwrap(), expected_layout);
                    assert!(app.main_terminal().unwrap().panes.iter().all(|s| s.pane.is_none()));
                    assert_eq!(app.state.settings.terminal_vt_backend, "ghostty");
                    assert!(app.main_terminal().unwrap().panes.iter().all(|s| s.restored_output_tail.is_empty() && s.restored_output_bytes == 0), "layout-only boot must not supply output history");
                    println!("restored ids={expected:?}; dormant; output tails={:?}", app.main_terminal().unwrap().panes.iter().map(|s| s.restored_output_tail.len()).collect::<Vec<_>>());
                    assert!(manager.list().is_empty());
                    assert!(expected.iter().all(|id| app.terminal_resume.available(id)));
                });
                // cmd finds the isolated project's CLI fixtures first. A failed
                // resume must return to the dormant pane before a normal start.
                fs::write(root.join("project-a/claude.cmd"), "@echo off\r\necho %* > failed.txt\r\necho Session not found\r\nexit /b 1\r\n").unwrap();
                fs::write(root.join("project-a/codex.cmd"), "@echo off\r\n>>resumed.txt echo %*\r\nexit /b 0\r\n").unwrap();
                window.update(cx, |_, w, cx| app.update(cx, |app, cx| {
                    app.continue_terminal_work(0, &expected[0], w, cx);
                    assert!(app.terminal_resume.errors.is_empty(), "resume preflight: {:?} {:?}", app.terminal_resume.errors, app.current_terminal_launch_context().map(|c| (c.project_id,c.project_path)));
                })).unwrap();
                let deadline = Instant::now() + Duration::from_secs(12);
                while !cx.update(|cx| app.read(cx).terminal_resume.errors.contains_key(&expected[0])) {
                    assert!(Instant::now() < deadline, "resume failure did not reset pane: {:?}", manager.snapshot(&expected[0]));
                    timer.timer(Duration::from_millis(50)).await;
                }
                let failure = cx.update(|cx| app.read(cx).terminal_resume.errors[&expected[0]].clone());
                assert!(failure.contains("Session not found") && !failure.contains("previous-a"), "{failure}");
                assert_eq!(fs::read_to_string(root.join("project-a/failed.txt")).unwrap().trim(), "--resume previous-a");
                assert!(cx.update(|cx| app.read(cx).main_terminal().unwrap().panes[0].pane.is_none()));
                assert!(manager.list().is_empty());
                window.update(cx, |_, w, cx| {
                    app.update(cx, |app, cx| {
                        app.ensure_terminal_slot_mounted(0, 0, cx).unwrap(); cx.notify();
                        let pane = app.main_terminal().unwrap().panes[0].pane.as_ref().unwrap();
                        assert_eq!(pane.view.read(cx).config().vt_backend, VtBackendKind::Ghostty);
                        assert_eq!(pane.view.read(cx).vt_backend_report(cx), expected_backend(VtBackendKind::Ghostty));
                        let text: String = pane.view.read(cx).screen_snapshot_for_test(cx).cells.iter().map(|c| c.text.as_str()).collect();
                        assert_eq!(text.matches(MARKER).count(), 0);
                        println!("rebuilt screen requested Ghostty, report={:?}; old output marker count={}", expected_backend(VtBackendKind::Ghostty), text.matches(MARKER).count());
                        fs::write(root.join("replay-count"), text.matches(MARKER).count().to_string()).unwrap();
                    });
                    w.refresh();
                }).unwrap();
                let id = cx.update(|cx| slots(app.read(cx))[0].clone());
                let deadline = Instant::now() + Duration::from_secs(15);
                while !manager.snapshot(&id).is_ok_and(|s| s.contains('>')) {
                    assert!(Instant::now() < deadline, "reopened cmd prompt");
                    timer.timer(Duration::from_millis(50)).await;
                }
                let previous: serde_json::Value = serde_json::from_slice(&fs::read(root.join("first-session.json")).unwrap()).unwrap();
                let current = manager.list().into_iter().find(|s| s.id == id).unwrap();
                assert!(current.is_running);
                assert_ne!(current.created_at, previous["createdAt"].as_str().unwrap());
                assert_eq!(manager.vt_backend_reports(), vec![expected_backend(VtBackendKind::Ghostty)]);
                assert_eq!(manager.snapshot(&id).unwrap().matches(MARKER).count(), 0);
                println!("explicit mount after dormant boot: new process created_at={}, previous={}, report={:?}", current.created_at, previous["createdAt"], expected_backend(VtBackendKind::Ghostty));
                // A separate pending screen consumes existing in-memory history without opening a PTY.
                cx.update(|cx| {
                    let config = app.read(cx).terminal_config_from_settings();
                    assert_eq!(config.vt_backend, VtBackendKind::Ghostty);
                    let tail = "T36-MEMORY-REPLAY\x1b[6n\x1b]10;?\x07";
                    let (pending, _attach) = TerminalPane::pending_with_restored_output(
                        cx, TerminalPtyConfig::default(), config,
                        Some(codux_runtime::terminal_pty::TerminalOutputSnapshot { bytes: tail.len(), tail: tail.into() }),
                    );
                    let view = pending.view.read(cx);
                    assert_eq!(view.vt_backend_report(cx), expected_backend(VtBackendKind::Ghostty));
                    let text: String = view.screen_snapshot_for_test(cx).cells.iter().map(|c| c.text.as_str()).collect();
                    assert_eq!(text.matches("T36-MEMORY-REPLAY").count(), 1);
                    pending.assert_pending_no_input_for_test();
                    println!("separate in-memory tail: marker exactly once, report={:?}; zero pending input, no disk source", expected_backend(VtBackendKind::Ghostty));
                });
                assert_eq!(manager.list().len(), 1);
                window.update(cx, |_, w, cx| app.update(cx, |app, cx| {
                    assert!(!app.terminal_resume.errors.contains_key(&expected[0]));
                    app.continue_terminal_work(1, &expected[1], w, cx);
                    app.continue_terminal_work(1, &expected[1], w, cx);
                    assert!(app.terminal_resume.available(&expected[1]), "preserve the session until confirmed");
                })).unwrap();
                let deadline = Instant::now() + Duration::from_secs(12);
                let resumed = root.join("project-a/resumed.txt");
                while !resumed.exists() {
                    assert!(Instant::now() < deadline, "resume command missing: {:?}", manager.snapshot(&expected[1]));
                    timer.timer(Duration::from_millis(50)).await;
                }
                announce_session(&service, &expected[1], "codex", "previous-b");
                while cx.update(|cx| app.read(cx).terminal_resume.available(&expected[1])) {
                    assert!(Instant::now() < deadline, "agent session was not confirmed");
                    timer.timer(Duration::from_millis(50)).await;
                }
                assert_eq!(fs::read_to_string(&resumed).unwrap().trim(), "resume previous-b");
                assert_eq!(manager.list().len(), 2);
                assert!(service.ai_runtime_state_snapshot().sessions.iter().any(|s|
                    s.terminal_id == expected[1] && s.ai_session_id.as_deref() == Some("previous-b")));
                println!("resume: CLI error reset, manual restart, exact second session and double click verified");
                announce_session(&service, &expected[0], "codex", "discard-me");
                let deadline = Instant::now() + Duration::from_secs(5);
                while !service.ai_runtime_state_snapshot().sessions.iter().any(|s|
                    s.terminal_id == expected[0] && s.ai_session_id.as_deref() == Some("discard-me"))
                {
                    assert!(Instant::now() < deadline, "first split did not bind");
                    timer.timer(Duration::from_millis(50)).await;
                }
                window.update(cx, |_, w, cx| app.update(cx, |app, cx| {
                    app.stop_terminal_pane(0, w, cx);
                    assert!(app.terminal_resume.available(&expected[0]));
                    app.close_terminal_pane(0, w, cx);
                    assert_eq!(slots(app), vec![expected[1].clone()]);
                    assert!(!app.terminal_resume.available(&expected[0]));
                    // Closing the last split keeps the slot, including its session.
                    app.close_terminal_pane(0, w, cx);
                    assert!(app.main_terminal().unwrap().panes[0].pane.is_none());
                    assert!(app.terminal_resume.available(&expected[1]));
                    assert!(manager.list().is_empty());
                    app.continue_terminal_work(0, &expected[1], w, cx);
                })).unwrap();
                let deadline = Instant::now() + Duration::from_secs(12);
                loop {
                    let commands = fs::read_to_string(&resumed).unwrap_or_default();
                    if commands.lines().count() >= 2 {
                        assert_eq!(commands.lines().collect::<Vec<_>>(), ["resume previous-b"; 2]);
                        break;
                    }
                    assert!(Instant::now() < deadline, "last split failed to resume");
                    timer.timer(Duration::from_millis(50)).await;
                }
                println!("stopped split discarded on X, last split resumed in place");
                assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                let settings: serde_json::Value = serde_json::from_slice(&fs::read(support.join("settings.json")).unwrap()).unwrap();
                assert_eq!(settings["terminalVtBackend"], "ghostty");
                println!("saved Ghostty preference unchanged after restart and fallback");
            } else {
                window.update(cx, |_, w, cx| {
                    app.update(cx, |app, cx|  { app.ensure_terminal_slot_mounted(0, 0, cx).unwrap(); cx.notify(); });
                    w.refresh();
                }).unwrap();
                let id = cx.update(|cx| slots(app.read(cx))[0].clone());
                let deadline = Instant::now() + Duration::from_secs(15);
                while !manager.snapshot(&id).is_ok_and(|s| s.contains('>')) {
                    assert!(Instant::now() < deadline, "first cmd prompt; sessions={:?}; raw={:?}", manager.list(), manager.snapshot(&id)); timer.timer(Duration::from_millis(50)).await;
                }
                let old = cx.update(|cx| app.read(cx).main_terminal().unwrap().panes[0].pane.clone().unwrap());
                let nonce = format!("T36-LIVE-{}", uuid::Uuid::new_v4());
                old.send_text(&format!("set CODUX_T36_LIVE={nonce}\rset CODUX_T36_SUFFIX=MARKER\recho T36-DISK-%CODUX_T36_SUFFIX%\r")).unwrap();
                while !manager.snapshot(&id).is_ok_and(|s| s.contains(MARKER)) {
                    assert!(Instant::now() < deadline, "marker"); timer.timer(Duration::from_millis(50)).await;
                }
                timer.timer(Duration::from_millis(300)).await;
                let before = manager.list().into_iter().find(|s| s.id == id).unwrap();
                let old_instance = old.terminal_instance_id();
                assert!(old_instance.is_some());
                fs::write(root.join("first-session.json"), serde_json::to_vec(&serde_json::json!({"createdAt": before.created_at, "logicalInstance": old_instance})).unwrap()).unwrap();
                let old_output = manager.output_snapshot(&id).unwrap();
                let old_screen = cx.update(|cx| {
                    let view = old.view.read(cx);
                    assert_eq!(view.config().vt_backend, VtBackendKind::Alacritty);
                    assert_eq!(view.vt_backend_report(cx), (VtBackendKind::Alacritty, None));
                    let text: String = view.screen_snapshot_for_test(cx).cells.iter().map(|c| c.text.as_str()).collect();
                    assert_eq!(text.matches(MARKER).count(), 1);
                    view.screen_identity_for_test(cx)
                });
                println!("first marker exactly once in client screen; old screen={old_screen:#x}, created_at={}", before.created_at);
                let saved = service.set_terminal_vt_backend("ghostty").unwrap();
                window.update(cx, |_, w, cx| {
                    app.update(cx, |app, cx| {
                        app.apply_settings_summary_local(saved);
                        app.split_terminal_direction(TerminalSplitDirection::Right, TerminalSplitScope::Inner, 0, w, cx);
                        let tab = app.main_terminal().unwrap();
                        assert_eq!(tab.panes.len(), 2);
                        assert_eq!(tab.panes[0].pane.as_ref().unwrap().view.entity_id(), old.view.entity_id());
                        assert_eq!(old.view.read(cx).screen_identity_for_test(cx), old_screen);
                        assert_eq!(old.view.read(cx).config().vt_backend, VtBackendKind::Alacritty);
                        let new = tab.panes[1].pane.as_ref().unwrap();
                        assert_eq!(new.view.read(cx).config().vt_backend, VtBackendKind::Ghostty);
                        assert_eq!(new.view.read(cx).vt_backend_report(cx), expected_backend(VtBackendKind::Ghostty));
                        assert!(new.view.read(cx).is_focused(w));
                        assert_eq!(codux_runtime::terminal_layout::split_tree_leaf_count(app.state.terminal_layout.split_tree.as_ref().unwrap()), 2);
                    });
                    w.refresh();
                }).unwrap();
                let ids = cx.update(|cx| slots(app.read(cx)));
                let deadline = Instant::now() + Duration::from_secs(15);
                while !manager.snapshot(&ids[1]).is_ok_and(|s| s.contains('>')) {
                    assert!(Instant::now() < deadline, "split cmd prompt"); timer.timer(Duration::from_millis(50)).await;
                }
                let reports = manager.vt_backend_reports();
                assert_eq!(reports.len(), 2);
                assert!(reports.contains(&(VtBackendKind::Alacritty, None)));
                assert!(reports.contains(&expected_backend(VtBackendKind::Ghostty)));
                let split_pane = cx.update(|cx| app.read(cx).main_terminal().unwrap().panes[1].pane.clone().unwrap());
                let split_instance = split_pane.terminal_instance_id();
                assert!(split_instance.is_some());
                println!("split ids={ids:?} focus verified old-instance={old_instance:?}");
                window.update(cx, |_, w, cx| app.update(cx, |app, cx| app.select_project(b.clone(), w, cx))).unwrap();
                timer.timer(Duration::from_millis(900)).await;
                window.update(cx, |_, w, cx| {
                    app.update(cx, |app, cx| {
                        assert_eq!(app.state.selected_project.as_ref().unwrap().id, b);
                        app.ensure_terminal_slot_mounted(0, 0, cx).unwrap(); cx.notify();
                        assert_eq!(app.main_terminal().unwrap().panes[0].pane.as_ref().unwrap().view.read(cx).vt_backend_report(cx), expected_backend(VtBackendKind::Ghostty));
                    });
                    w.refresh();
                }).unwrap();
                let bid = cx.update(|cx| slots(app.read(cx))[0].clone());
                let deadline = Instant::now() + Duration::from_secs(15);
                while !manager.snapshot(&bid).is_ok_and(|s| s.contains('>')) {
                    assert!(Instant::now() < deadline, "second project cmd prompt"); timer.timer(Duration::from_millis(50)).await;
                }
                assert_ne!(bid, ids[0]);
                assert_ne!(bid, ids[1]);
                let reports = manager.vt_backend_reports();
                assert_eq!(reports.len(), 3);
                assert_eq!(reports.iter().filter(|r| **r == expected_backend(VtBackendKind::Ghostty)).count(), 2);
                window.update(cx, |_, w, cx| app.update(cx, |app, cx| app.select_project(a.clone(), w, cx))).unwrap();
                timer.timer(Duration::from_millis(900)).await;
                cx.update(|cx| {
                    let app = app.read(cx);
                    assert_eq!(slots(app), ids);
                    let pane = app.main_terminal().unwrap().panes[0].pane.as_ref().unwrap();
                    assert_eq!(pane.view.entity_id(), old.view.entity_id());
                    assert_eq!(pane.terminal_instance_id(), old_instance);
                    assert_eq!(pane.view.read(cx).screen_identity_for_test(cx), old_screen);
                    let split = app.main_terminal().unwrap().panes[1].pane.as_ref().unwrap();
                    assert_eq!(split.view.entity_id(), split_pane.view.entity_id());
                    assert_eq!(split.terminal_instance_id(), split_instance);
                    assert_eq!(split.view.read(cx).config().vt_backend, VtBackendKind::Ghostty);
                    assert_eq!(split.view.read(cx).vt_backend_report(cx), expected_backend(VtBackendKind::Ghostty));
                    let text: String = pane.view.read(cx).screen_snapshot_for_test(cx).cells.iter().map(|c| c.text.as_str()).collect();
                    assert_eq!(text.matches(MARKER).count(), 1);
                    assert_eq!(pane.view.read(cx).config().vt_backend, VtBackendKind::Alacritty);
                    assert_eq!(pane.view.read(cx).vt_backend_report(cx), (VtBackendKind::Alacritty, None));
                });
                assert_eq!(manager.list().into_iter().find(|s| s.id == id).unwrap().created_at, before.created_at);
                assert!(manager.output_snapshot(&id).unwrap().tail.contains(MARKER));
                assert!(old_output.tail.contains(MARKER));
                let before_nonce = manager.snapshot(&id).unwrap().matches(&nonce).count();
                old.send_text("echo %CODUX_T36_LIVE%\r").unwrap();
                let deadline = Instant::now() + Duration::from_secs(10);
                while manager.snapshot(&id).unwrap().matches(&nonce).count() <= before_nonce {
                    assert!(Instant::now() < deadline, "process-local nonce did not survive project switch");
                    timer.timer(Duration::from_millis(30)).await;
                }
                println!("process-local environment nonce survived A->B->A; no process replacement");
                assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                let settings: serde_json::Value = serde_json::from_slice(&fs::read(support.join("settings.json")).unwrap()).unwrap();
                assert_eq!(settings["terminalVtBackend"], "ghostty");
                println!("project B={bid}; switched back ids={ids:?}; old pane/instance/created_at/marker preserved");
                app.update(cx, |app, _| app.persist_current_terminal_layout());
                let deadline = Instant::now() + Duration::from_secs(10);
                while service.reload_terminal_layout(Some(&key)).top_panes.len() != 2 {
                    assert!(Instant::now() < deadline, "layout not persisted"); timer.timer(Duration::from_millis(50)).await;
                }
                fs::write(root.join("layout-ids.json"), serde_json::to_vec(&ids).unwrap()).unwrap();
                let saved_layout = service.reload_terminal_layout(Some(&key));
                fs::write(root.join("layout.json"), serde_json::to_vec(&saved_layout).unwrap()).unwrap();
                let b_key = codux_runtime::terminal_layout::terminal_layout_storage_key(&b, &b);
                let b_layout = service.reload_terminal_layout(Some(&b_key));
                assert_eq!(b_layout.top_panes.len(), 1);
                assert_eq!(b_layout.top_panes[0].terminal_id, bid);
                println!("disk layout B={}", serde_json::to_string(&b_layout).unwrap());
                println!("disk layout A={}", serde_json::to_string(&saved_layout).unwrap());
                announce_session(&service, &ids[0], "claude", "previous-a");
                announce_session(&service, &ids[1], "codex", "previous-b");
                let deadline = Instant::now() + Duration::from_secs(5);
                while service.ai_runtime_state_snapshot().sessions.len() < 2 {
                    assert!(Instant::now() < deadline, "missing agent events");
                    timer.timer(Duration::from_millis(50)).await;
                }
                // Stop one split via its power action. The other stays live until quit.
                window.update(cx, |_, w, cx| app.update(cx, |app, cx| {
                    app.stop_terminal_pane(1, w, cx);
                    assert_eq!(slots(app), ids);
                    assert!(app.main_terminal().unwrap().panes[1].pane.is_none());
                    assert!(app.terminal_resume.available(&ids[1]));
                    assert!(!app.terminal_resume.available(&ids[0]));
                    assert_eq!(manager.list().len(), 2); // First split and project B.
                })).unwrap();
            }
            let deadline = Instant::now() + Duration::from_secs(10);
            while cx.update(|cx| !app.read(cx).terminal_attach_in_flight.is_empty()) { assert!(Instant::now() < deadline); timer.timer(Duration::from_millis(50)).await; }
            app.update(cx, |app, cx| app.shutdown_main_window(cx));
            let deadline = Instant::now() + Duration::from_secs(10);
            while manager.list().iter().any(|s| s.is_running) {
                assert!(Instant::now() < deadline, "shutdown still has running PTY"); timer.timer(Duration::from_millis(50)).await;
            }
            println!("shutdown pid={} no running PTY", std::process::id());
            codux_runtime::config::flush_all_config_writes();
            fs::write(root.join(if restoring {"restore.completed"} else {"create.completed"}), "controlled shutdown").unwrap();
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
