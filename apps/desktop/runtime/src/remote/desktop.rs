use super::{DesktopMode, DesktopState, RemoteService, RemoteSummary, remote_settings_from_raw};
use serde::{Deserialize, Serialize};

// Old settings and existing pairings do not opt in to system desktop access.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub mode: DesktopMode,
}

pub enum DesktopChange {
    Enabled(bool),
    Mode(DesktopMode),
    Origin(String),
    Device { device_id: String, allowed: bool },
}

/// Store the exact HTTPS origin from TailRemote's panel. No access code, URL
/// userinfo or path is ever accepted as part of a saved origin.
pub fn desktop_origin(input: &str) -> Result<String, String> {
    let invalid =
        "Use the HTTPS root URL from TailRemote, without credentials, path, query or fragment.";
    let input = input.trim();
    let url = url::Url::parse(input).map_err(|_| invalid)?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || input.contains(['@', '\\'])
        || input.chars().any(char::is_control)
    {
        return Err(invalid.into());
    }
    Ok(url.origin().ascii_serialization())
}

impl RemoteSummary {
    pub(crate) fn desktop_access(&self, device_id: &str) -> DesktopState {
        if !self.enabled || !self.desktop.enabled {
            return DesktopState::Disabled;
        }
        if !self.device_list.iter().any(|dev| {
            !device_id.is_empty()
                && dev.id == device_id
                && dev.allow_desktop
                && dev.revoked_at.as_deref().unwrap_or_default().is_empty()
        }) {
            return DesktopState::Unauthorized;
        }
        if desktop_origin(&self.desktop.origin).is_err() {
            return DesktopState::NotConfigured;
        }
        if self.desktop.mode == DesktopMode::Managed && !self.desktop.origin.ends_with(":8443") {
            return DesktopState::NotConfigured;
        }
        DesktopState::Ready
    }
}

impl RemoteService {
    pub(crate) fn change_desktop(&self, change: DesktopChange) -> Result<(), String> {
        self.update_raw_settings_sync(|raw| {
            let mut settings = remote_settings_from_raw(raw);
            match change {
                DesktopChange::Enabled(enabled) => settings.desktop.enabled = enabled,
                DesktopChange::Mode(mode) => {
                    if settings.desktop.mode != mode {
                        // The two providers have different trust boundaries.
                        settings.desktop.enabled = false;
                        settings.desktop.mode = mode;
                        settings.desktop.origin.clear();
                        for device in &mut settings.cached_devices {
                            device.allow_desktop = false;
                        }
                    }
                }
                DesktopChange::Origin(origin) => {
                    settings.desktop.origin = if origin.trim().is_empty() {
                        String::new()
                    } else {
                        desktop_origin(&origin)?
                    };
                }
                DesktopChange::Device { device_id, allowed } => {
                    let device = settings
                        .cached_devices
                        .iter_mut()
                        .find(|d| {
                            d.id == device_id
                                && d.revoked_at.is_none()
                                && (d.host_id.is_empty() || d.host_id == settings.host_id)
                        })
                        .ok_or("This device is no longer paired.")?;
                    device.allow_desktop = allowed;
                }
            }
            let remote = super::remote_settings_mut(raw)?;
            remote.insert(
                "desktop".into(),
                serde_json::to_value(settings.desktop).map_err(|e| e.to_string())?,
            );
            if let Some(devices) = remote
                .get_mut("cachedDevices")
                .and_then(|v| v.as_array_mut())
            {
                for (device, typed) in devices.iter_mut().zip(&settings.cached_devices) {
                    device["allowDesktop"] = typed.allow_desktop.into();
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_origins_are_canonical_and_do_not_carry_secrets() {
        assert_eq!(
            desktop_origin("https://My-PC.example:7443/").unwrap(),
            "https://my-pc.example:7443"
        );
        assert_eq!(
            desktop_origin("https://[::1]:443").unwrap(),
            "https://[::1]"
        );
        for value in [
            "",
            "file:///tmp",
            "data:text/plain,demo",
            "http://pc",
            "https://me@pc",
            "https://a:b@pc",
            "https://pc/a",
            "https://pc/?code=demo",
            "https://pc/#demo",
            "https://pc\\test",
        ] {
            assert!(desktop_origin(value).is_err());
        }
    }

    #[test]
    fn older_pairings_are_workspace_only_until_both_switches_are_enabled() {
        let mut settings: super::super::types::RemoteSettings =
            serde_json::from_value(serde_json::json!({
                "isEnabled":true,"hostID":"pc","cachedDevices":[{"id":"a","hostId":"pc"}]
            }))
            .unwrap();
        assert!(!settings.desktop.enabled);
        settings.desktop.enabled = true;
        settings.desktop.origin = "https://pc".into();
        let mut summary = super::super::summary::remote_summary_from_settings(settings);
        assert_eq!(summary.desktop_access("a"), DesktopState::Unauthorized);
        summary.device_list[0].allow_desktop = true;
        assert_eq!(summary.desktop_access("a"), DesktopState::Ready);
        assert_eq!(summary.desktop_access("c"), DesktopState::Unauthorized);
        summary.enabled = false;
        assert_eq!(summary.desktop_access("a"), DesktopState::Disabled);
    }
}
