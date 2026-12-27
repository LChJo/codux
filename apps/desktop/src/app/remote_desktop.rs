//! Dedicated viewer. Only the authenticated host chooses the TailRemote origin.
//! The macOS TailRemote viewer handles its own input and exposes no Codux IPC.
use super::*;
use codux_runtime::{
    remote::{DesktopMode, DesktopState},
    runtime_state::DesktopViewer,
};
mod control;
#[cfg(all(test, windows, feature = "smoke-loopback"))]
mod fixture;
#[cfg(any(windows, target_os = "macos"))]
mod mac;
use control::{Controls, ViewerEvent};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Notice {
    External,
    Closed,
    CloseUnconfirmed,
    ControlUnconfirmed,
}
#[cfg(any(target_os = "windows", target_os = "macos"))]
use gpui_component::WindowExt;

#[derive(Default)]
pub(super) struct DesktopSession {
    pub(super) generation: u64,
    opening: bool,
    mounting: bool,
    remember_password: bool,
    pending_launch: Option<String>,
    // Media teardown may beat DESKTOP_REVOKED on the workspace connection.
    failed_launch: Option<String>,
    viewer: Option<DesktopViewer>,
    verified_origin: Option<(DesktopMode, String)>,
    control: Controls,
    closing: Option<String>,
    notice: Option<Notice>,
    error: Option<DesktopState>,
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    view: Option<gpui::Entity<gpui_wry::WebView>>,
}

// A DHCP address may be reused by another computer. Scope the keychain item
// to both the authenticated host and this particular pairing.
pub(super) fn desktop_password_key(host: &str, device: &str) -> String {
    let identity = serde_json::json!([host, device]).to_string();
    let id = uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, identity.as_bytes());
    format!("codux-desktop://{id}")
}

#[cfg(any(test, target_os = "windows", target_os = "macos"))]
fn allowed_navigation(origin: &str, address: &str) -> bool {
    let Ok(origin_url) = url::Url::parse(origin) else {
        return false;
    };
    if !matches!(origin_url.scheme(), "http" | "https") {
        return false;
    }
    url::Url::parse(address).is_ok_and(|url| {
        url.scheme() == origin_url.scheme()
            && url.username().is_empty()
            && url.password().is_none()
            && url.origin().ascii_serialization() == origin
    })
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
struct OwnedWindowHandle(raw_window_handle::RawWindowHandle);

#[cfg(any(target_os = "windows", target_os = "macos"))]
impl raw_window_handle::HasWindowHandle for OwnedWindowHandle {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(self.0) })
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn build_desktop_webview(
    handle: &impl raw_window_handle::HasWindowHandle,
    origin: &str,
    mode: DesktopMode,
    launch: &str,
    ticket: Option<String>,
    tx: Option<flume::Sender<ViewerEvent>>,
) -> Option<wry::WebView> {
    let managed = mode == DesktopMode::Managed;
    let pinned = origin.to_string();
    let allowed_id = launch.to_string();
    let mut builder = wry::WebViewBuilder::new()
        .with_incognito(true)
        .with_focused(false)
        .with_navigation_handler(move |url| {
            url == "about:blank"
                || if managed {
                    control::managed_navigation(&pinned, &allowed_id, &url)
                } else {
                    allowed_navigation(&pinned, &url)
                }
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny);
    if managed {
        use wry::http::{HeaderMap, HeaderValue, header::AUTHORIZATION};
        let ticket = ticket?;
        let mut auth = HeaderValue::from_str(&format!("Bearer {ticket}")).ok()?;
        auth.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, auth);
        let root = format!("{origin}/codux/{launch}/");
        builder = builder.with_url_and_headers(root, headers);
        if let Some(tx) = tx {
            let expected = origin.to_string();
            let id = launch.to_string();
            builder = builder.with_ipc_handler(move |request| {
                if !control::managed_navigation(&expected, &id, &request.uri().to_string()) {
                    return;
                }
                if let Ok(event) = serde_json::from_str::<ViewerEvent>(request.body())
                    && event.launch_id == id
                {
                    let _ = tx.send(event);
                }
            });
        }
    } else {
        builder = builder.with_url(origin);
    }
    #[cfg(all(test, windows, feature = "smoke-loopback"))]
    if managed
        && origin == fixture::ORIGIN
        && std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").is_some()
    {
        builder = fixture::builder(builder);
    }
    builder.build_as_child(handle).ok()
}

impl CoduxApp {
    fn save_desktop_password(&self, key: &str, password: &str, cx: &mut Context<Self>) {
        let write = cx.write_credentials(key, "codux-desktop", password.as_bytes());
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            if write.await.is_err() {
                let _ = this.update(cx, |app, cx| {
                    app.status_message = app.text(
                        "remote.desktop.passwordSaveFailed",
                        "Could not save the desktop password on this device.",
                    );
                    app.invalidate_status_bar(cx);
                });
            }
        })
        .detach();
    }

    pub(super) fn forget_desktop_password(
        &mut self,
        host: &str,
        device: &str,
        cx: &mut Context<Self>,
    ) {
        let key = desktop_password_key(host, device);
        let read = cx.read_credentials(&key);
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let deleted = match read.await {
                Ok(None) => true,
                Ok(Some(_)) => cx.update(|cx| cx.delete_credentials(&key)).await.is_ok(),
                Err(_) => false,
            };
            let _ = this.update(cx, |app, cx| {
                app.status_message = if deleted {
                    app.text(
                        "remote.desktop.passwordForgotten",
                        "No saved desktop password for this host.",
                    )
                } else {
                    app.text(
                        "remote.desktop.passwordDeleteFailed",
                        "Could not remove the saved desktop password.",
                    )
                };
                app.invalidate_status_bar(cx);
            });
        })
        .detach();
    }

    pub(super) fn exit_desktop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self
            .machine
            .last_page
            .take()
            .filter(|page| *page != WorkspaceView::Desktop)
            .filter(|page| *page == WorkspaceView::Stats || self.state.selected_project.is_some())
            .unwrap_or(WorkspaceView::Terminal);
        self.set_workspace_view(page, window, cx);
        self.root_focus_handle(cx).focus(window, cx);
        if page == WorkspaceView::Terminal && self.state.selected_project.is_some() {
            self.focus_active_terminal(window, cx);
        }
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn retry_remote_desktop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = &self.machine.desktop;
        if session.view.is_none() || !session.control.awaiting_first_grant() {
            return;
        }
        let managed = session
            .viewer
            .as_ref()
            .is_some_and(|v| v.launch().mode == DesktopMode::Managed);
        self.finish_desktop_viewer(managed.then(|| window.window_handle()), cx);
        self.root_focus_handle(cx).focus(window, cx);
        if !managed {
            self.open_remote_desktop(window, cx);
        }
        self.invalidate_workspace(cx);
    }

    pub(super) fn close_remote_desktop(&mut self, cx: &mut Context<Self>) {
        self.finish_desktop_viewer(None, cx);
    }

    fn finish_desktop_viewer(
        &mut self,
        retry: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let session = &mut self.machine.desktop;
        session.generation = session.generation.wrapping_add(1);
        session.opening = false;
        session.mounting = false;
        session.pending_launch = None;
        session.failed_launch = None;
        session.control = Controls::default();
        let managed = session
            .viewer
            .as_ref()
            .is_some_and(|v| v.launch().mode == DesktopMode::Managed);
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        if let Some(view) = session.view.take() {
            view.update(cx, |view, _| {
                // Upstream releases pressed keys on blur and retires WebRTC
                // on pagehide. Destroy the child even if the page has crashed.
                if managed
                    && !session
                        .viewer
                        .as_ref()
                        .is_some_and(DesktopViewer::mac_tailremote)
                {
                    let _ = view.raw().evaluate_script("window.coduxViewer?.stop()");
                }
                view.hide();
                view.load_url("about:blank");
            });
        }
        if let Some(viewer) = session.viewer.take() {
            if managed {
                let key = viewer.launch().launch_id.clone();
                let generation = session.generation;
                session.closing = Some(key.clone());
                cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
                    let ok = matches!(
                        codux_runtime::async_runtime::spawn_blocking(move || viewer.close()).await,
                        Ok(Ok(()))
                    );
                    let _ = this.update(cx, |app, cx| {
                        let session = &mut app.machine.desktop;
                        if session.closing.as_ref() != Some(&key)
                            || session.generation != generation
                        {
                            return;
                        }
                        session.closing = None;
                        if session.viewer.is_none()
                            && !session.opening
                            && session.notice != Some(Notice::ControlUnconfirmed)
                        {
                            session.notice = Some(if ok {
                                Notice::Closed
                            } else {
                                Notice::CloseUnconfirmed
                            });
                            if !ok {
                                app.status_message = app.text(
                                    "remote.desktop.closeUnconfirmed",
                                    "Viewer closed. Host closure unconfirmed.",
                                );
                                app.invalidate_status_bar(cx);
                            }
                        }
                        app.invalidate_workspace(cx);
                    });
                    // A navigation error may happen before the ticket is used.
                    // Get a new launch only after the previous one is retired.
                    if let Some(handle) = retry.filter(|_| ok) {
                        let _ = handle.update(cx, |_, window, cx| {
                            let _ = this.update(cx, |app, cx| {
                                if app.machine.desktop.generation == generation
                                    && app.machine.desktop.notice == Some(Notice::Closed)
                                    && app.workspace_view == WorkspaceView::Desktop
                                    && !app.machine.inactive()
                                    && app.runtime_service.machine_connected()
                                {
                                    app.open_remote_desktop(window, cx);
                                }
                            });
                        });
                    }
                })
                .detach();
            } else {
                session.notice = Some(Notice::External);
                self.status_message = self.text(
                    "remote.desktop.externalExit",
                    "Viewer closed. The independent service is still running.",
                );
                self.invalidate_status_bar(cx);
            }
        }
    }

    pub(super) fn desktop_revoked(&mut self, payload: &serde_json::Value, cx: &mut Context<Self>) {
        let Some(id) = self.runtime_service.machine_identity() else {
            return;
        };
        if payload["hostId"] != id.host.host_id || payload["runtimeInstanceId"] != id.instance {
            return;
        }
        if let Some(launch) = payload["launchId"].as_str() {
            if self.machine.desktop.pending_launch.as_deref() != Some(launch)
                && self.machine.desktop.failed_launch.as_deref() != Some(launch)
                && self
                    .machine
                    .desktop
                    .viewer
                    .as_ref()
                    .is_none_or(|v| v.launch().launch_id != launch)
            {
                return;
            }
        } else if payload["mode"] == "managed" {
            // A managed revocation must identify the launch it invalidates.
            return;
        }
        self.close_remote_desktop(cx);
        let session = &mut self.machine.desktop;
        session.closing = None;
        match payload["reason"].as_str() {
            Some("hostDisconnect") => {
                session.error = None;
                session.notice = Some(Notice::Closed);
            }
            Some("providerExited") => {
                session.notice = None;
                session.error = Some(DesktopState::Unavailable);
            }
            _ => {
                session.verified_origin = None;
                if payload["mode"] != "external" {
                    session.notice = None;
                    session.error = Some(DesktopState::Unauthorized);
                }
            }
        }
        self.invalidate_workspace(cx);
    }

    pub(super) fn open_remote_desktop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_desktop_with_password(None, window, cx);
    }

    fn open_desktop_with_password(
        &mut self,
        password: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(identity) = self.runtime_service.machine_identity() else {
            return;
        };
        if self.machine.desktop.viewer.is_some() || self.machine.desktop.opening {
            return;
        }
        let key = desktop_password_key(&identity.host.host_id, &identity.host.device_id);
        let remember = self.machine.desktop.remember_password;
        self.close_remote_desktop(cx);
        self.machine.desktop.error = None;
        self.machine.desktop.notice = None;
        if !cfg!(any(target_os = "windows", target_os = "macos")) {
            self.machine.desktop.error = Some(DesktopState::Unsupported);
            return;
        }
        self.machine.desktop.opening = true;
        self.machine.desktop.closing = None;
        let launch = uuid::Uuid::new_v4();
        self.machine.desktop.pending_launch = Some(launch.to_string());
        let generation = self.machine.desktop.generation;
        let service = self.runtime_service.clone();
        let handle = window.window_handle();
        self.invalidate_workspace(cx);
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let initial = service.clone();
            let (mut result, password) = codux_runtime::async_runtime::spawn_blocking(move || {
                let result =
                    initial.open_machine_desktop_with_password(launch, password.as_deref());
                (result, password)
            })
            .await
            .unwrap_or((Err(DesktopState::Unavailable), None));
            // Consult the OS vault only for hosts actually requesting a password.
            // The first STATUS request has not yet allocated a launch.
            if matches!(result, Err(DesktopState::PasswordRequired))
                && let Ok(Some((_, bytes))) = cx.update(|cx| cx.read_credentials(&key)).await
                && let Ok(saved) = String::from_utf8(bytes)
                && this
                    .update(cx, |app, _| app.machine.desktop.generation == generation)
                    .unwrap_or(false)
            {
                result = codux_runtime::async_runtime::spawn_blocking(move || {
                    service.open_machine_desktop_with_password(launch, Some(&saved))
                })
                .await
                .unwrap_or(Err(DesktopState::Unavailable));
                if matches!(result, Err(DesktopState::InvalidPassword))
                    && this
                        .update(cx, |app, _| app.machine.desktop.generation == generation)
                        .unwrap_or(false)
                {
                    let _ = cx.update(|cx| cx.delete_credentials(&key)).await;
                }
            }
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |app, cx| {
                    if app.machine.desktop.generation != generation
                        || app.machine.inactive()
                        || app.workspace_view != WorkspaceView::Desktop
                    {
                        return;
                    }
                    app.machine.desktop.opening = false;
                    app.machine.desktop.pending_launch = None;
                    match result {
                        Ok(viewer) if app.runtime_service.machine_connected() => {
                            if viewer.mac_tailremote() {
                                app.runtime_trace(
                                    "remote-desktop",
                                    "macOS bundled TailRemote host ready",
                                );
                            }
                            if viewer.password_verified
                                && remember
                                && let Some(password) = password
                            {
                                app.save_desktop_password(&key, &password, cx);
                            }
                            let verified = viewer.launch().mode == DesktopMode::Managed
                                && app.machine.desktop.verified_origin.as_ref()
                                    == Some(&(viewer.launch().mode, viewer.address()));
                            app.machine.desktop.viewer = Some(viewer);
                            if verified {
                                app.mount_desktop(window, cx);
                            }
                        }
                        Ok(_) => app.machine.desktop.error = Some(DesktopState::Unavailable),
                        Err(error) => {
                            app.runtime_trace(
                                "remote-desktop",
                                &format!("open failed reason={error:?}"),
                            );
                            app.machine.desktop.error = Some(error);
                        }
                    }
                    app.invalidate_workspace(cx);
                });
            });
        })
        .detach();
    }

    fn mount_desktop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        {
            use raw_window_handle::HasWindowHandle;
            let window_id = gpui::Window::window_handle(window);
            let desktop = &mut self.machine.desktop;
            if desktop.view.is_some() || desktop.mounting {
                return;
            }
            if !self.runtime_service.machine_connected() {
                return;
            }
            let Some(viewer) = desktop.viewer.as_mut() else {
                return;
            };
            let origin = viewer.address();
            let mac_viewer = viewer.mac();
            let mac_tailremote = viewer.mac_tailremote();
            let mode = viewer.launch().mode;
            let launch = viewer.launch().launch_id.clone();
            let managed = mode == DesktopMode::Managed;
            let ticket = if managed {
                let Some(ticket) = viewer.take_ticket() else {
                    desktop.viewer = None;
                    desktop.error = Some(DesktopState::Unavailable);
                    self.invalidate_workspace(cx);
                    return;
                };
                Some(ticket)
            } else {
                None
            };
            let raw = match HasWindowHandle::window_handle(window) {
                Ok(handle) => handle.as_raw(),
                Err(_) => {
                    desktop.viewer = None;
                    desktop.error = Some(DesktopState::Unavailable);
                    self.invalidate_workspace(cx);
                    return;
                }
            };
            // Creating a WebView2 child pumps window messages. Do it from a
            // foreground task after the current GPUI update borrow is released
            // so nested messages/tasks cannot re-enter the App RefCell.
            let (tx, rx) = flume::unbounded::<ViewerEvent>();
            let generation = desktop.generation;
            desktop.mounting = true;
            let timer = cx.background_executor().clone();
            let handle = window_id;
            cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
                timer.timer(Duration::from_millis(1)).await;
                let wanted = handle
                    .update(cx, |_, _, cx| {
                        this.update(cx, |app, _| {
                            let session = &app.machine.desktop;
                            session.generation == generation
                                && session.viewer.is_some()
                                && app.workspace_view == WorkspaceView::Desktop
                                && app.runtime_service.machine_connected()
                        })
                        .unwrap_or(false)
                    })
                    .unwrap_or(false);
                if !wanted {
                    let _ = handle.update(cx, |_, _, cx| {
                        let _ = this.update(cx, |app, _| {
                            if app.machine.desktop.generation == generation {
                                app.machine.desktop.mounting = false;
                            }
                        });
                    });
                    return;
                }
                let owned = OwnedWindowHandle(raw);
                let windows_managed = managed && mac_viewer.is_none() && !mac_tailremote;
                let webview = if let Some(viewer) = mac_viewer {
                    mac::build(&owned, viewer, &launch, tx)
                } else {
                    build_desktop_webview(
                        &owned,
                        &origin,
                        mode,
                        &launch,
                        ticket,
                        windows_managed.then_some(tx),
                    )
                };
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        let session = &mut app.machine.desktop;
                        if session.generation != generation || session.viewer.is_none() {
                            return;
                        }
                        session.mounting = false;
                        if let Some(webview) = webview {
                            session.verified_origin = Some((mode, origin.clone()));
                            session.view =
                                Some(cx.new(|cx| gpui_wry::WebView::new(webview, window, cx)));

                            if managed && !mac_tailremote {
                                cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
                                    while let Ok(event) = rx.recv_async().await {
                                        let live = this.update(cx, |app, cx| {
                                            if app.machine.desktop.generation != generation
                                                || app.machine.desktop.viewer.as_ref().is_none_or(
                                                    |viewer| {
                                                        viewer.launch().launch_id != event.launch_id
                                                    },
                                                )
                                            {
                                                return false;
                                            }
                                            let had_frame = app.machine.desktop.control.frame;
                                            let was_authorized =
                                                app.machine.desktop.control.authorized;
                                            if let Err(reason) =
                                                app.machine.desktop.control.apply(event)
                                            {
                                                app.control_unconfirmed(reason, cx);
                                                return false;
                                            }
                                            let c = &app.machine.desktop.control;
                                            if windows_managed
                                                && (had_frame != c.frame
                                                    || was_authorized != c.authorized)
                                            {
                                                app.runtime_trace(
                                                    "remote-desktop",
                                                    &format!(
                                                        "windows viewer authorized={} frame={}",
                                                        c.authorized, c.frame
                                                    ),
                                                );
                                            }
                                            app.invalidate_workspace(cx);
                                            true
                                        });
                                        if !live.unwrap_or(false) {
                                            break;
                                        }
                                    }
                                })
                                .detach();
                            }
                            let timer = cx.background_executor().clone();
                            cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
                                loop {
                                    timer.timer(Duration::from_millis(100)).await;
                                    let alive = handle
                                        .update(cx, |_, window, cx| {
                                            this.update(cx, |app, cx| {
                                                if app.machine.desktop.generation != generation
                                                    || app.machine.desktop.view.is_none()
                                                {
                                                    return false;
                                                }
                                                app.sync_desktop_visibility(window, cx);
                                                true
                                            })
                                            .unwrap_or(false)
                                        })
                                        .unwrap_or(false);
                                    if !alive {
                                        break;
                                    }
                                }
                            })
                            .detach();
                        } else {
                            session.viewer = None;
                            session.error = Some(DesktopState::Unavailable);
                        }
                        app.invalidate_workspace(cx);
                    });
                });
            })
            .detach();
            self.invalidate_workspace(cx);
        }
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn control_unconfirmed(&mut self, reason: Option<DesktopState>, cx: &mut Context<Self>) {
        let session = &self.machine.desktop;
        let launch = session
            .viewer
            .as_ref()
            .map(|v| v.launch().launch_id.clone());
        let mac_failure = session.viewer.as_ref().and_then(|v| v.mac()).and(reason);
        self.runtime_trace(
            "remote-desktop",
            &format!(
                "viewer closed reason={:?} authorized={} frame={} pending={}",
                mac_failure,
                session.control.authorized,
                session.control.frame,
                session.control.pending.is_some()
            ),
        );
        self.close_remote_desktop(cx);
        self.machine.desktop.failed_launch = launch;
        self.machine.desktop.error = mac_failure;
        self.machine.desktop.notice = Some(Notice::ControlUnconfirmed);
        self.invalidate_workspace(cx);
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn change_desktop_control(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.machine.desktop.view.clone() else {
            return;
        };
        let Some((request, script)) = self.machine.desktop.control.change() else {
            return;
        };
        if view.read(cx).raw().evaluate_script(&script).is_err() {
            self.control_unconfirmed(None, cx);
            return;
        }
        let generation = self.machine.desktop.generation;
        let timer = cx.background_executor().clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            // Same response deadline as the controller RPC. If the WebView
            // stops running scripts altogether there can be no safe grant.
            timer.timer(Duration::from_secs(20)).await;
            let _ = this.update(cx, |app, cx| {
                if app.machine.desktop.generation == generation
                    && app.machine.desktop.control.pending.as_ref() == Some(&request)
                {
                    app.control_unconfirmed(None, cx)
                }
            });
        })
        .detach();
        self.invalidate_workspace(cx);
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn sync_desktop_visibility(&self, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.workspace_view == WorkspaceView::Desktop
            && !self.machine.inactive()
            && !self.machine.disconnected
            && !window.has_active_dialog(cx)
            && !window.has_active_sheet(cx)
            && !window
                .context_stack()
                .iter()
                .any(|v| v.contains("PopupMenu") || v.contains("Popover"));
        if let Some(view) = &self.machine.desktop.view {
            view.update(cx, |view, cx| {
                if visible != view.visible() {
                    if visible {
                        view.show()
                    } else {
                        if self.machine.desktop.viewer.as_ref().is_some_and(|v| {
                            v.launch().mode == DesktopMode::Managed && !v.mac_tailremote()
                        }) {
                            let _ = view.raw().evaluate_script("window.coduxViewer?.blur()");
                        }
                        view.hide();
                    }
                    cx.notify();
                }
                if visible {
                    let bounds = view.bounds();
                    if bounds.size.width > px(0.0) && bounds.size.height > px(0.0) {
                        let rect = wry::Rect {
                            size: wry::dpi::Size::Logical(wry::dpi::LogicalSize {
                                width: bounds.size.width.into(),
                                height: bounds.size.height.into(),
                            }),
                            position: wry::dpi::Position::Logical(wry::dpi::LogicalPosition::new(
                                bounds.origin.x.into(),
                                bounds.origin.y.into(),
                            )),
                        };
                        let _ = view.raw().set_bounds(rect);
                    }
                }
            });
        }
    }

    pub(super) fn remote_desktop_body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = self.machine_name();
        let mut bar = div()
            .flex()
            .flex_shrink_0()
            .w_full()
            .min_w_0()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            );
        if let Some(viewer) = self.machine.desktop.viewer.as_ref() {
            let c = &self.machine.desktop.control;
            let managed = viewer.launch().mode == DesktopMode::Managed;
            let label = if viewer.mac_tailremote() || !managed {
                "TailRemote".to_owned()
            } else if c.pending.is_some() {
                if c.controlling {
                    self.text("remote.desktop.releasing", "Releasing control…")
                } else {
                    self.text("remote.desktop.acquiring", "Requesting control…")
                }
            } else if c.ready {
                if c.view_only {
                    self.text(
                        "remote.desktop.macViewOnly",
                        "View only · Allow Accessibility on the Mac and reconnect to control it.",
                    )
                } else if c.controlling {
                    self.text("remote.desktop.controlling", "Controlling")
                } else {
                    self.text("remote.desktop.watching", "View only")
                }
            } else if c.frame {
                self.text("remote.desktop.inputWait", "Waiting for input channel…")
            } else if c.authorized && viewer.mac().is_none() {
                self.text(
                    "remote.desktop.windowsFrameWait",
                    "Waiting for video… Unlock Windows and check for an active display.",
                )
            } else if c.authorized {
                self.text("remote.desktop.frameWait", "Waiting for video…")
            } else {
                self.text("remote.desktop.managed", "LAN desktop control")
            };
            bar = bar.child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(cx.theme().muted_foreground)
                    .child(label),
            );
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            if self.machine.desktop.view.is_some() && c.awaiting_first_grant() {
                bar = bar.child(
                    Button::new("retry-desktop-viewer")
                        .small()
                        .label(self.text("remote.machine.retry", "Retry"))
                        .on_click(
                            cx.listener(|app, _, window, cx| app.retry_remote_desktop(window, cx)),
                        ),
                );
            }
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            if managed && self.machine.desktop.view.is_some() {
                if !viewer.mac_tailremote() && c.ready && !c.view_only && c.pending.is_none() {
                    bar = bar.child(
                        Button::new("change-desktop-control")
                            .small()
                            .label(if c.controlling {
                                self.text("remote.desktop.release", "Release control")
                            } else {
                                self.text("remote.desktop.acquire", "Take control")
                            })
                            .on_click(cx.listener(|app, _, _, cx| app.change_desktop_control(cx))),
                    );
                }
                bar = bar.child(
                    Button::new("disconnect-desktop")
                        .small()
                        .label(self.text("remote.desktop.disconnect", "Disconnect"))
                        .on_click(cx.listener(|app, _, window, cx| {
                            app.close_remote_desktop(cx);
                            app.root_focus_handle(cx).focus(window, cx);
                            app.invalidate_workspace(cx);
                        })),
                );
            }
        }
        let body = div()
            .flex_1()
            .flex_basis(px(0.0))
            .min_h_0()
            .min_w_0()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .text_sm()
            .bg(cx.theme().background)
            .child(
                bar.child(div().flex_1()).child(
                    Button::new("exit-desktop")
                        .small()
                        .label(self.text("remote.desktop.exit", "Exit viewer"))
                        .on_click(cx.listener(|app, _, window, cx| app.exit_desktop(window, cx))),
                ),
            );
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        if let Some(view) = self.machine.desktop.view.clone() {
            self.sync_desktop_visibility(window, cx);
            let target = view.downgrade();
            let listener = canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let target = target.clone();
                    window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Capture
                            && !bounds.contains(&event.position)
                        {
                            let _ = target.update(cx, |v, _| v.hide());
                        }
                    });
                },
            )
            .absolute()
            .size_full();
            return body
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .flex_basis(px(0.0))
                        .w_full()
                        .min_h_0()
                        .child(view)
                        .child(listener),
                )
                .into_any_element();
        }
        let mut prompt = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .max_w(px(490.))
            .p_4();
        if self.runtime_service.machine_identity().is_none() {
            prompt = prompt.child(self.text(
                "remote.desktop.local",
                "Remote control is unavailable on this computer. Switch to a paired computer.",
            ));
            return body
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .flex_basis(px(0.0))
                        .w_full()
                        .min_h_0()
                        .items_center()
                        .justify_center()
                        .child(prompt),
                )
                .into_any_element();
        } else if self.machine.desktop.opening {
            prompt = prompt
                .child(Spinner::new())
                .child(self.text("remote.desktop.opening", "Checking desktop access…"));
        } else if matches!(
            self.machine.desktop.error,
            Some(DesktopState::PasswordRequired | DesktopState::InvalidPassword)
        ) {
            let field = window.use_keyed_state(
                SharedString::from(format!(
                    "desktop-unlock-{}-{}",
                    cx.entity_id(),
                    self.machine.desktop.generation
                )),
                cx,
                |window, cx| InputState::new(window, cx).masked(true),
            );
            let remember = self.machine.desktop.remember_password;
            prompt = prompt
                .child(self.text("remote.desktop.password", "Desktop password"))
                .child(div().w(px(290.)).child(Input::new(&field).w_full()))
                .when(
                    self.machine.desktop.error == Some(DesktopState::InvalidPassword),
                    |prompt| {
                        prompt.child(self.text(
                            "remote.desktop.passwordWrong",
                            "Incorrect password. Try again.",
                        ))
                    },
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Switch::new("desktop-remember").checked(remember).on_click(
                            cx.listener(move |app, _, _, cx| {
                                app.machine.desktop.remember_password = !remember;
                                app.invalidate_workspace(cx);
                            }),
                        ))
                        .child(self.text(
                            "remote.desktop.rememberPassword",
                            "Remember password on this device",
                        )),
                )
                .child(
                    Button::new("desktop-unlock")
                        .primary()
                        .label(self.text("remote.desktop.connect", "Open viewer"))
                        .on_click(cx.listener(move |app, _, window, cx| {
                            let password = field.read(cx).value().to_string();
                            if !password.is_empty() {
                                field.update(cx, |s, cx| s.set_value("", window, cx));
                                app.open_desktop_with_password(Some(password), window, cx);
                            }
                        })),
                );
        } else if let Some(viewer) = self.machine.desktop.viewer.as_ref() {
            let confirm = if viewer.mac_tailremote() {
                self.text(
                    "remote.desktop.tailConfirm",
                    "Verify the Mac’s LAN address. The bundled TailRemote viewer uses HTTP for setup on a trusted LAN.",
                )
            } else if viewer.launch().mode == DesktopMode::Managed {
                self.text(
                    "remote.desktop.confirmManaged",
                    "Verify the LAN address belongs to the selected computer. Opening it gives you keyboard and mouse control.",
                )
            } else {
                self.text(
                    "remote.desktop.confirm",
                    "Verify this LAN address on the selected computer before opening its desktop.",
                )
            };
            prompt = prompt
                .child(confirm)
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(viewer.address()),
                )
                .child(
                    Button::new("desktop-confirm")
                        .primary()
                        .label(self.text("remote.desktop.connect", "Open viewer"))
                        .on_click(cx.listener(|app, _, window, cx| app.mount_desktop(window, cx))),
                );
        } else {
            let message = if self.machine.desktop.error.is_none() {
                match self.machine.desktop.notice {
                    Some(Notice::ControlUnconfirmed) => self.text(
                        "remote.desktop.controlUnconfirmed",
                        "Control state unconfirmed. Viewer closed.",
                    ),
                    Some(Notice::CloseUnconfirmed) => self.text(
                        "remote.desktop.closeUnconfirmed",
                        "Viewer closed. Host closure unconfirmed.",
                    ),
                    Some(Notice::External) => {
                        self.text("remote.desktop.externalExit", "Viewer closed.")
                    }
                    Some(Notice::Closed) => {
                        self.text("remote.desktop.closed", "Desktop session closed")
                    }
                    None => self.text("remote.desktop.closing", "Confirming session closure…"),
                }
            } else {
                match self.machine.desktop.error {
                    Some(DesktopState::ScreenPermission) => self.text(
                        "remote.desktop.macScreenRequired",
                        "On the remote Mac, allow Screen Recording in Codux Settings → Remote. Follow the macOS prompt and reconnect.",
                    ),
                    Some(DesktopState::MacNetwork) => self.text(
                        "remote.desktop.macNetwork",
                        "Check the Mac’s LAN address, local network permission and UDP connectivity.",
                    ),
                    Some(DesktopState::MacCapture) => self.text(
                        "remote.desktop.macCapture",
                        "The Mac could not capture or encode video. Check its display and Screen Recording permission.",
                    ),
                    Some(DesktopState::MacDecode) => self.text(
                        "remote.desktop.macDecode",
                        "This device could not decode the Mac’s H.264 video. Check the system WebView.",
                    ),
                    Some(DesktopState::Unsupported) => self.text(
                        "remote.desktop.unsupported",
                        "This version or platform does not support the embedded viewer.",
                    ),
                    Some(DesktopState::Disabled) => self.text(
                        "remote.desktop.disabled",
                        "Enable desktop access in Remote settings on this host.",
                    ),
                    Some(DesktopState::Unauthorized) => self.text(
                        "remote.desktop.unauthorized",
                        "Check desktop permission for this device on the host.",
                    ),
                    Some(DesktopState::NotInstalled) => self.text(
                        "remote.desktop.notInstalled",
                        "The desktop component is missing. Reinstall the latest Codux on the host.",
                    ),
                    Some(DesktopState::InvalidPackage) => self.text(
                        "remote.desktop.invalidPackage",
                        "The desktop component failed verification. Reinstall Codux on the host.",
                    ),
                    Some(DesktopState::RouteUnavailable) => self.text(
                        "remote.desktop.routeUnavailable",
                        "Check that the host’s LAN address and port 17583 are reachable.",
                    ),
                    Some(DesktopState::BindFailed) => self.text(
                        "remote.desktop.bindFailed",
                        "The LAN desktop component could not listen on the host. Check port 17583.",
                    ),
                    Some(DesktopState::NotConfigured) => self.text(
                        "remote.desktop.notConfigured",
                        "Check the LAN address of the host.",
                    ),
                    _ => self.text(
                        "remote.desktop.unavailable",
                        "Could not open the desktop. Check the host, LAN connection and system WebView.",
                    ),
                }
            };
            prompt = prompt.child(message);
            if self.machine.desktop.closing.is_none() {
                prompt = prompt.child(
                    Button::new("desktop-retry")
                        .primary()
                        .label(self.text("remote.machine.retry", "Retry"))
                        .on_click(
                            cx.listener(|app, _, window, cx| app.open_remote_desktop(window, cx)),
                        ),
                );
            }
        }
        body.child(
            div()
                .flex()
                .flex_1()
                .flex_basis(px(0.0))
                .w_full()
                .min_h_0()
                .items_center()
                .justify_center()
                .child(prompt),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_password_is_scoped_to_the_host_and_pairing() {
        let key = desktop_password_key("host", "device");
        assert_eq!(key, desktop_password_key("host", "device"));
        assert_ne!(key, desktop_password_key("other", "device"));
        assert_ne!(key, desktop_password_key("host", "other"));
    }
    #[test]
    fn viewer_only_follows_the_verified_origin() {
        let origin = "https://pc.example";
        assert!(allowed_navigation(
            origin,
            "https://PC.example:443/display/0"
        ));
        for url in [
            "http://pc.example",
            "https://pc.example:8443",
            "https://pc.example.other",
            "https://pc.example@other",
            "https://name@pc.example",
            "file:///home",
            "data:text/plain,hi",
            "blob:https://pc.example/abc",
            "javascript:alert(1)",
        ] {
            assert!(!allowed_navigation(origin, url));
        }
        let lan = "http://192.168.1.20:17583";
        assert!(allowed_navigation(
            lan,
            "http://192.168.1.20:17583/codux/target/display/one"
        ));
        assert!(!allowed_navigation(lan, "https://192.168.1.20:17583/"));
        assert!(!allowed_navigation(lan, "http://192.168.1.21:17583/"));
    }
}
