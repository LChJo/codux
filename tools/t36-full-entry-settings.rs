//! Read-only preflight against the exact runtime library used by the build.
use codux_runtime::{
    runtime_paths::{app_support_dir, runtime_temp_dir},
    settings::{AppSettingsStore, SettingsService},
    update::UpdateService,
};
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).expect("isolation root"));
    let support = app_support_dir();
    let tmp = runtime_temp_dir();
    println!("support={support:?} temp={tmp:?}");
    assert_eq!(
        support,
        PathBuf::from(std::env::var_os("APPDATA").unwrap()).join("Codux Dev")
    );
    assert!(support.starts_with(&root) && tmp.starts_with(root.join("tmp")));
    let path = support.join("settings.json");
    let before = std::fs::read(&path).unwrap();
    let a = AppSettingsStore::from_support_dir(support.clone()).snapshot();
    let s = SettingsService::new(support.clone()).summary();
    // settings_summary does not load a manifest, even when updates are enabled.
    let u = UpdateService::new(support, root).settings_summary();
    println!(
        "typed backend={} update={} remote={} wsl={} pet={} memory-injection={} memory-extraction={} providers={} devices={} sleep={}",
        a.terminal_vt_backend,
        a.update.enabled,
        a.remote.is_enabled,
        a.wsl_enabled,
        a.pet.enabled,
        a.ai.memory.automatic_injection_enabled,
        a.ai.memory.automatic_extraction_enabled,
        a.ai.providers.len(),
        a.remote.cached_devices.len(),
        a.sleep_mode
    );
    println!(
        "summary backend={} update={} remote={} wsl={} pet={} memory-injection={} memory-extraction={} providers={} devices={} sleep={} update-service-enabled={}",
        s.terminal_vt_backend,
        s.update_enabled,
        s.remote_enabled,
        s.wsl_enabled,
        s.pet_enabled,
        s.memory_automatic_injection_enabled,
        s.memory_automatic_extraction_enabled,
        s.provider_count,
        s.remote_cached_devices,
        s.sleep_mode,
        u.enabled
    );
    assert_eq!(
        before,
        std::fs::read(path).unwrap(),
        "parser must not alter settings"
    );
    assert_eq!(a.terminal_vt_backend, "alacritty");
    assert_eq!(s.terminal_vt_backend, "alacritty");
    assert!(!a.update.enabled && !s.update_enabled && !u.enabled);
    assert!(
        !a.remote.is_enabled
            && !s.remote_enabled
            && a.remote.cached_devices.is_empty()
            && s.remote_cached_devices == 0
    );
    assert!(a.remote.host_id.is_empty() && a.remote.host_token.is_empty());
    assert!(!a.wsl_enabled && !s.wsl_enabled && !a.pet.enabled && !s.pet_enabled);
    assert!(
        !a.ai.memory.automatic_injection_enabled && !s.memory_automatic_injection_enabled,
        "memory injection gate"
    );
    assert!(
        !a.ai.memory.automatic_extraction_enabled && !s.memory_automatic_extraction_enabled,
        "memory extraction gate"
    );
    assert!(
        a.ai.providers.is_empty() && s.provider_count == 0 && a.notification_channels.is_empty()
    );
    assert_eq!(a.sleep_mode, "off");
    assert_eq!(s.sleep_mode, "off");
    println!("PASS semantic gates, read-only");
}
