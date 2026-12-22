use super::*;
use codux_runtime::remote::{DesktopChange, DesktopMode, RemoteDeviceSummary};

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
    let managed = remote.desktop.mode == DesktopMode::Managed;
    let origin = remote.desktop.origin.clone();
    let field = window.use_keyed_state(
        SharedString::from(format!("desktop-origin-{managed}-{origin}")),
        cx,
        |window, cx| {
            InputState::new(window, cx)
                .default_value(origin)
                .placeholder(if managed {
                    "https://pc.example.ts.net:8443"
                } else {
                    "https://pc.example.ts.net:7443"
                })
        },
    );
    let editor = div()
        .w_full()
        .flex()
        .gap_2()
        .items_center()
        .child(div().flex_1().min_w_0().child(Input::new(&field).w_full()))
        .child(settings_small_button_state(
            "desktop-save-origin",
            settings_text(language, "remote.desktop.save", "Save address"),
            false,
            false,
            cx,
            move |app, _, _, cx| {
                let input = field.read(cx).value().to_string();
                app.edit_desktop_access(DesktopChange::Origin(input), cx);
            },
        ))
        .into_any_element();
    let mut rows = Vec::new();
    if cfg!(windows) || managed {
        rows.push(settings_row(settings_text(language,"remote.desktop.managed","TailRemote · Managed"),
            Some(settings_text(language,"remote.desktop.modeHelp","Changing provider clears the address and resets desktop access for all paired devices.")),
            settings_toggle("desktop-managed",managed,cx,move |app,_,cx|{
                app.edit_desktop_access(DesktopChange::Mode(if managed{DesktopMode::External}else{DesktopMode::Managed}),cx)
            })).into_any_element());
    }
    rows.push(
        settings_row(
            settings_text(language, "remote.desktop.enable", "Allow desktop access"),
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
    );
    rows.push(editor);
    if managed && !remote.desktop_provider_installed {
        rows.push(
            div()
                .w_full()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(settings_text(
                    language,
                    "remote.desktop.notInstalled",
                    "Install the managed TailRemote package next to Codux on this host.",
                ))
                .into_any_element(),
        );
    }
    settings_card(
        Some(if managed{settings_text(language,"remote.desktop.managed","TailRemote · Managed")}else{
            settings_text(language,"remote.desktop.external","TailRemote · Independent service")}),
        Some(if managed{
            settings_text(language,"remote.desktop.managedHelp","Requires the Codux TailRemote package and a private Tailscale HTTPS address on port 8443. Grants apply only to this signed-in Windows session.")
        }else{
            settings_text(language,"remote.desktop.help","Paste the HTTPS address from tailremote url on this computer. Grant desktop access to each paired controller below. TailRemote manages its own sign-in and sessions.")
        }),rows,cx,
    ).into_any_element()
}
