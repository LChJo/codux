use super::*;
use crate::remote::{DesktopChange, desktop_origin};
use codux_protocol::desktop::*;

/// Owned by exactly one opening attempt. Cancellation, navigation and a
/// stale async reply all close the same launch on the original controller.
pub struct DesktopViewer {
    launch: DesktopLaunch,
    controller: Arc<RemoteController>,
    closed: bool,
}

impl DesktopViewer {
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
        let response = self
            .controller
            .machine_request(DESKTOP_CLOSED, DESKTOP_CLOSE, self.target())
            .map_err(|_| DesktopState::Unavailable)?;
        if response["launchId"] != self.launch.launch_id
            || response["mode"] != json!(self.launch.mode)
            || response["hostStopped"] != (self.launch.mode == DesktopMode::Managed)
        {
            return Err(DesktopState::Unavailable);
        }
        self.closed = true;
        Ok(())
    }
}

impl Drop for DesktopViewer {
    fn drop(&mut self) {
        if !self.closed {
            self.controller.fire(DESKTOP_CLOSE, self.target());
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
        let m = self.machine.as_ref().ok_or(DesktopState::Unsupported)?;
        let api = &m.identity.capabilities["desktopControl"];
        if api["version"] != 1 || api["provider"] != "tailremote" {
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
        let result = controller
            .machine_request(DESKTOP_OPENED, DESKTOP_OPEN, target.clone())
            .map_err(|code| match code.as_str() {
                INVALID_PACKAGE => DesktopState::InvalidPackage,
                ROUTE_UNAVAILABLE => DesktopState::RouteUnavailable,
                BIND_FAILED => DesktopState::BindFailed,
                _ => DesktopState::Unavailable,
            })
            .and_then(|value| {
                serde_json::from_value::<DesktopLaunch>(value)
                    .map_err(|_| DesktopState::Unavailable)
            });
        let mut launch = result.inspect_err(|_| {
            controller.fire(DESKTOP_CLOSE, target.clone());
        })?;
        let valid_ticket = match status.mode {
            DesktopMode::External => launch.ticket.is_none(),
            DesktopMode::Managed => launch
                .ticket
                .as_deref()
                .is_some_and(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit())),
        };
        let origin = desktop_origin(&launch.origin);
        if launch.host_id != m.identity.host.host_id
            || launch.runtime_instance_id != m.identity.instance
            || target["launchId"] != launch.launch_id
            || launch.mode != status.mode
            || !valid_ticket
            || origin.as_ref() != Ok(&launch.origin)
        {
            controller.fire(DESKTOP_CLOSE, target);
            return Err(DesktopState::Unauthorized);
        }
        launch.origin = origin.unwrap();
        let viewer = DesktopViewer {
            launch,
            controller,
            closed: false,
        };
        m.controller().map_err(|_| DesktopState::Unavailable)?;
        Ok(viewer)
    }
}
