//! One local owner per native window. Every remote workspace has its own GPUI
//! entity and scoped RuntimeService, so asynchronous callbacks cannot paint a
//! different computer with the same file paths, project IDs or terminal IDs.
use super::*;
use codux_runtime::remote::ControllerLinkState;
use codux_runtime::runtime_state::{MachineHost, MachineKey};
use gpui::{Entity, WeakEntity};

#[derive(Default)]
struct SwitchGate {
    sequence: u64,
    pending: Option<(u64, MachineHost)>,
}

impl SwitchGate {
    fn begin(&mut self, host: MachineHost) -> u64 {
        self.sequence = self.sequence.wrapping_add(1);
        self.pending = Some((self.sequence, host));
        self.sequence
    }
    fn complete(&mut self, sequence: u64) -> Option<MachineHost> {
        if self.pending.as_ref()?.0 != sequence {
            return None;
        }
        self.pending.take().map(|(_, host)| host)
    }
    fn cancel(&mut self) {
        self.pending = None;
    }
}

#[derive(Default)]
pub(super) struct MachineWindow {
    owner: Option<WeakEntity<CoduxApp>>,
    directory: Vec<MachineHost>,
    verified: HashMap<MachineKey, MachineHost>,
    local_name: String,
    current: Option<MachineKey>,
    views: HashMap<MachineKey, Entity<CoduxApp>>,
    switch: SwitchGate,
    error: Option<(MachineHost, String)>,
    pub(super) detached: bool,
    pub(super) disconnected: bool,
    pub(super) last_page: Option<WorkspaceView>,
    pub(super) desktop: super::remote_desktop::DesktopSession,
    pub(super) stats: Option<super::workspace_stats::StatsWorkspaceSnapshot>,
    pub(super) stats_error: Option<String>,
    pub(super) stats_sequence: u64,
    profiles_revision: u64,
    pub(super) activity_sequence: u64,
    sessions_sequence: u64,
    refresh_worktrees: bool,
    pub(super) stats_settings: Option<codux_runtime::remote::WorkspaceSettings>,
}

impl MachineWindow {
    // Pairing records may predate a rename. Use the authenticated host.info
    // for display only, preserving the original target and pairing order.
    fn remember_host(&mut self, host: &MachineHost) {
        if let Some(row) = self.directory.iter_mut().find(|h| h.key() == host.key()) {
            *row = host.clone();
            self.verified.insert(host.key(), host.clone());
        }
    }

    fn refresh_directory(&mut self, mut hosts: Vec<MachineHost>) -> bool {
        self.verified
            .retain(|key, _| hosts.iter().any(|h| h.key() == *key));
        for row in &mut hosts {
            if let Some(verified) = self.verified.get(&row.key()) {
                *row = verified.clone();
            }
        }
        if self.directory == hosts {
            return false;
        }
        self.directory = hosts;
        true
    }

    pub(super) fn local(runtime: &RuntimeService) -> Self {
        Self {
            local_name: codux_runtime::remote::remote_host_name(),
            directory: runtime.machine_hosts(),
            ..Default::default()
        }
    }

    #[cfg(all(test, windows, feature = "smoke-loopback"))]
    pub(super) fn failed_candidate(&self) -> bool {
        self.error.is_some()
    }

    pub(super) fn active_view(&self) -> Option<Entity<CoduxApp>> {
        self.views.get(self.current.as_ref()?).cloned()
    }

    pub(super) fn toolbar_key(&self) -> (bool, bool, u64) {
        (self.disconnected, self.detached, self.desktop.generation)
    }

    pub(super) fn inactive(&self) -> bool {
        self.detached || self.current.is_some()
    }

    fn root(&self, app: &Entity<CoduxApp>) -> Entity<CoduxApp> {
        self.owner
            .as_ref()
            .and_then(WeakEntity::upgrade)
            .unwrap_or_else(|| app.clone())
    }

    pub(super) fn owner(&self) -> Option<Entity<CoduxApp>> {
        self.owner.as_ref().and_then(WeakEntity::upgrade)
    }
}

impl CoduxApp {
    pub(super) fn machine_name(&self) -> String {
        self.runtime_service
            .machine_identity()
            .map(|m| m.host.name.clone())
            .unwrap_or_else(|| self.machine.local_name.clone())
    }

    pub(super) fn machine_directory_changed(&mut self, hosts: Vec<MachineHost>) -> bool {
        self.machine.refresh_directory(hosts)
    }

    pub(super) fn refresh_machine_selector(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.project_column_view {
            view.update(cx, |_, cx| cx.notify());
        }
        self.invalidate_ui_region(cx, UiRegion::WorkspaceChrome);
        cx.notify();
    }

    fn leave_desktop_for_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.workspace_view == WorkspaceView::Desktop {
            self.exit_desktop(window, cx);
        }
        self.hide_blackboard_web(cx);
        self.clear_codux_tooltip(cx);
        self.root_focus_handle(cx).focus(window, cx);
    }

    fn suspend_machine(&mut self, cx: &mut Context<Self>) {
        self.remember_current_file_panel_state();
        self.machine.detached = true;
        self.machine.refresh_worktrees = false;
        self.machine.stats_sequence = self.machine.stats_sequence.wrapping_add(1);
        self.machine.activity_sequence = self.machine.activity_sequence.wrapping_add(1);
        self.detach_machine_triggers();
        self.task_column_refreshing = false;
        self.git_review_refreshing = false;
        self.file_panel_refreshing = false;
        self.file_editor_loading_states.clear();
        self.project_switch_generation = self.project_switch_generation.wrapping_add(1);
        self.hide_blackboard_web(cx);
        self.close_remote_desktop(cx);
        self.runtime_service.detach_machine();
        for pane in self.terminal_pane_registry.values() {
            pane.view
                .update(cx, |v, cx| v.set_render_visible(false, cx));
        }
        // Detach the views, not the PTYs. The next authenticated snapshot
        // determines which sessions are still alive when the user returns.
        self.terminal_pane_registry.clear();
        self.terminal_attach_in_flight.clear();
        self.terminal_layout_loading = false;
        for slot in self
            .terminals
            .iter_mut()
            .flat_map(|tab| &mut tab.panes)
            .chain(&mut self.collapsed_terminal_panes)
        {
            slot.pane = None;
        }
        self.terminal_restored_generation = None;
        self.terminal_restore_epoch = self.terminal_restore_epoch.wrapping_add(1);
        self.invalidate_terminal_workspace(cx);
    }

    fn commit_machine(
        &mut self,
        service: Option<RuntimeService>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let previous = self.machine.active_view();
        if let Some(previous) = previous {
            previous.update(cx, |app, cx| app.suspend_machine(cx));
        }
        self.machine.switch.cancel();
        self.machine.error = None;
        let Some(service) = service else {
            self.machine.current = None;
            self.invalidate_project_context(cx);
            self.refresh_machine_selector(cx);
            self.focus_current_machine(window, cx);
            return;
        };
        let host = &service.machine_identity().unwrap().host;
        self.machine.remember_host(host);
        let key = host.key();
        let state = service.machine_workspace_state(&self.state);
        let view = if let Some(view) = self.machine.views.get(&key) {
            view.clone()
        } else {
            let mut app = Self::new_auxiliary_window_from_state(
                state.clone(),
                self.runtime.clone(),
                service.clone(),
            );
            app.window_mode = AppWindowMode::Main;
            // The local entity owns lifecycle observers and host shutdown.
            app.main_window_close_handler_registered = true;
            app.machine.owner = Some(cx.entity().downgrade());
            app.machine.local_name = self.machine.local_name.clone();
            app.project_column_collapsed = self.project_column_collapsed;
            app.status_message = String::new();
            let entity = cx.new(|_| app);
            self.machine.views.insert(key.clone(), entity.clone());
            entity
        };
        self.machine.current = Some(key);
        let hosts = self.machine.directory.clone();
        let links = self.remote_link_states.clone();
        view.update(cx, |app, cx| {
            let previous_id = app.selected_project_id();
            let previous_worktree = app.state.worktrees.selected_worktree_id.clone();
            let selected = previous_id
                .clone()
                .filter(|id| state.projects.iter().any(|p| p.id == *id))
                .or_else(|| state.selected_project.as_ref().map(|p| p.id.clone()));
            app.machine.directory = hosts;
            app.machine.disconnected = false;
            app.machine.detached = false;
            app.remote_link_states = links;
            app.window_appearance = window.appearance();
            app.main_window_fullscreen = window.is_fullscreen();
            app.runtime_service = service;
            app.machine.stats = None;
            app.machine.stats_settings = None;
            app.machine.stats_error = None;
            app.state.notifications = state.notifications;
            app.state.pet = state.pet;
            app.state.daily_level = state.daily_level;
            app.state.ai_runtime_state = state.ai_runtime_state;
            app.pane_agent_lifecycle.clear();
            app.task_favorite_command_list_view = None;
            app.load_machine_commands(cx);
            app.load_machine_activity(cx);
            app.machine.profiles_revision = 0;
            app.state.ssh = state.ssh;
            app.state.db = state.db;
            app.state.projects = state.projects;
            app.state.settings = state.settings;
            // Terminal versions belong to this subscription. A new snapshot
            // may reuse a version from the retired view even in the same host.
            app.terminal_layout_cache.clear();
            app.terminal_layout_runtime_revision = None;
            if let Some(id) = selected {
                let _ = app.runtime_service.select_project(&id);
                if previous_id.as_deref() == Some(&id)
                    && let Some(wt) = previous_worktree
                {
                    let _ = app.runtime_service.select_worktree(&id, &wt);
                }
                app.select_project_after_state_reload(id, window, cx);
                app.restore_selected_project_terminal_layout_now(
                    app.project_switch_generation,
                    window,
                    cx,
                );
            } else {
                app.clear_machine_project(cx);
            }
            app.refresh_machine_selector(cx);
            app.reload_project_open_applications_async(cx);
            if app.workspace_view == WorkspaceView::Stats {
                app.load_machine_stats(cx);
            }
            if app.workspace_view == WorkspaceView::Triggers {
                app.load_machine_triggers(cx);
            }
            app.focus_current_machine(window, cx);
        });
        cx.notify();
    }

    fn clear_machine_project(&mut self, cx: &mut Context<Self>) {
        self.remember_current_file_panel_state();
        self.state.db = Default::default();
        self.state.selected_project = None;
        self.runtime_service.bind_machine_project(None);
        self.clear_current_worktree_ui_state();
        self.load_machine_profiles(cx);
        self.state.worktrees = Default::default();
        self.state.terminal_layout = Default::default();
        self.state.terminal_runtime = Default::default();
        self.terminals.clear();
        self.sync_project_list_state(cx);
        self.invalidate_project_context(cx);
    }

    fn focus_current_machine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.root_focus_handle(cx).focus(window, cx);
        if self.workspace_view == WorkspaceView::Terminal && self.state.selected_project.is_some() {
            self.focus_active_terminal(window, cx);
        }
        self.invalidate_workspace(cx);
    }

    pub(super) fn switch_machine(
        &mut self,
        target: Option<MachineHost>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(root) = self.machine.owner() {
            defer_codux_app_update(root, window, cx, move |app, window, cx| {
                app.switch_machine(target, window, cx)
            });
            return;
        }
        self.machine.switch.cancel();
        self.machine.error = None;
        if let Some(view) = self.machine.active_view() {
            if self.machine.current == target.as_ref().map(MachineHost::key)
                && !view.read(cx).machine.disconnected
                && view.read(cx).runtime_service.machine_connected()
            {
                cx.notify();
                return;
            }
            view.update(cx, |app, cx| app.leave_desktop_for_switch(window, cx));
        } else if target.is_none() {
            cx.notify();
            return;
        } else {
            self.leave_desktop_for_switch(window, cx);
        }
        let Some(target) = target else {
            self.commit_machine(None, window, cx);
            return;
        };
        let sequence = self.machine.switch.begin(target.clone());
        let service = self.runtime_service.clone();
        let handle = window.window_handle();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.connect_machine(target)
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r);
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |app, cx| {
                    if app.is_exiting {
                        return;
                    }
                    let Some(host) = app.machine.switch.complete(sequence) else {
                        return;
                    };
                    match result {
                        Ok(service)
                            if service.machine_connected()
                                && app
                                    .machine
                                    .directory
                                    .iter()
                                    .any(|row| row.key() == host.key()) =>
                        {
                            app.commit_machine(Some(service), window, cx)
                        }
                        Ok(_) => {
                            app.machine.error = Some((
                                host,
                                app.text("remote.machine.disconnected", "Connection lost"),
                            ))
                        }
                        Err(error) => app.machine.error = Some((host, error)),
                    }
                    cx.notify();
                });
            });
        })
        .detach();
    }
}

impl CoduxApp {
    pub(super) fn cancel_machine_switch(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(owner) = self.machine.owner() {
            return owner.update(cx, |app, cx| app.cancel_machine_switch(cx));
        }
        if self.machine.switch.pending.is_none() && self.machine.error.is_none() {
            return false;
        }
        self.machine.switch.cancel();
        self.machine.error = None;
        cx.notify();
        true
    }

    pub(super) fn machine_overlay(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let connecting = self.machine.switch.pending.as_ref().map(|(_, host)| host);
        let error = self.machine.error.as_ref();
        let offline = self
            .runtime_service
            .machine_identity()
            .filter(|_| self.machine.disconnected);
        let host = connecting
            .or_else(|| error.map(|(h, _)| h))
            .or_else(|| offline.map(|i| &i.host))?
            .clone();
        let title = if connecting.is_some() {
            self.text("remote.machine.switching", "Connecting to %@…")
        } else if offline.is_some() {
            self.text("remote.machine.lost", "Disconnected from %@")
        } else {
            self.text("remote.machine.failed", "Could not connect to %@")
        }
        .replace("%@", &host.name);
        let retry = host.clone();
        let current = offline.is_some();
        let actions = div()
            .flex()
            .gap_2()
            .justify_end()
            .when(connecting.is_none(), |row| {
                row.child(
                    Button::new("machine-retry")
                        .primary()
                        .small()
                        .label(self.text("remote.machine.retry", "Retry"))
                        .on_click(cx.listener(move |app, _, window, cx| {
                            app.switch_machine(Some(retry.clone()), window, cx)
                        })),
                )
            })
            .child(
                Button::new("machine-cancel")
                    .small()
                    .label(if current {
                        self.text("remote.machine.return", "Return to this computer")
                    } else {
                        self.text("remote.machine.cancel", "Cancel")
                    })
                    .on_click(cx.listener(move |app, _, window, cx| {
                        if current {
                            app.switch_machine(None, window, cx);
                        } else {
                            app.cancel_machine_switch(cx);
                        }
                    })),
            );
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.42))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .rounded_lg()
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().background)
                        .shadow_lg()
                        .w(px(396.))
                        .p_4()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .when(connecting.is_some(), |row| row.child(Spinner::new()))
                                .child(title),
                        )
                        .when_some(error, |body, (_, detail)| {
                            body.child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(detail.clone()),
                            )
                        })
                        .child(actions),
                )
                .into_any_element(),
        )
    }

    pub(super) fn shutdown_machine_views(&mut self, cx: &mut Context<Self>) {
        self.machine.switch.cancel();
        self.close_remote_desktop(cx);
        for (_, view) in self.machine.views.drain() {
            view.update(cx, |app, cx| {
                app.suspend_machine(cx);
                app.close_auxiliary_windows(cx);
                app.is_exiting = true;
            });
        }
    }

    /// Only the owner runs the local scheduler and drains host/runtime events.
    /// A remote workspace receives a copy of events from its own connection.
    pub(super) fn tick_machine_view(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.machine.active_view() else {
            return;
        };
        let available = self
            .machine
            .directory
            .iter()
            .any(|h| Some(h.key()) == self.machine.current);
        view.update(cx, |app, cx| {
            let changed = app.machine.directory != self.machine.directory
                || app.remote_link_states != self.remote_link_states;
            if changed {
                app.machine.directory = self.machine.directory.clone();
                app.remote_link_states = self.remote_link_states.clone();
                app.refresh_machine_selector(cx);
            }
            if !available || !app.runtime_service.machine_connected() {
                if !app.machine.disconnected {
                    app.machine.disconnected = true;
                    app.suspend_machine(cx);
                    // The read-only fallback must not leave an editor, terminal
                    // or trigger canvas focused behind the disconnect overlay.
                    cx.spawn(async move |this: WeakEntity<Self>, cx| {
                        let _ = this.update_in(cx, |app, window, cx| {
                            if app.machine.disconnected
                                && app.machine.owner().is_some_and(|owner| {
                                    owner.read(cx).machine.active_view().as_ref()
                                        == Some(&cx.entity())
                                })
                            {
                                app.root_focus_handle(cx).focus(window, cx);
                            }
                        });
                    })
                    .detach();
                    app.workspace_view = app
                        .machine
                        .last_page
                        .take()
                        .filter(|_| app.workspace_view == WorkspaceView::Desktop)
                        .unwrap_or_else(|| {
                            if app.workspace_view == WorkspaceView::Desktop {
                                WorkspaceView::Terminal
                            } else {
                                app.workspace_view
                            }
                        });
                    app.refresh_machine_selector(cx);
                    app.invalidate_workspace(cx);
                }
                return;
            }
            let updates = app.runtime_service.poll_machine_updates();
            let history = app.runtime_service.drain_ai_history_events();
            if !history.events.is_empty() && app.apply_ai_history_events(history.events, cx) > 0 {
                app.invalidate_workspace(cx);
            }
            if updates.projects {
                let current = app.selected_project_id();
                app.state.projects = app.runtime_service.machine_projects();
                if let Some(project) = app
                    .state
                    .projects
                    .iter()
                    .find(|p| Some(&p.id) == current.as_ref())
                    .cloned()
                {
                    app.state.selected_project = Some(project);
                } else {
                    app.clear_machine_project(cx);
                    let selected = app.runtime_service.project_list().selected_project_id;
                    if let Some(id) = selected {
                        app.state.selected_project =
                            app.state.projects.iter().find(|p| p.id == id).cloned();
                        cx.spawn(async move |this: WeakEntity<Self>, cx| {
                            let _ = this.update_in(cx, |app, window, cx| {
                                if !app.machine.detached
                                    && app.selected_project_id().as_ref() == Some(&id)
                                {
                                    app.select_project_after_state_reload(id, window, cx);
                                }
                            });
                        })
                        .detach();
                    }
                }
                app.sync_project_list_state(cx);
                app.invalidate_project_context(cx);
            }
            app.machine.refresh_worktrees |= updates.worktrees;
            if app.machine.refresh_worktrees
                && !app.task_column_refreshing
                && app.state.selected_project.is_some()
            {
                app.machine.refresh_worktrees = false;
                app.refresh_task_column_async(cx);
            }
            if updates.terminals {
                app.refresh_remote_terminal_layout(cx);
                if app.workspace_view == WorkspaceView::Triggers {
                    app.load_machine_triggers(cx);
                }
            }
            for (kind, value) in updates.events {
                app.apply_machine_event(&kind, value, cx);
            }
            if app.machine.profiles_revision != app.runtime_service.machine_profiles_revision() {
                app.machine.profiles_revision = app.runtime_service.machine_profiles_revision();
                app.install_machine_profiles(cx);
            }
            app.tick_blackboard(cx);
            app.reconcile_hosted_terminal_bindings(cx);
        });
    }

    fn refresh_remote_terminal_layout(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_project_id() else {
            return;
        };
        let generation = self.project_switch_generation;
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let _ = this.update_in(cx, |app, window, cx| {
                if app.machine.detached
                    || app.project_switch_generation != generation
                    || app.selected_project_id().as_ref() != Some(&id)
                {
                    return;
                }
                let key = super::ai_runtime_status::current_terminal_layout_storage_key(&app.state);
                app.state.terminal_layout =
                    app.runtime_service.reload_terminal_layout(key.as_deref());
                app.restore_selected_project_terminal_layout_now(generation, window, cx);
            });
        })
        .detach();
    }

    pub(super) fn load_machine_sessions(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.state.selected_project.clone() else {
            return;
        };
        let scope = current_worktree_scope_key(&self.state);
        let worktree = scope
            .as_ref()
            .map(|s| s.worktree_id.clone())
            .unwrap_or(project.id.clone());
        let cached = self.state.settings.statistics_mode == "includingCache";
        let service = self.runtime_service.clone();
        self.machine.sessions_sequence = self.machine.sessions_sequence.wrapping_add(1);
        let sequence = self.machine.sessions_sequence;
        let generation = self.project_switch_generation;
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.remote_ai_current_sessions(&project.path, &worktree, cached)
            })
            .await;
            let Ok(Some(Ok(views))) = result else { return };
            let _ = this.update(cx, |app, cx| {
                if generation != app.project_switch_generation
                    || app.machine.detached
                    || sequence != app.machine.sessions_sequence
                    || scope != current_worktree_scope_key(&app.state)
                    || app.selected_project_id().as_deref() != Some(&project.id)
                {
                    return;
                }
                app.state.remote_ai_current_sessions = views;
                app.state.refresh_ai_history_stats();
                app.invalidate_task_column(cx);
                app.invalidate_status_bar(cx);
            });
        })
        .detach();
    }

    fn apply_machine_event(
        &mut self,
        kind: &str,
        value: serde_json::Value,
        cx: &mut Context<Self>,
    ) {
        let legacy = kind == "ai.stats"
            && !self
                .runtime_service
                .machine_identity()
                .is_some_and(|i| i.supports("sessionSnapshots"));
        if (kind == "workspace.sessions.changed" || legacy)
            && value["projectId"]
                .as_str()
                .is_none_or(|id| self.selected_project_id().as_deref() == Some(id))
        {
            self.load_machine_sessions(cx);
        }
        if kind == "terminal.status"
            && let Some(device) = self
                .runtime_service
                .machine_identity()
                .map(|i| i.host.device_id.clone())
        {
            if self.apply_remote_terminal_status_payloads(&[(device, value)]) {
                self.refresh_agent_lifecycle_ui(cx);
            }
            return;
        }
        if matches!(
            kind,
            "workspace.activity.changed" | "workspace.stats.changed"
        ) {
            self.load_machine_activity(cx);
        }
        if kind == "workspace.favorites.changed" {
            self.load_machine_commands(cx);
        }
        if kind == "workspace.profiles.changed" {
            self.load_machine_profiles(cx);
        }
        if kind == "trigger.changed" && self.workspace_view == WorkspaceView::Triggers {
            self.load_machine_triggers(cx);
        }
        if kind == "workspace.stats.changed" && self.workspace_view == WorkspaceView::Stats {
            self.load_machine_stats(cx);
        }
        if kind == "desktop.revoked" {
            self.desktop_revoked(&value, cx);
        }
    }
}

#[derive(Default)]
struct MachineMenu {
    open: bool,
    popup: Option<Entity<PopupMenu>>,
    return_focus: Option<FocusHandle>,
}

fn menu_name(host: &MachineHost, hosts: &[MachineHost], local: &str) -> String {
    let name = host.name.trim();
    let others = hosts
        .iter()
        .filter(|h| h.name.trim() == name && h.key() != host.key());
    if !name.is_empty() && name != local.trim() && others.clone().next().is_none() {
        return name.to_owned();
    }
    let short = |id: &str| id.chars().take(8).collect::<String>();
    let mut tag = short(&host.host_id);
    if others.clone().any(|h| short(&h.host_id) == tag) {
        tag = host.host_id.clone();
        if others.clone().any(|h| h.host_id == host.host_id) {
            tag.push_str(&format!("/{}", host.device_id));
        }
    }
    [name, host.platform.as_str(), &tag]
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

pub(super) fn machine_selector(
    app: &Entity<CoduxApp>,
    collapsed: bool,
    window: &mut Window,
    cx: &mut Context<super::project_column::ProjectColumnView>,
) -> AnyElement {
    use gpui::Focusable;
    use gpui_component::popover::Popover;
    let state = window.use_keyed_state("machine-menu-state", cx, |_, _| MachineMenu::default());
    let current = app.read(cx);
    let root = current.machine.root(app);
    let local_name = current.machine.local_name.clone();
    let remote = current.runtime_service.machine_identity();
    let name = current.machine_name();
    let key = remote.map(|m| m.host.key()).unwrap_or(MachineKey::Local);
    let local_label = current.text("remote.machine.local", "This computer");
    let pair = current.text("remote.machine.pair", "Connect a computer");
    let title = current.text("remote.machine.switch", "Switch computer");
    let back = current.text("remote.machine.return", "Return to this computer");
    let hosts = &current.machine.directory;
    let mut rows = vec![(format!("{local_name} · {local_label}"), None)];
    for host in hosts {
        let link = if host.key() == key {
            Some(if current.machine.disconnected {
                ControllerLinkState::Disconnected
            } else {
                ControllerLinkState::Connected
            })
        } else {
            current.remote_link_states.get(&host.device_id).copied()
        };
        let state = match link {
            Some(ControllerLinkState::Connected) => current.text("remote.machine.online", "Online"),
            Some(ControllerLinkState::Connecting) => {
                current.text("remote.machine.connecting", "Connecting")
            }
            Some(ControllerLinkState::Disconnected) => {
                current.text("remote.machine.offline", "Offline")
            }
            None => current.text("remote.machine.paired", "Paired"),
        };
        rows.push((
            format!("{} · {state}", menu_name(host, hosts, &local_name)),
            Some(host.clone()),
        ));
    }
    let status = if current.machine.disconnected {
        current.text("remote.machine.offline", "Offline")
    } else if remote.is_some() {
        current.text("remote.machine.online", "Online")
    } else {
        local_label
    };
    let tooltip = format!("{title} · {name} · {status}");
    let root_for_menu = root.clone();
    let trigger = Button::new("machine-selector")
        .small()
        .ghost()
        .w_full()
        .h(px(34.))
        .tooltip(tooltip)
        .child(
            div()
                .flex()
                .w_full()
                .min_w_0()
                .items_center()
                .gap_2()
                .child(
                    Icon::new(HeroIconName::ComputerDesktop)
                        .size_4()
                        .text_color(if current.machine.disconnected {
                            cx.theme().danger
                        } else if remote.is_some() {
                            cx.theme().primary
                        } else {
                            cx.theme().foreground
                        }),
                )
                .when(!collapsed, |row| {
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(name),
                    )
                    .child(Icon::new(HeroIconName::ChevronDown).size_3())
                }),
        );
    let menu_state = state.clone();
    let change_state = state.clone();
    let column = cx.entity().downgrade();
    let menu = Popover::new("machine-menu")
        .appearance(false)
        .overlay_closable(false)
        .anchor(gpui::Anchor::TopLeft)
        .trigger(trigger)
        .trigger_style(gpui::StyleRefinement::default().w_full())
        .open(state.read(cx).open)
        .on_open_change(move |open, window, cx| {
            change_state.update(cx, |s, cx| {
                s.open = *open;
                if !*open {
                    if let Some(previous) = s.return_focus.take()
                        && s.popup.as_ref().is_some_and(|popup| {
                            popup.focus_handle(cx).contains_focused(window, cx)
                        })
                    {
                        previous.focus(window, cx);
                    }
                    s.popup = None;
                }
            });
            let _ = column.update(cx, |_, cx| cx.notify());
        })
        .content(move |_, window, cx| {
            if let Some(menu) = &menu_state.read(cx).popup {
                return menu.clone();
            }
            let popup = PopupMenu::build(window, cx, |mut menu, _, _| {
                for (label, target) in &rows {
                    let selected = target
                        .as_ref()
                        .map(MachineHost::key)
                        .unwrap_or(MachineKey::Local)
                        == key;
                    let target = target.clone();
                    let owner = root_for_menu.clone();
                    menu = menu.item(
                        PopupMenuItem::new(label.clone())
                            .icon(if selected {
                                HeroIconName::Check
                            } else {
                                HeroIconName::ComputerDesktop
                            })
                            .on_click(move |_, window, cx| {
                                owner.update(cx, |app, cx| {
                                    app.switch_machine(target.clone(), window, cx)
                                })
                            }),
                    );
                }
                let owner = root_for_menu.clone();
                menu.separator().item(
                    PopupMenuItem::new(pair.clone())
                        .icon(HeroIconName::Plus)
                        .on_click(move |_, window, cx| {
                            owner.update(cx, |app, cx| app.open_remote_settings_window(window, cx))
                        }),
                )
            });
            let popover = cx.entity().downgrade();
            window
                .subscribe(&popup, cx, move |_, _: &gpui::DismissEvent, window, cx| {
                    let _ = popover.update(cx, |state, cx| state.dismiss(window, cx));
                })
                .detach();
            menu_state.update(cx, |s, _| s.popup = Some(popup.clone()));
            popup.focus_handle(cx).focus(window, cx);
            popup
        });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .px(px(if collapsed { 4. } else { 10. }))
        .pt_1()
        .gap_1()
        .child(
            div()
                .key_context("MachineSelector")
                .on_key_down(cx.listener(move |_, event: &KeyDownEvent, window, cx| {
                    if !event.keystroke.modifiers.modified()
                        && !event.is_held
                        && matches!(event.keystroke.key.as_str(), "space" | "enter" | "down")
                        && !state.read(cx).open
                    {
                        let previous = window.focused(cx);
                        state.update(cx, |s, _| {
                            s.open = true;
                            s.return_focus = previous;
                        });
                        cx.notify();
                        cx.stop_propagation();
                    }
                }))
                .rounded_md()
                .border_1()
                .border_color(cx.theme().border)
                .when(remote.is_some(), |row| {
                    row.bg(cx.theme().primary.opacity(0.08))
                })
                .child(menu),
        )
        .when(remote.is_some(), |col| {
            col.child(
                Button::new("machine-return")
                    .small()
                    .ghost()
                    .w_full()
                    .icon(HeroIconName::ArrowUturnLeft)
                    .tooltip(back.clone())
                    .when(!collapsed, |b| b.label(back))
                    .on_click(move |_, window, cx| {
                        root.update(cx, |app, cx| app.switch_machine(None, window, cx))
                    }),
            )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_name_survives_the_saved_list_refresh_but_not_unpairing() {
        let mut window = MachineWindow::default();
        let mut host = MachineHost {
            device_id: "device-one".into(),
            host_id: "machine-1".into(),
            name: "Original".into(),
            platform: "windows".into(),
        };
        let paired = vec![host.clone()];
        assert!(window.refresh_directory(paired.clone()));
        host.name = "Studio".into();
        window.remember_host(&host);
        assert_eq!(window.directory, vec![host.clone()]);
        assert!(!window.refresh_directory(paired.clone()));
        assert_eq!(window.directory[0].name, "Studio");
        assert!(window.refresh_directory(Vec::new()));
        assert!(window.refresh_directory(paired));
        assert_eq!(window.directory[0].name, "Original");
    }

    #[test]
    fn same_names_and_matching_host_fragments_have_distinct_menu_labels() {
        let mut hosts = vec![MachineHost {
            device_id: "a".into(),
            host_id: "host-000-first-01234567".into(),
            name: "Studio".into(),
            platform: "windows".into(),
        }];
        assert_eq!(menu_name(&hosts[0], &hosts, "Local"), "Studio");
        assert!(menu_name(&hosts[0], &hosts, "Studio").contains("windows"));
        hosts.push(MachineHost {
            device_id: "b".into(),
            host_id: "host-000-second-01234567".into(),
            ..hosts[0].clone()
        });
        hosts.push(MachineHost {
            device_id: "c".into(),
            ..hosts[0].clone()
        });
        let labels = hosts
            .iter()
            .map(|h| menu_name(h, &hosts, "Local"))
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(labels.len(), 3);
    }

    #[test]
    fn cancellation_and_latest_selection_discard_late_success() {
        let host = |id: &str| MachineHost {
            device_id: id.into(),
            host_id: id.into(),
            name: "Same".into(),
            platform: "windows".into(),
        };
        let mut gate = SwitchGate::default();
        let b = gate.begin(host("b"));
        let c = gate.begin(host("c"));
        assert!(gate.complete(b).is_none());
        assert_eq!(gate.complete(c).unwrap().host_id, "c");
        assert!(gate.complete(c).is_none());
        let b = gate.begin(host("b"));
        gate.cancel();
        assert!(gate.complete(b).is_none());
        assert_ne!(host("a").key(), host("b").key());
    }
}
