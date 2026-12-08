use codux_terminal_core::VtBackendKind;

pub(super) const EXPECT_CAPABILITY: &str = "CODUX_T3_EXPECT_CAPABILITY";

/// Validate the production capability probe independently of pane/host reports.
/// Explicit run expectations prevent a missing DLL or feature from passing a native run.
pub(super) fn ghostty_unavailable() -> Option<&'static str> {
    let reason = VtBackendKind::Ghostty.unavailable_reason();
    match std::env::var(EXPECT_CAPABILITY).as_deref() {
        Ok("on") => assert_eq!(reason, None),
        Ok("off") => assert_eq!(reason, Some("backend-unavailable")),
        Ok("missing") => assert_eq!(reason, Some("ghostty-init-failed: native library unavailable")),
        Ok(other) => panic!("unknown VT capability expectation: {other}"),
        Err(_) => {}
    }
    if std::env::var_os("CODUX_T26_EXPECT_GHOSTTY").is_some() {
        assert_eq!(reason, None, "Ghostty required for this test run");
    }
    if let Some(reason) = reason {
        assert!(
            reason == "backend-unavailable" || reason.starts_with("ghostty-init-failed: "),
            "unexpected capability reason: {reason}"
        );
    }
    reason
}

pub(super) fn expected_backend(kind: VtBackendKind) -> (VtBackendKind, Option<String>) {
    match kind {
        VtBackendKind::Alacritty => (VtBackendKind::Alacritty, None),
        VtBackendKind::Ghostty => match ghostty_unavailable() {
            None => (VtBackendKind::Ghostty, None),
            Some(reason) => (VtBackendKind::Alacritty, Some(reason.to_owned())),
        },
    }
}
