use super::*;

impl CoduxApp {
    pub(in crate::app) fn toggle_project_column(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.project_column_collapsed = !self.project_column_collapsed;
        self.invalidate_project_shell(cx);
    }

    pub(in crate::app) fn toggle_task_column(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.task_column_collapsed = !self.task_column_collapsed;
        self.invalidate_project_shell(cx);
    }

    pub(in crate::app) fn close_active_workspace_item(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.workspace_view == WorkspaceView::Desktop {
            self.exit_desktop(window, cx);
            return;
        }
        let selected_project_missing = self
            .state
            .selected_project
            .as_ref()
            .is_some_and(|project| self.runtime_service.project_root_missing(&project.id));
        if selected_project_missing {
            self.close_selected_project(window, cx);
            return;
        }

        match self.workspace_view {
            WorkspaceView::Terminal => {
                // In split mode, if the file editor holds focus, Cmd+W closes the
                // active file tab (and the split collapses once the last one is
                // gone) instead of closing the terminal.
                let close_split_file = self.workspace_split == Some(WorkspaceSplitKind::FileEditor)
                    && self.active_file_editor_tab.is_some()
                    && self.active_file_editor_split_focused(window, cx);
                if close_split_file {
                    if let Some(relative_path) = self.active_file_editor_tab.clone() {
                        self.close_file_editor_tab(relative_path, window, cx);
                        self.status_message = "file tab closed".to_string();
                    }
                } else {
                    self.confirm_or_close_active_terminal_target(window, cx);
                }
            }
            WorkspaceView::Files => {
                if let Some(relative_path) = self.active_file_editor_tab.clone() {
                    self.close_file_editor_tab(relative_path, window, cx);
                    self.status_message = "file tab closed".to_string();
                } else if self.selected_file_entry.take().is_some() {
                    self.file_preview = "select a file to preview it".to_string();
                    self.file_editable = false;
                    self.file_dirty = false;
                    self.status_message = "file preview closed".to_string();
                } else {
                    self.status_message = "no active file preview".to_string();
                }
                self.invalidate_file_panel(cx);
            }
            WorkspaceView::Review => {
                self.status_message = "no active review item to close".to_string();
                self.invalidate_git_panel(cx);
            }
            WorkspaceView::Desktop => self.close_remote_desktop(cx),
            WorkspaceView::Stats => {
                self.set_workspace_view(WorkspaceView::Terminal, window, cx);
            }
            WorkspaceView::Triggers => {
                if let Some(id) = self.trigger_workspace.selected.clone() {
                    self.exit_trigger_terminal(&id, cx);
                }
            }
            WorkspaceView::Blackboard => {
                let component = self.blackboard.selected;
                let mut layout = self.blackboard_layout();
                layout.close(component);
                self.save_blackboard_layout(layout, cx);
            }
        }
    }

    pub(in crate::app) fn set_workspace_view(
        &mut self,
        view: WorkspaceView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.workspace_view == WorkspaceView::Desktop && view != self.workspace_view {
            self.close_remote_desktop(cx);
        } else if view == WorkspaceView::Desktop && view != self.workspace_view {
            self.machine.last_page = Some(self.workspace_view);
        }
        if self.workspace_view != view {
            self.clear_codux_tooltip(cx);
            if view == WorkspaceView::Review {
                self.git_review_sidebar_open = true;
            }
        }
        self.workspace_view = view;
        if view != WorkspaceView::Blackboard {
            self.hide_blackboard_web(cx);
        }
        for pane in self.trigger_workspace.panes.values() {
            pane.view.update(cx, |terminal, cx| {
                terminal.set_render_visible(view == WorkspaceView::Triggers, cx)
            });
        }
        match view {
            WorkspaceView::Desktop => {
                self.assistant_panel = None;
                self.root_focus_handle(cx).focus(window, cx);
                self.open_remote_desktop(window, cx);
            }
            WorkspaceView::Blackboard => {
                self.assistant_panel = None;
                self.tick_blackboard(cx);
            }
            WorkspaceView::Files => {
                self.assistant_panel = Some(AssistantPanel::FileManager);
                self.refresh_files_panel_state_async(cx);
            }
            WorkspaceView::Review => {
                self.assistant_panel = None;
                self.refresh_git_panel_state_async(cx);
                if self.active_git_comparison().is_some() {
                    self.refresh_git_review(cx);
                }
                self.ensure_selected_git_review_file_loaded_async(cx);
            }
            WorkspaceView::Stats => {
                self.assistant_panel = None;
                self.refresh_stats_workspace_data(false, cx);
            }
            WorkspaceView::Triggers => {
                self.assistant_panel = None;
                if self.runtime_service.machine_identity().is_some() {
                    self.load_machine_triggers(cx);
                } else {
                    self.initialize_trigger_terminals(cx);
                }
            }
            WorkspaceView::Terminal => {
                self.activate_first_terminal();
                self.focus_active_terminal(window, cx);
            }
        }
        self.invalidate_workspace(cx);
        self.invalidate_ui_region(cx, UiRegion::Root);
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn show_stats_workspace_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.workspace_view == WorkspaceView::Stats {
            self.set_workspace_view(WorkspaceView::Terminal, window, cx);
        } else {
            self.set_workspace_view(WorkspaceView::Stats, window, cx);
        }
    }

    pub(in crate::app) fn refresh_stats_workspace_data(
        &mut self,
        _show_progress: bool,
        cx: &mut Context<Self>,
    ) {
        if self.runtime_service.machine_identity().is_some() {
            self.load_machine_stats(cx);
            return;
        }
        if let Err(error) = self.runtime_service.refresh_global_ai_history_sources() {
            self.status_message = format!("failed to refresh usage history: {error}");
        }
        self.invalidate_ui(cx, [UiRegion::WorkspaceBody, UiRegion::StatusBar]);
    }

    pub(in crate::app) fn set_stats_time_range(
        &mut self,
        range: StatsTimeRange,
        cx: &mut Context<Self>,
    ) {
        if self.stats_time_range == range {
            return;
        }
        self.stats_time_range = range;
        if self.runtime_service.machine_identity().is_some() {
            self.load_machine_stats(cx);
        }
        self.invalidate_ui(cx, [UiRegion::WorkspaceBody]);
    }

    pub(in crate::app) fn set_settings_pane(&mut self, pane: SettingsPane, cx: &mut Context<Self>) {
        self.active_settings_pane = pane;
        if pane == SettingsPane::Wsl {
            self.load_wsl_distribution_catalog(cx);
        }
        self.invalidate_ui_region(cx, UiRegion::Root);
    }

    pub(in crate::app) fn toggle_assistant_panel(
        &mut self,
        panel: AssistantPanel,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if panel == AssistantPanel::Git {
            if self.workspace_view == WorkspaceView::Review {
                self.git_review_sidebar_open = !self.git_review_sidebar_open;
            } else {
                self.git_sidebar_pinned = !self.git_sidebar_pinned;
                if self.git_sidebar_pinned {
                    self.refresh_git_panel_state_async(cx);
                }
            }
            self.invalidate_workspace(cx);
            return;
        }
        self.assistant_panel = if self.assistant_panel == Some(panel) {
            None
        } else {
            Some(panel)
        };
        if self.assistant_panel == Some(panel) {
            self.refresh_assistant_panel_state(panel, cx);
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::WorkspaceChrome,
                UiRegion::WorkspaceAssistant,
                UiRegion::AIStatsSidebar,
                UiRegion::ServerInfoSidebar,
                UiRegion::SshSidebar,
                UiRegion::DbSidebar,
                UiRegion::FileSidebar,
                UiRegion::GitSidebar,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn git_sidebar_visible(&self) -> bool {
        match self.workspace_view {
            WorkspaceView::Review => self.git_review_sidebar_open,
            _ => self.git_sidebar_pinned,
        }
    }

    pub(in crate::app) fn refresh_assistant_panel_state(
        &mut self,
        panel: AssistantPanel,
        cx: &mut Context<Self>,
    ) {
        match panel {
            AssistantPanel::AIStats => {
                self.refresh_ai_stats_panel_async(cx);
            }
            AssistantPanel::ServerInfo => {
                self.refresh_server_info_panel(cx);
            }
            AssistantPanel::Ssh => {
                self.state.ssh = self.runtime_service.reload_ssh(self.runtime.root.clone());
                self.normalize_selected_ssh_profile();
            }
            AssistantPanel::DB => {
                self.reload_selected_project_db();
                self.normalize_selected_db_profile();
            }
            AssistantPanel::FileManager => {
                self.refresh_files_panel_state_async(cx);
            }
            AssistantPanel::Git => {
                self.refresh_git_panel_state_async(cx);
            }
        }
    }
}
