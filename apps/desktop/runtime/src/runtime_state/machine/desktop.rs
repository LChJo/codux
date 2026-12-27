use super::*;
use crate::remote::mac_desktop;
use crate::remote::{DesktopChange, desktop_origin};
use codux_protocol::desktop::*;

/// Owned by exactly one opening attempt. Cancellation, navigation and a
/// stale async reply all close the same launch on the original controller.
enum DesktopBackend {
    Remote(Arc<RemoteController>),
    Local(Arc<crate::remote::RemoteHostRuntime>),
}

pub struct DesktopViewer {
    mac_tailremote: bool,
    mac: Option<Arc<mac_desktop::Viewer>>,
    launch: DesktopLaunch,
    backend: DesktopBackend,
    pub password_verified: bool,
    closed: bool,
}

impl DesktopViewer {
    pub fn mac_tailremote(&self) -> bool {
        self.mac_tailremote
    }

    pub fn mac(&self) -> Option<Arc<mac_desktop::Viewer>> {
        self.mac.clone()
    }
    pub fn address(&self) -> String {
        self.mac
            .as_ref()
            .map(|v| v.address())
            .unwrap_or_else(|| self.launch.origin.clone())
    }
    pub fn launch(&self) -> &DesktopLaunch {
        &self.launch
    }
    pub fn take_ticket(&mut self) -> Option<String> {
        self.launch.ticket.take()
    }
    fn target(&self) -> Value {
        let l = &self.launch;
        json!({"hostId":l.host_id,"runtimeInstanceId":l.runtime_instance_id,"launchId":l.launch_id,"mode":l.mode})
    }
    /// A local exit and a confirmed stop have different semantics.
    pub fn close(mut self) -> Result<(), DesktopState> {
        match &self.backend {
            DesktopBackend::Remote(controller) => {
                let response = controller
                    .machine_request(DESKTOP_CLOSED, DESKTOP_CLOSE, self.target())
                    .map_err(|_| DesktopState::Unavailable)?;
                if response["launchId"] != self.launch.launch_id
                    || response["mode"] != json!(self.launch.mode)
                    || response["hostStopped"] != (self.launch.mode == DesktopMode::Managed)
                {
                    return Err(DesktopState::Unavailable);
                }
            }
            DesktopBackend::Local(runtime) => {
                if !runtime.close_local_desktop(&self.launch.launch_id) {
                    return Err(DesktopState::Unavailable);
                }
            }
        }
        self.closed = true;
        Ok(())
    }
}

impl Drop for DesktopViewer {
    fn drop(&mut self) {
        if self.closed {
            return;
        }
        match &self.backend {
            DesktopBackend::Remote(controller) => {
                controller.fire(DESKTOP_CLOSE, self.target());
            }
            DesktopBackend::Local(runtime) => {
                runtime.close_local_desktop(&self.launch.launch_id);
            }
        }
    }
}

impl RuntimeService {
    pub fn update_desktop_settings(&self, change: DesktopChange) -> Result<RemoteSummary, String> {
        if self.machine.is_some() {
            return Err("Use local settings on the host.".into());
        }
        self.remote_host.change_desktop(change)
    }
    pub fn disconnect_desktops(&self, device: &str) -> Result<RemoteSummary, String> {
        if self.machine.is_some() {
            return Err("Use local settings on the host.".into());
        }
        Ok(self.remote_host.disconnect_desktops(device))
    }
    pub fn open_machine_desktop(&self) -> Result<DesktopViewer, DesktopState> {
        self.open_machine_desktop_for(uuid::Uuid::new_v4())
    }
    pub fn open_machine_desktop_for(
        &self,
        launch_id: uuid::Uuid,
    ) -> Result<DesktopViewer, DesktopState> {
        self.open_machine_desktop_with_password(launch_id, None)
    }

    pub fn open_machine_desktop_with_password(
        &self,
        launch_id: uuid::Uuid,
        password: Option<&str>,
    ) -> Result<DesktopViewer, DesktopState> {
        let Some(m) = self.machine.as_ref() else {
            let launch = self.remote_host.open_local_desktop(launch_id)?;
            let valid_ticket = launch
                .ticket
                .as_deref()
                .is_some_and(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()));
            let origin = desktop_origin(&launch.origin);
            if launch.runtime_instance_id != self.remote_host.runtime_instance_id
                || launch.launch_id != launch_id.to_string()
                || launch.mode != DesktopMode::Managed
                || !valid_ticket
                || origin.as_ref() != Ok(&launch.origin)
            {
                self.remote_host.close_local_desktop(&launch.launch_id);
                return Err(DesktopState::Unauthorized);
            }
            return Ok(DesktopViewer {
                mac: None,
                mac_tailremote: false,
                launch,
                backend: DesktopBackend::Local(self.remote_host.clone()),
                password_verified: false,
                closed: false,
            });
        };
        let api = &m.identity.capabilities["desktopControl"];
        let mac = api["provider"] == MAC_PROVIDER;
        if api["version"] != 1 || (!mac && api["provider"] != "tailremote") {
            return Err(DesktopState::Unsupported);
        }
        let controller = m.controller().map_err(|_| DesktopState::Unavailable)?;
        let mut target =
            json!({"hostId":m.identity.host.host_id,"runtimeInstanceId":m.identity.instance});
        let status: DesktopStatus = serde_json::from_value(
            controller
                .machine_request(DESKTOP_STATE, DESKTOP_STATUS, target.clone())
                .map_err(|_| DesktopState::Unavailable)?,
        )
        .map_err(|_| DesktopState::Unsupported)?;
        if status.state != DesktopState::Ready {
            return Err(status.state);
        }
        m.controller().map_err(|_| DesktopState::Unavailable)?;
        target["launchId"] = launch_id.to_string().into();
        target["mode"] = json!(status.mode);
        // Only the authenticated paired control channel receives the password.
        // Keep it out of close requests, the LAN viewer, and the provider pipe.
        let mut request = target.clone();
        let mac_tailremote = mac && api["tailRemote"] == 1 && status.mode == DesktopMode::Managed;
        if mac_tailremote {
            request["tailRemote"] = 1.into();
        }
        let key = (mac && !mac_tailremote).then(mac_desktop::ClientKey::new);
        if let Some(key) = &key {
            request["viewerKey"] = key.id().into();
        }
        if status.password_required {
            request["desktopPassword"] = password.ok_or(DesktopState::PasswordRequired)?.into();
        }
        let result = controller
            .machine_request(DESKTOP_OPENED, DESKTOP_OPEN, request)
            .map_err(|code| match code.as_str() {
                INVALID_PASSWORD => DesktopState::InvalidPassword,
                SCREEN_PERMISSION => DesktopState::ScreenPermission,
                MAC_NETWORK => DesktopState::MacNetwork,
                INVALID_PACKAGE => DesktopState::InvalidPackage,
                ROUTE_UNAVAILABLE => DesktopState::RouteUnavailable,
                BIND_FAILED => DesktopState::BindFailed,
                _ => DesktopState::Unavailable,
            })
            .and_then(|value| {
                serde_json::from_value::<DesktopLaunch>(value)
                    .map_err(|_| DesktopState::Unavailable)
            });
        let launch = result.inspect_err(|_| {
            controller.fire(DESKTOP_CLOSE, target.clone());
        })?;
        let valid_ticket = match status.mode {
            DesktopMode::External => launch.ticket.is_none(),
            DesktopMode::Managed => launch
                .ticket
                .as_deref()
                .is_some_and(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit())),
        };
        let native = key.and_then(|key| key.viewer(&launch)).map(Arc::new);
        let valid_origin = if mac_tailremote {
            mac_desktop::tailremote::direct_address(&launch.origin).is_some()
        } else if mac {
            status.mode == DesktopMode::Managed && native.is_some()
        } else {
            desktop_origin(&launch.origin).as_ref() == Ok(&launch.origin)
        };
        if launch.host_id != m.identity.host.host_id
            || launch.runtime_instance_id != m.identity.instance
            || target["launchId"] != launch.launch_id
            || launch.mode != status.mode
            || !valid_ticket
            || !valid_origin
        {
            controller.fire(DESKTOP_CLOSE, target);
            return Err(DesktopState::Unauthorized);
        }
        let viewer = DesktopViewer {
            mac: native,
            mac_tailremote,
            launch,
            backend: DesktopBackend::Remote(controller),
            password_verified: status.password_required,
            closed: false,
        };
        m.controller().map_err(|_| DesktopState::Unavailable)?;
        Ok(viewer)
    }
}
