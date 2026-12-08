use super::options::*;
use super::widgets::*;
use super::*;
use codux_terminal_core::VtBackendKind;

pub(super) fn settings_general_pane(
    settings: &SettingsSummary,
    pending_restart_language: Option<&str>,
    terminal_font_families: &[String],
    update: &UpdateSummary,
    vt_backend_reports: &[(VtBackendKind, Option<String>)],
    status_message: &str,
    window: &mut Window,
    cx: &mut Context<CoduxApp>,
) -> AnyElement {
    let language = settings.language.as_str();
    let visible_language = pending_restart_language.unwrap_or(language);
    settings_form(vec![
        settings_card(
            None,
            None,
            vec![
                settings_row(
                    settings_text(language, "settings.language", "Language"),
                    Some(settings_text(
                        language,
                        "settings.language.restart_message",
                        "Restart Codux to apply the selected language.",
                    )),
                    settings_select_impl(
                        "settings-language",
                        visible_language,
                        language_options(language),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_language(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.dock_badge", "Dock Badge"),
                    None,
                    settings_toggle(
                        "settings-dock-badge",
                        settings.shows_dock_badge,
                        cx,
                        |app, window, cx| app.toggle_dock_badge(window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.sleep_prevention", "Prevent System Sleep"),
                    Some(settings_text(
                        language,
                        "settings.sleep_prevention.help",
                        "Allows the display to turn off, but prevents this device from idle sleeping while enabled.",
                    )),
                    settings_select_impl(
                        "settings-sleep-mode",
                        &settings.sleep_mode,
                        sleep_mode_options(language),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_sleep_mode(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.file_open_default", "File Open Default"),
                    Some(settings_text(
                        language,
                        "settings.file_open_default.help",
                        "Used when opening files outside the Files view.",
                    )),
                    settings_select_impl(
                        "settings-file-open-default",
                        &settings.file_open_default,
                        file_open_default_options(language),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_file_open_default(value, window, cx),
                    ),
                )
                .into_any_element(),
            ],
            cx,)
        .into_any_element(),
        settings_card(
            None,
            None,
            vec![
                settings_row(
                    settings_text(language, "settings.git_auto_refresh", "Git Auto Refresh"),
                    None,
                    settings_select_impl(
                        "settings-git-refresh",
                        &settings.git_refresh,
                        git_refresh_options(),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_git_refresh(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.ai_auto_refresh", "AI Auto Refresh"),
                    None,
                    settings_select_impl(
                        "settings-ai-refresh",
                        &settings.ai_refresh,
                        ai_refresh_options(),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_ai_refresh(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(
                        language,
                        "settings.ai_background_refresh",
                        "AI Background Refresh",
                    ),
                    None,
                    settings_select_impl(
                        "settings-ai-background-refresh",
                        &settings.ai_background_refresh,
                        ai_background_refresh_options(),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_ai_background_refresh(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.ai_statistics_mode", "AI Statistics Mode"),
                    None,
                    settings_select_impl(
                        "settings-statistics-mode",
                        &settings.statistics_mode,
                        statistics_mode_options(language),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_statistics_mode(value, window, cx),
                    ),
                )
                .into_any_element(),
            ],
            cx,)
        .into_any_element(),
        settings_card(
            Some(settings_text(language, "settings.terminal_text", "Terminal Text")),
            None,
            vec![
                settings_row(
                    settings_text(language, "settings.terminal_font_family", "Terminal Font"),
                    Some(settings_text(
                        language,
                        "settings.terminal_font_family.help",
                        "Only monospaced fonts are shown to keep terminal layout accurate.",
                    )),
                    settings_select_impl(
                        "settings-terminal-font-family",
                        &settings.terminal_font_family,
                        terminal_font_family_options(
                            language,
                            &settings.terminal_font_family,
                            terminal_font_families,
                        ),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_terminal_font_family(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.terminal_font_size", "Terminal Font Size"),
                    None,
                    settings_select_impl(
                        "settings-terminal-font-size",
                        &settings.terminal_font_size,
                        terminal_font_size_options(),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_terminal_font_size(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.terminal_line_height", "Terminal Line Height"),
                    None,
                    settings_select_impl(
                        "settings-terminal-line-height",
                        &settings.terminal_line_height,
                        terminal_line_height_options(),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_terminal_line_height(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.terminal_padding", "Terminal Padding"),
                    None,
                    settings_select_impl(
                        "settings-terminal-padding",
                        &settings.terminal_padding,
                        terminal_padding_options(),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_terminal_padding(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.terminal_scrollback", "Terminal Scrollback"),
                    Some(settings_text(
                        language,
                        "settings.terminal_scrollback.help",
                        "Limit terminal scrollback and restored output to reduce long-session memory usage.",
                    )),
                    settings_select_impl(
                        "settings-terminal-scrollback",
                        &settings.terminal_scrollback_lines,
                        terminal_scrollback_options(language),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_terminal_scrollback_lines(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.terminal_shell", "Terminal Shell"),
                    Some(settings_text(
                        language,
                        "settings.terminal_shell.help",
                        "Applies to newly opened terminals.",
                    )),
                    settings_select_impl(
                        "settings-terminal-shell",
                        &settings.terminal_shell,
                        terminal_shell_options(language, &settings.terminal_shell),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_terminal_shell(value, window, cx),
                    ),
                )
                .into_any_element(),
                terminal_vt_backend_row(settings, vt_backend_reports, status_message, cx),
                settings_row(
                    settings_text(
                        language,
                        "settings.terminal_paste_images_as_paths",
                        "Paste Images as Paths",
                    ),
                    Some(settings_text(
                        language,
                        "settings.terminal_paste_images_as_paths.help",
                        "When pasting an image into a terminal, save it to a temporary file and paste the local path instead of image data.",
                    )),
                    settings_toggle(
                        "settings-terminal-paste-images-as-paths",
                        settings.terminal_paste_images_as_paths,
                        cx,
                        |app, window, cx| app.toggle_terminal_paste_images_as_paths(window, cx),
                    ),
                )
                .into_any_element(),
            ],
            cx,)
        .into_any_element(),
        settings_card(
            Some(settings_text(language, "settings.update.section", "Updates")),
            Some(settings_text(
                language,
                "settings.update.description",
                "Updates are checked from the selected GitHub Release channel.",
            )),
            vec![
                settings_row(
                    settings_text(language, "settings.update.enabled", "Enable Update Checks"),
                    None,
                    settings_toggle(
                        "settings-update-enabled",
                        settings.update_enabled,
                        cx,
                        |app, window, cx| app.toggle_update_enabled(window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.update.channel", "Update Channel"),
                    None,
                    settings_select_impl(
                        "settings-update-channel",
                        &settings.update_channel,
                        update_channel_options(language),
                        window,
                        cx,
                        language,
                        |app, value, window, cx| app.set_update_channel(value, window, cx),
                    ),
                )
                .into_any_element(),
                settings_row(
                    settings_text(language, "settings.update.status", "Update Status"),
                    Some(update_status_text(update, language)),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(settings_small_button_state(
                            "settings-check-update",
                            settings_text(language, "about.updates", "Check for Updates"),
                            false,
                            false,
                            cx,
                            |app, _event, window, cx| app.open_update_dialog_window(window, cx),
                        ))
                        .into_any_element(),
                )
                .into_any_element(),
            ],
            cx,)
        .into_any_element(),
    ])
    .into_any_element()
}

pub(super) fn update_status_text(update: &UpdateSummary, language: &str) -> String {
    if let Some(error) = &update.error {
        return format!(
            "{}: {error}",
            settings_text(
                language,
                "settings.update.status.error",
                "Update check failed"
            )
        );
    }
    if let Some(version) = &update.latest_version {
        if !update.available {
            return settings_text(
                language,
                "settings.update.status.latest_format",
                "Current version %@ is up to date.",
            )
            .replace("%@", env!("CARGO_PKG_VERSION"));
        }
        let notes = update.notes_preview.trim();
        let available = settings_text(
            language,
            "settings.update.status.available_format",
            "Version %@ is available. Current version: %@.",
        )
        .replacen("%@", version, 1)
        .replacen("%@", env!("CARGO_PKG_VERSION"), 1);
        if notes.is_empty() {
            return available;
        }
        return format!("{available} · {notes}");
    }
    if update.enabled {
        String::new()
    } else {
        settings_text(
            language,
            "settings.update.status.disabled",
            "Update checks are turned off.",
        )
    }
}

const VT_BACKEND: &str = "settings.terminal_vt_backend";

struct VtBackendUi {
    selected: String,
    options: Vec<CoduxSelectOption>,
    description: String,
}

impl VtBackendUi {
    fn new(
        locale: &str,
        preference: &str,
        unavailable: Option<&str>,
        reports: &[(VtBackendKind, Option<String>)],
    ) -> Self {
        let message = |suffix: &str, fallback: &str| {
            translate(locale, &format!("{VT_BACKEND}.{suffix}"), fallback)
        };
        let alacritty = CoduxSelectOption::new(
            "alacritty",
            message("alacritty", "Alacritty (default · stable)"),
        );
        let mut ghostty =
            CoduxSelectOption::new("ghostty", message("ghostty", "Ghostty (experimental)"));
        ghostty.disabled = unavailable.is_some();
        let mut lines = vec![message(
            "help",
            "New terminals only. Existing terminals are unaffected. Ghostty is experimental.",
        )];
        if preference == "ghostty" {
            lines.push(message("preference_ghostty", "Preference: Ghostty"));
        }
        let reason = |reason: &str| match reason {
            "backend-unavailable" => {
                message("unavailable", "Ghostty is not included in this build.")
            }
            _ => message("initialization_failed", "Ghostty initialization failed."),
        };
        if let Some(unavailable) = unavailable {
            lines.push(reason(unavailable));
            lines.push(message(
                "new_alacritty",
                "New terminals use Alacritty in this build.",
            ));
        }
        let mut actual = Vec::new();
        for (kind, fallback) in reports {
            let name = match kind {
                VtBackendKind::Alacritty => "Alacritty",
                VtBackendKind::Ghostty => "Ghostty",
            };
            let mut line = format!(
                "{}: {name}",
                message("actual", "Actual local session backend")
            );
            if let Some(fallback) = fallback {
                line.push_str(" · ");
                line.push_str(&reason(fallback));
                line.push_str(&format!(" ({fallback})"));
            }
            if !actual.contains(&line) {
                actual.push(line);
            }
        }
        actual.sort();
        lines.extend(actual);
        Self {
            selected: preference.to_owned(),
            options: vec![alacritty, ghostty],
            description: lines.join("\n"),
        }
    }

    fn append_feedback(&mut self, locale: &str, status: &str) {
        if let Some(feedback) = vt_backend_feedback(locale, status) {
            self.description.push('\n');
            self.description.push_str(&feedback);
        }
    }
}

fn vt_backend_feedback(locale: &str, status: &str) -> Option<String> {
    if status == "saving terminal VT backend preference" {
        Some(translate(
            locale,
            "settings.terminal_vt_backend.saving",
            "Saving VT backend preference…",
        ))
    } else if status.starts_with("terminal VT backend preference saved: ") {
        Some(translate(
            locale,
            "settings.terminal_vt_backend.saved",
            "VT backend preference saved.",
        ))
    } else if let Some(error) =
        status.strip_prefix("failed to save settings: terminal VT backend preference: ")
    {
        Some(format!(
            "{}: {error}",
            translate(
                locale,
                "settings.terminal_vt_backend.save_failed",
                "Failed to save VT backend preference"
            )
        ))
    } else {
        None
    }
}

fn terminal_vt_backend_row(
    settings: &SettingsSummary,
    reports: &[(VtBackendKind, Option<String>)],
    status_message: &str,
    cx: &mut Context<CoduxApp>,
) -> AnyElement {
    let unavailable = VtBackendKind::Ghostty.unavailable_reason();
    let locale = locale_from_language_setting(&settings.language);
    let mut state = VtBackendUi::new(&locale, &settings.terminal_vt_backend, unavailable, reports);
    state.append_feedback(&locale, status_message);
    render_vt_backend_row(state, &settings.language, cx, save_vt_backend_selection)
}

fn render_vt_backend_row(
    state: VtBackendUi,
    language: &str,
    cx: &mut Context<CoduxApp>,
    action: impl Fn(&mut CoduxApp, String, &mut Window, &mut Context<CoduxApp>) + 'static,
) -> AnyElement {
    settings_row(
        settings_text(language, VT_BACKEND, "VT Backend"),
        Some(state.description),
        settings_select_options(
            "settings-terminal-vt-backend",
            &state.selected,
            state.options,
            (false, language),
            cx,
            action,
        ),
    )
    .into_any_element()
}

fn save_vt_backend_selection(
    app: &mut CoduxApp,
    value: String,
    _: &mut Window,
    cx: &mut Context<CoduxApp>,
) {
    let selectable = value == "alacritty"
        || (value == "ghostty" && VtBackendKind::Ghostty.unavailable_reason().is_none());
    if selectable && app.state.settings.terminal_vt_backend != value {
        app.set_terminal_vt_backend(value, cx);
    }
}

#[cfg(all(test, windows))]
#[path = "general/vt_backend_native.rs"]
mod vt_backend_native;

#[cfg(test)]
const VT_BACKEND_KEYS: &[&str] = &[
    "settings.terminal_vt_backend",
    "settings.terminal_vt_backend.alacritty",
    "settings.terminal_vt_backend.ghostty",
    "settings.terminal_vt_backend.help",
    "settings.terminal_vt_backend.preference_ghostty",
    "settings.terminal_vt_backend.unavailable",
    "settings.terminal_vt_backend.initialization_failed",
    "settings.terminal_vt_backend.new_alacritty",
    "settings.terminal_vt_backend.actual",
    "settings.terminal_vt_backend.creation_fallback",
    "settings.terminal_vt_backend.saving",
    "settings.terminal_vt_backend.saved",
    "settings.terminal_vt_backend.save_failed",
];

#[cfg(test)]
mod vt_backend_tests {
    use super::*;
    use codux_terminal_core::VtBackendKind;

    #[test]
    fn terminal_vt_backend_ui_states() {
        let unavailable = crate::app::vt_backend_test_support::ghostty_unavailable();
        assert_eq!(VtBackendKind::Alacritty.unavailable_reason(), None);
        let actual = VtBackendUi::new("en", "alacritty", unavailable, &[]);
        assert_eq!(actual.selected, "alacritty");
        assert!(!actual.options[0].disabled);
        assert_eq!(actual.options[1].disabled, unavailable.is_some());
        assert!(actual.description.contains("New terminals"));
        assert!(!actual.description.contains("Actual local session backend"));
        match unavailable {
            None => {
                assert!(!actual.description.contains("not included"));
                assert!(!actual.description.contains("initialization failed"));
                let active = VtBackendUi::new("en", "ghostty", None, &[(VtBackendKind::Ghostty, None)]);
                assert_eq!(active.selected, "ghostty");
                assert!(!active.options[1].disabled);
                assert!(active.description.contains("Preference: Ghostty"));
                assert!(active.description.contains("Actual local session backend: Ghostty"));
            }
            Some("backend-unavailable") => assert!(actual.description.contains("not included")),
            Some(_) => assert!(actual.description.contains("Ghostty initialization failed")),
        }
        let stable = VtBackendUi::new("en", "alacritty", Some("backend-unavailable"), &[]);
        assert_eq!(stable.selected, "alacritty");
        assert!(!stable.options[0].disabled);
        assert!(stable.options[1].disabled);
        assert!(stable.description.contains("not included"));
        assert!(stable.description.contains("New terminals"));
        assert!(!stable.description.contains("Actual local session backend"));
        let fallback = VtBackendUi::new(
            "en",
            "ghostty",
            Some("backend-unavailable"),
            &[(VtBackendKind::Alacritty, Some("backend-unavailable".into()))],
        );
        assert_eq!(fallback.selected, "ghostty");
        assert!(fallback.description.contains("Preference: Ghostty"));
        assert!(
            fallback
                .description
                .contains("Actual local session backend: Alacritty")
        );
        assert!(fallback.options[1].disabled);
        assert!(!fallback.options[0].disabled);
        let available = VtBackendUi::new("en", "alacritty", None, &[]);
        assert!(!available.options[1].disabled);
        assert!(
            !available
                .description
                .contains("Actual local session backend")
        );
        let failed = VtBackendUi::new("en", "ghostty", Some("initialization-failed"), &[]);
        assert!(failed.options[1].disabled);
        assert!(failed.description.contains("Ghostty initialization failed"));
        let switched = VtBackendUi::new("en", "alacritty", Some("backend-unavailable"), &[]);
        assert!(!switched.description.contains("Preference: Ghostty"));
    }

    #[test]
    fn terminal_vt_backend_ui_feedback() {
        assert_eq!(
            vt_backend_feedback("en", "saving terminal VT backend preference").as_deref(),
            Some("Saving VT backend preference…")
        );
        assert_eq!(
            vt_backend_feedback("en", "terminal VT backend preference saved: alacritty").as_deref(),
            Some("VT backend preference saved.")
        );
        assert_eq!(
            vt_backend_feedback(
                "en",
                "failed to save settings: terminal VT backend preference: access denied"
            )
            .as_deref(),
            Some("Failed to save VT backend preference: access denied")
        );
        assert_eq!(
            vt_backend_feedback("en", "failed to save settings: unrelated error"),
            None
        );
    }

    #[test]
    fn terminal_vt_backend_ui_translations() {
        let bundle = codux_runtime::i18n::i18n_bundle();
        for locale in ["en", "zh-Hans", "ja", "ko"] {
            for key in VT_BACKEND_KEYS {
                assert!(
                    bundle.strings[locale]
                        .get(*key)
                        .is_some_and(|v| !v.is_empty()),
                    "{locale}: {key}"
                );
            }
        }
    }
}
