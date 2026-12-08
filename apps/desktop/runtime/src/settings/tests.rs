#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_runtime_tools_are_ignored_and_removed_when_saving_settings() {
        let support_dir = temp_dir("settings-retired-runtime-tools");
        let path = support_dir.join("settings.json");
        fs::write(&path, serde_json::json!({
            "futureSetting": "keep-me",
            "ai": {
                "globalPrompt": "Keep project instructions.",
                "runtimeTools": {"codex": "fullAccess", "codexModel": "old-model", "codexEffort": "high"}
            }
        }).to_string()).unwrap();
        let service = SettingsService::new(support_dir.clone());
        let ai = service.ai_settings();
        assert_eq!(ai.global_prompt, "Keep project instructions.");
        assert!(
            serde_json::to_value(
                AppSettingsStore::from_settings_file(path.clone())
                    .snapshot()
                    .ai
            )
            .unwrap()
            .get("runtimeTools")
            .is_none()
        );
        assert!(
            serde_json::to_value(service.summary())
                .unwrap()
                .get("runtimeToolCount")
                .is_none()
        );
        service.set_theme("Slate").unwrap();
        crate::config::flush_all_config_writes();
        let raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(raw["ai"].get("runtimeTools").is_none());
        assert_eq!(raw["ai"]["globalPrompt"], "Keep project instructions.");
        assert_eq!(raw["futureSetting"], "keep-me");
        assert_eq!(raw["theme"], "Slate");
        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn retired_terminal_themes_migrate_on_read_and_write() {
        for (old, new) in [
            ("Arctic Night", "Slate"),
            ("Amethyst Dusk", "Slate"),
            ("Rose Noir", "Ember"),
            ("Glacier", "Paper Ink"),
            ("Morning Mist", "Paper Ink"),
            ("Lavender", "Rose Dawn"),
            ("Rosewater", "Rose Dawn"),
            ("Sandstone", "Ivory"),
        ] {
            let raw = serde_json::json!({"theme": old})
                .as_object()
                .unwrap()
                .clone();
            assert_eq!(summary_from_raw(&raw).theme, new);
            assert_eq!(sanitize_terminal_theme(old), new);
        }
    }

    #[test]
    fn curated_terminal_themes_cycle_save_and_reload() {
        let support_dir = temp_dir("settings-curated-themes");
        let settings_path = support_dir.join("settings.json");
        fs::write(
            &settings_path,
            r#"{"theme":"morning_mist","futureSetting":"keep-me"}"#,
        )
        .unwrap();
        let store = AppSettingsStore::from_settings_file(settings_path.clone());
        assert_eq!(store.snapshot().theme, "Paper Ink");
        assert_eq!(
            SettingsService::new(support_dir.clone()).summary().theme,
            "Paper Ink"
        );
        let service = SettingsService::new(support_dir.clone());
        for theme in TERMINAL_THEMES {
            assert_eq!(service.set_theme(theme.name).unwrap().theme, theme.name);
            assert_eq!(store.reload_snapshot().theme, theme.name);
        }
        service.set_theme("Auto").unwrap();
        let mut cycled = Vec::new();
        for _ in TERMINAL_THEMES {
            cycled.push(service.cycle_theme().unwrap().theme);
        }
        assert_eq!(cycled.len(), 12);
        assert_eq!(cycled.last().unwrap(), "Auto");
        cycled.sort();
        cycled.dedup();
        assert_eq!(cycled.len(), 12);
        store
            .update(|settings| settings.theme = "rosewater".to_string())
            .unwrap();
        crate::config::flush_all_config_writes();
        let raw: Value =
            serde_json::from_str(&fs::read_to_string(&settings_path).unwrap()).unwrap();
        assert_eq!(raw["theme"], "Rose Dawn");
        assert_eq!(raw["futureSetting"], "keep-me");
        assert_eq!(
            AppSettingsStore::from_settings_file(settings_path)
                .snapshot()
                .theme,
            "Rose Dawn"
        );
        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn curated_terminal_theme_names_are_normalized() {
        assert_eq!(canonical_terminal_theme("  PAPER-ink  "), "Paper Ink");
        assert_eq!(canonical_terminal_theme("amethyst_dusk"), "Slate");
        assert_eq!(canonical_terminal_theme("rose   dawn"), "Rose Dawn");
        assert_eq!(canonical_terminal_theme("nonsense"), "Auto");
        assert_eq!(canonical_terminal_theme(""), "Auto");
        assert_eq!(canonical_terminal_theme("Auto"), "Auto");
    }
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn terminal_vt_backend_defaults_to_alacritty() {
        assert_eq!(SettingsSummary::default().terminal_vt_backend, "alacritty");
        assert_eq!(AppSettings::default().terminal_vt_backend, "alacritty");
        let settings: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.terminal_vt_backend, "alacritty");
        assert_eq!(summary_from_raw(&Map::new()).terminal_vt_backend, "alacritty");
    }

    #[test]
    fn terminal_vt_backend_normalizes_both_read_paths() {
        for (value, expected) in [
            (serde_json::json!("alacritty"), "alacritty"),
            (serde_json::json!("  ALACRITTY\t"), "alacritty"),
            (serde_json::json!("ghostty"), "ghostty"),
            (serde_json::json!(" \tGhOsTtY\n"), "ghostty"),
            (serde_json::json!("unknown"), "alacritty"),
            (serde_json::json!(""), "alacritty"),
            (serde_json::json!(" \t\n"), "alacritty"),
            (serde_json::json!("ghostty!"), "alacritty"),
            (serde_json::json!(null), "alacritty"),
            (serde_json::json!(42), "alacritty"),
            (serde_json::json!(true), "alacritty"),
            (serde_json::json!(["ghostty"]), "alacritty"),
            (serde_json::json!({"backend": "ghostty"}), "alacritty"),
        ] {
            let support_dir = temp_dir("settings-vt-backend-normalization");
            let path = support_dir.join("settings.json");
            let raw = serde_json::json!({"language": "ja", "terminalVtBackend": value});
            let original = format!("{}\n", serde_json::to_string_pretty(&raw).unwrap());
            fs::write(&path, &original).unwrap();
            let service = SettingsService::new(support_dir.clone());
            let store = AppSettingsStore::from_settings_file(path.clone());
            assert_eq!(service.summary().terminal_vt_backend, expected, "{value}");
            assert_eq!(store.snapshot().terminal_vt_backend, expected, "{value}");
            assert_eq!(
                store.reload_snapshot().terminal_vt_backend,
                expected,
                "{value}"
            );
            assert_eq!(service.summary().language, "ja");
            assert_eq!(store.snapshot().language, "ja", "{value}");
            assert_eq!(ConfigStore::for_file(path.clone()).revision(), 0);
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            fs::remove_dir_all(support_dir).ok();
        }
    }

    #[test]
    fn terminal_vt_backend_legacy_config_load_does_not_write_back() {
        for original in ["{\n  \"language\": \"ja\"\n}\n", "{}\n"] {
            let support_dir = temp_dir("settings-vt-backend-legacy");
            let path = support_dir.join("settings.json");
            fs::write(&path, original).unwrap();
            let service = SettingsService::new(support_dir.clone());
            let store = AppSettingsStore::from_settings_file(path.clone());
            assert_eq!(service.summary().terminal_vt_backend, "alacritty");
            assert_eq!(store.snapshot().terminal_vt_backend, "alacritty");
            assert_eq!(store.reload_snapshot().terminal_vt_backend, "alacritty");
            assert_eq!(ConfigStore::for_file(path.clone()).revision(), 0);
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            fs::remove_dir_all(support_dir).ok();
        }
    }

    #[test]
    fn terminal_vt_backend_setter_persists_normalized_preference() {
        let support_dir = temp_dir("settings-vt-backend-persistence");
        let path = support_dir.join("settings.json");
        fs::write(&path, r#"{"futureSetting":"keep-me","language":"ja"}"#).unwrap();
        let service = SettingsService::new(support_dir.clone());
        let store = AppSettingsStore::from_settings_file(path.clone());

        for (input, expected) in [
            ("  GhOsTtY\t", "ghostty"),
            (" ALACRITTY ", "alacritty"),
            ("ghostty", "ghostty"),
            ("unknown", "alacritty"),
            (" \t", "alacritty"),
        ] {
            let summary = service.set_terminal_vt_backend(input).unwrap();
            assert_eq!(summary.terminal_vt_backend, expected);
            assert_eq!(
                serde_json::to_value(summary).unwrap()["terminalVtBackend"],
                expected
            );
            crate::config::flush_all_config_writes();
            let raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(raw["terminalVtBackend"], expected);
            assert_eq!(raw["futureSetting"], "keep-me");
            assert_eq!(raw["language"], "ja");
            let persisted: AppSettings = serde_json::from_value(raw).unwrap();
            assert_eq!(persisted.terminal_vt_backend, expected);
            assert_eq!(
                SettingsService::new(support_dir.clone())
                    .summary()
                    .terminal_vt_backend,
                expected
            );
            assert_eq!(store.reload_snapshot().terminal_vt_backend, expected);
        }

        let updated = store
            .update(|settings| settings.terminal_vt_backend = " GHOSTTY ".to_string())
            .unwrap();
        assert_eq!(updated.terminal_vt_backend, "ghostty");
        crate::config::flush_all_config_writes();
        let raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(raw["terminalVtBackend"], "ghostty");
        assert_eq!(raw["futureSetting"], "keep-me");
        assert_eq!(service.summary().terminal_vt_backend, "ghostty");
        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn defaults_terminal_scrollback_to_2000_lines() {
        let support_dir = temp_dir("settings-default-scrollback");
        let summary = SettingsService::new(support_dir).summary();
        assert_eq!(summary.terminal_scrollback_lines, "2000");
        assert!(summary.wsl_enabled);
    }

    #[test]
    fn terminal_font_family_survives_app_settings_reload() {
        let support_dir = temp_dir("settings-terminal-font-family");
        let service = crate::runtime_state::RuntimeService::new(support_dir.clone());

        let summary = service
            .set_terminal_font_family("Menlo")
            .expect("set terminal font family");
        assert_eq!(summary.terminal_font_family, "Menlo");

        let summary = service
            .set_terminal_font_size("16")
            .expect("set terminal font size");
        assert_eq!(summary.terminal_font_family, "Menlo");
        assert_eq!(summary.terminal_font_size, "16");

        crate::config::flush_all_config_writes();
        let saved = fs::read_to_string(support_dir.join("settings.json")).expect("saved settings");
        let saved: serde_json::Value = serde_json::from_str(&saved).expect("saved json");
        assert_eq!(
            saved
                .get("terminalFontFamily")
                .and_then(|value| value.as_str()),
            Some("Menlo")
        );
        assert_eq!(
            SettingsService::new(support_dir.clone())
                .summary()
                .terminal_font_family,
            "Menlo"
        );

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn app_settings_save_preserves_unknown_top_level_keys() {
        let support_dir = temp_dir("settings-preserve-unknown");
        let settings_path = support_dir.join("settings.json");
        fs::write(
            &settings_path,
            serde_json::to_string_pretty(&serde_json::json!({
                "futureSetting": "keep-me",
                "theme": "Auto"
            }))
            .expect("settings json"),
        )
        .expect("settings");

        let store = AppSettingsStore::from_settings_file(settings_path.clone());
        store
            .update(|settings| settings.theme = "Codux Dark".to_string())
            .expect("update settings");
        crate::config::flush_all_config_writes();

        let saved = fs::read_to_string(settings_path).expect("saved settings");
        let saved: serde_json::Value = serde_json::from_str(&saved).expect("saved json");
        assert_eq!(
            saved.get("futureSetting").and_then(|value| value.as_str()),
            Some("keep-me")
        );
        assert_eq!(
            saved.get("theme").and_then(|value| value.as_str()),
            Some("Codux Dark")
        );

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn app_settings_store_construction_does_not_rewrite_non_empty_files() {
        let support_dir = temp_dir("settings-read-no-rewrite");
        let settings_path = support_dir.join("settings.json");
        let original = "{\n  \"futureSetting\": \"keep-me\"\n}\n";
        fs::write(&settings_path, original).expect("settings");

        let store = AppSettingsStore::from_settings_file(settings_path.clone());
        assert_eq!(
            store.snapshot().terminal_font_size,
            AppSettings::default().terminal_font_size
        );
        crate::config::flush_all_config_writes();

        let saved = fs::read_to_string(settings_path).expect("saved settings");
        assert_eq!(saved, original);

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn summarizes_ai_providers_without_secret_fields() {
        let support_dir = temp_dir("settings");
        fs::write(
            support_dir.join("settings.json"),
            r#"
            {
              "language": "system",
              "themeColor": "Blue",
              "iconStyle": "default",
              "showsDockBadge": true,
              "terminalFontSize": "14",
              "terminalScrollbackLines": "500",
              "gitRefresh": "60",
              "aiRefresh": "180",
              "aiBackgroundRefresh": "600",
              "statisticsMode": "includingCache",
              "developerRefresh": "3",
              "pet": {
                "enabled": true,
                "desktopWidget": false,
                "staticMode": false,
                "reminders": false,
                "sedentaryReminders": false,
                "lateNightReminders": false,
                "hydrationReminderMinutes": "30",
                "sedentaryReminderMinutes": "90",
                "lateNightReminderMinutes": "120",
                "speechMode": "mixed",
                "speechFrequency": "normal",
                "customField": "keep-me"
              },
              "update": {
                "enabled": false,
                "channel": "stable",
                "endpoint": "file:///tmp/latest.json"
              },
              "ai": {
                "globalPrompt": "  Keep answers concise.  ",
                "gitCommitMessageProviderId": "api-openAICompatible-1",
                "gitCommitMessageTone": "conventional",
                "gitCommitMessageLanguage": "application",
                "gitCommitMessageStyleRules": "  Keep scope clear.  ",
                "memory": {
                  "enabled": true,
                  "automaticInjectionEnabled": true,
                  "automaticExtractionEnabled": true,
                  "allowCrossProjectUserRecall": true,
                  "defaultExtractorProviderId": "automatic",
                  "maxInjectedUserWorkingMemories": 4,
                  "maxInjectedProjectWorkingMemories": 6,
                  "maxActiveWorkingEntries": 50,
                  "maxSummaryVersions": 10,
                  "summaryTargetTokenBudget": 900,
                  "maxInjectedSummaryTokens": 900,
                  "extractionIdleDelaySeconds": 300,
                  "sessionExtractionCooldownSeconds": 900,
                  "maxIndexSessions": 20,
                  "maxExtractionTranscriptLines": 80,
                  "maxExtractionTranscriptTokens": 8000
                },
                "pet": {
                  "speechMode": "off",
                  "speechFrequency": "quiet",
                  "speechLlmEnabled": false,
                  "speechProviderId": "api-openAICompatible-1",
                  "speechQuietDuringWork": true,
                  "speechLouderAtNight": false,
                  "speechMuteOnFullscreen": true,
                  "speechQuietHoursStart": null,
                  "speechQuietHoursEnd": null,
                  "speechTemporaryMuteUntil": null,
                  "customPetSpeechField": "preserve"
                },
                "providers": [
                  {
                    "id": "api-openAICompatible-1",
                    "kind": "openAICompatible",
                    "displayName": "DeepSeek",
                    "isEnabled": true,
                    "model": "deepseek-v4-flash",
                    "baseUrl": "https://api.deepseek.com/v1",
                    "apiKey": "secret-value",
                    "useForMemoryExtraction": true,
                    "priority": 2
                  }
                ]
              }
            }
            "#,
        )
        .expect("settings");

        let summary = SettingsService::new(support_dir.clone()).summary();
        assert_eq!(summary.provider_count, 1);
        assert_eq!(summary.theme_color, "Blue");
        assert_eq!(summary.icon_style, "default");
        assert!(summary.shows_dock_badge);
        assert!(summary.pet_enabled);
        assert!(!summary.pet_desktop_widget);
        assert!(!summary.pet_static_mode);
        assert!(!summary.pet_reminders);
        assert!(!summary.pet_sedentary_reminders);
        assert!(!summary.pet_late_night_reminders);
        assert_eq!(summary.pet_hydration_reminder_minutes, "30");
        assert_eq!(summary.pet_sedentary_reminder_minutes, "90");
        assert_eq!(summary.pet_late_night_reminder_minutes, "120");
        assert_eq!(summary.pet_speech_mode, "off");
        assert_eq!(summary.pet_speech_frequency, "quiet");
        assert!(!summary.pet_speech_llm_enabled);
        assert_eq!(summary.pet_speech_provider_id, "api-openAICompatible-1");
        assert!(summary.pet_speech_quiet_during_work);
        assert!(!summary.pet_speech_louder_at_night);
        assert!(summary.pet_speech_mute_on_fullscreen);
        assert!(!summary.pet_speech_quiet_hours_enabled);
        assert!(!summary.pet_speech_temporary_muted);
        assert_eq!(summary.terminal_font_family, "");
        assert_eq!(summary.terminal_font_size, "14");
        assert_eq!(summary.terminal_scrollback_lines, "500");
        assert!(summary.terminal_paste_images_as_paths);
        assert_eq!(summary.git_refresh, "60");
        assert_eq!(summary.ai_refresh, "180");
        assert_eq!(summary.ai_background_refresh, "600");
        assert_eq!(summary.developer_refresh, "3");
        assert_eq!(summary.statistics_mode, "includingCache");
        assert_eq!(
            summary.ai_global_prompt_chars,
            "Keep answers concise.".chars().count()
        );
        assert_eq!(summary.git_commit_provider_id, "api-openAICompatible-1");
        assert_eq!(summary.git_commit_tone, "conventional");
        assert_eq!(summary.git_commit_language, "application");
        assert_eq!(
            summary.git_commit_style_rules_chars,
            "Keep scope clear.".chars().count()
        );
        assert_eq!(summary.memory_extraction_idle_delay_seconds, "300");
        assert_eq!(summary.memory_session_extraction_cooldown_seconds, "900");
        assert_eq!(summary.memory_max_index_sessions, "20");
        assert_eq!(summary.memory_max_injected_user_working_memories, "4");
        assert_eq!(summary.memory_max_injected_project_working_memories, "6");
        assert_eq!(summary.memory_max_active_working_entries, "50");
        assert_eq!(summary.memory_max_summary_versions, "10");
        assert_eq!(summary.memory_summary_target_token_budget, "900");
        assert_eq!(summary.memory_max_injected_summary_tokens, "900");
        assert_eq!(summary.memory_max_extraction_transcript_lines, "80");
        assert_eq!(summary.memory_max_extraction_transcript_tokens, "8000");
        assert_eq!(summary.sleep_mode, "off");
        let provider = summary.ai_providers.first().expect("provider");
        assert_eq!(provider.display_name, "DeepSeek");
        assert_eq!(provider.kind, "openAICompatible");
        assert_eq!(provider.model, "deepseek-v4-flash");
        assert_eq!(provider.base_url, "https://api.deepseek.com/v1");
        assert!(provider.enabled);
        assert!(provider.memory_extraction);
        assert_eq!(provider.priority, 2);
        let serialized = serde_json::to_string(&summary).expect("serialize");
        assert!(!serialized.contains("secret-value"));
        assert!(!serialized.contains("\"apiKey\""));

        let toggled = SettingsService::new(support_dir.clone())
            .toggle_ai_provider("api-openAICompatible-1")
            .expect("toggle provider");
        assert!(!toggled.ai_providers[0].enabled);
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains("secret-value"));

        let selected = SettingsService::new(support_dir.clone())
            .set_git_commit_provider("api-openAICompatible-1")
            .expect("set git provider");
        assert_eq!(selected.git_commit_provider_id, "api-openAICompatible-1");
        let selected = SettingsService::new(support_dir.clone())
            .set_git_commit_provider("automatic")
            .expect("set automatic git provider");
        assert_eq!(selected.git_commit_provider_id, "automatic");
        let missing = SettingsService::new(support_dir.clone()).toggle_ai_provider("missing");
        assert!(missing.is_err());

        let language = SettingsService::new(support_dir.clone())
            .cycle_language()
            .expect("cycle language");
        assert_eq!(language.language, "english");
        let theme_color = SettingsService::new(support_dir.clone())
            .cycle_theme_color()
            .expect("cycle theme color");
        assert_eq!(theme_color.theme_color, "Sky");
        let icon_style = SettingsService::new(support_dir.clone())
            .cycle_icon_style()
            .expect("cycle icon style");
        assert_eq!(icon_style.icon_style, "cobalt");
        let dock_badge = SettingsService::new(support_dir.clone())
            .toggle_dock_badge()
            .expect("toggle dock badge");
        assert!(!dock_badge.shows_dock_badge);
        let wsl = SettingsService::new(support_dir.clone())
            .toggle_wsl_enabled()
            .expect("toggle WSL integration");
        assert!(!wsl.wsl_enabled);

        let memory = SettingsService::new(support_dir.clone())
            .toggle_memory_enabled()
            .expect("toggle memory");
        assert!(!memory.memory_enabled);
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains("\"automaticInjectionEnabled\": true"));

        let memory_number = SettingsService::new(support_dir.clone())
            .set_ai_memory_number("maxInjectedUserWorkingMemories", "8")
            .expect("set user memory injection count");
        assert_eq!(memory_number.memory_max_injected_user_working_memories, "8");
        let memory_number = SettingsService::new(support_dir.clone())
            .set_ai_memory_number("maxExtractionTranscriptTokens", "12000")
            .expect("set transcript token limit");
        assert_eq!(
            memory_number.memory_max_extraction_transcript_tokens,
            "12000"
        );

        let terminal_font = SettingsService::new(support_dir.clone())
            .cycle_terminal_font_size()
            .expect("cycle terminal font size");
        assert_eq!(terminal_font.terminal_font_size, "16");
        let terminal_font_family = SettingsService::new(support_dir.clone())
            .set_terminal_font_family("Menlo")
            .expect("set terminal font family");
        assert_eq!(terminal_font_family.terminal_font_family, "Menlo");
        let scrollback = SettingsService::new(support_dir.clone())
            .cycle_terminal_scrollback_lines()
            .expect("cycle scrollback");
        assert_eq!(scrollback.terminal_scrollback_lines, "1000");
        let paste_images = SettingsService::new(support_dir.clone())
            .toggle_terminal_paste_images_as_paths()
            .expect("toggle terminal image paste");
        assert!(!paste_images.terminal_paste_images_as_paths);
        let git_refresh = SettingsService::new(support_dir.clone())
            .cycle_git_refresh()
            .expect("cycle git refresh");
        assert_eq!(git_refresh.git_refresh, "120");
        let ai_refresh = SettingsService::new(support_dir.clone())
            .cycle_ai_refresh()
            .expect("cycle ai refresh");
        assert_eq!(ai_refresh.ai_refresh, "300");
        let ai_background = SettingsService::new(support_dir.clone())
            .cycle_ai_background_refresh()
            .expect("cycle ai background refresh");
        assert_eq!(ai_background.ai_background_refresh, "900");
        let developer_refresh = SettingsService::new(support_dir.clone())
            .cycle_developer_refresh()
            .expect("cycle developer refresh");
        assert_eq!(developer_refresh.developer_refresh, "5");

        let statistics = SettingsService::new(support_dir.clone())
            .cycle_statistics_mode()
            .expect("cycle statistics mode");
        assert_eq!(statistics.statistics_mode, "normalized");
        let git_tone = SettingsService::new(support_dir.clone())
            .cycle_git_commit_tone()
            .expect("cycle git commit tone");
        assert_eq!(git_tone.git_commit_tone, "concise");
        let git_language = SettingsService::new(support_dir.clone())
            .cycle_git_commit_language()
            .expect("cycle git commit language");
        assert_eq!(git_language.git_commit_language, "english");
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains("\"globalPrompt\": \"  Keep answers concise.  \""));
        assert!(updated.contains("\"gitCommitMessageStyleRules\": \"  Keep scope clear.  \""));

        let update = SettingsService::new(support_dir.clone())
            .toggle_update_enabled()
            .expect("toggle update");
        assert!(update.update_enabled);
        let update = SettingsService::new(support_dir.clone())
            .cycle_update_channel()
            .expect("cycle update channel");
        assert_eq!(update.update_channel, "beta");
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains("\"endpoint\": \"file:///tmp/latest.json\""));

        let pet = SettingsService::new(support_dir.clone())
            .toggle_pet_enabled()
            .expect("toggle pet enabled");
        assert!(!pet.pet_enabled);
        let pet = SettingsService::new(support_dir.clone())
            .toggle_pet_desktop_widget()
            .expect("toggle desktop pet");
        assert!(pet.pet_desktop_widget);
        let pet = SettingsService::new(support_dir.clone())
            .toggle_pet_static_mode()
            .expect("toggle static pet");
        assert!(pet.pet_static_mode);
        let pet = SettingsService::new(support_dir.clone())
            .toggle_pet_reminders()
            .expect("toggle pet reminders");
        assert!(pet.pet_reminders);
        let pet = SettingsService::new(support_dir.clone())
            .toggle_pet_sedentary_reminders()
            .expect("toggle sedentary reminders");
        assert!(pet.pet_sedentary_reminders);
        let pet = SettingsService::new(support_dir.clone())
            .toggle_pet_late_night_reminders()
            .expect("toggle late-night reminders");
        assert!(pet.pet_late_night_reminders);
        let pet = SettingsService::new(support_dir.clone())
            .set_pet_hydration_reminder_minutes("5")
            .expect("set hydration reminder interval");
        assert_eq!(pet.pet_hydration_reminder_minutes, "15");
        let pet = SettingsService::new(support_dir.clone())
            .set_pet_sedentary_reminder_minutes("180")
            .expect("set sedentary reminder interval");
        assert_eq!(pet.pet_sedentary_reminder_minutes, "180");
        let pet = SettingsService::new(support_dir.clone())
            .set_pet_late_night_reminder_minutes("999")
            .expect("set late-night reminder interval");
        assert_eq!(pet.pet_late_night_reminder_minutes, "240");
        let summary = SettingsService::new(support_dir.clone()).summary();
        assert_eq!(summary.pet_hydration_reminder_minutes, "15");
        assert_eq!(summary.pet_sedentary_reminder_minutes, "180");
        assert_eq!(summary.pet_late_night_reminder_minutes, "240");
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains("\"speechMode\": \"mixed\""));
        assert!(updated.contains("\"speechFrequency\": \"normal\""));
        assert!(updated.contains("\"customField\": \"keep-me\""));

        let speech = SettingsService::new(support_dir.clone())
            .cycle_pet_speech_mode()
            .expect("cycle pet speech mode");
        assert_eq!(speech.pet_speech_mode, "mixed");
        let speech = SettingsService::new(support_dir.clone())
            .cycle_pet_speech_frequency()
            .expect("cycle pet speech frequency");
        assert_eq!(speech.pet_speech_frequency, "normal");
        let speech = SettingsService::new(support_dir.clone())
            .toggle_pet_speech_llm_enabled()
            .expect("toggle pet speech llm");
        assert!(speech.pet_speech_llm_enabled);
        let speech = SettingsService::new(support_dir.clone())
            .toggle_pet_speech_quiet_during_work()
            .expect("toggle pet quiet work");
        assert!(!speech.pet_speech_quiet_during_work);
        let speech = SettingsService::new(support_dir.clone())
            .toggle_pet_speech_louder_at_night()
            .expect("toggle pet night speech");
        assert!(speech.pet_speech_louder_at_night);
        let speech = SettingsService::new(support_dir.clone())
            .toggle_pet_speech_mute_on_fullscreen()
            .expect("toggle pet fullscreen mute");
        assert!(!speech.pet_speech_mute_on_fullscreen);
        let speech = SettingsService::new(support_dir.clone())
            .toggle_pet_speech_quiet_hours()
            .expect("toggle pet quiet hours");
        assert!(speech.pet_speech_quiet_hours_enabled);
        let speech = SettingsService::new(support_dir.clone())
            .toggle_pet_speech_temporary_mute()
            .expect("toggle pet temp mute");
        assert!(speech.pet_speech_temporary_muted);
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains("\"speechProviderId\": \"api-openAICompatible-1\""));
        assert!(updated.contains("\"customPetSpeechField\": \"preserve\""));
        assert!(updated.contains("\"apiKey\": \"secret-value\""));

        let sleep = SettingsService::new(support_dir.clone())
            .set_sleep_mode("powerAdapterOnly")
            .expect("set sleep mode");
        assert_eq!(sleep.sleep_mode, "powerAdapterOnly");
        crate::config::flush_all_config_writes();
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        let updated: serde_json::Value = serde_json::from_str(&updated).expect("updated json");
        assert_eq!(
            updated.get("sleepMode").and_then(|value| value.as_str()),
            Some("powerAdapterOnly")
        );

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn accepts_all_gpui_shortcut_setting_ids() {
        let support_dir = temp_dir("settings-shortcuts");
        let service = SettingsService::new(support_dir.clone());
        for shortcut_id in [
            "view.terminal",
            "view.files",
            "view.review",
            "project.create",
            "project.open_folder",
            "settings.open",
            "task.create",
            "sidebar.projects.toggle",
            "sidebar.tasks.toggle",
            "assistant.git.open",
            "assistant.files.open",
            "assistant.ai.open",
            "assistant.ssh.open",
            "terminal.split.create",
            "editor.save",
            "editor.search",
            "close.active",
            "panel.git",
            "panel.ai",
            "terminal.split",
        ] {
            let summary = service
                .set_shortcut(shortcut_id, "Cmd+Shift+P")
                .expect("set shortcut");
            assert_eq!(
                summary.shortcuts.get(shortcut_id),
                Some(&"Cmd+Shift+P".to_string())
            );
            let summary = service.reset_shortcut(shortcut_id).expect("reset shortcut");
            assert!(!summary.shortcuts.contains_key(shortcut_id));
        }

        assert!(
            service
                .set_shortcut("unsupported.shortcut", "Cmd+P")
                .is_err()
        );
        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn update_channel_keeps_managed_endpoint_in_sync() {
        let support_dir = temp_dir("settings-update-channel");
        fs::write(
            support_dir.join("settings.json"),
            r#"
            {
              "update": {
                "enabled": true,
                "channel": "stable",
                "endpoint": "https://github.com/duxweb/codux/releases/latest/download/latest.json"
              }
            }
            "#,
        )
        .expect("settings");

        let service = SettingsService::new(support_dir.clone());
        let summary = service
            .set_update_channel("beta")
            .expect("set beta channel");
        assert_eq!(summary.update_channel, "beta");
        crate::config::flush_all_config_writes();
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains(
            "\"endpoint\": \"https://raw.githubusercontent.com/LChJo/codux/main/updates/beta/latest.json\""
        ));

        let summary = service
            .set_update_channel("stable")
            .expect("set stable channel");
        assert_eq!(summary.update_channel, "stable");
        crate::config::flush_all_config_writes();
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains(
            "\"endpoint\": \"https://raw.githubusercontent.com/LChJo/codux/main/updates/stable/latest.json\""
        ));

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn update_channel_keeps_raw_endpoint_in_sync() {
        let support_dir = temp_dir("settings-update-channel-raw");
        fs::write(
            support_dir.join("settings.json"),
            r#"
            {
              "update": {
                "enabled": true,
                "channel": "stable",
                "endpoint": "https://raw.githubusercontent.com/duxweb/codux/main/updates/stable/latest.json"
              }
            }
            "#,
        )
        .expect("settings");

        let service = SettingsService::new(support_dir.clone());
        let summary = service
            .set_update_channel("beta")
            .expect("set beta channel");
        assert_eq!(summary.update_channel, "beta");
        crate::config::flush_all_config_writes();
        let updated = fs::read_to_string(support_dir.join("settings.json")).expect("updated");
        assert!(updated.contains(
            "\"endpoint\": \"https://raw.githubusercontent.com/LChJo/codux/main/updates/beta/latest.json\""
        ));

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn disabled_parent_update_endpoint_is_migrated_on_read() {
        let support_dir = temp_dir("settings-migrate-fork-update");
        fs::write(support_dir.join("settings.json"), r#"{"update":{
            "enabled":false,"channel":"beta",
            "endpoint":"https://raw.githubusercontent.com/duxweb/codux/main/updates/beta/latest.json"
        }}"#).unwrap();
        let settings = AppSettingsStore::from_support_dir(support_dir.clone()).snapshot();
        assert!(!settings.update.enabled);
        assert_eq!(
            settings.update.endpoint,
            "https://raw.githubusercontent.com/LChJo/codux/main/updates/beta/latest.json"
        );
        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn empty_remote_relay_url_uses_global_relay_preset() {
        let support_dir = temp_dir("settings-remote-empty-url");
        fs::write(
            support_dir.join("settings.json"),
            r#"
            {
              "remote": {
                "isEnabled": false,
                "relayUrl": "   "
              }
            }
            "#,
        )
        .expect("settings");

        let service = SettingsService::new(support_dir.clone());
        let summary = service.summary();
        assert_eq!(summary.remote_relay_preset, "global");
        assert_eq!(
            summary.remote_relay_url,
            crate::remote::GLOBAL_RELAY_SERVER_URL
        );

        let service = crate::runtime_state::RuntimeService::new(support_dir.clone());
        let (updated, remote) = service
            .set_remote_relay_url("")
            .expect("update remote server");
        assert_eq!(updated.remote_relay_preset, "global");
        assert_eq!(
            updated.remote_relay_url,
            crate::remote::GLOBAL_RELAY_SERVER_URL
        );
        assert_eq!(remote.relay, crate::remote::GLOBAL_RELAY_SERVER_URL);

        let (updated, remote) = service
            .set_remote_relay_preset("global")
            .expect("set global relay");
        assert_eq!(updated.remote_relay_preset, "global");
        assert_eq!(
            updated.remote_relay_url,
            crate::remote::GLOBAL_RELAY_SERVER_URL
        );
        assert_eq!(remote.relay, crate::remote::GLOBAL_RELAY_SERVER_URL);

        let (updated, remote) = service
            .set_remote_relay_url("https://relay.example")
            .expect("set custom relay");
        assert_eq!(updated.remote_relay_preset, "custom");
        assert_eq!(updated.remote_relay_url, "https://relay.example");
        assert_eq!(remote.relay, "https://relay.example");

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn remote_relay_preset_is_not_overridden_by_existing_relay_url() {
        let support_dir = temp_dir("settings-remote-preset-primary");
        let relay_url = relay_url_for_test_preset("china-tencent");
        fs::write(
            support_dir.join("settings.json"),
            serde_json::to_string_pretty(&serde_json::json!({
                "remote": {
                    "isEnabled": true,
                    "relayPreset": "custom",
                    "relayUrl": relay_url
                }
            }))
            .expect("settings json"),
        )
        .expect("settings");

        let summary = SettingsService::new(support_dir.clone()).summary();
        assert_eq!(summary.remote_relay_preset, "custom");
        assert_eq!(summary.remote_relay_url, relay_url);

        let service = crate::runtime_state::RuntimeService::new(support_dir.clone());
        let (updated, remote) = service
            .set_remote_relay_preset("custom")
            .expect("set custom relay");
        assert_eq!(updated.remote_relay_preset, "custom");
        assert_eq!(updated.remote_relay_url, relay_url);
        assert_eq!(remote.relay, relay_url);

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn remote_relay_preset_migrates_from_url_when_missing() {
        let support_dir = temp_dir("settings-remote-preset-migration");
        let relay_url = relay_url_for_test_preset("china-tencent");
        fs::write(
            support_dir.join("settings.json"),
            serde_json::to_string_pretty(&serde_json::json!({
                "remote": {
                    "isEnabled": true,
                    "relayUrl": relay_url
                }
            }))
            .expect("settings json"),
        )
        .expect("settings");

        let summary = SettingsService::new(support_dir.clone()).summary();
        assert_eq!(summary.remote_relay_preset, "china-tencent");
        assert_eq!(summary.remote_relay_url, relay_url);

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn missing_remote_relay_url_uses_global_relay_preset() {
        let support_dir = temp_dir("settings-remote-missing-url");
        fs::write(
            support_dir.join("settings.json"),
            r#"
            {
              "remote": {
                "isEnabled": true
              }
            }
            "#,
        )
        .expect("settings");

        let summary = SettingsService::new(support_dir.clone()).summary();
        assert_eq!(summary.remote_relay_preset, "global");
        assert_eq!(
            summary.remote_relay_url,
            crate::remote::GLOBAL_RELAY_SERVER_URL
        );

        let service = crate::runtime_state::RuntimeService::new(support_dir.clone());
        let (updated, remote) = service
            .set_remote_relay_preset("invalid")
            .expect("set relay preset");
        assert_eq!(updated.remote_relay_preset, "global");
        assert_eq!(
            updated.remote_relay_url,
            crate::remote::GLOBAL_RELAY_SERVER_URL
        );
        assert_eq!(remote.relay, crate::remote::GLOBAL_RELAY_SERVER_URL);

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn provider_summary_defaults_memory_extraction_to_true_when_key_missing() {
        // The summary must agree with the engine's serde default
        // (`AIProviderSettings::use_for_memory_extraction` = default_true),
        // otherwise providers created before the flag existed vanish from the
        // extraction-provider picker while the engine still considers them.
        let raw = serde_json::json!({
            "id": "api-legacy-1",
            "kind": "openAICompatible",
            "displayName": "Legacy",
            "isEnabled": true,
            "model": "model",
            "baseUrl": "https://example.test/v1"
        });
        let summary = provider_summary(&raw).expect("provider object");
        assert!(summary.memory_extraction);

        let raw = serde_json::json!({
            "id": "api-opted-out",
            "kind": "openAICompatible",
            "displayName": "Opted Out",
            "isEnabled": true,
            "useForMemoryExtraction": false
        });
        let summary = provider_summary(&raw).expect("provider object");
        assert!(!summary.memory_extraction);
    }

    #[test]
    fn memory_provider_picker_lists_legacy_providers_without_flag() {
        // End to end through the summary the UI reads: a provider whose JSON
        // lacks `useForMemoryExtraction` must still be offered as an
        // extraction-provider option.
        let support_dir = temp_dir("settings-memory-picker-legacy");
        let settings_path = support_dir.join("settings.json");
        fs::write(
            &settings_path,
            serde_json::json!({
                "ai": {
                    "providers": [
                        {
                            "id": "api-legacy-1",
                            "kind": "openAICompatible",
                            "displayName": "Legacy Provider",
                            "isEnabled": true,
                            "model": "model",
                            "baseUrl": "https://example.test/v1",
                            "apiKey": "key"
                        }
                    ]
                }
            })
            .to_string(),
        )
        .expect("write settings");
        crate::config::flush_all_config_writes();

        let summary = SettingsService::new(support_dir.clone()).summary();
        let provider = summary.ai_providers.first().expect("provider");
        assert!(provider.memory_extraction);

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn kimi_provider_uses_moonshot_anthropic_defaults() {
        let support_dir = temp_dir("settings-kimi-provider");
        let summary = SettingsService::new(support_dir.clone())
            .add_ai_provider("kimi")
            .expect("add kimi provider");

        let provider = summary.ai_providers.first().expect("kimi provider");
        assert_eq!(provider.kind, "kimi");
        assert_eq!(provider.display_name, "Kimi API");
        assert_eq!(provider.model, "kimi-k3");
        assert_eq!(provider.base_url, "https://api.moonshot.cn/anthropic");
        assert!(provider.enabled);
        assert!(provider.memory_extraction);

        fs::remove_dir_all(support_dir).ok();
    }

    #[test]
    fn kimi_code_provider_uses_membership_api_defaults() {
        let support_dir = temp_dir("settings-kimi-code-provider");
        let summary = SettingsService::new(support_dir.clone())
            .add_ai_provider("kimiCode")
            .expect("add kimi code provider");

        let provider = summary.ai_providers.first().expect("kimi code provider");
        assert_eq!(provider.kind, "kimiCode");
        assert_eq!(provider.display_name, "Kimi Code");
        assert_eq!(provider.model, "kimi-for-coding");
        assert_eq!(provider.base_url, "https://api.kimi.com/coding/");
        assert!(provider.enabled);
        assert!(provider.memory_extraction);

        fs::remove_dir_all(support_dir).ok();
    }

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("codux-gpui-{label}-{nanos}"));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn relay_url_for_test_preset(key: &str) -> &'static str {
        crate::remote::remote_relay_presets()
            .iter()
            .find(|preset| preset.key == key)
            .expect("relay preset")
            .url
            .as_str()
    }
}
