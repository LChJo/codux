use super::*;
use codux_runtime::remote::{DesktopChange, DesktopMode, RemoteDeviceSummary};

#[cfg(target_os = "macos")]
use codux_runtime::remote::mac_desktop::{self, tailremote};

// Probe the actual capture process. Its privacy grant may differ from the
// main application’s, and can change while System Settings is in front.
#[cfg(target_os = "macos")]
#[derive(Default)]
struct MacPermissionCheck {
    busy: bool,
    refresh_pending: bool,
    result: Option<tailremote::Permissions>,
}

#[cfg(target_os = "macos")]
impl MacPermissionCheck {
    fn refresh(&mut self, request: Option<bool>, cx: &mut Context<Self>) {
        if self.busy {
            self.refresh_pending = true;
            return;
        }
        self.busy = true;
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                tailremote::permissions(request)
            })
            .await
            .ok()
            .flatten();
            let _ = this.update(cx, |check, cx| {
                check.busy = false;
                check.result = result;
                if std::mem::take(&mut check.refresh_pending) {
                    check.refresh(None, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl CoduxApp {
    fn edit_desktop_access(&mut self, change: DesktopChange, cx: &mut Context<Self>) {
        let service = self.runtime_service.clone();
        self.desktop_settings_task(move || service.update_desktop_settings(change), cx);
    }
    fn desktop_settings_task(
        &mut self,
        operation: impl FnOnce() -> Result<RemoteSummary, String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(operation).await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(Ok(remote)) => {
                        app.state.remote = remote;
                        app.status_message =
                            app.text("remote.desktop.saved", "Desktop settings saved");
                    }
                    Ok(Err(error)) => app.status_message = error,
                    Err(_) => {
                        app.status_message = app.text(
                            "remote.desktop.closeUnconfirmed",
                            "Viewer closed. Host closure unconfirmed.",
                        )
                    }
                }
                app.invalidate_remote_panel(cx);
            });
        })
        .detach();
    }
}

pub(super) fn permission_toggle(
    device: &RemoteDeviceSummary,
    language: &str,
    cx: &mut Context<CoduxApp>,
) -> AnyElement {
    let allowed = device.allow_desktop;
    let id = device.id.clone();
    let mut row = div().flex().items_center().gap_2().text_xs();
    if device.active_desktops > 0 {
        let target = id.clone();
        row = row.child(settings_small_button_state(
            format!("desktop-disconnect-{id}"),
            format!(
                "{} ({})",
                settings_text(language, "remote.desktop.disconnect", "Disconnect"),
                device.active_desktops
            ),
            false,
            false,
            cx,
            move |app, _, _, cx| {
                let service = app.runtime_service.clone();
                let device = target.clone();
                app.desktop_settings_task(move || service.disconnect_desktops(&device), cx);
            },
        ));
    }
    row.child(settings_text(language, "titlebar.desktop", "Desktop"))
        .child(settings_toggle(
            format!("device-desktop-{id}"),
            allowed,
            cx,
            move |app, _, cx| {
                app.edit_desktop_access(
                    DesktopChange::Device {
                        device_id: id.clone(),
                        allowed: !allowed,
                    },
                    cx,
                );
            },
        ))
        .into_any_element()
}

pub(super) fn desktop_settings_card(
    remote: &RemoteSummary,
    language: &str,
    window: &mut Window,
    cx: &mut Context<CoduxApp>,
) -> AnyElement {
    let mut rows = vec![
        settings_row(
            settings_text(language, "remote.desktop.enable", "Allow desktop control"),
            None,
            settings_toggle(
                "desktop-enabled",
                remote.desktop.enabled,
                cx,
                |app, _, cx| {
                    app.edit_desktop_access(
                        DesktopChange::Enabled(!app.state.remote.desktop.enabled),
                        cx,
                    )
                },
            ),
        )
        .into_any_element(),
    ];
    let placeholder = if remote.desktop_password_set {
        settings_text(
            language,
            "remote.desktop.passwordSet",
            "Password set · enter a new password",
        )
    } else {
        settings_text(
            language,
            "remote.desktop.passwordOptional",
            "Desktop password (optional)",
        )
    };
    let field = window.use_keyed_state(
        SharedString::from(format!("desktop-password-{}", remote.desktop_password_set)),
        cx,
        |window, cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(placeholder)
        },
    );
    let mut editor = div()
        .flex()
        .w_full()
        .items_center()
        .gap_2()
        .child(div().min_w_0().flex_1().child(Input::new(&field).w_full()))
        .child(settings_small_button(
            "desktop-save-password",
            settings_text(language, "remote.desktop.savePassword", "Set password"),
            cx,
            move |app, _, window, cx| {
                let password = field.read(cx).value().to_string();
                if !password.is_empty() {
                    field.update(cx, |s, cx| s.set_value("", window, cx));
                    app.edit_desktop_access(DesktopChange::Password(Some(password)), cx);
                }
            },
        ));
    if remote.desktop_password_set {
        editor = editor.child(settings_small_button(
            "desktop-clear-password",
            settings_text(language, "remote.desktop.clearPassword", "Remove password"),
            cx,
            |app, _, _, cx| app.edit_desktop_access(DesktopChange::Password(None), cx),
        ));
    }
    rows.push(div().flex().flex_col().gap_2().child(editor).child(
        div().text_xs().text_color(cx.theme().muted_foreground).child(settings_text(
            language, "remote.desktop.passwordHelp",
            "Paired devices still need permission. Changing the password disconnects desktop sessions.",
        )),
    ).into_any_element());
    #[cfg(target_os = "macos")]
    if remote.desktop.mode == DesktopMode::Managed {
        let probe = tailremote::installed().then(|| {
            window.use_keyed_state("mac-desktop-permissions", cx, |window, cx| {
                let mut check = MacPermissionCheck::default();
                cx.observe_window_activation(
                    window,
                    |check: &mut MacPermissionCheck, window, cx| {
                        if window.is_window_active() {
                            check.refresh(None, cx);
                        }
                    },
                )
                .detach();
                check.refresh(None, cx);
                check
            })
        });
        if let Some(probe) = &probe {
            let state = probe.read(cx);
            let status = if state.busy {
                settings_text(
                    language,
                    "remote.desktop.tailChecking",
                    "Checking permissions…",
                )
            } else if state.result.is_none() {
                settings_text(
                    language,
                    "remote.desktop.invalidPackage",
                    "The desktop component failed verification. Reinstall Codux on the host.",
                )
            } else if remote.device_list.iter().any(|d| d.active_desktops > 0) {
                settings_text(
                    language,
                    "remote.desktop.tailRunning",
                    "Desktop session active",
                )
            } else {
                settings_text(language, "remote.desktop.tailIdle", "Starts on demand")
            };
            let probe = probe.clone();
            rows.push(
                settings_row(
                    "TailRemote",
                    Some(status),
                    settings_small_button_state(
                        "desktop-refresh-permissions",
                        settings_text(language, "remote.desktop.tailRefresh", "Check permissions"),
                        false,
                        state.busy,
                        cx,
                        move |_, _, _, cx| {
                            probe.update(cx, |check, cx| check.refresh(None, cx));
                        },
                    ),
                )
                .into_any_element(),
            );
        }
        for (input, key, title) in [
            (false, "remote.desktop.macScreen", "Screen Recording"),
            (true, "remote.desktop.macInput", "Accessibility"),
        ] {
            let probe = probe.clone();
            let busy = probe.as_ref().is_some_and(|p| p.read(cx).busy);
            let granted = if let Some(probe) = &probe {
                probe
                    .read(cx)
                    .result
                    .is_some_and(|p| if input { p.control } else { p.screen })
            } else {
                mac_desktop::permission_granted(input)
            };
            let action = if granted {
                settings_text(language, "remote.desktop.macAllowed", "Allowed")
            } else if busy {
                "…".to_owned()
            } else {
                settings_text(language, "remote.desktop.macAllow", "Allow…")
            };
            let description = (!input && !granted && !busy).then(|| {
                settings_text(
                    language,
                    "remote.desktop.macScreenRefresh",
                    "Allow the app named by macOS, then return here to check access again.",
                )
            });
            let button = settings_small_button_state(
                key,
                action,
                false,
                granted || busy,
                cx,
                move |app, _, _, cx| {
                    if let Some(probe) = &probe {
                        probe.update(cx, |check, cx| check.refresh(Some(input), cx));
                    } else {
                        mac_desktop::request_permission(input);
                        app.invalidate_remote_panel(cx);
                    }
                },
            );
            rows.push(
                settings_row(settings_text(language, key, title), description, button)
                    .into_any_element(),
            );
        }
    }
    if !remote.desktop_provider_installed {
        rows.push(
            div()
                .w_full()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(settings_text(
                    language,
                    "remote.desktop.notInstalled",
                    "The desktop component is missing. Reinstall the latest Codux on the host.",
                ))
                .into_any_element(),
        );
    }
    #[cfg(target_os = "macos")]
    let bundled = tailremote::installed();
    #[cfg(not(target_os = "macos"))]
    let bundled = false;
    settings_card(
        Some(settings_text(
            language,
            "remote.desktop.managed",
            "LAN desktop control",
        )),
        Some(if bundled {
            settings_text(
                language,
                "remote.desktop.tailHelp",
                "Codux starts the bundled TailRemote for authorized sessions and stops it on disconnect. Use a trusted LAN. Allow Accessibility for keyboard and mouse control.",
            )
        } else if cfg!(target_os = "macos") {
            settings_text(
                language,
                "remote.desktop.macHelp",
                "Allow Screen Recording to share the Mac’s main display on the LAN. Allow Accessibility for keyboard and mouse control. Restart Codux after granting permissions.",
            )
        } else {
            settings_text(
                language,
                "remote.desktop.managedHelp",
                "Works only on the same local network. Paired and authorized devices can control this signed-in Windows desktop.",
            )
        }),
        rows,
        cx,
    )
    .into_any_element()
}
