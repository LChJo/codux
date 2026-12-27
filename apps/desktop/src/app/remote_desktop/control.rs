//! Minimal one-way status channel from the dedicated managed viewer.
//! There is deliberately no general command or document interface.
use super::*;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ViewerEvent {
    pub(super) launch_id: String,
    kind: String,
    #[serde(default)]
    session_id: String,
    #[serde(default)]
    request_id: String,
    #[serde(default)]
    epoch: u32,
    #[serde(default)]
    controlling: bool,
    #[serde(default)]
    view_only: bool,
}

#[derive(Default)]
pub(super) struct Controls {
    pub(super) authorized: bool,
    pub(super) frame: bool,
    pub(super) ready: bool,
    pub(super) controlling: bool,
    pub(super) view_only: bool,
    pub(super) pending: Option<String>,
    session: String,
    epoch: u32,
}

impl Controls {
    // A frame, focus or a reconnected session is never a control grant.
    pub(super) fn apply(&mut self, event: ViewerEvent) -> Result<(), Option<DesktopState>> {
        match event.kind.as_str() {
            "captureFailed" => return Err(Some(DesktopState::MacCapture)),
            "decodeFailed" => return Err(Some(DesktopState::MacDecode)),
            "networkFailed" => return Err(Some(DesktopState::MacNetwork)),
            "unconfirmed" => return Err(None),
            "connecting" if self.pending.is_none() => {
                self.ready = false;
                self.frame = false;
                self.authorized = false;
            }
            "authorized" => self.authorized = true,
            "frame" => self.frame = true,
            "ready"
                if self.authorized
                    && self.frame
                    && event.epoch != 0
                    && !event.session_id.is_empty() =>
            {
                if let Some(id) = &self.pending {
                    if id != &event.request_id
                        || event.session_id != self.session
                        || self.epoch.checked_add(1) != Some(event.epoch)
                        || self.controlling == event.controlling
                    {
                        return Err(None);
                    }
                    self.pending = None;
                } else {
                    // Switching displays creates a fresh WebRTC session. It
                    // advances the stamp but must preserve view-only state.
                    let replaced =
                        !self.ready && self.session != event.session_id && event.epoch > self.epoch;
                    if !event.request_id.is_empty()
                        || (self.epoch != 0
                            && (self.controlling != event.controlling
                                || (!replaced
                                    && (self.epoch != event.epoch
                                        || self.session != event.session_id))))
                    {
                        return Err(None);
                    }
                }
                self.ready = true;
                self.view_only = event.view_only;
                self.controlling = event.controlling;
                self.session = event.session_id;
                self.epoch = event.epoch;
            }
            _ => return Err(None),
        }
        Ok(())
    }

    /// A new launch may grant control. Only offer a direct retry before
    /// the first grant. Reconnecting a view-only session needs a fresh choice.
    pub(super) fn awaiting_first_grant(&self) -> bool {
        self.session.is_empty() && !self.ready && self.pending.is_none()
    }

    pub(super) fn change(&mut self) -> Option<(String, String)> {
        if !self.ready || self.view_only || self.pending.is_some() {
            return None;
        }
        let request = uuid::Uuid::new_v4().to_string();
        let action = if self.controlling {
            "control.release"
        } else {
            "control.acquire"
        };
        let args = serde_json::json!([action, request, self.session, self.epoch]);
        self.pending = Some(request.clone());
        Some((request, format!("window.coduxViewer.control(...{args})")))
    }
}

#[cfg(any(test, target_os = "windows", target_os = "macos"))]
pub(super) fn managed_navigation(origin: &str, id: &str, address: &str) -> bool {
    allowed_navigation(origin, address)
        && url::Url::parse(address).is_ok_and(|u| {
            let prefix = format!("/codux/{id}/");
            u.path().strip_prefix(&prefix).is_some_and(|path| {
                path.is_empty()
                    || path == "index.html"
                    || path.starts_with("display/")
                    || path == "source.zip"
                    || path == "api/files/download"
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(kind: &str, epoch: u32, controlling: bool, id: &str) -> ViewerEvent {
        ViewerEvent {
            launch_id: "target".into(),
            kind: kind.into(),
            request_id: id.into(),
            session_id: "present".into(),
            epoch,
            controlling,
            view_only: false,
        }
    }
    #[test]
    fn mac_failure_is_independent_of_first_frame_timing() {
        for frame in [false, true] {
            let mut c = Controls {
                authorized: true,
                frame,
                ..Controls::default()
            };
            for (kind, expected) in [
                ("captureFailed", DesktopState::MacCapture),
                ("decodeFailed", DesktopState::MacDecode),
                ("networkFailed", DesktopState::MacNetwork),
            ] {
                assert_eq!(c.apply(event(kind, 0, false, "")), Err(Some(expected)));
            }
            assert_eq!(c.apply(event("unconfirmed", 0, false, "")), Err(None));
        }
    }

    #[test]
    fn viewer_requires_frame_and_matching_release_confirmation() {
        let mut c = Controls::default();
        assert!(c.change().is_none());
        c.apply(event("authorized", 0, false, "")).unwrap();
        c.apply(event("frame", 0, false, "")).unwrap();
        assert!(c.change().is_none());
        c.apply(event("ready", 1, true, "")).unwrap();
        let (key, cmd) = c.change().unwrap();
        assert!(cmd.contains("control.release"));
        assert!(c.change().is_none());
        assert!(c.apply(event("ready", 2, false, "wrong")).is_err());
        assert!(c.controlling);
        c.apply(event("ready", 2, false, &key)).unwrap();
        assert!(!c.controlling);
        c.apply(event("connecting", 0, false, "")).unwrap();
        c.apply(event("authorized", 0, false, "")).unwrap();
        c.apply(event("frame", 0, false, "")).unwrap();
        assert!(c.apply(event("ready", 3, true, "")).is_err());
        c.apply(event("ready", 2, false, "")).unwrap();
        c.apply(event("connecting", 0, false, "")).unwrap();
        c.apply(event("authorized", 0, false, "")).unwrap();
        c.apply(event("frame", 0, false, "")).unwrap();
        let mut replacement = event("ready", 3, false, "");
        replacement.session_id = "replacement".into();
        c.apply(replacement).unwrap();
        assert!(!c.controlling);
        let (key, cmd) = c.change().unwrap();
        assert!(cmd.contains("control.acquire"));
        let mut acknowledged = event("ready", 4, true, &key);
        acknowledged.session_id = "replacement".into();
        c.apply(acknowledged).unwrap();
        assert!(c.controlling);
    }

    #[test]
    fn reconnecting_after_release_never_offers_a_fresh_grant() {
        let mut state = Controls::default();
        assert!(state.awaiting_first_grant());
        state.apply(event("authorized", 0, false, "")).unwrap();
        state.apply(event("frame", 0, false, "")).unwrap();
        state.apply(event("ready", 1, true, "")).unwrap();
        let (request, _) = state.change().unwrap();
        state.apply(event("ready", 2, false, &request)).unwrap();
        state.apply(event("connecting", 0, false, "")).unwrap();
        assert!(!state.awaiting_first_grant());
    }

    #[test]
    fn managed_navigation_stays_in_one_launch() {
        let origin = "https://pc.example:8443";
        let ok = |url| managed_navigation(origin, "target", url);
        assert!(ok("https://pc.example:8443/codux/target/display/one"));
        for url in [
            "https://pc.example:8443/",
            "https://pc.example:8443/codux/other/",
            "https://pc.example:8443/codux/target/../other/",
            "https://pc.example:8443/codux/target/api/offer",
        ] {
            assert!(!ok(url));
        }
    }
}
