use super::*;

pub(super) fn default_project_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("Project")
        .to_string()
}

impl RemoteHostRuntime {
    pub(super) fn handle_project_add(&self, envelope: &RemoteEnvelope) {
        let Some(path) = envelope.payload.get("path").and_then(Value::as_str) else {
            self.send_error(envelope, "Project path is required.");
            return;
        };
        let name = envelope
            .payload
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| default_project_name(path));
        match ProjectStore::new(self.support_dir.clone()).create_project(ProjectCreateRequest {
            name,
            path: path.to_string(),
            badge_text: None,
            badge_symbol: None,
            badge_color_hex: None,
            environment_variables: Default::default(),
            runtime_target: ProjectRuntimeTarget::Local,
        }) {
            Ok(baseline) => {
                crate::runtime_state::note_pet_project_membership_change(&self.support_dir);
                let project_id = baseline.selected_project_id.unwrap_or_default();
                self.reply(
                    envelope,
                    REMOTE_PROJECT_UPDATED,
                    json!({ "action": "add", "projectId": project_id }),
                );
                self.broadcast_project_and_terminal_lists(envelope.device_id.as_deref());
            }
            Err(error) => self.send_error(envelope, &error),
        }
    }

    pub(super) fn handle_project_edit(&self, envelope: &RemoteEnvelope) {
        let Some(project_id) = envelope.payload.get("projectId").and_then(Value::as_str) else {
            self.send_error(envelope, "Project id is required.");
            return;
        };
        let Some(path) = envelope.payload.get("path").and_then(Value::as_str) else {
            self.send_error(envelope, "Project path is required.");
            return;
        };
        let name = envelope
            .payload
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| default_project_name(path));
        match ProjectStore::new(self.support_dir.clone()).apply_paired_project_edit(
            Some(project_id),
            &name,
            path,
            None,
        ) {
            Ok(_) => {
                crate::runtime_state::note_pet_project_membership_change(&self.support_dir);
                self.reply(
                    envelope,
                    REMOTE_PROJECT_UPDATED,
                    json!({ "action": "edit", "projectId": project_id }),
                );
                self.broadcast_project_and_terminal_lists(envelope.device_id.as_deref());
            }
            Err(error) => self.send_error(envelope, &error),
        }
    }

    pub(super) fn handle_project_remove(&self, envelope: &RemoteEnvelope) {
        let Some(project_id) = envelope.payload.get("projectId").and_then(Value::as_str) else {
            self.send_error(envelope, "Project id is required.");
            return;
        };
        match ProjectStore::new(self.support_dir.clone()).close_project(project_id) {
            Ok(_) => {
                crate::runtime_state::note_pet_project_membership_change(&self.support_dir);
                self.remove_project_state(project_id);
                self.reply(
                    envelope,
                    REMOTE_PROJECT_UPDATED,
                    json!({ "action": "remove", "projectId": project_id }),
                );
                self.broadcast_project_and_terminal_lists(envelope.device_id.as_deref());
            }
            Err(error) => self.send_error(envelope, &error),
        }
    }

    pub(super) fn handle_project_select(self: &Arc<Self>, envelope: &RemoteEnvelope) {
        let Some(project_id) = envelope.payload.get("projectId").and_then(Value::as_str) else {
            self.send_error(envelope, "Project id is required.");
            return;
        };
        crate::runtime_trace::runtime_trace(
            "remote",
            &format!(
                "project_select start device={} project={project_id}",
                envelope.device_id.as_deref().unwrap_or("")
            ),
        );
        let preferred_worktree_id = envelope
            .payload
            .get("worktreeId")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty());
        let device_id = envelope.device_id.as_deref();
        match self.remote_project_scope_with_worktree(project_id, preferred_worktree_id) {
            Ok(scope) => {
                if let Err(error) = self.ensure_remote_project_terminal(&scope) {
                    crate::runtime_trace::runtime_trace(
                        "remote",
                        &format!(
                            "project_select error device={} project={project_id} error={error}",
                            envelope.device_id.as_deref().unwrap_or("")
                        ),
                    );
                    self.send_error(envelope, &error);
                    return;
                }
                self.set_remote_project_scope(device_id, &scope.project_id);
                self.reply(
                    envelope,
                    REMOTE_PROJECT_SELECTED,
                    json!({ "projectId": scope.project_id, "worktreeId": scope.worktree_id }),
                );
                self.send_project_and_terminal_snapshots(envelope.device_id.as_deref());
                crate::runtime_trace::runtime_trace(
                    "remote",
                    &format!(
                        "project_select ok device={} project={}",
                        envelope.device_id.as_deref().unwrap_or(""),
                        scope.project_id
                    ),
                );
            }
            Err(error) => {
                crate::runtime_trace::runtime_trace(
                    "remote",
                    &format!(
                        "project_select error device={} project={project_id} error={error}",
                        envelope.device_id.as_deref().unwrap_or("")
                    ),
                );
                self.send_error(envelope, &error)
            }
        }
    }

    pub(super) fn remote_project_list_payload(&self, device_id: Option<&str>) -> Value {
        let store = ProjectStore::new(self.support_dir.clone());
        let baseline = store.list_snapshot();
        // Only advertise local projects to a controller. A project backed by
        // another runtime target lives there; this host can't
        // serve its terminal — it would spawn a wrong local shell because the
        // remote path doesn't exist here. Chained host→host forwarding isn't
        // supported, so hiding them keeps the controller from opening a project
        // it can never actually use, so derive the local set from full records.
        let local_ids: HashSet<String> = store
            .projects_snapshot()
            .into_iter()
            .filter(|project| project.runtime_target.is_local())
            .map(|project| project.id)
            .collect();
        let selected_project_id = self
            .remote_project_scope_id(device_id)
            .filter(|id| local_ids.contains(id))
            .or_else(|| {
                baseline
                    .selected_project_id
                    .clone()
                    .filter(|id| local_ids.contains(id))
            })
            .or_else(|| {
                baseline
                    .projects
                    .iter()
                    .find(|project| local_ids.contains(&project.id))
                    .map(|project| project.id.clone())
            });
        let mut payload = runtime_project::project_list_payload_with_worktrees(
            baseline
                .projects
                .iter()
                .cloned()
                .filter(|project| local_ids.contains(&project.id))
                .map(|project| runtime_project::ProjectListItem {
                    id: project.id,
                    name: project.name,
                    path: project.path,
                }),
            selected_project_id,
            // Legacy device-scoped selection stays independent of the host.
            None,
            store
                .snapshot()
                .worktrees
                .into_iter()
                .filter(|worktree| local_ids.contains(&worktree.project_id))
                .map(|worktree| runtime_project::ProjectWorktreeListItem {
                    id: worktree.id,
                    project_id: worktree.project_id,
                    name: worktree.name,
                    branch: worktree.branch,
                    exists: Path::new(&worktree.path).is_dir(),
                    path: worktree.path,
                    status: worktree.status,
                    is_default: worktree.is_default,
                }),
        );
        if let Some(rows) = payload["projects"].as_array_mut() {
            for (row, project) in rows.iter_mut().zip(
                baseline
                    .projects
                    .iter()
                    .filter(|p| local_ids.contains(&p.id)),
            ) {
                row["exists"] = Path::new(&project.path).is_dir().into();
                row["badge"] = json!(project.badge);
                row["badgeSymbol"] = json!(project.badge_symbol);
                row["badgeColorHex"] = json!(project.badge_color_hex);
                row["gitDefaultPushRemoteName"] = json!(project.git_default_push_remote_name);
                row["selectedWorktreeId"] =
                    json!(baseline.selected_worktree_id_by_project.get(&project.id));
            }
        }
        // Preserve the mobile/legacy list verbatim. Only a whole-machine client
        // consumes the additional B-owned distribution rows and their order.
        let wsl: HashSet<_> = baseline
            .projects
            .iter()
            .filter(|p| {
                matches!(p.runtime_target, ProjectRuntimeTarget::Wsl { .. })
                    && self.workspace_owns(&p.runtime_target)
            })
            .map(|p| p.id.as_str())
            .collect();
        if !wsl.is_empty() {
            payload["wslProjects"] =
                json!(baseline.projects.iter().filter(|p|wsl.contains(p.id.as_str()))
                .map(|p|json!({
                    "id":p.id, "name":p.name, "path":p.path, "badge":p.badge,
                    "badgeSymbol":p.badge_symbol, "badgeColorHex":p.badge_color_hex,
                    "gitDefaultPushRemoteName":p.git_default_push_remote_name,
                    "selectedWorktreeId":baseline.selected_worktree_id_by_project.get(&p.id),
                })).collect::<Vec<_>>());
            payload["workspaceOrder"] = json!(
                baseline
                    .projects
                    .iter()
                    .filter(|p| self.workspace_owns(&p.runtime_target))
                    .map(|p| &p.id)
                    .collect::<Vec<_>>()
            );
            payload["wslWorktrees"] = json!(
                store
                    .snapshot()
                    .worktrees
                    .into_iter()
                    .filter(|w| wsl.contains(w.project_id.as_str()))
                    .map(|w| runtime_project::ProjectWorktreeListItem {
                        id: w.id,
                        project_id: w.project_id,
                        name: w.name,
                        branch: w.branch,
                        path: w.path,
                        status: w.status,
                        is_default: w.is_default,
                        exists: true,
                    })
                    .collect::<Vec<_>>()
            );
            if let Some(id) = baseline
                .selected_project_id
                .filter(|id| wsl.contains(id.as_str()))
            {
                payload["workspaceSelectedProjectId"] = id.into();
            }
        }
        payload
    }
}
