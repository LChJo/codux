use super::{DesktopMode, DesktopState, RemoteService, RemoteSummary, remote_settings_from_raw};
use ring::{
    pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

// Only the host persists this verifier. Neither the summary nor the viewer
// receives it. Version the format before changing the derivation parameters.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct DesktopPassword {
    salt: [u8; 16],
    pbkdf2_sha256_600k: [u8; 32],
}

impl std::fmt::Debug for DesktopPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DesktopPassword(<redacted>)")
    }
}

impl DesktopPassword {
    const ROUNDS: NonZeroU32 = NonZeroU32::new(600_000).unwrap();

    fn new(password: &str) -> Result<Self, String> {
        if password.is_empty() {
            return Err("Enter a desktop password.".into());
        }
        let mut salt = [0; 16];
        SystemRandom::new()
            .fill(&mut salt)
            .map_err(|_| "Failed to generate desktop salt.")?;
        let mut hash = [0; 32];
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            Self::ROUNDS,
            &salt,
            password.as_bytes(),
            &mut hash,
        );
        Ok(Self {
            salt,
            pbkdf2_sha256_600k: hash,
        })
    }

    pub(crate) fn matches(&self, password: &str) -> bool {
        pbkdf2::verify(
            pbkdf2::PBKDF2_HMAC_SHA256,
            Self::ROUNDS,
            &self.salt,
            password.as_bytes(),
            &self.pbkdf2_sha256_600k,
        )
        .is_ok()
    }
}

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
    Password(Option<String>),
    Mode(DesktopMode),
    Origin(String),
    Device { device_id: String, allowed: bool },
}

fn is_lan_host(host: url::Host<&str>) -> bool {
    match host {
        url::Host::Ipv4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        url::Host::Ipv6(ip) => {
            ip.is_loopback() || ip.is_unicast_link_local() || (ip.segments()[0] & 0xfe00) == 0xfc00
        }
        url::Host::Domain(name) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            name == "localhost" || name.ends_with(".localhost") || name.ends_with(".local")
        }
    }
}

/// Store a canonical origin. LAN desktop control uses plain HTTP only for
/// loopback and private/local hosts; HTTPS remains accepted for test fixtures.
pub fn desktop_origin(input: &str) -> Result<String, String> {
    let invalid = "Use the LAN address of the host on this computer, without credentials, path, query or fragment.";
    let input = input.trim();
    let url = url::Url::parse(input).map_err(|_| invalid)?;
    let scheme_ok =
        url.scheme() == "https" || (url.scheme() == "http" && url.host().is_some_and(is_lan_host));
    if !scheme_ok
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
        if self.desktop.mode == DesktopMode::External
            && desktop_origin(&self.desktop.origin).is_err()
        {
            return DesktopState::NotConfigured;
        }
        DesktopState::Ready
    }
}

impl RemoteService {
    pub(crate) fn change_desktop(&self, change: DesktopChange) -> Result<(), String> {
        // Derive before taking the shared settings lock.
        let verifier = match &change {
            DesktopChange::Password(Some(password)) => Some(DesktopPassword::new(password)?),
            _ => None,
        };
        self.update_raw_settings_sync(|raw| {
            let mut settings = remote_settings_from_raw(raw);
            match change {
                DesktopChange::Enabled(enabled) => settings.desktop.enabled = enabled,
                DesktopChange::Password(_) => {
                    let remote = super::remote_settings_mut(raw)?;
                    if let Some(verifier) = verifier {
                        remote.insert(
                            "desktopPassword".into(),
                            serde_json::to_value(verifier).map_err(|e| e.to_string())?,
                        );
                    } else {
                        remote.remove("desktopPassword");
                    }
                    return Ok(());
                }
                DesktopChange::Mode(_) => {
                    // Only the LAN desktop provider is exposed in this build.
                    settings.desktop.mode = DesktopMode::Managed;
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
    fn legacy_external_tailremote_does_not_select_a_standalone_server() {
        let old = serde_json::json!({"remote": {"desktop": {
            "enabled": true, "mode": "external", "tailRemoteApp": true,
            "origin": "http://192.168.1.20:7444"
        }}});
        let settings = remote_settings_from_raw(old.as_object().unwrap());
        assert!(settings.desktop.enabled);
        assert_eq!(settings.desktop.mode, DesktopMode::Managed);
        assert!(settings.desktop.origin.is_empty());
    }

    #[test]
    fn password_survives_settings_rewrite_without_persisting_plaintext() {
        let root = std::env::temp_dir().join(format!("desktop-password-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let service = RemoteService::new(root.clone());
        service.set_enabled(true).unwrap();
        let password = "fixture password 远控";
        service
            .change_desktop(DesktopChange::Password(Some(password.into())))
            .unwrap();
        service.refresh_devices().unwrap();
        let raw = service.raw_settings();
        let stored = serde_json::to_string(&raw).unwrap();
        assert!(!stored.contains(password));
        let verifier = remote_settings_from_raw(&raw).desktop_password.unwrap();
        assert!(verifier.matches(password));
        assert!(!verifier.matches("different"));
        assert!(service.summary().desktop_password_set);
        service
            .change_desktop(DesktopChange::Password(None))
            .unwrap();
        assert!(!service.summary().desktop_password_set);
        std::fs::remove_dir_all(root).unwrap();
    }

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
        assert_eq!(
            desktop_origin("http://192.168.1.20:17583/").unwrap(),
            "http://192.168.1.20:17583"
        );
        assert_eq!(
            desktop_origin("http://127.0.0.1:17583").unwrap(),
            "http://127.0.0.1:17583"
        );
        assert_eq!(
            desktop_origin("http://workstation.local:17583").unwrap(),
            "http://workstation.local:17583"
        );
        for value in [
            "",
            "file:///tmp",
            "data:text/plain,demo",
            "http://pc",
            "http://example.com",
            "http://8.8.8.8:17583",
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
        let mut summary = super::super::summary::remote_summary_from_settings(settings);
        assert_eq!(summary.desktop_access("a"), DesktopState::Unauthorized);
        summary.device_list[0].allow_desktop = true;
        assert_eq!(summary.desktop_access("a"), DesktopState::Ready);
        assert_eq!(summary.desktop_access("c"), DesktopState::Unauthorized);
        summary.enabled = false;
        assert_eq!(summary.desktop_access("a"), DesktopState::Disabled);
    }
}
