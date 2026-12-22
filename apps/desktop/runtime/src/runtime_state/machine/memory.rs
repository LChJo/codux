//! Route memory tools to the service that owns their store. Avoid passing a
//! model provider, queue implementation or extraction credentials over iroh.
use super::*;
use crate::remote::{WorkspaceCall, WorkspaceCommand};
use codux_protocol::workspace::{MEMORY_CALL, MEMORY_RESULT, MemoryAction};

impl MachineWorkspace {
    pub(in crate::runtime_state) fn memory_call<T: serde::de::DeserializeOwned>(
        &self,
        action: MemoryAction,
    ) -> Result<T, String> {
        let mut reply: Value =
            self.request("workspaceMemory", MEMORY_CALL, MEMORY_RESULT, action)?;
        let value = reply.get_mut("value").ok_or("Invalid memory reply")?.take();
        serde_json::from_value(value).map_err(|e| format!("Invalid remote memory result: {e}"))
    }
}

impl RuntimeService {
    pub fn run_memory_request(&self, call: WorkspaceCall) {
        let host = self.clone();
        crate::async_runtime::spawn_blocking(move || {
            if !host.workspace_call_allowed(&call) {
                return;
            }
            let WorkspaceCommand::Memory(action) = &call.command else {
                return;
            };
            let result = host
                .host_memory_action(action.clone())
                .map(|value| json!({"value":value}));
            host.complete_workspace_call(call, result);
        });
    }

    fn host_memory_action(&self, action: MemoryAction) -> Result<Value, String> {
        use MemoryAction::*;
        if self.machine.is_some() {
            return Err("Cannot forward memory calls.".into());
        }
        let projects = ProjectStore::new(self.support_dir.clone()).projects_snapshot();
        // Orphaned records remain manageable after closing a local project.
        // A project on another paired machine is outside this authorization.
        let check = |id: Option<&str>| -> Result<(), String> {
            if id.is_some_and(|id| {
                projects
                    .iter()
                    .any(|p| p.id == id && p.runtime_target.remote_device_id().is_some())
            }) {
                return Err("The selected project belongs to another computer.".into());
            }
            Ok(())
        };
        match &action {
            Summary { project_id }
            | Manager { project_id, .. }
            | Management { project_id, .. }
            | Archive { project_id, .. }
            | Restore { project_id, .. }
            | DeleteEntry { project_id, .. }
            | DeleteSummary { project_id, .. } => check(project_id.as_deref())?,
            DeleteProfile { project_id }
            | DeleteProject { project_id }
            | GenerateProfile { project_id }
            | RefreshProfile { project_id } => check(Some(project_id))?,
            Migrate {
                from_project_id,
                to_project_id,
                ..
            } => {
                check(Some(from_project_id))?;
                check(Some(to_project_id))?;
            }
            _ => {}
        }
        let store = MemoryService::new(self.support_dir.clone());
        Ok(match action {
            Summary { project_id } => json!(store.summary(project_id.as_deref())),
            Management {
                scope,
                project_id,
                tier,
                status,
                limit,
            } => json!(store.management_snapshot(MemoryManagementRequest {
                scope,
                project_id,
                tier,
                status,
                limit
            })?),
            Manager {
                scope,
                project_id,
                tab,
                limit,
            } => {
                let rows = projects
                    .into_iter()
                    .filter(|p| p.runtime_target.remote_device_id().is_none())
                    .map(|p| crate::memory::MemoryProjectInfo {
                        id: p.id,
                        name: p.name,
                        path: p.path,
                    })
                    .collect::<Vec<_>>();
                json!(store.manager_snapshot_for_request(
                    &rows,
                    MemoryManagerSnapshotRequest {
                        scope,
                        project_id,
                        tab,
                        limit
                    }
                ))
            }
            Archive {
                project_id,
                entry_id,
            } => json!(self.archive_memory_entry(project_id.as_deref(), &entry_id)?),
            Restore {
                project_id,
                entry_id,
            } => json!(self.restore_memory_entry(project_id.as_deref(), &entry_id)?),
            DeleteEntry {
                project_id,
                entry_id,
            } => json!(self.delete_memory_entry(project_id.as_deref(), &entry_id)?),
            DeleteSummary {
                project_id,
                summary_id,
            } => json!(self.delete_memory_summary(project_id.as_deref(), &summary_id)?),
            EditSummary {
                summary_id,
                content,
                max_versions,
            } => json!(self.update_memory_summary(MemorySummaryUpdateRequest {
                summary_id,
                content,
                max_versions
            })?),
            DeleteProject { project_id } => json!(self.delete_memory_project(&project_id)?),
            DeleteProfile { project_id } => json!(self.delete_memory_project_profile(&project_id)?),
            Migrate {
                from_project_id,
                to_project_id,
                overwrite,
            } => json!(self.migrate_memory_project(MemoryProjectMigrationRequest {
                from_project_id,
                to_project_id,
                overwrite
            })?),
            GenerateProfile { project_id } => {
                json!(self.refresh_memory_project_profile_local(&project_id)?)
            }
            RefreshProfile { project_id } => json!(crate::async_runtime::block_on(
                self.force_refresh_memory_project_profile_with_llm(&project_id)
            )?),
            Process => json!(crate::async_runtime::block_on(
                self.process_memory_sessions_now()
            )?),
            Status => json!(self.memory_extraction_status()?),
            QueueIssue => json!(self.memory_queue_blocked_error()),
            Cancel => json!(self.cancel_memory_extraction_queue()?),
            ClearFailures => json!(self.clear_memory_extraction_failures()?),
            ClearFailed { task_id } => json!(self.clear_failed_memory_extraction(&task_id)?),
            ClearPending { task_id } => json!(self.clear_pending_memory_extraction(&task_id)?),
            Retry { task_id } => json!(self.retry_failed_memory_extraction(&task_id)?),
        })
    }
}
