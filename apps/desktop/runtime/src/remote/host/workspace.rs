use super::*;
use codux_protocol::workspace::*;

impl RemoteHostRuntime {
    pub(super) fn workspace_domains(&self) -> Vec<&'static str> {
        let mut domains = vec![
            "projects",
            "sessionSnapshots",
            "favorites",
            "taskMemo",
            "workspaceProfiles",
            "workspaceSettings",
            "dbQuery",
            "dbExecute",
            "operationStatus",
        ];
        if self.workspace_wsl.get().is_some() {
            domains.push("wslProjects");
        }
        if self
            .workspace_dispatch
            .lock()
            .ok()
            .is_some_and(|s| s.as_ref().is_some_and(|s| !s.is_disconnected()))
        {
            domains.extend(["globalStats", "triggers", "activity", "workspaceMemory"]);
        }
        domains
    }

    pub(super) fn target_body<T: serde::de::DeserializeOwned>(
        &self,
        envelope: &RemoteEnvelope,
    ) -> Result<T, String> {
        // Validate the remaining object separately. Serde flatten may silently
        // discard extra keys of a deny_unknown_fields body.
        let mut body = envelope.payload.clone();
        let object = body.as_object_mut().ok_or("Malformed workspace request.")?;
        let host = object.remove("hostId").ok_or("Missing host identity")?;
        let instance = object
            .remove("runtimeInstanceId")
            .ok_or("Missing host instance")?;
        if host.as_str().unwrap_or_default().is_empty()
            || host != self.snapshot().host_id
            || instance != self.runtime_instance_id
            || envelope.device_id.as_deref().unwrap_or_default().is_empty()
        {
            return Err("The remote workspace has changed.".into());
        }
        serde_json::from_value(body).map_err(|_| "Malformed workspace request.".into())
    }

    pub(super) fn handle_workspace_project(&self, envelope: &RemoteEnvelope) {
        match self
            .target_body::<ProjectAction>(envelope)
            .and_then(|operation| self.apply_project_action(operation))
        {
            Ok((value, changed)) => {
                if changed {
                    crate::runtime_state::note_pet_project_membership_change(&self.support_dir);
                    self.broadcast_project_and_terminal_lists(envelope.device_id.as_deref());
                }
                self.reply(envelope, PROJECT_RESULT, value)
            }
            Err(reason) => self.send_error(envelope, &reason),
        }
    }

    fn apply_project_action(&self, op: ProjectAction) -> Result<(Value, bool), String> {
        use crate::project_store::{ProjectDefaultPushRemoteRequest, ProjectReorderRequest};
        let store = ProjectStore::new(self.support_dir.clone());
        let local = |id: &str| -> Result<(), String> {
            if store
                .projects_snapshot()
                .iter()
                .any(|p| p.id == id && self.workspace_owns(&p.runtime_target))
            {
                Ok(())
            } else {
                Err("Project is not on this computer.".into())
            }
        };
        let local_path = |path: &str| -> Result<(), String> {
            if store.runtime_target_for_workspace_path(path)?.is_local()
                && store.workspace_summary_by_path(path).is_some()
            {
                Ok(())
            } else {
                Err("Unknown workspace.".into())
            }
        };
        let mut value = json!({});
        match op {
            ProjectAction::Add { name, path, badge } => {
                value["projectId"] = store
                    .apply_paired_project_edit(None, &name, &path, badge)?
                    .into();
            }
            ProjectAction::Edit {
                project_id,
                name,
                path,
                badge,
            } => {
                value["projectId"] = store
                    .apply_paired_project_edit(Some(&project_id), &name, &path, badge)?
                    .into();
            }
            ProjectAction::Remove { project_id } => {
                local(&project_id)?;
                store.close_project(&project_id)?;
                self.remove_project_state(&project_id);
            }
            ProjectAction::Reorder { project_ids } => {
                let all = store.projects_snapshot();
                let visible: HashSet<_> = all
                    .iter()
                    .filter(|p| self.workspace_owns(&p.runtime_target))
                    .map(|p| p.id.clone())
                    .collect();
                if project_ids.len() != visible.len()
                    || project_ids.iter().cloned().collect::<HashSet<_>>() != visible
                {
                    return Err("Project order has changed.".into());
                }
                // Preserve the slots of projects owned by other paired computers.
                let mut ordered = project_ids.into_iter();
                let project_ids = all
                    .into_iter()
                    .map(|p| {
                        if visible.contains(&p.id) {
                            ordered.next().expect("validated visible set")
                        } else {
                            p.id
                        }
                    })
                    .collect();
                store.reorder_projects(ProjectReorderRequest { project_ids })?;
            }
            ProjectAction::PushRemote {
                project_id,
                remote_name,
            } => {
                local(&project_id)?;
                store.set_default_push_remote(ProjectDefaultPushRemoteRequest {
                    project_id,
                    remote_name,
                })?;
            }
            ProjectAction::Applications => {
                return Ok((
                    json!(crate::project_open::project_open_applications()),
                    false,
                ));
            }
            ProjectAction::Open {
                path,
                application_id,
            } => {
                local_path(&path)?;
                crate::project_open::project_open_in_application(
                    crate::project_open::ProjectOpenApplicationRequest {
                        project_path: path,
                        application_id,
                    },
                )?;
                return Ok((value, false));
            }
            ProjectAction::FileOpen { path, entry } => {
                local_path(&path)?;
                crate::files::FilesService::open_path(&path, &entry)?;
                return Ok((value, false));
            }
            ProjectAction::FileReveal { path, entry } => {
                local_path(&path)?;
                crate::files::FilesService::reveal(&path, &entry)?;
                return Ok((value, false));
            }
            ProjectAction::Reveal { path } => {
                local_path(&path)?;
                crate::project_open::project_reveal_in_file_manager(&path)?;
                return Ok((value, false));
            }
        }
        Ok((value, true))
    }
}

pub enum WorkspaceCommand {
    Memory(MemoryAction),
    Activity,
    Stats(StatsRequest),
    TriggerList(ProjectQuery),
    TriggerApply(TriggerApply),
}

pub struct WorkspaceCall {
    envelope: RemoteEnvelope,
    pub command: WorkspaceCommand,
}

impl WorkspaceCall {
    pub fn device(&self) -> &str {
        self.envelope.device_id.as_deref().unwrap_or_default()
    }
}

impl RemoteHostRuntime {
    pub fn bind_workspace_dispatch(&self) -> flume::Receiver<WorkspaceCall> {
        let (tx, rx) = flume::unbounded();
        *self.workspace_dispatch.lock().unwrap() = Some(tx);
        rx
    }
    pub fn workspace_call_allowed(&self, call: &WorkspaceCall) -> bool {
        self.route_active(&call.envelope) && self.workspace_device_allowed(call.device())
    }
    pub fn workspace_device_allowed(&self, id: &str) -> bool {
        let summary = self.snapshot();
        summary.enabled
            && !id.is_empty()
            && summary
                .device_list
                .iter()
                .any(|d| d.id == id && d.revoked_at.is_none())
    }
    pub(super) fn dispatch_workspace_call(&self, envelope: &RemoteEnvelope) {
        let command = match envelope.kind.as_str() {
            MEMORY_CALL => self.target_body(envelope).map(WorkspaceCommand::Memory),
            ACTIVITY_GET => self
                .target_body::<EmptyQuery>(envelope)
                .map(|_| WorkspaceCommand::Activity),
            STATS_GET => self.target_body(envelope).map(WorkspaceCommand::Stats),
            TRIGGER_LIST => self
                .target_body(envelope)
                .map(WorkspaceCommand::TriggerList),
            TRIGGER_APPLY => self
                .target_body(envelope)
                .map(WorkspaceCommand::TriggerApply),
            _ => return,
        };
        let Ok(command) = command else {
            return self.send_error(envelope, "Invalid workspace request");
        };
        let call = WorkspaceCall {
            envelope: envelope.clone(),
            command,
        };
        if !self.workspace_call_allowed(&call) {
            return self.send_error(envelope, "Workspace permission revoked");
        }
        if let Some(tx) = self.workspace_dispatch.lock().unwrap().as_ref()
            && tx.send(call).is_ok()
        {
            return;
        }
        self.send_error(envelope, "Host workspace is unavailable")
    }
    pub fn complete_workspace_call(&self, call: WorkspaceCall, result: Result<Value, String>) {
        if !self.workspace_call_allowed(&call) {
            return;
        }
        let kind = match &call.command {
            WorkspaceCommand::Memory(_) => MEMORY_RESULT,
            WorkspaceCommand::Activity => ACTIVITY_SNAPSHOT,
            WorkspaceCommand::Stats(_) => STATS_SNAPSHOT,
            WorkspaceCommand::TriggerList(_) => TRIGGER_SNAPSHOT,
            WorkspaceCommand::TriggerApply(_) => TRIGGER_RESULT,
        };
        match result {
            Ok(snapshot) => self.reply(&call.envelope, kind, snapshot),
            Err(reason) => self.send_error(&call.envelope, &reason),
        }
    }
    pub fn notify_workspace_change(&self, stats: bool, revision: u64) {
        let kind = if stats {
            STATS_CHANGED
        } else {
            TRIGGER_CHANGED
        };
        for device in self
            .resource_subscriptions
            .devices_for(REMOTE_RESOURCE_PROJECTS, None, None)
        {
            self.send(kind, Some(&device), None, json!({"revision":revision}));
        }
    }
}
