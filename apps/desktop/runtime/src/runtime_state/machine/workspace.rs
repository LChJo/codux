use super::*;
use crate::remote::WorkspaceCall;
use codux_protocol::workspace::*;

impl RuntimeService {
    pub fn bind_workspace_dispatch(&self) -> Option<flume::Receiver<WorkspaceCall>> {
        self.machine
            .is_none()
            .then(|| self.remote_host.bind_workspace_dispatch())
    }
    pub fn workspace_call_allowed(&self, call: &WorkspaceCall) -> bool {
        self.machine.is_none() && self.remote_host.workspace_call_allowed(call)
    }
    pub fn workspace_device_allowed(&self, id: &str) -> bool {
        self.machine.is_none() && self.remote_host.workspace_device_allowed(id)
    }
    pub fn complete_workspace_call(&self, call: WorkspaceCall, result: Result<Value, String>) {
        self.remote_host.complete_workspace_call(call, result)
    }
    pub fn notify_workspace_change(&self, stats: bool, revision: u64) {
        if self.machine.is_none() {
            self.remote_host.notify_workspace_change(stats, revision);
        }
    }
    fn target_workspace(&self) -> Result<&MachineWorkspace, String> {
        self.machine
            .as_deref()
            .ok_or_else(|| "Choose a remote workspace.".into())
    }
    pub fn machine_stats(&self, range: StatsRange) -> Result<Value, String> {
        self.target_workspace()?.request(
            "globalStats",
            STATS_GET,
            STATS_SNAPSHOT,
            StatsRequest {
                range,
                include_cached: None,
            },
        )
    }
    pub fn machine_trigger_list(&self, project_id: String) -> Result<Value, String> {
        self.target_workspace()?.request(
            "triggers",
            TRIGGER_LIST,
            TRIGGER_SNAPSHOT,
            ProjectQuery { project_id },
        )
    }
    pub fn execute_trigger_intent(
        &self,
        device: &str,
        op: &TriggerApply,
        run: impl FnOnce() -> Result<(OperationState, u64), String>,
    ) -> Result<WriteResult, String> {
        use crate::remote::operations::{Journal, answer};
        let q = OperationQuery {
            kind: TRIGGER_APPLY.into(),
            project_id: op.project_id.clone(),
            resource_id: op.trigger_id.clone(),
            operation_id: op.operation_id.clone(),
        };
        if !self.workspace_device_allowed(device)
            || !self
                .project_list()
                .projects
                .iter()
                .any(|p| p.id == op.project_id && p.runtime_target.remote_device_id().is_none())
        {
            return Ok(answer(&q, OperationState::Forbidden, None));
        }
        let host = self.remote_host.snapshot().host_id;
        let journal = Journal {
            root: &self.support_dir,
            host: &host,
            instance: &self.remote_host.runtime_instance_id,
            device,
        };
        journal.execute(&q, op, || {
            run().map(|(state, rev)| answer(&q, state, Some(rev)))
        })
    }

    pub fn machine_trigger_apply(&self, op: TriggerApply) -> Result<WriteResult, String> {
        let q = OperationQuery {
            kind: TRIGGER_APPLY.into(),
            project_id: op.project_id.clone(),
            resource_id: op.trigger_id.clone(),
            operation_id: op.operation_id.clone(),
        };
        self.target_workspace()?
            .write("triggers", TRIGGER_RESULT, q, &op)
    }
}

use crate::db::workspace as database;
use crate::remote::operations::{Journal, answer};

impl MachineWorkspace {
    fn write(
        &self,
        domain: &str,
        expected: &str,
        query: OperationQuery,
        body: &impl serde::Serialize,
    ) -> Result<WriteResult, String> {
        if !self.identity.supports(domain) {
            return Ok(answer(&query, OperationState::Unsupported, None));
        }
        self.controller()?;
        let result: Result<WriteResult, _> = self.request(domain, &query.kind, expected, body);
        if let Ok(result) = result
            && result.operation_id == query.operation_id
        {
            return Ok(result);
        }
        // Lost reply or ambiguous response. Never resubmit the mutation. The
        // original immutable controller is the only eligible status source.
        let status: Result<WriteResult, _> =
            self.request("operationStatus", OPERATION_STATUS, OPERATION_STATE, &query);
        Ok(status
            .ok()
            .filter(|r| r.operation_id == query.operation_id)
            .unwrap_or_else(|| answer(&query, OperationState::Unknown, None)))
    }
}

impl RuntimeService {
    fn local_journal(&self) -> Journal<'_> {
        debug_assert!(self.machine.is_none());
        Journal {
            root: &self.support_dir,
            host: "local",
            instance: &self.remote_host.runtime_instance_id,
            device: "local",
        }
    }

    pub fn task_memo(&self, task: MemoQuery) -> Result<TaskMemo, String> {
        if let Some(m) = &self.machine {
            return m.request("taskMemo", MEMO_GET, MEMO_SNAPSHOT, task);
        }
        self.local_journal().task_memo(&task)
    }
    pub fn update_task_memo(&self, op: MemoUpdate) -> Result<WriteResult, String> {
        if let Some(m) = &self.machine {
            let query = OperationQuery {
                kind: MEMO_UPDATE.into(),
                project_id: op.project_id.clone(),
                resource_id: op.task_id.clone(),
                operation_id: op.operation_id.clone(),
            };
            return m.write("taskMemo", MEMO_RESULT, query, &op);
        }
        self.local_journal().update_task_memo(&op)
    }
    pub fn workspace_settings(&self) -> Result<WorkspaceSettings, String> {
        if let Some(m) = &self.machine {
            return m.request(
                "workspaceSettings",
                SETTINGS_GET,
                SETTINGS_SNAPSHOT,
                EmptyQuery {},
            );
        }
        Ok(self.local_journal().settings())
    }
    pub fn patch_workspace_settings(&self, patch: WorkspacePatch) -> Result<WriteResult, String> {
        if let Some(m) = &self.machine {
            let q = OperationQuery {
                kind: SETTINGS_PATCH.into(),
                project_id: String::new(),
                resource_id: "statisticsMode".into(),
                operation_id: patch.operation_id.clone(),
            };
            return m.write("workspaceSettings", SETTINGS_RESULT, q, &patch);
        }
        self.local_journal().patch_settings(&patch)
    }
    pub fn workspace_db_query(&self, q: DbQuery) -> Result<DbRows, String> {
        if let Some(m) = &self.machine {
            return m.request("dbQuery", DB_QUERY, DB_QUERY_RESULT, q);
        }
        let store = self.local_journal();
        Ok(database::query(
            store.root,
            &q,
            store.project(&q.project_id),
        ))
    }
    pub fn workspace_db_execute(&self, op: DbExecute) -> Result<WriteResult, String> {
        if let Some(m) = &self.machine {
            let q = OperationQuery {
                kind: DB_EXECUTE.into(),
                project_id: op.query.project_id.clone(),
                resource_id: op.query.profile_id.clone(),
                operation_id: op.operation_id.clone(),
            };
            return m.write("dbExecute", DB_EXECUTE_RESULT, q, &op);
        }
        let store = self.local_journal();
        database::execute(&store, &op, store.project(&op.query.project_id))
    }
    pub fn operation_status(&self, q: OperationQuery) -> Result<WriteResult, String> {
        if let Some(m) = &self.machine {
            return m.request("operationStatus", OPERATION_STATUS, OPERATION_STATE, q);
        }
        self.local_journal().permitted_status(&q)
    }
}
