use super::*;
use codux_runtime::remote::{OperationState, TriggerAction, TriggerApply};
use codux_runtime::triggers::TriggerProject;
use serde_json::{Value, json};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TriggerSnapshot {
    project_id: String,
    revision: u64,
    data: TriggerProject,
    terminals: HashMap<String, TerminalState>,
}

impl CoduxApp {
    pub(in crate::app) fn host_trigger_snapshot(&self, project: &str) -> Result<Value, String> {
        if !self
            .runtime_service
            .project_list()
            .projects
            .iter()
            .any(|p| p.id == project && p.runtime_target.remote_device_id().is_none())
        {
            return Err("Unknown local project.".into());
        }
        self.trigger_workspace
            .store
            .as_ref()
            .map_err(Clone::clone)?;
        let engine = &self.trigger_workspace.engine;
        let mut data = engine.project(project).cloned().unwrap_or_default();
        data.git_fingerprints.clear();
        let terminals = data
            .definitions
            .iter()
            .map(|d| (d.terminal_id.clone(), engine.terminal_state(&d.terminal_id)))
            .collect();
        Ok(json!(TriggerSnapshot {
            project_id: project.into(),
            revision: engine.project_revision(project),
            data,
            terminals
        }))
    }

    pub(in crate::app) fn apply_host_trigger(
        &mut self,
        device: &str,
        op: &TriggerApply,
        cx: &mut Context<Self>,
    ) -> Result<Value, String> {
        let service = self.runtime_service.clone();
        let result = service.execute_trigger_intent(device, op, || {
            use OperationState::*;
            let project = &op.project_id;
            let id = &op.trigger_id;
            let current = self.trigger_workspace.engine.project_revision(project);
            if current != op.expected_revision {
                return Ok((Conflict, current));
            }
            let existing = self.trigger_workspace.engine.definition(id).cloned();
            if existing.as_ref().is_some_and(|d| &d.project_id != project)
                || (existing.is_none() && !matches!(op.action, TriggerAction::Save { .. }))
            {
                return Ok((Forbidden, current));
            }
            if self.trigger_workspace.store.is_err() {
                return Ok((Failed, current));
            }
            match &op.action {
                TriggerAction::Save { definition, layout } => {
                    let mut d: TriggerDefinition = serde_json::from_value(definition.clone())
                        .map_err(|_| "Invalid trigger.")?;
                    let workspaces = codux_runtime::project_store::ProjectStore::new(
                        self.state.support_dir.clone(),
                    )
                    .project_workspaces_snapshot();
                    if &d.id != id
                        || &d.project_id != project
                        || !workspaces.iter().any(|p| {
                            &p.root_project_id == project && p.workspace_path == d.working_directory
                        })
                    {
                        return Ok((Forbidden, current));
                    }
                    d.runtime_target = ProjectRuntimeTarget::Local;
                    // A new trigger receives a host-owned terminal identity.
                    d.terminal_id = existing
                        .as_ref()
                        .map(|d| d.terminal_id.clone())
                        .unwrap_or_else(|| format!("gpui-trigger-{}", uuid::Uuid::new_v4()));
                    d.exited = existing.as_ref().is_some_and(|d| d.exited);
                    let mut next = self.trigger_workspace.engine.clone();
                    if next.upsert(d.clone(), app_now_seconds() as i64).is_err() {
                        return Ok((Failed, current));
                    }
                    if let Some(layout) = layout {
                        set_layout(&mut next, project, layout.clone())?;
                    }
                    if self
                        .trigger_workspace
                        .store
                        .as_ref()
                        .unwrap()
                        .save(&next.data)
                        .is_err()
                    {
                        return Ok((Failed, current));
                    }
                    self.reset_blackboard_trigger(id);
                    self.trigger_workspace.engine = next;
                    self.invalidate_trigger_git_probe(project);
                    self.mount_trigger_terminal(&d, cx);
                    self.flush_trigger_changes(cx);
                }
                TriggerAction::Layout { layout } => {
                    let mut next = self.trigger_workspace.engine.clone();
                    set_layout(&mut next, project, layout.clone())?;
                    next.revision = next.revision.wrapping_add(1);
                    if self
                        .trigger_workspace
                        .store
                        .as_ref()
                        .unwrap()
                        .save(&next.data)
                        .is_err()
                    {
                        return Ok((Failed, current));
                    }
                    self.trigger_workspace.engine = next;
                    self.flush_trigger_changes(cx);
                }
                TriggerAction::SetEnabled { enabled } => {
                    if existing.as_ref().is_some_and(|d| d.enabled != *enabled) {
                        self.toggle_trigger(id, cx);
                    }
                    if self
                        .trigger_workspace
                        .engine
                        .definition(id)
                        .is_none_or(|d| d.enabled != *enabled)
                    {
                        return Ok((Failed, current));
                    }
                }
                TriggerAction::Delete => {
                    if let Some(d) = self.trigger_workspace.engine.remove(id) {
                        self.invalidate_trigger_git_probe(&d.project_id);
                        let _ = self.kill_terminal_session_if_present(&d.terminal_id);
                        self.trigger_workspace.panes.remove(&d.terminal_id);
                        self.remove_registered_terminal_pane(&d.terminal_id);
                        self.flush_trigger_changes(cx);
                    }
                }
                TriggerAction::Fire => self.fire_trigger(id, cx),
                TriggerAction::Exit => self.exit_trigger_terminal(id, cx),
                TriggerAction::Restart => self.restart_trigger_terminal(id, cx),
            }
            let revision = self.trigger_workspace.engine.project_revision(project);
            Ok((
                if self.trigger_workspace.save_error.is_some() {
                    Unknown
                } else {
                    Applied
                },
                revision,
            ))
        })?;
        Ok(json!(result))
    }

    pub(in crate::app) fn detach_machine_triggers(&mut self) {
        let state = &mut self.trigger_workspace;
        state.request_sequence = state.request_sequence.wrapping_add(1);
        state.panes.clear();
        state.attach_errors.clear();
        state.remote_revision = 0;
    }

    pub(in crate::app) fn load_machine_triggers(&mut self, cx: &mut Context<Self>) {
        let Some(project_id) = self.selected_project_id() else {
            return;
        };
        if self.runtime_service.machine_identity().is_none() || self.machine.detached {
            return;
        }
        let state = &mut self.trigger_workspace;
        if state.remote_project.as_ref() != Some(&project_id) {
            state.remote_project = Some(project_id.clone());
            state.remote_revision = 0;
            state.engine = TriggerEngine::default();
            state.selected = None;
            state.panes.clear();
        }
        state.request_sequence = state.request_sequence.wrapping_add(1);
        let sequence = state.request_sequence;
        let service = self.runtime_service.clone();
        let requested = project_id.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                serde_json::from_value::<TriggerSnapshot>(service.machine_trigger_list(requested)?)
                    .map_err(|_| "Invalid trigger snapshot.".to_string())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r);
            let _ = this.update(cx, |app, cx| {
                if app.machine.detached
                    || sequence != app.trigger_workspace.request_sequence
                    || app.selected_project_id().as_ref() != Some(&project_id)
                {
                    return;
                }
                match result {
                    Ok(snapshot) if snapshot.project_id == project_id => {
                        let mut engine = TriggerEngine::default();
                        let mut data = snapshot.data;
                        let target = app
                            .state
                            .selected_project
                            .as_ref()
                            .unwrap()
                            .runtime_target
                            .clone();
                        for d in &mut data.definitions {
                            d.runtime_target = target.clone();
                        }
                        let definitions = data.definitions.clone();
                        engine.data.projects.insert(project_id, data);
                        for (id, state) in snapshot.terminals {
                            engine.set_terminal_state(&id, state);
                        }
                        app.trigger_workspace.engine = engine;
                        app.trigger_workspace.remote_revision = snapshot.revision;
                        app.trigger_workspace.remote_error = None;
                        app.trigger_workspace.panes.retain(|id, _| {
                            definitions
                                .iter()
                                .any(|d| !d.exited && d.terminal_id == *id)
                        });
                        for d in &definitions {
                            app.attach_remote_trigger(d, cx);
                        }
                    }
                    Ok(_) => return,
                    Err(e) => app.trigger_workspace.remote_error = Some(e),
                }
                app.invalidate_ui_region(cx, UiRegion::WorkspaceBody);
            });
        })
        .detach();
    }

    fn attach_remote_trigger(&mut self, d: &TriggerDefinition, cx: &mut Context<Self>) {
        if d.exited
            || self.trigger_workspace.panes.contains_key(&d.terminal_id)
            || self
                .runtime_service
                .machine_terminal_running(Some(&d.terminal_id))
                != Some(true)
        {
            return;
        }
        let config = codux_runtime::terminal_pty::TerminalPtyConfig {
            runtime_target: d.runtime_target.clone(),
            root_project_id: Some(d.project_id.clone()),
            cwd: Some(d.working_directory.clone()),
            terminal_id: Some(d.terminal_id.clone()),
            title: Some(d.title.clone()),
            ..Default::default()
        };
        let (pane, pending) = TerminalPane::pending_for_workspace_pty(
            cx,
            &self.runtime_service,
            config.clone(),
            self.terminal_config_from_settings(),
        );
        self.register_terminal_pane(Some(&d.terminal_id), &pane, cx);
        self.trigger_workspace
            .panes
            .insert(d.terminal_id.clone(), pane);
        self.spawn_attach_pending_terminals(None, vec![(config, pending.existing_only())], cx);
    }

    pub(super) fn submit_trigger(
        &mut self,
        id: &str,
        action: TriggerAction,
        cx: &mut Context<Self>,
    ) {
        let Some(project_id) = self.selected_project_id() else {
            return;
        };
        if self.trigger_workspace.remote_project.as_ref() != Some(&project_id) {
            return;
        }
        let saving = matches!(&action, TriggerAction::Save { .. });
        let deleting = matches!(&action, TriggerAction::Delete);
        let revision = if saving {
            self.trigger_workspace.editor_revision
        } else {
            None
        }
        .unwrap_or(self.trigger_workspace.remote_revision);
        let request = TriggerApply {
            project_id: project_id.clone(),
            trigger_id: id.into(),
            action,
            expected_revision: revision,
            operation_id: uuid::Uuid::new_v4().to_string(),
        };
        let service = self.runtime_service.clone();
        let origin = service.clone();
        let generation = self.project_switch_generation;
        let editor = self.trigger_workspace.editor.clone();
        let target = id.to_string();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.machine_trigger_apply(request)
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r);
            let _ = this.update(cx, |app, cx| {
                if app.machine.detached
                    || !app.runtime_service.same_workspace(&origin)
                    || generation != app.project_switch_generation
                    || app.selected_project_id().as_ref() != Some(&project_id)
                {
                    return;
                }
                match result {
                    Ok(r) if r.state == OperationState::Applied => {
                        if saving && app.trigger_workspace.editor == editor {
                            app.trigger_workspace.selected = Some(target);
                            app.trigger_workspace.split_target = None;
                            app.trigger_workspace.editor = None;
                            app.trigger_workspace.editor_revision = None;
                        }
                        if deleting {
                            app.trigger_workspace.delete_pending = None;
                            app.trigger_workspace.maximized = None;
                        }
                    }
                    result => {
                        let state = result
                            .as_ref()
                            .map(|r| r.state)
                            .unwrap_or(OperationState::Unknown);
                        let message = app.operation_feedback(state);
                        app.show_toast(message, cx);
                    }
                }
                app.load_machine_triggers(cx);
                app.invalidate_ui_region(cx, UiRegion::WorkspaceBody);
            });
        })
        .detach();
    }
}

fn set_layout(engine: &mut TriggerEngine, project: &str, layout: Value) -> Result<(), String> {
    let data = engine
        .data
        .projects
        .get_mut(project)
        .ok_or("Unknown trigger project.")?;
    let tree = serde_json::from_value(layout).map_err(|_| "Invalid trigger layout.")?;
    data.layout = codux_runtime::terminal_layout::normalize_split_tree(
        Some(tree),
        &Default::default(),
        &[],
        data.definitions.len(),
    );
    Ok(())
}
