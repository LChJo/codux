//! The paired window talks only to this host. Resolve each distribution on
//! the owning machine and use the same stdio client as its desktop window.
use super::*;
use crate::wsl::{WslRuntimeClient, WslRuntimeManager};
use codux_protocol::workspace::{WSL_RESULT, WslProjectRequest};

impl RemoteHostRuntime {
    pub(crate) fn attach_workspace_wsl(&self, manager: Arc<WslRuntimeManager>) {
        let _ = self.workspace_wsl.set(manager);
    }

    pub(super) fn workspace_owns(&self, target: &ProjectRuntimeTarget) -> bool {
        target.is_local()
            || (matches!(target, ProjectRuntimeTarget::Wsl { .. })
                && self.workspace_wsl.get().is_some())
    }

    pub(super) fn workspace_wsl_client(
        &self,
        target: &ProjectRuntimeTarget,
    ) -> Result<Arc<WslRuntimeClient>, String> {
        let ProjectRuntimeTarget::Wsl { distribution } = target else {
            return Err("Unknown WSL project on the host.".into());
        };
        if !crate::settings::SettingsService::new(self.support_dir.clone())
            .summary()
            .wsl_enabled
        {
            return Err("WSL integration is disabled on the host.".into());
        }
        self.workspace_wsl
            .get()
            .ok_or("WSL is not supported on this host.")?
            .client_for(distribution)
            .map_err(|_| "The host WSL runtime is unavailable.".to_string())
    }

    pub(super) fn handle_workspace_wsl(&self, envelope: &RemoteEnvelope) {
        let device = envelope.device_id.as_deref().unwrap_or_default();
        if !self.route_active(envelope) || !self.workspace_device_allowed(device) {
            return;
        }
        let result = self
            .target_body(envelope)
            .and_then(|body| self.request_workspace_wsl(body));
        if !self.route_active(envelope) || !self.workspace_device_allowed(device) {
            return;
        }
        match result {
            Ok(value) => self.reply(envelope, WSL_RESULT, json!({"result":value})),
            Err(error) => self.send_error(envelope, &error),
        }
    }

    fn request_workspace_wsl(&self, request: WslProjectRequest) -> Result<Value, String> {
        let WslProjectRequest {
            project_id,
            method,
            mut params,
        } = request;
        // No arbitrary stdio methods, terminal controls, client routing data or
        // commands from another remote project are accepted on this channel.
        if !matches!(
            method.as_str(),
            "file.list"
                | "file.read"
                | "file.readBytes"
                | "file.write"
                | "file.writeBytes"
                | "file.mkdir"
                | "file.delete"
                | "file.rename"
                | "file.copy"
                | "file.move"
                | "git.status"
                | "git.invoke"
                | "git.read"
                | "worktree.list"
                | "worktree.create"
                | "worktree.merge"
                | "worktree.remove"
                | "ai.state"
                | "ai.session"
        ) && !method.starts_with("blackboard.")
        {
            return Err("Unsupported WSL project operation.".into());
        }
        let store = ProjectStore::new(self.support_dir.clone());
        let snapshot = store.snapshot();
        let project = snapshot
            .projects
            .iter()
            .find(|p| p.id == project_id)
            .ok_or("Unknown WSL project on the host.")?;
        let object = params
            .as_object_mut()
            .ok_or("Invalid WSL operation parameters.")?;
        if let Some(path) = object.get("projectPath").and_then(Value::as_str) {
            if path != project.path
                && !snapshot
                    .worktrees
                    .iter()
                    .any(|w| w.project_id == project_id && w.path == path)
            {
                return Err("The WSL workspace has changed.".into());
            }
        }
        if method.starts_with("blackboard.")
            || method.starts_with("worktree.")
            || method.starts_with("ai.")
        {
            object.insert("projectId".into(), json!(project_id));
            object.insert("projectName".into(), json!(project.name));
            object
                .entry("projectPath")
                .or_insert_with(|| json!(project.path));
        }
        let client = self.workspace_wsl_client(&project.runtime_target)?;
        let task_title = params["taskTitle"].as_str().map(str::to_owned);
        let base = params["baseBranch"].as_str().map(str::to_owned);
        let mut value = client.request(&method, params)?;
        if method.starts_with("worktree.") {
            let fresh = store
                .projects_snapshot()
                .into_iter()
                .find(|p| p.id == project_id);
            if fresh.is_none_or(|p| {
                p.path != project.path || p.runtime_target != project.runtime_target
            }) {
                return Err("The WSL project has changed.".into());
            }
            crate::runtime_state::RuntimeService::reconcile_paired_wsl_worktrees(
                &store,
                &project_id,
                &mut value,
                method == "worktree.create",
                task_title.as_deref(),
                base.as_deref(),
            )?;
        }
        if matches!(
            method.as_str(),
            "worktree.create" | "worktree.merge" | "worktree.remove"
        ) {
            self.broadcast_project_list(None);
            self.push_event(RemoteHostEvent::WorktreesChanged {
                project_id,
                project_path: project.path.clone(),
            });
        }
        Ok(value)
    }
}
