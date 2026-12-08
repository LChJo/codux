use super::*;
use crate::app::RuntimeInventory;
use crate::app::vt_backend_test_support::{expected_backend, ghostty_unavailable};
use codux_runtime::runtime_state::RuntimeService;
use gpui::{
    Bounds, Entity, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, QuitMode,
    Render, WindowBounds, WindowHandle, WindowOptions, point, size,
};
use gpui_component::Root;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    process::Command,
    rc::Rc,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindow, IsWindowVisible};

const ROOT_ENV: &str = "CODUX_T33_NATIVE_ROOT";

#[test]
fn terminal_vt_backend_ui_native_window() {
    if let Some(root) = std::env::var_os(ROOT_ENV) {
        run_native(PathBuf::from(root));
        return;
    }
    let root = std::env::temp_dir().join(format!("codux-t33-native-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(root.join("home")).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "app::settings::general::vt_backend_native::terminal_vt_backend_ui_native_window",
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
            panic!("native fixture timed out: {}", root.display());
        }
        thread::sleep(Duration::from_millis(30));
    };
    assert!(
        status.success(),
        "native fixture exited {status}: {}",
        root.display()
    );
    let receipt = fs::read_to_string(root.join("completed")).unwrap();
    println!("native fixture: {}\n{receipt}", root.display());
    assert_eq!(
        receipt,
        completion_receipt(ghostty_unavailable())
    );
}

fn completion_receipt(unavailable: Option<&str>) -> &'static str {
    if unavailable.is_some() {
        "available preview, disabled, saved preference fallback, switch back, save failure verified"
    } else {
        "available preview, real Ghostty save and creation, switch back, save failure verified"
    }
}

struct Preview {
    app: Entity<CoduxApp>,
    available_fixture: Rc<Cell<bool>>,
    fixture_selection: Rc<RefCell<String>>,
    calls: Rc<RefCell<Vec<String>>>,
    last_render: Rc<RefCell<String>>,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let available_fixture = self.available_fixture.get();
        let selected = self.fixture_selection.clone();
        let calls = self.calls.clone();
        let last_render = self.last_render.clone();
        let row = self.app.update(cx, |app, cx| {
            let settings = &app.state.settings;
            let language = settings.language.clone();
            let preference = if available_fixture {
                selected.borrow().clone()
            } else {
                settings.terminal_vt_backend.clone()
            };
            let unavailable = if available_fixture {
                None
            } else {
                VtBackendKind::Ghostty.unavailable_reason()
            };
            let reports = app.runtime_service.terminal_manager().vt_backend_reports();
            let mut state = VtBackendUi::new("en", &preference, unavailable, &reports);
            if !available_fixture {
                state.append_feedback("en", &app.status_message);
            }
            let rendered = format!(
                "selected={}, ghostty_disabled={} | {}",
                state.selected,
                state.options[1].disabled,
                state.description.replace('\n', " | ")
            );
            if *last_render.borrow() != rendered {
                println!("native row rendered: {rendered}");
                *last_render.borrow_mut() = rendered;
            }
            render_vt_backend_row(state, &language, cx, move |app, value, window, cx| {
                calls.borrow_mut().push(value.clone());
                if available_fixture {
                    *selected.borrow_mut() = value;
                    window.refresh();
                } else {
                    save_vt_backend_selection(app, value, window, cx);
                }
            })
        });
        div()
            .size_full()
            .bg(cx.theme().background)
            .child(
                div()
                    .absolute()
                    .top(px(15.))
                    .left(px(20.))
                    .child(if available_fixture {
                        "T3.3 TEST ONLY — simulated capability, no Ghostty engine"
                    } else {
                        "T3.3 TEST ONLY — real production capability, isolated settings"
                    }),
            )
            .child(
                div()
                    .absolute()
                    .top(px(60.))
                    .left(px(20.))
                    .w(px(840.))
                    .h(px(200.))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .child(row),
            )
    }
}

fn click(window: &mut Window, cx: &mut gpui::App, x: f32, y: f32) {
    let position = point(px(x), px(y));
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
}

fn run_native(root: PathBuf) {
    let unavailable = ghostty_unavailable();
    let report = expected_backend(VtBackendKind::Ghostty);
    let disabled = unavailable.is_some();
    let support = root.join("support");
    fs::create_dir_all(&support).unwrap();
    let path = support.join("settings.json");
    fs::write(
        &path,
        r#"{"language":"english","terminalVtBackend":"alacritty"}"#,
    )
    .unwrap();
    let service = RuntimeService::new(support);
    let state = service.reload_state();
    let runtime = RuntimeInventory::load();
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    gpui_platform::application().with_assets(crate::assets::CoduxAssets)
        .with_quit_mode(QuitMode::Explicit).run(move |cx| {
            gpui_component::init(cx);
            crate::theme::apply_component_theme(&state.settings.theme, &state.settings.theme_color, None, cx);
            let app = cx.new(|_| CoduxApp::new_settings_window_from_state(state, runtime, service.clone()));
            let available_fixture = Rc::new(Cell::new(true));
            let fixture_selection = Rc::new(RefCell::new("alacritty".into()));
            let calls = Rc::new(RefCell::new(Vec::new()));
            let last_render = Rc::new(RefCell::new(String::new()));
            let bounds = Bounds::centered(None, size(px(900.), px(360.)), cx);
            let window: WindowHandle<Root> = cx.open_window(WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: false, show: true, ..Default::default()
            }, |window, cx| {
                window.set_window_title("Codux T3.3 isolated native VT settings test");
                let preview = cx.new(|_| Preview {
                    app: app.clone(), available_fixture: available_fixture.clone(),
                    fixture_selection: fixture_selection.clone(), calls: calls.clone(),
                    last_render: last_render.clone()
                });
                cx.new(|cx| Root::new(preview, window, cx))
            }).unwrap();
            let window: gpui::AnyWindowHandle = window.into();
            cx.spawn(async move |cx| {
                let timer = cx.background_executor().clone();
                timer.timer(Duration::from_millis(700)).await;
                window.update(cx, |_, window, _| {
                    let raw = window.window_handle().unwrap().as_raw();
                    let RawWindowHandle::Win32(raw) = raw else { panic!("not a Win32 HWND"); };
                    let hwnd = raw.hwnd.get() as windows_sys::Win32::Foundation::HWND;
                    assert_ne!(unsafe { IsWindow(hwnd) }, 0);
                    assert_ne!(unsafe { IsWindowVisible(hwnd) }, 0);
                    println!("native visible HWND={hwnd:?}, bounds={:?}", window.bounds());
                }).unwrap();
                // The fixture uses a fixed row center (x=740, y=160) in logical pixels.
                window.update(cx, |_, window, cx| click(window, cx, 740., 160.)).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                window.update(cx, |_, window, cx| {
                    for key in ["down", "down", "enter"] {
                        window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                    }
                }).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                assert_eq!(&*fixture_selection.borrow(), "ghostty", "available fixture menu selection");
                assert!(last_render.borrow().contains("selected=ghostty, ghostty_disabled=false"));
                assert_eq!(calls.borrow().as_slice(), ["ghostty"]);
                assert_eq!(service.reload_settings().terminal_vt_backend, "alacritty");
                println!("available fixture: selected Ghostty in memory only; persisted preference unchanged");

                available_fixture.set(false);
                calls.borrow_mut().clear();
                window.update(cx, |_, window, _| window.refresh()).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                let before = fs::read(&path).unwrap();
                window.update(cx, |_, window, cx| click(window, cx, 740., 160.)).unwrap();
                timer.timer(Duration::from_millis(200)).await;
                window.update(cx, |_, window, cx| {
                    // Keyboard navigation skips Ghostty only when capability is unavailable.
                    for key in ["down", "down", "enter"] {
                        window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                    }
                }).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                if disabled {
                    assert_eq!(calls.borrow().as_slice(), ["alacritty"], "disabled option must not dispatch");
                    assert_eq!(fs::read(&path).unwrap(), before);
                    assert!(last_render.borrow().contains("selected=alacritty, ghostty_disabled=true"));
                    println!("disabled: menu skipped Ghostty; no configuration write");
                } else {
                    assert_eq!(calls.borrow().as_slice(), ["ghostty"]);
                    let deadline = Instant::now() + Duration::from_secs(10);
                    while !cx.update(|cx| app.read(cx).status_message == "terminal VT backend preference saved: ghostty") {
                        assert!(Instant::now() < deadline, "Ghostty save feedback timed out");
                        timer.timer(Duration::from_millis(30)).await;
                    }
                    assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                    assert_eq!(cx.update(|cx| app.read(cx).state.settings.terminal_vt_backend.clone()), "ghostty");
                    window.update(cx, |_, window, _| window.refresh()).unwrap();
                    timer.timer(Duration::from_millis(300)).await;
                    assert!(last_render.borrow().contains("selected=ghostty, ghostty_disabled=false"));
                    assert!(last_render.borrow().contains("VT backend preference saved."));
                    assert_ne!(fs::read(&path).unwrap(), before);
                    println!("available: real Ghostty menu selection, async save and feedback verified");
                }

                let summary = service.set_terminal_vt_backend("ghostty").unwrap();
                app.update(cx, |app, _| app.apply_settings_summary_local(summary));
                window.update(cx, |_, window, _| window.refresh()).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                let before = fs::read(&path).unwrap();
                assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                assert!(last_render.borrow().contains(&format!("selected=ghostty, ghostty_disabled={disabled}")));
                assert!(last_render.borrow().contains("Preference: Ghostty"));
                assert!(!last_render.borrow().contains("Actual local session backend"));
                println!("saved Ghostty preference, capability={unavailable:?}; no instance observed");
                assert_eq!(fs::read(&path).unwrap(), before);
                // Create through the actual local PTY + desktop screen path.
                let manager = service.terminal_manager();
                let terminal_id = format!("t35-fallback-{}", uuid::Uuid::new_v4());
                let pane = cx.update(|cx| {
                    let config = app.read(cx).terminal_config_from_settings();
                    let pane = crate::terminal::TerminalPane::spawn_with_pty_config(
                        cx, manager.clone(),
                        codux_runtime::terminal_pty::TerminalPtyConfig {
                            terminal_id: Some(terminal_id.clone()),
                            shell: Some("cmd.exe".into()),
                            cwd: Some(root.to_string_lossy().into_owned()),
                            support_dir: Some(root.join("support")),
                            ..Default::default()
                        }, config,
                    ).unwrap();
                    app.update(cx, |app, cx| {
                        let before_status = app.status_message.clone();
                        let before_toast = app.toast_message.clone();
                        let before_revision = app.toast_revision;
                        app.register_terminal_pane(Some(&terminal_id), &pane, cx);
                        if let Some(reason) = unavailable {
                            assert_eq!(app.status_message, format!("New terminal uses Alacritty ({reason})"));
                            assert_eq!(app.toast_message.as_deref(), Some(app.status_message.as_str()));
                        } else {
                            assert_eq!(app.status_message, before_status);
                            assert_eq!(app.toast_message, before_toast);
                            assert_eq!(app.toast_revision, before_revision);
                        }
                        let revision = app.toast_revision;
                        app.register_terminal_pane(Some(&terminal_id), &pane, cx);
                        assert_eq!(app.toast_revision, revision);
                        println!("T3.5 creation status and toast: {}", app.status_message);
                    });
                    pane
                });
                assert_eq!(cx.update(|cx| pane.view.read(cx).vt_backend_report(cx)), report);
                assert_eq!(manager.vt_backend_reports(), vec![report.clone()]);
                window.update(cx, |_, window, _| window.refresh()).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                let log_path = codux_runtime::runtime_paths::live_log_path();
                if let Some(reason) = unavailable {
                    let explanation = if reason == "backend-unavailable" {
                        "Ghostty is not included in this build."
                    } else {
                        "Ghostty initialization failed."
                    };
                    assert!(last_render.borrow().contains(&format!("Actual local session backend: Alacritty · {explanation} ({reason})")));
                    let log = fs::read_to_string(&log_path).unwrap();
                    for source in ["host", "desktop"] {
                        let expected = format!("VT backend fallback source={source} actual=Alacritty reason={reason}");
                        let matches: Vec<_> = log.lines().filter(|line| line.contains(&expected)).collect();
                        assert_eq!(matches.len(), 1, "{source} fallback: {log}");
                        println!("T3.5 runtime log: {}", matches[0]);
                    }
                } else {
                    assert!(last_render.borrow().contains("Actual local session backend: Ghostty"));
                    assert!(!last_render.borrow().contains("Actual local session backend: Alacritty"));
                    if log_path.exists() {
                        let log = fs::read_to_string(&log_path).unwrap();
                        assert!(!log.contains("VT backend fallback"), "{log}");
                    }
                    println!("T3.5 actual Ghostty in host and desktop, no fallback report");
                }
                assert_eq!(fs::read(&path).unwrap(), before);
                assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                println!("T3.5 saved preference readback: {}", String::from_utf8(before.clone()).unwrap());
                manager.kill_and_wait(&terminal_id, Duration::from_secs(3)).unwrap();

                calls.borrow_mut().clear();
                window.update(cx, |_, window, cx| click(window, cx, 740., 160.)).unwrap();
                timer.timer(Duration::from_millis(200)).await;
                window.update(cx, |_, window, cx| {
                    for key in ["down", "enter"] {
                        window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                    }
                }).unwrap();
                let deadline = Instant::now() + Duration::from_secs(10);
                loop {
                    if cx.update(|cx| app.read(cx).status_message == "terminal VT backend preference saved: alacritty") { break; }
                    assert!(Instant::now() < deadline, "switch back feedback timed out");
                    timer.timer(Duration::from_millis(30)).await;
                }
                assert_eq!(calls.borrow().as_slice(), ["alacritty"]);
                assert_eq!(service.reload_settings().terminal_vt_backend, "alacritty");
                assert_eq!(cx.update(|cx| app.read(cx).state.settings.terminal_vt_backend.clone()), "alacritty");
                window.update(cx, |_, window, _| window.refresh()).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                assert!(last_render.borrow().contains(&format!("selected=alacritty, ghostty_disabled={disabled}")));
                assert!(last_render.borrow().contains("VT backend preference saved."));
                println!("switch back: real async save, summary, and success feedback verified");

                let summary = service.set_terminal_vt_backend("ghostty").unwrap();
                app.update(cx, |app, _| app.apply_settings_summary_local(summary));
                fs::rename(&path, path.with_file_name("saved-settings.json")).unwrap();
                fs::create_dir(&path).unwrap();
                window.update(cx, |_, window, _| window.refresh()).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                window.update(cx, |_, window, cx| click(window, cx, 740., 160.)).unwrap();
                timer.timer(Duration::from_millis(200)).await;
                window.update(cx, |_, window, cx| {
                    for key in ["down", "enter"] {
                        window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                    }
                }).unwrap();
                let deadline = Instant::now() + Duration::from_secs(10);
                loop {
                    if cx.update(|cx| app.read(cx).status_message.starts_with("failed to save settings: ")) { break; }
                    assert!(Instant::now() < deadline, "failure feedback timed out");
                    timer.timer(Duration::from_millis(30)).await;
                }
                assert_eq!(cx.update(|cx| app.read(cx).state.settings.terminal_vt_backend.clone()), "ghostty");
                assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
                window.update(cx, |_, window, _| window.refresh()).unwrap();
                timer.timer(Duration::from_millis(300)).await;
                assert!(last_render.borrow().contains(&format!("selected=ghostty, ghostty_disabled={disabled}")));
                assert!(last_render.borrow().contains("Failed to save VT backend preference:"));
                fs::write(root.join("completed"), completion_receipt(unavailable)).unwrap();
                cx.update(|cx| cx.quit());
            }).detach();
        });
}
