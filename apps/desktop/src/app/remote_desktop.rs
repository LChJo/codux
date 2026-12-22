//! Dedicated viewer. Only the authenticated host chooses the TailRemote origin.
//! External viewers expose no Codux IPC, document observer or clipboard bridge.
use super::*;
use codux_runtime::{
    remote::{DesktopMode, DesktopState},
    runtime_state::DesktopViewer,
};
mod control;
#[cfg(all(test, windows, feature = "smoke-loopback"))]
mod fixture;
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
    pending_launch: Option<String>,
    viewer: Option<DesktopViewer>,
    verified_origin: Option<(DesktopMode, String)>,
    control: Controls,
    closing: Option<String>,
    notice: Option<Notice>,
    error: Option<DesktopState>,
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    view: Option<gpui::Entity<gpui_wry::WebView>>,
}

#[cfg(any(test, target_os = "windows", target_os = "macos"))]
fn allowed_navigation(origin: &str, address: &str) -> bool {
    url::Url::parse(address).is_ok_and(|url| {
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.origin().ascii_serialization() == origin
    })
}

impl CoduxApp {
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
        session.pending_launch = None;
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
                if managed {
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
        if self.machine.desktop.viewer.is_some()
            || self.machine.desktop.opening
            || self.runtime_service.machine_identity().is_none()
        {
            return;
        }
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
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.open_machine_desktop_for(launch)
            })
            .await
            .unwrap_or(Err(DesktopState::Unavailable));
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
                            let verified = app.machine.desktop.verified_origin.as_ref()
                                == Some(&(viewer.launch().mode, viewer.launch().origin.clone()));
                            app.machine.desktop.viewer = Some(viewer);
                            if verified {
                                app.mount_desktop(window, cx);
                            }
                        }
                        Ok(_) => app.machine.desktop.error = Some(DesktopState::Unavailable),
                        Err(error) => app.machine.desktop.error = Some(error),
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
            let window_id = gpui::Window::window_handle(window);
            use raw_window_handle::HasWindowHandle;
            let desktop = &mut self.machine.desktop;
            let Some(viewer) = desktop.viewer.as_mut() else {
                return;
            };
            if desktop.view.is_some() || !self.runtime_service.machine_connected() {
                return;
            }
            let origin = viewer.launch().origin.clone();
            let mode = viewer.launch().mode;
            let launch = viewer.launch().launch_id.clone();
            let managed = mode == DesktopMode::Managed;
            let pinned = origin.clone();
            let allowed_id = launch.clone();
            let (tx, rx) = flume::unbounded::<ViewerEvent>();
            let handle = window.window_handle();
            let webview = handle.ok().and_then(|handle| {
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
                    let ticket = viewer.take_ticket()?;
                    let mut auth = HeaderValue::from_str(&format!("Bearer {ticket}")).ok()?;
                    auth.set_sensitive(true);
                    let mut headers = HeaderMap::new();
                    headers.insert(AUTHORIZATION, auth);
                    let root = format!("{origin}/codux/{launch}/");
                    let expected = origin.clone();
                    let id = launch.clone();
                    builder = builder
                        .with_url_and_headers(root, headers)
                        .with_ipc_handler(move |request| {
                            if !control::managed_navigation(
                                &expected,
                                &id,
                                &request.uri().to_string(),
                            ) {
                                return;
                            }
                            if let Ok(event) = serde_json::from_str::<ViewerEvent>(request.body())
                                && event.launch_id == id
                            {
                                let _ = tx.send(event);
                            }
                        });
                } else {
                    builder = builder.with_url(&origin);
                }
                #[cfg(all(test, windows, feature = "smoke-loopback"))]
                if managed
                    && origin == fixture::ORIGIN
                    && std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").is_some()
                {
                    builder = fixture::builder(builder);
                }
                builder.build_as_child(&handle).ok()
            });
            if let Some(webview) = webview {
                desktop.verified_origin = Some((mode, origin));
                desktop.view = Some(cx.new(|cx| gpui_wry::WebView::new(webview, window, cx)));
                let generation = desktop.generation;
                if managed {
                    cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
                        while let Ok(event) = rx.recv_async().await {
                            let live = this.update(cx, |app, cx| {
                                if app.machine.desktop.generation != generation
                                    || app.machine.desktop.viewer.as_ref().is_none_or(|viewer| {
                                        viewer.launch().launch_id != event.launch_id
                                    })
                                {
                                    return false;
                                }
                                if app.machine.desktop.control.apply(event).is_err() {
                                    app.control_unconfirmed(cx);
                                    return false;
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
                let handle = window_id;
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
                desktop.viewer = None;
                desktop.error = Some(DesktopState::Unavailable);
            }
            self.invalidate_workspace(cx);
        }
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn control_unconfirmed(&mut self, cx: &mut Context<Self>) {
        self.close_remote_desktop(cx);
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
            self.control_unconfirmed(cx);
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
                    app.control_unconfirmed(cx)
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
                        if self
                            .machine
                            .desktop
                            .viewer
                            .as_ref()
                            .is_some_and(|v| v.launch().mode == DesktopMode::Managed)
                        {
                            let _ = view.raw().evaluate_script("window.coduxViewer?.blur()");
                        }
                        view.hide();
                    }
                    cx.notify();
                }
            });
        }
    }

    pub(super) fn remote_desktop_body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let remote = self.runtime_service.machine_identity().is_some();
        let title = self.machine_name();
        let mut bar = div()
            .flex()
            .flex_shrink_0()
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
            let label = if !managed {
                self.text(
                    "remote.desktop.external",
                    "TailRemote · Independent service",
                )
            } else if c.pending.is_some() {
                if c.controlling {
                    self.text("remote.desktop.releasing", "Releasing control…")
                } else {
                    self.text("remote.desktop.acquiring", "Requesting control…")
                }
            } else if c.ready {
                if c.controlling {
                    self.text("remote.desktop.controlling", "Controlling")
                } else {
                    self.text("remote.desktop.watching", "View only")
                }
            } else if c.frame {
                self.text("remote.desktop.inputWait", "Waiting for input channel…")
            } else if c.authorized {
                self.text("remote.desktop.frameWait", "Waiting for video…")
            } else {
                self.text("remote.desktop.managed", "TailRemote · Managed")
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
                if c.ready && c.pending.is_none() {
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
            .min_h_0()
            .min_w_0()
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
        if !remote {
            prompt = prompt
                .child(self.text(
                    "remote.desktop.local",
                    "Choose a paired computer under Codux to view its desktop.",
                ))
                .child(
                    Button::new("desktop-settings")
                        .primary()
                        .label(self.text("remote.machine.settings", "Remote settings"))
                        .on_click(cx.listener(|app, _, window, cx| {
                            app.open_remote_settings_window(window, cx)
                        })),
                );
        } else if self.machine.desktop.opening {
            prompt = prompt
                .child(Spinner::new())
                .child(self.text("remote.desktop.opening", "Checking desktop access…"));
        } else if let Some(viewer) = self.machine.desktop.viewer.as_ref() {
            let confirm = if viewer.launch().mode == DesktopMode::Managed {
                self.text("remote.desktop.confirmManaged","Verify the managed address on the host before opening its desktop. You will have keyboard and mouse control.")
            } else {
                self.text("remote.desktop.confirm","Check this address against TailRemote on the selected computer. Exiting the viewer leaves the independent service running.")
            };
            prompt = prompt
                .child(confirm)
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(viewer.launch().origin.clone()),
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
                    Some(Notice::External) => self.text(
                        "remote.desktop.externalExit",
                        "Viewer closed. The independent service is still running.",
                    ),
                    Some(Notice::Closed) => {
                        self.text("remote.desktop.closed", "Desktop session closed")
                    }
                    None => self.text("remote.desktop.closing", "Confirming session closure…"),
                }
            } else {
                match self.machine.desktop.error {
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
                        "Install the managed TailRemote package next to Codux on this host.",
                    ),
                    Some(DesktopState::InvalidPackage) => self.text(
                        "remote.desktop.invalidPackage",
                        "The managed package failed verification. Reinstall it on the host.",
                    ),
                    Some(DesktopState::RouteUnavailable) => self.text(
                        "remote.desktop.routeUnavailable",
                        "Check the host’s private Tailscale address and Serve mapping from HTTPS 8443 to 127.0.0.1:17583.",
                    ),
                    Some(DesktopState::BindFailed) => self.text(
                        "remote.desktop.bindFailed",
                        "TailRemote could not listen on the host. Check port 17583.",
                    ),
                    Some(DesktopState::NotConfigured) => self.text(
                        "remote.desktop.notConfigured",
                        "Set the TailRemote HTTPS address on the host.",
                    ),
                    _ => self.text(
                        "remote.desktop.unavailable",
                        "Could not open the desktop. Check the host, connection and system WebView.",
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
    fn viewer_only_follows_the_verified_https_origin() {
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
    }
}
