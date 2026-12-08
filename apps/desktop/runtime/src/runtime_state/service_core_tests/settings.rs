#[test]
fn terminal_vt_backend_runtime_persists_normalized_summary() {
    let dir = std::env::temp_dir().join(format!("codux-runtime-vt-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    fs::write(&path, r#"{"terminalFontSize":"18"}"#).unwrap();
    let service = RuntimeService::new(dir.clone());

    for (input, expected) in [
        ("  GhOsTtY ", "ghostty"),
        ("unknown", "alacritty"),
        (" ALACRITTY ", "alacritty"),
        ("ghostty", "ghostty"),
    ] {
        let summary = service.set_terminal_vt_backend(input).unwrap();
        assert_eq!(summary.terminal_vt_backend, expected);
        assert_eq!(summary.terminal_font_size, "18");
        let raw: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(raw["terminalVtBackend"], expected);
        assert_eq!(raw["terminalFontSize"], "18");
        assert_eq!(service.reload_settings().terminal_vt_backend, expected);
        assert_eq!(
            service.app_settings_snapshot().terminal_vt_backend,
            expected
        );
    }
}

#[test]
fn terminal_vt_backend_runtime_write_failure_keeps_previous_summary() {
    let dir =
        std::env::temp_dir().join(format!("codux-runtime-vt-failure-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    fs::write(&path, r#"{"terminalVtBackend":"ghostty"}"#).unwrap();
    let service = RuntimeService::new(dir.clone());
    assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
    fs::rename(&path, dir.join("previous-settings.json")).unwrap();
    fs::create_dir(&path).unwrap();
    let store = crate::config::ConfigStore::for_settings_dir(dir.clone());
    let revision = store.revision();

    assert!(service.set_terminal_vt_backend("alacritty").is_err());
    assert_eq!(store.revision(), revision);
    assert_eq!(service.reload_settings().terminal_vt_backend, "ghostty");
    assert_eq!(
        service.app_settings_snapshot().terminal_vt_backend,
        "ghostty"
    );
    assert!(path.is_dir());
    assert_eq!(
        fs::read_to_string(dir.join("previous-settings.json")).unwrap(),
        r#"{"terminalVtBackend":"ghostty"}"#
    );
}
