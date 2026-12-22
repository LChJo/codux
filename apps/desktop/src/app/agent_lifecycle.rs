use super::ai_runtime_status::AgentLifecycleState;
use super::{CoduxApp, ProjectInfo, WorktreeInfo};
use crate::terminal::TerminalPane;
use codux_runtime::ai_runtime::{
    AIRuntimeStateSnapshot, TERMINAL_COMMAND_OSC_SOURCE, TerminalStatusEvent, TerminalStatusState,
    canonical_tool_name,
};
use std::collections::{HashMap, HashSet};

pub(in crate::app) struct PaneAgentLifecycle {
    pub state: AgentLifecycleState,
    project_id: Option<String>,
    worktree_id: Option<String>,
    terminal_instance_id: Option<String>,
    updated_at: f64,
    remote_device_id: Option<String>,
    claude_runtime_managed: bool,
}

impl PaneAgentLifecycle {
    pub(in crate::app) fn new() -> Self {
        Self {
            state: AgentLifecycleState::Idle,
            project_id: None,
            worktree_id: None,
            terminal_instance_id: None,
            updated_at: 0.0,
            remote_device_id: None,
            claude_runtime_managed: false,
        }
    }

    fn apply_status_event(
        &mut self,
        state: AgentLifecycleState,
        mut project_id: Option<String>,
        mut worktree_id: Option<String>,
        terminal_instance_id: Option<String>,
        updated_at: f64,
        remote_device_id: Option<String>,
    ) -> bool {
        let same_instance = self.terminal_instance_id == terminal_instance_id
            && self.remote_device_id == remote_device_id;
        if same_instance {
            if project_id.is_none() && (worktree_id.is_none() || worktree_id == self.worktree_id) {
                project_id.clone_from(&self.project_id);
            }
            if worktree_id.is_none() && (project_id.is_none() || project_id == self.project_id) {
                worktree_id.clone_from(&self.worktree_id);
            }
        }
        let changed = self.state != state
            || (state != AgentLifecycleState::Idle
                && (self.project_id != project_id || self.worktree_id != worktree_id));
        self.project_id = project_id;
        self.worktree_id = worktree_id;
        self.terminal_instance_id = terminal_instance_id;
        self.updated_at = updated_at;
        self.remote_device_id = remote_device_id;
        self.state = state;
        changed
    }

    fn reconcile_worktree_project(&mut self, worktrees: &[WorktreeInfo]) -> bool {
        let Some(project_id) = worktree_project_id(worktrees, self.worktree_id.as_deref()) else {
            return false;
        };
        if self.project_id.as_deref() == Some(project_id) {
            return false;
        }
        self.project_id = Some(project_id.to_string());
        self.state != AgentLifecycleState::Idle
    }

    fn accepts_status_event(&self, terminal_instance_id: Option<&str>, updated_at: f64) -> bool {
        if self.terminal_instance_id.as_deref() == terminal_instance_id {
            return self.updated_at <= 0.0
                || updated_at > self.updated_at
                || (updated_at == self.updated_at && self.state != AgentLifecycleState::Idle);
        }
        updated_at > self.updated_at
    }

    pub(in crate::app) fn dismiss_completed(&mut self) -> bool {
        if self.state != AgentLifecycleState::Completed {
            return false;
        }
        self.state = AgentLifecycleState::Idle;
        true
    }
}

fn pane_lifecycle_removal_changed(state: AgentLifecycleState) -> bool {
    state != AgentLifecycleState::Idle
}

pub(in crate::app) fn aggregate_agent_lifecycle(
    states: impl Iterator<Item = AgentLifecycleState>,
) -> Option<AgentLifecycleState> {
    let mut has_error = false;
    let mut has_working = false;
    let mut has_waiting = false;
    let mut has_completed = false;
    for state in states {
        match state {
            AgentLifecycleState::Error => has_error = true,
            AgentLifecycleState::Working => has_working = true,
            AgentLifecycleState::Waiting => has_waiting = true,
            AgentLifecycleState::Warning => has_waiting = true,
            AgentLifecycleState::Completed => has_completed = true,
            AgentLifecycleState::Idle => {}
        }
    }
    if has_error {
        Some(AgentLifecycleState::Error)
    } else if has_waiting {
        Some(AgentLifecycleState::Waiting)
    } else if has_working {
        Some(AgentLifecycleState::Working)
    } else if has_completed {
        Some(AgentLifecycleState::Completed)
    } else {
        None
    }
}

fn reconcile_runtime_agent_lifecycle_entries<'a>(
    entries: &mut HashMap<String, PaneAgentLifecycle>,
    sessions: impl Iterator<Item = (&'a str, Option<&'a str>, &'a str, &'a str, &'a str, f64)>,
) -> bool {
    let mut changed = false;
    let mut observed_claude_terminals = HashSet::new();
    for (terminal_id, terminal_instance_id, project_id, tool, state, updated_at) in sessions {
        if canonical_tool_name(tool).as_deref() != Some("claude") {
            continue;
        }
        observed_claude_terminals.insert(terminal_id.to_string());
        if entries.get(terminal_id).is_some_and(|existing| {
            !existing.accepts_status_event(terminal_instance_id, updated_at)
        }) {
            continue;
        }
        let next = match state {
            "responding" => Some(AgentLifecycleState::Working),
            "needsInput" => Some(AgentLifecycleState::Waiting),
            _ => None,
        };
        let Some(next) = next else {
            if let Some(entry) = entries.remove(terminal_id) {
                changed |= pane_lifecycle_removal_changed(entry.state);
            }
            continue;
        };

        let entry = entries
            .entry(terminal_id.to_string())
            .or_insert_with(PaneAgentLifecycle::new);
        let worktree_id = entry
            .worktree_id
            .clone()
            .or_else(|| Some(project_id.to_string()));
        let project_id = entry
            .project_id
            .clone()
            .or_else(|| Some(project_id.to_string()));
        let terminal_instance_id = terminal_instance_id
            .map(str::to_string)
            .or_else(|| entry.terminal_instance_id.clone());
        let remote_device_id = entry.remote_device_id.clone();
        changed |= entry.apply_status_event(
            next,
            project_id,
            worktree_id,
            terminal_instance_id,
            updated_at,
            remote_device_id,
        );
        entry.claude_runtime_managed = true;
    }
    let orphaned_terminal_ids = entries
        .iter()
        .filter(|(terminal_id, entry)| {
            entry.claude_runtime_managed && !observed_claude_terminals.contains(*terminal_id)
        })
        .map(|(terminal_id, _entry)| terminal_id.clone())
        .collect::<Vec<_>>();
    for terminal_id in orphaned_terminal_ids {
        if let Some(entry) = entries.remove(&terminal_id) {
            changed |= pane_lifecycle_removal_changed(entry.state);
        }
    }
    changed
}

impl CoduxApp {
    pub(in crate::app) fn refresh_agent_lifecycle_ui(&mut self, cx: &mut gpui::Context<Self>) {
        self.ensure_agent_pulse(cx);
        self.sync_project_lifecycle_state(cx);
        self.invalidate_task_column(cx);
    }

    pub(in crate::app) fn any_pane_agent_working(&self) -> bool {
        self.pane_agent_lifecycle
            .values()
            .any(|lifecycle| lifecycle.state == AgentLifecycleState::Working)
    }

    pub(in crate::app) fn ensure_agent_pulse(&mut self, cx: &mut gpui::Context<Self>) {
        if self.agent_pulse_active
            || !self.any_pane_agent_working()
            || super::agent_display::reduce_motion_enabled()
        {
            return;
        }
        self.agent_pulse_active = true;
        let timer = cx.background_executor().clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            loop {
                timer.timer(std::time::Duration::from_millis(33)).await;
                let keep_running = this
                    .update(cx, |app, cx| {
                        if app.window_mode != super::AppWindowMode::Main
                            || !app.any_pane_agent_working()
                        {
                            app.agent_pulse_active = false;
                            return false;
                        }
                        if let Some(view) = &app.task_worktree_list_view {
                            view.update(cx, |_, cx| cx.notify());
                        }
                        if let Some(view) = &app.task_terminal_list_view {
                            view.update(cx, |_, cx| cx.notify());
                        }
                        if let Some(view) = &app.project_column_view {
                            view.update(cx, |_, cx| cx.notify());
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep_running {
                    break;
                }
            }
        })
        .detach();
    }

    pub(in crate::app) fn drain_and_apply_terminal_lifecycle_events(
        &mut self,
        events: &[codux_runtime::ai_runtime::AIRuntimeSupervisorEvent],
    ) -> bool {
        let disconnected_devices = self.runtime_service.drain_disconnected_remote_devices();
        let remote_statuses = self.runtime_service.drain_remote_terminal_status();
        self.enqueue_trigger_completion_events(events);
        let mut changed = self.clear_remote_agent_lifecycle_for_devices(&disconnected_devices);
        changed |= self.apply_terminal_status_events(events);
        changed |= self.apply_remote_terminal_status_payloads(&remote_statuses);
        changed
    }

    pub(in crate::app) fn apply_terminal_status_events(
        &mut self,
        events: &[codux_runtime::ai_runtime::AIRuntimeSupervisorEvent],
    ) -> bool {
        let mut changed = false;
        for event in events {
            let codux_runtime::ai_runtime::AIRuntimeSupervisorEvent::TerminalStatus { status } =
                event
            else {
                continue;
            };
            if self.apply_terminal_status_event(status, None) {
                changed = true;
            }
        }
        changed
    }

    pub(in crate::app) fn reconcile_claude_agent_lifecycle(
        &mut self,
        snapshot: &AIRuntimeStateSnapshot,
    ) -> bool {
        let sessions = snapshot
            .sessions
            .iter()
            .filter(|session| {
                let current_instance_id = self
                    .terminal_pane_registry
                    .get(&session.terminal_id)
                    .and_then(TerminalPane::terminal_instance_id);
                status_matches_terminal_instance(
                    session.terminal_instance_id.as_deref(),
                    current_instance_id.as_deref(),
                )
            })
            .map(|session| {
                (
                    session.terminal_id.as_str(),
                    session.terminal_instance_id.as_deref(),
                    session.project_id.as_str(),
                    session.tool.as_str(),
                    session.state.as_str(),
                    session.updated_at,
                )
            })
            .collect::<Vec<_>>();
        reconcile_runtime_agent_lifecycle_entries(
            &mut self.pane_agent_lifecycle,
            sessions.into_iter(),
        )
    }

    // Status pushed by a viewed remote host; same apply path as local events.
    pub(in crate::app) fn apply_remote_terminal_status_payloads(
        &mut self,
        payloads: &[(String, serde_json::Value)],
    ) -> bool {
        let mut changed = false;
        for (device_id, payload) in payloads {
            let Ok(status) = serde_json::from_value::<TerminalStatusEvent>(payload.clone()) else {
                continue;
            };
            if self.apply_terminal_status_event(&status, Some(device_id)) {
                changed = true;
            }
        }
        changed
    }

    fn apply_terminal_status_event(
        &mut self,
        status: &TerminalStatusEvent,
        remote_device_id: Option<&str>,
    ) -> bool {
        let terminal_instance_id = normalized_status_id(status.terminal_instance_id.as_deref());
        let current_instance_id = self
            .terminal_pane_registry
            .get(&status.terminal_id)
            .and_then(TerminalPane::terminal_instance_id);
        if !status_matches_terminal_instance(
            terminal_instance_id.as_deref(),
            current_instance_id.as_deref(),
        ) {
            return false;
        }
        if self
            .pane_agent_lifecycle
            .get(&status.terminal_id)
            .is_some_and(|existing| {
                !existing.accepts_status_event(terminal_instance_id.as_deref(), status.updated_at)
            })
        {
            return false;
        }
        if self.runtime_service.machine_identity().is_none() {
            self.note_trigger_terminal_status(status);
        }
        let next = agent_lifecycle_state_for_terminal_status(status.state);
        if next == AgentLifecycleState::Idle
            && self
                .pane_agent_lifecycle
                .get(&status.terminal_id)
                .is_none_or(|entry| {
                    entry.state == AgentLifecycleState::Completed
                        && status.source == TERMINAL_COMMAND_OSC_SOURCE
                })
        {
            return false;
        }
        // Keep the last accepted timestamp after clearing a visible dot so a
        // delayed event cannot light it up again.
        let terminal_id = status.terminal_id.clone();
        let worktree_id = normalized_status_id(status.worktree_id.as_deref());
        let project_id =
            worktree_project_id(&self.state.worktrees.worktrees, worktree_id.as_deref())
                .map(str::to_string)
                .or_else(|| normalized_status_id(status.project_id.as_deref()));
        let entry = self
            .pane_agent_lifecycle
            .entry(terminal_id.clone())
            .or_insert_with(PaneAgentLifecycle::new);
        let previous = entry.state;
        let changed = entry.apply_status_event(
            next,
            project_id,
            worktree_id,
            terminal_instance_id,
            status.updated_at,
            remote_device_id.map(str::to_string),
        );
        entry.claude_runtime_managed = false;
        if changed {
            codux_runtime::runtime_trace::runtime_trace(
                "agent-lifecycle",
                &format!(
                    "terminal={} {:?}->{:?} status_source={} project={:?} worktree={:?}",
                    status.terminal_id,
                    previous,
                    entry.state,
                    status.source,
                    entry.project_id,
                    entry.worktree_id
                ),
            );
        }
        changed
    }

    pub(in crate::app) fn clear_remote_agent_lifecycle_for_devices(
        &mut self,
        device_ids: &[String],
    ) -> bool {
        if device_ids.is_empty() {
            return false;
        }
        let terminal_ids = self
            .pane_agent_lifecycle
            .iter()
            .filter(|&(_terminal_id, lifecycle)| {
                lifecycle
                    .remote_device_id
                    .as_deref()
                    .is_some_and(|device_id| {
                        device_ids.iter().any(|candidate| candidate == device_id)
                    })
            })
            .map(|(terminal_id, _lifecycle)| terminal_id.clone())
            .collect::<Vec<_>>();
        let mut changed = false;
        for terminal_id in terminal_ids {
            changed |= self.clear_pane_agent_lifecycle(&terminal_id);
        }
        changed
    }

    pub(in crate::app) fn clear_pane_agent_lifecycle(&mut self, terminal_id: &str) -> bool {
        self.pane_agent_lifecycle
            .remove(terminal_id)
            .map(|entry| pane_lifecycle_removal_changed(entry.state))
            .unwrap_or(false)
    }

    pub(in crate::app) fn dismiss_pane_agent_lifecycle_completion(
        &mut self,
        terminal_id: &str,
    ) -> bool {
        let Some(entry) = self.pane_agent_lifecycle.get_mut(terminal_id) else {
            return false;
        };
        let changed = entry.dismiss_completed();
        if changed {
            codux_runtime::runtime_trace::runtime_trace(
                "agent-lifecycle",
                &format!("terminal={terminal_id} Completed->Idle dismissed"),
            );
        }
        changed
    }

    pub(in crate::app) fn dismiss_worktree_pane_agent_lifecycle_completion(
        &mut self,
        worktree_id: &str,
    ) -> bool {
        let terminal_ids = self.terminal_ids_for_worktree_id(worktree_id);
        let mut changed = false;
        for terminal_id in terminal_ids {
            changed |= self.dismiss_pane_agent_lifecycle_completion(&terminal_id);
        }
        changed
    }

    pub(in crate::app) fn worktree_agent_lifecycle(
        &self,
        worktree: &WorktreeInfo,
    ) -> Option<AgentLifecycleState> {
        aggregate_agent_lifecycle(
            self.pane_agent_lifecycle
                .values()
                .filter(|lifecycle| lifecycle_belongs_to_worktree(lifecycle, worktree))
                .map(|lifecycle| lifecycle.state),
        )
    }

    pub(in crate::app) fn project_agent_lifecycle(
        &self,
        project: &ProjectInfo,
    ) -> Option<AgentLifecycleState> {
        aggregate_agent_lifecycle(
            self.pane_agent_lifecycle
                .values()
                .filter(|lifecycle| lifecycle.project_id.as_deref() == Some(project.id.as_str()))
                .map(|lifecycle| lifecycle.state),
        )
    }

    pub(super) fn reconcile_pane_agent_worktree_projects(&mut self) -> bool {
        let worktrees = &self.state.worktrees.worktrees;
        let mut changed = false;
        for lifecycle in self.pane_agent_lifecycle.values_mut() {
            changed |= lifecycle.reconcile_worktree_project(worktrees);
        }
        changed
    }

    fn terminal_ids_for_worktree_id(&self, worktree_id: &str) -> Vec<String> {
        self.state
            .worktrees
            .worktrees
            .iter()
            .find(|worktree| worktree.id == worktree_id)
            .map(|worktree| {
                self.pane_agent_lifecycle
                    .iter()
                    .filter(|(_, lifecycle)| lifecycle_belongs_to_worktree(lifecycle, worktree))
                    .map(|(terminal_id, _)| terminal_id.clone())
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn lifecycle_belongs_to_worktree(lifecycle: &PaneAgentLifecycle, worktree: &WorktreeInfo) -> bool {
    match lifecycle.worktree_id.as_deref() {
        Some(worktree_id) => worktree_id == worktree.id,
        None => {
            worktree.is_default && lifecycle.project_id.as_deref() == Some(&worktree.project_id)
        }
    }
}

fn worktree_project_id<'a>(
    worktrees: &'a [WorktreeInfo],
    worktree_id: Option<&str>,
) -> Option<&'a str> {
    let worktree_id = worktree_id?;
    worktrees
        .iter()
        .find(|worktree| worktree.id == worktree_id)
        .map(|worktree| worktree.project_id.as_str())
}

fn normalized_status_id(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn status_matches_terminal_instance(
    event_instance_id: Option<&str>,
    current_instance_id: Option<&str>,
) -> bool {
    current_instance_id.is_none() || event_instance_id == current_instance_id
}

fn agent_lifecycle_state_for_terminal_status(state: TerminalStatusState) -> AgentLifecycleState {
    match state {
        TerminalStatusState::Idle => AgentLifecycleState::Idle,
        TerminalStatusState::Working => AgentLifecycleState::Working,
        TerminalStatusState::Waiting => AgentLifecycleState::Waiting,
        TerminalStatusState::Completed => AgentLifecycleState::Completed,
        TerminalStatusState::Error => AgentLifecycleState::Error,
        TerminalStatusState::Warning => AgentLifecycleState::Warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lifecycle(
        state: AgentLifecycleState,
        project_id: Option<&str>,
        worktree_id: Option<&str>,
    ) -> PaneAgentLifecycle {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(
            state,
            project_id.map(str::to_string),
            worktree_id.map(str::to_string),
            None,
            0.0,
            None,
        );
        lifecycle
    }

    #[test]
    fn pane_lifecycle_applies_status_directly() {
        let mut lifecycle = PaneAgentLifecycle::new();

        lifecycle.apply_status_event(
            AgentLifecycleState::Working,
            Some("project-a".to_string()),
            Some("worktree-a".to_string()),
            None,
            0.0,
            None,
        );
        assert_eq!(lifecycle.state, AgentLifecycleState::Working);
        assert_eq!(lifecycle.project_id.as_deref(), Some("project-a"));
        assert_eq!(lifecycle.worktree_id.as_deref(), Some("worktree-a"));

        lifecycle.apply_status_event(
            AgentLifecycleState::Completed,
            Some("project-a".to_string()),
            Some("worktree-a".to_string()),
            None,
            0.0,
            None,
        );
        assert_eq!(lifecycle.state, AgentLifecycleState::Completed);
    }

    #[test]
    fn completed_update_keeps_scope_for_the_same_terminal_instance() {
        let mut entry = PaneAgentLifecycle::new();
        entry.apply_status_event(
            AgentLifecycleState::Working,
            Some("project-a".to_string()),
            Some("worktree-a".to_string()),
            Some("instance-a".to_string()),
            1.0,
            None,
        );

        assert!(entry.apply_status_event(
            AgentLifecycleState::Completed,
            None,
            Some("worktree-a".to_string()),
            Some("instance-a".to_string()),
            2.0,
            None,
        ));
        assert_eq!(entry.project_id.as_deref(), Some("project-a"));

        assert!(entry.apply_status_event(
            AgentLifecycleState::Completed,
            None,
            Some("worktree-a".to_string()),
            Some("instance-b".to_string()),
            3.0,
            None,
        ));
        assert_eq!(entry.project_id, None);
    }

    #[test]
    fn completed_status_stays_until_dismissed() {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(AgentLifecycleState::Completed, None, None, None, 0.0, None);

        assert!(lifecycle.dismiss_completed());
        assert_eq!(lifecycle.state, AgentLifecycleState::Idle);
    }

    #[test]
    fn dismiss_completed_ignores_non_completed_state() {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(AgentLifecycleState::Working, None, None, None, 0.0, None);

        assert!(!lifecycle.dismiss_completed());
        assert_eq!(lifecycle.state, AgentLifecycleState::Working);
    }

    #[test]
    fn completed_status_is_overwritten_by_following_loading() {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(AgentLifecycleState::Completed, None, None, None, 0.0, None);
        lifecycle.apply_status_event(AgentLifecycleState::Working, None, None, None, 0.0, None);

        assert_eq!(lifecycle.state, AgentLifecycleState::Working);
    }

    #[test]
    fn removal_changed_for_non_idle() {
        assert!(pane_lifecycle_removal_changed(AgentLifecycleState::Working));
        assert!(!pane_lifecycle_removal_changed(AgentLifecycleState::Idle));
    }

    #[test]
    fn idle_claude_runtime_clears_stale_title_lifecycle() {
        let terminal_id = "terminal-claude".to_string();
        let mut entries = std::collections::HashMap::from([(
            terminal_id.clone(),
            lifecycle(
                AgentLifecycleState::Working,
                Some("project-a"),
                Some("worktree-a"),
            ),
        )]);

        let changed = reconcile_runtime_agent_lifecycle_entries(
            &mut entries,
            [(
                terminal_id.as_str(),
                Some("instance-a"),
                "project-a",
                "claude",
                "idle",
                20.0,
            )]
            .into_iter(),
        );

        assert!(changed);
        assert!(!entries.contains_key(&terminal_id));
    }

    #[test]
    fn responding_claude_runtime_is_authoritative_over_completed_title() {
        let terminal_id = "terminal-claude".to_string();
        let mut entries = std::collections::HashMap::from([(
            terminal_id.clone(),
            lifecycle(
                AgentLifecycleState::Completed,
                Some("project-a"),
                Some("worktree-a"),
            ),
        )]);

        let changed = reconcile_runtime_agent_lifecycle_entries(
            &mut entries,
            [(
                terminal_id.as_str(),
                Some("instance-a"),
                "project-a",
                "claude-code",
                "responding",
                21.0,
            )]
            .into_iter(),
        );

        assert!(changed);
        let lifecycle = entries.get(&terminal_id).expect("lifecycle");
        assert_eq!(lifecycle.state, AgentLifecycleState::Working);
        assert_eq!(lifecycle.worktree_id.as_deref(), Some("worktree-a"));
    }

    #[test]
    fn missing_claude_runtime_session_clears_managed_lifecycle() {
        let terminal_id = "terminal-claude".to_string();
        let mut entries = HashMap::new();

        assert!(reconcile_runtime_agent_lifecycle_entries(
            &mut entries,
            [(
                terminal_id.as_str(),
                Some("instance-a"),
                "project-a",
                "claude",
                "responding",
                21.0,
            )]
            .into_iter(),
        ));
        assert!(entries.contains_key(&terminal_id));

        let changed = reconcile_runtime_agent_lifecycle_entries(
            &mut entries,
            std::iter::empty::<(&str, Option<&str>, &str, &str, &str, f64)>(),
        );

        assert!(changed);
        assert!(!entries.contains_key(&terminal_id));
    }

    #[test]
    fn stale_claude_runtime_snapshot_cannot_replace_newer_terminal_instance() {
        let terminal_id = "terminal-claude".to_string();
        let mut lifecycle = lifecycle(
            AgentLifecycleState::Completed,
            Some("project-a"),
            Some("worktree-a"),
        );
        lifecycle.terminal_instance_id = Some("instance-new".to_string());
        lifecycle.updated_at = 30.0;
        let mut entries = HashMap::from([(terminal_id.clone(), lifecycle)]);

        let changed = reconcile_runtime_agent_lifecycle_entries(
            &mut entries,
            [(
                terminal_id.as_str(),
                Some("instance-old"),
                "project-a",
                "claude",
                "responding",
                20.0,
            )]
            .into_iter(),
        );

        assert!(!changed);
        let lifecycle = entries.get(&terminal_id).expect("lifecycle");
        assert_eq!(lifecycle.state, AgentLifecycleState::Completed);
        assert_eq!(
            lifecycle.terminal_instance_id.as_deref(),
            Some("instance-new")
        );
    }

    #[test]
    fn idle_non_claude_runtime_keeps_title_lifecycle() {
        let terminal_id = "terminal-codex".to_string();
        let mut entries = std::collections::HashMap::from([(
            terminal_id.clone(),
            lifecycle(
                AgentLifecycleState::Completed,
                Some("project-a"),
                Some("worktree-a"),
            ),
        )]);

        let changed = reconcile_runtime_agent_lifecycle_entries(
            &mut entries,
            [(
                terminal_id.as_str(),
                Some("instance-a"),
                "project-a",
                "codex",
                "idle",
                22.0,
            )]
            .into_iter(),
        );

        assert!(!changed);
        assert_eq!(
            entries.get(&terminal_id).map(|entry| entry.state),
            Some(AgentLifecycleState::Completed)
        );
    }

    #[test]
    fn lifecycle_rejects_older_event_for_same_terminal_instance() {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(
            AgentLifecycleState::Working,
            Some("project-a".to_string()),
            Some("worktree-a".to_string()),
            Some("instance-2".to_string()),
            20.0,
            None,
        );

        assert!(!lifecycle.accepts_status_event(Some("instance-2"), 19.0));
        assert!(lifecycle.accepts_status_event(Some("instance-2"), 20.0));
        assert!(lifecycle.accepts_status_event(Some("instance-2"), 21.0));
    }

    #[test]
    fn idle_and_dismissed_completion_reject_stale_status_replay() {
        for state in [AgentLifecycleState::Idle, AgentLifecycleState::Completed] {
            let mut entry = PaneAgentLifecycle::new();
            entry.apply_status_event(state, None, None, Some("instance".to_string()), 20.0, None);
            entry.dismiss_completed();

            assert!(!entry.accepts_status_event(Some("instance"), 19.0));
            assert!(!entry.accepts_status_event(Some("instance"), 20.0));
            assert!(entry.accepts_status_event(Some("instance"), 21.0));
        }
    }

    #[test]
    fn lifecycle_rejects_old_terminal_instance_event() {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(
            AgentLifecycleState::Working,
            Some("project-a".to_string()),
            Some("worktree-a".to_string()),
            Some("instance-2".to_string()),
            20.0,
            None,
        );

        assert!(!lifecycle.accepts_status_event(Some("instance-1"), 20.0));
        assert!(!lifecycle.accepts_status_event(Some("instance-1"), 19.0));
        assert!(lifecycle.accepts_status_event(Some("instance-3"), 21.0));
    }

    #[test]
    fn status_must_match_mounted_terminal_instance() {
        assert!(status_matches_terminal_instance(
            Some("instance-2"),
            Some("instance-2")
        ));
        assert!(!status_matches_terminal_instance(
            Some("instance-1"),
            Some("instance-2")
        ));
        assert!(!status_matches_terminal_instance(None, Some("instance-2")));
        assert!(status_matches_terminal_instance(Some("instance-1"), None));
    }

    #[test]
    fn remote_status_records_its_source_device() {
        let mut lifecycle = PaneAgentLifecycle::new();
        lifecycle.apply_status_event(
            AgentLifecycleState::Working,
            None,
            None,
            Some("instance-1".to_string()),
            10.0,
            Some("device-1".to_string()),
        );

        assert_eq!(lifecycle.remote_device_id.as_deref(), Some("device-1"));
    }

    #[test]
    fn aggregate_agent_lifecycle_prefers_waiting_over_working() {
        let states = [
            AgentLifecycleState::Completed,
            AgentLifecycleState::Waiting,
            AgentLifecycleState::Working,
        ];
        assert_eq!(
            aggregate_agent_lifecycle(states.into_iter()),
            Some(AgentLifecycleState::Waiting)
        );
    }

    #[test]
    fn aggregate_agent_lifecycle_prefers_error_regardless_of_order() {
        for states in [
            [AgentLifecycleState::Working, AgentLifecycleState::Error],
            [AgentLifecycleState::Error, AgentLifecycleState::Working],
        ] {
            assert_eq!(
                aggregate_agent_lifecycle(states.into_iter()),
                Some(AgentLifecycleState::Error)
            );
        }
    }

    #[test]
    fn aggregate_agent_lifecycle_prefers_waiting_over_completed() {
        let states = [
            AgentLifecycleState::Completed,
            AgentLifecycleState::Waiting,
            AgentLifecycleState::Idle,
        ];
        assert_eq!(
            aggregate_agent_lifecycle(states.into_iter()),
            Some(AgentLifecycleState::Waiting)
        );
    }

    #[test]
    fn aggregate_agent_lifecycle_returns_completed_when_only_completed() {
        let states = [AgentLifecycleState::Completed, AgentLifecycleState::Idle];
        assert_eq!(
            aggregate_agent_lifecycle(states.into_iter()),
            Some(AgentLifecycleState::Completed)
        );
    }

    #[test]
    fn aggregate_agent_lifecycle_returns_none_for_empty_or_idle_only() {
        assert_eq!(aggregate_agent_lifecycle([].into_iter()), None);
        assert_eq!(
            aggregate_agent_lifecycle([AgentLifecycleState::Idle].into_iter()),
            None
        );
    }

    #[test]
    fn worktree_requires_matching_worktree_lifecycle() {
        let mut worktree = WorktreeInfo {
            id: "worktree-a".to_string(),
            project_id: "project-a".to_string(),
            name: "feature".to_string(),
            branch: "feature".to_string(),
            path: "/tmp/project-a-feature".to_string(),
            status: "active".to_string(),
            is_default: false,
            exists: true,
            git_summary: Default::default(),
        };
        let linked_lifecycle = lifecycle(
            AgentLifecycleState::Working,
            Some("project-a"),
            Some("worktree-a"),
        );
        let other_lifecycle = lifecycle(
            AgentLifecycleState::Working,
            Some("project-a"),
            Some("project-a"),
        );
        let unscoped_lifecycle = lifecycle(AgentLifecycleState::Working, Some("project-a"), None);

        assert!(lifecycle_belongs_to_worktree(&linked_lifecycle, &worktree));
        assert!(!lifecycle_belongs_to_worktree(&other_lifecycle, &worktree));
        assert!(!lifecycle_belongs_to_worktree(
            &unscoped_lifecycle,
            &worktree
        ));
        worktree.is_default = true;
        assert!(lifecycle_belongs_to_worktree(
            &unscoped_lifecycle,
            &worktree
        ));
    }

    #[test]
    fn completed_worktree_updates_project_badge_when_its_scope_arrives() {
        let worktrees = [WorktreeInfo {
            id: "worktree-a".to_string(),
            project_id: "project-a".to_string(),
            name: "feature".to_string(),
            branch: "feature".to_string(),
            path: "/tmp/project-a-feature".to_string(),
            status: "active".to_string(),
            is_default: false,
            exists: true,
            git_summary: Default::default(),
        }];
        let mut entry = lifecycle(
            AgentLifecycleState::Completed,
            Some("worktree-a"),
            Some("worktree-a"),
        );

        assert!(lifecycle_belongs_to_worktree(&entry, &worktrees[0]));
        assert!(entry.reconcile_worktree_project(&worktrees));
        assert_eq!(entry.project_id.as_deref(), Some("project-a"));
        assert_eq!(entry.state, AgentLifecycleState::Completed);
        assert!(!entry.reconcile_worktree_project(&worktrees));
    }

    #[test]
    fn project_lifecycle_aggregates_terminal_entries_from_all_worktrees() {
        let project_id = "project-a";
        let entries = [
            lifecycle(
                AgentLifecycleState::Completed,
                Some(project_id),
                Some(project_id),
            ),
            lifecycle(
                AgentLifecycleState::Working,
                Some(project_id),
                Some("worktree-a"),
            ),
            lifecycle(
                AgentLifecycleState::Waiting,
                Some("project-b"),
                Some("project-b"),
            ),
        ];

        let lifecycle = aggregate_agent_lifecycle(
            entries
                .iter()
                .filter(|entry| entry.project_id.as_deref() == Some(project_id))
                .map(|entry| entry.state),
        );

        assert_eq!(lifecycle, Some(AgentLifecycleState::Working));
    }

    #[test]
    fn worktree_lifecycle_aggregates_only_its_terminal_entries() {
        let worktree = WorktreeInfo {
            id: "worktree-a".to_string(),
            project_id: "project-a".to_string(),
            name: "feature".to_string(),
            branch: "feature".to_string(),
            path: "/tmp/project-a-feature".to_string(),
            status: "active".to_string(),
            is_default: false,
            exists: true,
            git_summary: Default::default(),
        };
        let entries = [
            lifecycle(
                AgentLifecycleState::Working,
                Some("project-a"),
                Some("project-a"),
            ),
            lifecycle(
                AgentLifecycleState::Completed,
                Some("project-a"),
                Some("worktree-a"),
            ),
        ];

        let lifecycle = aggregate_agent_lifecycle(
            entries
                .iter()
                .filter(|entry| lifecycle_belongs_to_worktree(entry, &worktree))
                .map(|entry| entry.state),
        );

        assert_eq!(lifecycle, Some(AgentLifecycleState::Completed));
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActivityPane {
    terminal_id: String,
    project_id: String,
    worktree_id: Option<String>,
    state: AgentLifecycleState,
    updated_at: f64,
}

impl CoduxApp {
    pub(super) fn host_activity_snapshot(&self) -> serde_json::Value {
        use serde_json::json;
        let local: HashSet<_> = self
            .state
            .projects
            .iter()
            .filter(|p| p.runtime_target.remote_device_id().is_none())
            .map(|p| p.id.as_str())
            .collect();
        let panes: Vec<_> = self
            .pane_agent_lifecycle
            .iter()
            .filter_map(|(id, p)| {
                let project_id = p.project_id.as_ref()?;
                if p.remote_device_id.is_some() || !local.contains(project_id.as_str()) {
                    return None;
                }
                Some(ActivityPane {
                    terminal_id: id.clone(),
                    project_id: project_id.clone(),
                    worktree_id: p.worktree_id.clone(),
                    state: p.state,
                    updated_at: p.updated_at,
                })
            })
            .collect();
        let states: Vec<_> = self
            .state
            .ai_runtime_state
            .project_states
            .iter()
            .filter(|s| local.contains(s.project_id.as_str()))
            .collect();
        let mut pet = self.state.pet.clone();
        pet.error = None;
        pet.source.clear();
        let counts = &self.state.notifications;
        let settings = self.runtime_service.workspace_settings().ok();
        json!({"settings":settings,"panes":panes,"projectStates":states,"pet":pet,"petEnabled":self.state.settings.pet_enabled,
        "dailyLevel":self.state.daily_level,"notificationCounts":{
            "channels":counts.channel_count,"enabled":counts.enabled_count,"configured":counts.configured_count
        }})
    }

    pub(super) fn apply_machine_activity(
        &mut self,
        mut value: serde_json::Value,
        cx: &mut gpui::Context<Self>,
    ) {
        let Some(identity) = self.runtime_service.machine_identity() else {
            return;
        };
        let device_id = identity.host.device_id.clone();
        let Ok(panes) = serde_json::from_value::<Vec<ActivityPane>>(value["panes"].take()) else {
            return;
        };
        let Ok(states) = serde_json::from_value(value["projectStates"].take()) else {
            return;
        };
        let Ok(level) = serde_json::from_value(value["dailyLevel"].take()) else {
            return;
        };
        let Ok(pet) = serde_json::from_value(value["pet"].take()) else {
            return;
        };
        if let Ok(settings) = serde_json::from_value(value["settings"].take()) {
            self.apply_machine_settings(settings, cx);
        }
        self.state.daily_level = level;
        self.state.pet = pet;
        self.state.settings.pet_enabled = value["petEnabled"].as_bool().unwrap_or_default();
        let counts = &value["notificationCounts"];
        self.state.notifications.channel_count =
            counts["channels"].as_u64().unwrap_or_default() as usize;
        self.state.notifications.enabled_count =
            counts["enabled"].as_u64().unwrap_or_default() as usize;
        self.state.notifications.configured_count =
            counts["configured"].as_u64().unwrap_or_default() as usize;
        self.state.ai_runtime_state.project_states = states;
        self.pane_agent_lifecycle = panes
            .into_iter()
            .filter(|p| {
                self.state
                    .projects
                    .iter()
                    .any(|project| project.id == p.project_id)
            })
            .map(|p| {
                (
                    p.terminal_id,
                    PaneAgentLifecycle {
                        state: p.state,
                        project_id: Some(p.project_id),
                        worktree_id: p.worktree_id,
                        terminal_instance_id: None,
                        remote_device_id: Some(device_id.clone()),
                        updated_at: p.updated_at,
                        claude_runtime_managed: false,
                    },
                )
            })
            .collect();
        self.refresh_agent_lifecycle_ui(cx);
        self.invalidate_ui_region(cx, super::UiRegion::WorkspaceChrome);
        self.invalidate_status_bar(cx);
    }
}
