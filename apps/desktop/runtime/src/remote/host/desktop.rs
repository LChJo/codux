use super::*;
use crate::remote::{DesktopChange, desktop_origin};
use codux_protocol::desktop::*;

impl RemoteHostRuntime {
    pub(crate) fn desktop_provider_installed() -> bool {
        cfg!(target_os = "macos") || managed::provider().is_some()
    }

    /// Open the managed LAN provider for the local user's own desktop view.
    /// Local consent is the explicit Desktop tab action; paired-device grants
    /// remain separate in the Remote settings pane.
    pub fn open_local_desktop(&self, launch_id: uuid::Uuid) -> Result<DesktopLaunch, DesktopState> {
        let mut registry = self.managed_desktop.lock().unwrap();
        if registry.mac() {
            return Err(DesktopState::Unsupported);
        }
        if !registry.installed() {
            return Err(if cfg!(windows) {
                DesktopState::NotInstalled
            } else {
                DesktopState::Unsupported
            });
        }
        let summary = self.snapshot();
        let mut launch = DesktopLaunch {
            host_id: summary.host_id,
            runtime_instance_id: self.runtime_instance_id.clone(),
            launch_id: launch_id.to_string(),
            origin: summary.desktop.origin,
            mode: DesktopMode::Managed,
            ticket: None,
        };
        registry
            .open_local(&mut launch)
            .map_err(|code| match code {
                INVALID_PACKAGE => DesktopState::InvalidPackage,
                ROUTE_UNAVAILABLE => DesktopState::RouteUnavailable,
                BIND_FAILED => DesktopState::BindFailed,
                _ => DesktopState::Unavailable,
            })?;
        if desktop_origin(&launch.origin).is_err() {
            registry.close_local(&launch.launch_id);
            self.publish_desktop_counts(&registry);
            return Err(DesktopState::Unauthorized);
        }
        Ok(launch)
    }

    pub fn close_local_desktop(&self, launch_id: &str) -> bool {
        let mut registry = self.managed_desktop.lock().unwrap();
        let closed = registry.close_local(launch_id);
        self.publish_desktop_counts(&registry);
        closed
    }

    pub fn change_desktop(&self, change: DesktopChange) -> Result<RemoteSummary, String> {
        let mut registry = self.managed_desktop.lock().unwrap();
        let previous = self.service().summary();
        let password_changed = matches!(&change, DesktopChange::Password(_));
        self.service().change_desktop(change)?;
        let current = self.reload_snapshot_from_settings();
        let desktop_changed = password_changed || current.desktop != previous.desktop;
        for device in &previous.device_list {
            if previous.desktop_access(&device.id) == DesktopState::Ready
                && (current.desktop_access(&device.id) != DesktopState::Ready || desktop_changed)
            {
                let sessions = registry.sessions(&device.id);
                registry.retire(&device.id, None);
                if previous.desktop.mode == DesktopMode::Managed {
                    for (launch, route) in sessions {
                        self.send_on_route(Some(route),DESKTOP_REVOKED,Some(&device.id),None,None,json!({
                            "hostId":previous.host_id,"runtimeInstanceId":self.runtime_instance_id,
                            "launchId":launch,"mode":"managed","reason":"authorizationChanged",
                        }));
                    }
                } else {
                    self.send(
                        DESKTOP_REVOKED,
                        Some(&device.id),
                        None,
                        json!({
                            "hostId":previous.host_id,"runtimeInstanceId":self.runtime_instance_id,
                            "mode":previous.desktop.mode,"reason":"authorizationChanged",
                        }),
                    );
                }
            }
        }
        if desktop_changed || !current.enabled {
            registry.stop_all()
        }
        self.publish_desktop_counts(&registry);
        Ok(self.snapshot())
    }

    pub(super) fn poll_desktop_provider(&self) {
        // UI event draining must never wait for a launch or a closing offer.
        let Ok(mut registry) = self.managed_desktop.try_lock() else {
            return;
        };
        let lost = registry.take_lost();
        if lost.is_empty() {
            return;
        }
        self.publish_desktop_counts(&registry);
        drop(registry);
        let summary = self.snapshot();
        for (device, id, route) in lost {
            self.send_on_route(
                Some(route),
                DESKTOP_REVOKED,
                Some(&device),
                None,
                None,
                json!({
                    "hostId":summary.host_id,"runtimeInstanceId":self.runtime_instance_id,
                    "launchId":id,"mode":"managed","reason":"providerExited",
                }),
            );
        }
    }

    #[cfg(all(test, windows, feature = "smoke-loopback"))]
    pub(crate) fn crash_desktop_fixture(&self) {
        assert!(self.smoke_loopback);
        self.managed_desktop.lock().unwrap().crash_fixture();
    }

    pub(super) fn publish_desktop_counts(&self, registry: &managed::Registry) {
        if let Ok(mut status) = self.snapshot.lock() {
            let mut changed = false;
            for d in &mut status.device_list {
                let count = registry.count(&d.id);
                changed |= d.active_desktops != count;
                d.active_desktops = count;
            }
            if changed {
                self.push_event(RemoteHostEvent::Summary(Box::new(status.clone())));
            }
        }
    }

    pub(crate) fn disconnect_desktops(&self, device: &str) -> RemoteSummary {
        let mut registry = self.managed_desktop.lock().unwrap();
        let records = registry.sessions(device);
        registry.retire(device, None);
        self.publish_desktop_counts(&registry);
        let summary = self.snapshot();
        for (id, route) in records {
            self.send_on_route(
                Some(route),
                DESKTOP_REVOKED,
                Some(device),
                None,
                None,
                json!({
                    "hostId":summary.host_id,"runtimeInstanceId":self.runtime_instance_id,
                    "launchId":id,"mode":"managed","reason":"hostDisconnect",
                }),
            );
        }
        summary
    }

    #[cfg(all(test, feature = "smoke-loopback", windows))]
    pub fn desktop_count(&self, device: &str) -> usize {
        self.managed_desktop.lock().unwrap().count(device)
    }

    #[cfg(all(windows, feature = "smoke-loopback"))]
    pub fn use_mac_media_fixture(&self) {
        assert!(self.smoke_loopback);
        let root = self.support_dir.parent().unwrap();
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("codux-machine-smoke-")
        );
        self.managed_desktop.lock().unwrap().mac_fixture = Some(root.join("media"));
    }

    #[cfg(all(windows, feature = "smoke-loopback"))]
    pub fn use_media_fixture(&self) {
        assert!(self.smoke_loopback);
        let root = std::path::PathBuf::from(std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").unwrap());
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("codux-machine-smoke-")
        );
        assert_eq!(self.support_dir, root.join("host"));
        self.managed_desktop.lock().unwrap().fixture =
            Some(root.join("media/codux-managed-host-test.exe"));
    }

    #[cfg(all(test, feature = "smoke-loopback", windows))]
    pub(crate) fn use_fixture_desktop(&self, path: std::path::PathBuf) {
        assert!(self.smoke_loopback);
        self.managed_desktop.lock().unwrap().fixture = Some(path)
    }

    #[cfg(all(test, feature = "smoke-loopback", target_os = "macos"))]
    pub(crate) fn use_tailremote_fixture(&self, path: std::path::PathBuf) {
        assert!(self.smoke_loopback);
        self.managed_desktop.lock().unwrap().tailremote_fixture = Some(path);
    }

    pub(super) fn handle_desktop(&self, envelope: &RemoteEnvelope) {
        // Only the transport creates a connection key. Recheck it after any
        // wait for a previous launch/close or a change to desktop permissions.
        let Some(device) = envelope.device_id.as_deref().filter(|d| !d.is_empty()) else {
            return;
        };
        let Some(route) = envelope.route else {
            return self.send_error(envelope, "Authenticated connection required");
        };
        let mut registry = self.managed_desktop.lock().unwrap();
        if !self.route_active(envelope) {
            return;
        }
        let mut settings = remote_settings_from_raw(&self.service().raw_settings());
        let password = settings.desktop_password.take();
        let summary = crate::remote::summary::remote_summary_from_settings(settings);
        if envelope.payload["hostId"] != summary.host_id
            || envelope.payload["runtimeInstanceId"] != self.runtime_instance_id
        {
            return self.send_error(envelope, "Desktop target changed");
        }
        let mode = summary.desktop.mode;
        let mut state = summary.desktop_access(device);
        if mode == DesktopMode::Managed && state == DesktopState::Ready && !registry.installed() {
            state = if cfg!(windows) {
                DesktopState::NotInstalled
            } else {
                DesktopState::Unsupported
            };
        }
        if envelope.kind == DESKTOP_STATUS {
            return self.reply(
                envelope,
                DESKTOP_STATE,
                json!(DesktopStatus {
                    state,
                    password_required: state == DesktopState::Ready && password.is_some(),
                    mode,
                    platform: std::env::consts::OS.into(),
                }),
            );
        }
        let Some(id) = envelope.payload["launchId"]
            .as_str()
            .filter(|v| uuid::Uuid::parse_str(v).is_ok_and(|id| id.to_string() == *v))
        else {
            return self.send_error(envelope, "Invalid desktop launch");
        };
        if envelope.kind == DESKTOP_CLOSE {
            let managed = envelope.payload["mode"] == "managed";
            if managed && !registry.close(device, route, id) {
                return self.send_error(envelope, "Desktop close unconfirmed");
            }
            self.reply(
                envelope,
                DESKTOP_CLOSED,
                json!({
                    "launchId":id,"mode":envelope.payload["mode"],"hostStopped":managed,
                }),
            );
            if managed {
                self.publish_desktop_counts(&registry)
            }
            return;
        }
        if envelope.kind != DESKTOP_OPEN
            || state != DesktopState::Ready
            || envelope.payload["mode"] != json!(mode)
        {
            return self.send_error(envelope, "Desktop access unavailable");
        }
        if mode == DesktopMode::External && desktop_origin(&summary.desktop.origin).is_err() {
            return self.send_error(envelope, "Invalid desktop origin");
        }
        // Enforce on OPEN even when a caller skips STATUS. A close must always
        // remain possible, including immediately after a password rotation.
        if let Some(verifier) = password
            && !envelope.payload["desktopPassword"]
                .as_str()
                .is_some_and(|p| verifier.matches(p))
        {
            return self.send_error(envelope, INVALID_PASSWORD);
        }
        let mut launch = DesktopLaunch {
            host_id: summary.host_id,
            runtime_instance_id: self.runtime_instance_id.clone(),
            launch_id: id.to_string(),
            origin: summary.desktop.origin.clone(),
            mode,
            ticket: None,
        };
        let tailremote = envelope.payload["tailRemote"] == 1;
        if mode == DesktopMode::Managed
            && let Err(code) = registry.open(
                device,
                route,
                &mut launch,
                envelope.payload["viewerKey"].as_str(),
                tailremote,
            )
        {
            return self.send_error(envelope, code);
        }
        if (tailremote || !registry.mac()) && desktop_origin(&launch.origin).is_err() {
            if mode == DesktopMode::Managed {
                registry.close(device, route, id);
                self.publish_desktop_counts(&registry);
            }
            return self.send_error(envelope, "Invalid desktop origin");
        }
        let delivered = self.route_active(envelope)
            && self.send_on_route(
                Some(route),
                DESKTOP_OPENED,
                Some(device),
                None,
                envelope.request_id.as_deref(),
                json!(launch),
            );
        if mode == DesktopMode::Managed {
            if !delivered {
                registry.close(device, route, id);
            }
            self.publish_desktop_counts(&registry);
        }
    }
}
