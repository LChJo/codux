//! Optional desktop extension. The control and media sessions are separate.
use serde::{Deserialize, Serialize};

pub const DESKTOP_STATUS: &str = "desktop.status";
pub const DESKTOP_STATE: &str = "desktop.state";
pub const DESKTOP_OPEN: &str = "desktop.open";
pub const DESKTOP_OPENED: &str = "desktop.opened";
pub const DESKTOP_CLOSE: &str = "desktop.close";
pub const DESKTOP_CLOSED: &str = "desktop.closed";
pub const DESKTOP_REVOKED: &str = "desktop.revoked";

// Stable, non-sensitive rejection codes. Never relay native process output.
pub const INVALID_PACKAGE: &str = "desktop.invalidPackage";
pub const BIND_FAILED: &str = "desktop.bindFailed";
pub const ROUTE_UNAVAILABLE: &str = "desktop.routeUnavailable";
pub const PROVIDER_UNAVAILABLE: &str = "desktop.providerUnavailable";
pub const INVALID_PASSWORD: &str = "desktop.invalidPassword";
pub const MAC_PROVIDER: &str = "codux-mac";
pub const SCREEN_PERMISSION: &str = "desktop.screenPermission";
pub const MAC_NETWORK: &str = "desktop.macNetwork";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DesktopMode {
    External,
    #[default]
    Managed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DesktopState {
    Unsupported,
    ScreenPermission,
    MacNetwork,
    MacCapture,
    MacDecode,
    Disabled,
    Unauthorized,
    PasswordRequired,
    InvalidPassword,
    NotConfigured,
    NotInstalled,
    InvalidPackage,
    RouteUnavailable,
    BindFailed,
    Unavailable,
    Ready,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopStatus {
    pub state: DesktopState,
    #[serde(default)]
    pub password_required: bool,
    pub mode: DesktopMode,
    pub platform: String,
}

// A launch may contain a one-time ticket. Do not derive Debug or pass it to
// logs, web observers or persistent workspace state.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopLaunch {
    pub host_id: String,
    pub runtime_instance_id: String,
    pub launch_id: String,
    pub mode: DesktopMode,
    pub origin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}
