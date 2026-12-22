use super::operations::{Journal, answer, digest};
use crate::{config::ConfigStore, db::workspace as database, project_store::ProjectStore};
use codux_protocol::workspace::*;
use serde_json::{Map, Value, json};

impl Journal<'_> {
    pub fn project(&self, project: &str) -> bool {
        !project.is_empty()
            && ProjectStore::new(self.root.to_owned())
                .projects_snapshot()
                .iter()
                .any(|p| p.id == project && p.runtime_target.remote_device_id().is_none())
    }

    fn task(&self, project: &str, task: &str) -> bool {
        self.project(project)
            && !task.is_empty()
            && (task == project
                || ProjectStore::new(self.root.to_owned())
                    .snapshot()
                    .worktrees
                    .iter()
                    .any(|w| w.project_id == project && w.id == task))
    }

    pub fn task_memo(&self, q: &MemoQuery) -> Result<TaskMemo, String> {
        if !self.task(&q.project_id, &q.task_id) {
            return Err("Unknown task on host.".into());
        }
        let (revision, value) = self.load(&digest(&("memo", &q.project_id, &q.task_id))?)?;
        Ok(TaskMemo {
            text: value.as_str().unwrap_or_default().to_owned(),
            revision,
        })
    }

    pub fn update_task_memo(&self, q: &MemoUpdate) -> Result<WriteResult, String> {
        let op = OperationQuery {
            project_id: q.project_id.clone(),
            kind: MEMO_UPDATE.into(),
            resource_id: q.task_id.clone(),
            operation_id: q.operation_id.clone(),
        };
        if !self.task(&q.project_id, &q.task_id) {
            return Ok(answer(&op, OperationState::Forbidden, None));
        }
        self.compare_and_write(
            &op,
            &digest(&("memo", &q.project_id, &q.task_id))?,
            q.expected_revision,
            q,
            |_| Ok(json!(&q.text)),
        )
    }

    pub fn settings(&self) -> WorkspaceSettings {
        settings(&ConfigStore::for_settings_dir(self.root).snapshot())
    }

    pub fn patch_settings(&self, patch: &WorkspacePatch) -> Result<WriteResult, String> {
        let op = OperationQuery {
            kind: SETTINGS_PATCH.into(),
            project_id: String::new(),
            resource_id: "statisticsMode".into(),
            operation_id: patch.operation_id.clone(),
        };
        self.execute(&op, patch, || {
            ConfigStore::for_settings_dir(self.root).update_sync(|raw| {
                let original = settings(raw);
                if original.revision != patch.expected_revision {
                    return Ok(answer(
                        &op,
                        OperationState::Conflict,
                        Some(original.revision),
                    ));
                }
                let revision = original
                    .revision
                    .checked_add(1)
                    .ok_or("Invalid settings revision")?;
                raw.insert("statisticsMode".into(), json!(patch.statistics_mode));
                raw.insert("workspaceSettingsRevision".into(), json!(revision));
                Ok(answer(&op, OperationState::Applied, Some(revision)))
            })
        })
    }

    pub fn permitted_status(&self, q: &OperationQuery) -> Result<WriteResult, String> {
        let allowed = match q.kind.as_str() {
            SETTINGS_PATCH => q.project_id.is_empty() && q.resource_id == "statisticsMode",
            MEMO_UPDATE => self.task(&q.project_id, &q.resource_id),
            TRIGGER_APPLY => self.project(&q.project_id),
            DB_EXECUTE => {
                self.project(&q.project_id)
                    && database::profile(self.root, &q.project_id, &q.resource_id)
                        .is_some_and(|p| !p.read_only)
            }
            _ => return Ok(answer(q, OperationState::Unsupported, None)),
        };
        if !allowed {
            return Ok(answer(q, OperationState::Forbidden, None));
        }
        self.status(q)
    }
}

fn settings(raw: &Map<String, Value>) -> WorkspaceSettings {
    let statistics_mode = match raw.get("statisticsMode").and_then(Value::as_str) {
        Some("includingCache") => StatisticsMode::IncludingCache,
        _ => StatisticsMode::Normalized,
    };
    WorkspaceSettings {
        statistics_mode,
        revision: raw
            .get("workspaceSettingsRevision")
            .and_then(Value::as_u64)
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use OperationState::*;
    #[test]
    fn uncertain_commit_is_never_repeated_or_exposed_to_another_device() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(&root).unwrap();
        let first = Journal {
            root: &root,
            host: "h",
            instance: "one",
            device: "a",
        };
        let op = OperationQuery {
            kind: DB_EXECUTE.into(),
            project_id: "p".into(),
            resource_id: "db".into(),
            operation_id: "one".into(),
        };
        let content = json!({"intent":"example"});
        first.save_pending_for_test(&op, &content);
        assert_eq!(first.status(&op).unwrap().state, Pending);
        let restarted = Journal {
            instance: "two",
            ..first
        };
        assert_eq!(
            restarted
                .execute(&op, &content, || panic!("never resubmit"))
                .unwrap()
                .state,
            Unknown
        );
        let other = Journal {
            device: "b",
            ..restarted
        };
        assert_eq!(
            other
                .execute(&op, &content, || Ok(answer(&op, Applied, None)))
                .unwrap()
                .state,
            Applied
        );
        assert_eq!(restarted.status(&op).unwrap().state, Unknown);
        std::fs::remove_dir_all(root).unwrap();
    }
}
