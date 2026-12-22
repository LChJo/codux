//! Optional per-computer services. Device identity comes from the transport,
//! never from a field supplied by a client.
use serde::{Deserialize, Serialize};

pub const PROJECT_APPLY: &str = "workspace.project.apply";
pub const PROJECT_RESULT: &str = "workspace.project.result";
pub const WORKSPACE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Targeted<T> {
    pub host_id: String,
    pub runtime_instance_id: String,
    #[serde(flatten)]
    pub body: T,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectBadge {
    pub text: Option<String>,
    pub symbol: Option<String>,
    pub color_hex: Option<String>,
}

/// Absent badge patches preserve all three existing fields. No API here
/// reads, replaces or exports the host's environment variables or credentials.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ProjectAction {
    Add {
        name: String,
        path: String,
        badge: Option<ProjectBadge>,
    },
    Edit {
        project_id: String,
        name: String,
        path: String,
        badge: Option<ProjectBadge>,
    },
    Remove {
        project_id: String,
    },
    Reorder {
        project_ids: Vec<String>,
    },
    PushRemote {
        project_id: String,
        remote_name: Option<String>,
    },
    Applications,
    Open {
        path: String,
        application_id: String,
    },
    Reveal {
        path: String,
    },
    FileOpen {
        path: String,
        entry: String,
    },
    FileReveal {
        path: String,
        entry: String,
    },
}

pub const STATS_GET: &str = "workspace.stats.get";
pub const STATS_SNAPSHOT: &str = "workspace.stats.snapshot";
pub const STATS_CHANGED: &str = "workspace.stats.changed";
pub const TRIGGER_LIST: &str = "trigger.list";
pub const TRIGGER_SNAPSHOT: &str = "trigger.snapshot";
pub const TRIGGER_APPLY: &str = "trigger.apply";
pub const TRIGGER_RESULT: &str = "trigger.result";
pub const TRIGGER_CHANGED: &str = "trigger.changed";
pub const OPERATION_STATUS: &str = "operation.status";
pub const OPERATION_STATE: &str = "operation.state";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StatsRange {
    Today,
    SevenDays,
    ThirtyDays,
    All,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatsRequest {
    pub range: StatsRange,
    #[serde(default)]
    pub include_cached: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectQuery {
    pub project_id: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum OperationState {
    Applied,
    Conflict,
    Forbidden,
    Unsupported,
    Pending,
    Unknown,
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub state: OperationState,
    pub operation_id: String,
    #[serde(default)]
    pub revision: Option<u64>,
    #[serde(default)]
    pub affected_rows: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OperationQuery {
    pub kind: String,
    pub project_id: String,
    pub resource_id: String,
    pub operation_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum TriggerAction {
    Save {
        definition: serde_json::Value,
        layout: Option<serde_json::Value>,
    },
    Layout {
        layout: serde_json::Value,
    },
    Delete,
    SetEnabled {
        enabled: bool,
    },
    Fire,
    Restart,
    Exit,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggerApply {
    pub project_id: String,
    pub trigger_id: String,
    pub operation_id: String,
    pub expected_revision: u64,
    #[serde(flatten)]
    pub action: TriggerAction,
}

pub const MEMO_GET: &str = "task.memo.get";
pub const MEMO_UPDATE: &str = "task.memo.update";
pub const MEMO_SNAPSHOT: &str = "task.memo.snapshot";
pub const MEMO_RESULT: &str = "task.memo.result";
pub const SETTINGS_GET: &str = "workspace.settings.get";
pub const SETTINGS_PATCH: &str = "workspace.settings.patch";
pub const SETTINGS_SNAPSHOT: &str = "workspace.settings.snapshot";
pub const SETTINGS_RESULT: &str = "workspace.settings.result";
pub const DB_QUERY: &str = "db.query";
pub const DB_QUERY_RESULT: &str = "db.query.result";
pub const DB_EXECUTE: &str = "db.execute";
pub const DB_EXECUTE_RESULT: &str = "db.execute.result";

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemoQuery {
    pub project_id: String,
    pub task_id: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemoUpdate {
    pub project_id: String,
    pub task_id: String,
    pub text: String,
    pub operation_id: String,
    pub expected_revision: u64,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TaskMemo {
    pub text: String,
    pub revision: u64,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum StatisticsMode {
    IncludingCache,
    Normalized,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceSettings {
    pub revision: u64,
    pub statistics_mode: StatisticsMode,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspacePatch {
    pub operation_id: String,
    pub expected_revision: u64,
    pub statistics_mode: StatisticsMode,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DbQuery {
    pub project_id: String,
    pub profile_id: String,
    pub statement: String,
    #[serde(default)]
    pub params: Vec<serde_json::Value>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DbExecute {
    pub operation_id: String,
    pub query: DbQuery,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DbRows {
    pub state: OperationState,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyQuery {}

pub const PROFILES_CALL: &str = "workspace.profiles.call";
pub const PROFILES_RESULT: &str = "workspace.profiles.result";
pub const PROFILES_CHANGED: &str = "workspace.profiles.changed";

/// S and D are write-only drafts. Results use explicit public DTOs.
#[derive(Serialize, Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ProfileAction<S, D> {
    List { project_id: Option<String> },
    SshSave { draft: S },
    SshRemove { id: String },
    SshTest { draft: S },
    DbSave { draft: D },
    DbRemove { project_id: String, id: String },
    DbTest { draft: D },
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicSsh {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub credential_kind: String,
    pub updated_at: i64,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicDb {
    pub project_id: String,
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub engine: String,
    pub database: String,
    pub read_only: bool,
    pub ssl_mode: String,
    pub updated_at: i64,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicProfiles {
    pub project_id: Option<String>,
    pub ssh: Vec<PublicSsh>,
    pub db: Vec<PublicDb>,
    pub ssh_available: bool,
    pub db_available: bool,
}

pub const FAVORITES_CALL: &str = "workspace.favorites.call";
pub const FAVORITES_RESULT: &str = "workspace.favorites.result";
pub const ACTIVITY_GET: &str = "workspace.activity.get";
pub const ACTIVITY_SNAPSHOT: &str = "workspace.activity.snapshot";
pub const SESSIONS_CHANGED: &str = "workspace.sessions.changed";
pub const ACTIVITY_CHANGED: &str = "workspace.activity.changed";
pub const FAVORITES_CHANGED: &str = "workspace.favorites.changed";
#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum FavoriteAction<T> {
    List,
    Upsert { command: T },
    Remove { id: String },
}

/// The host resolves a B-owned WSL project to its own configured distribution.
/// A cannot supply a distribution, another host or a transport destination.
pub const WSL_CALL: &str = "workspace.wsl.call";
pub const WSL_RESULT: &str = "workspace.wsl.result";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WslProjectRequest {
    pub project_id: String,
    pub method: String,
    pub params: serde_json::Value,
}

pub const MEMORY_CALL: &str = "workspace.memory.call";
pub const MEMORY_RESULT: &str = "workspace.memory.result";

/// Local extraction providers, credentials and automatic queue scheduling
/// stay on the machine with the memory store. Only user actions cross iroh.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum MemoryAction {
    Summary {
        project_id: Option<String>,
    },
    Manager {
        project_id: Option<String>,
        scope: String,
        tab: String,
        limit: Option<i64>,
    },
    Management {
        project_id: Option<String>,
        scope: String,
        tier: Option<String>,
        status: Option<String>,
        limit: Option<i64>,
    },
    Archive {
        project_id: Option<String>,
        entry_id: String,
    },
    Restore {
        project_id: Option<String>,
        entry_id: String,
    },
    DeleteEntry {
        project_id: Option<String>,
        entry_id: String,
    },
    DeleteSummary {
        project_id: Option<String>,
        summary_id: String,
    },
    EditSummary {
        summary_id: String,
        content: String,
        max_versions: Option<i32>,
    },
    DeleteProject {
        project_id: String,
    },
    DeleteProfile {
        project_id: String,
    },
    RefreshProfile {
        project_id: String,
    },
    GenerateProfile {
        project_id: String,
    },
    Migrate {
        from_project_id: String,
        to_project_id: String,
        overwrite: bool,
    },
    Process,
    Status,
    QueueIssue,
    Cancel,
    ClearFailures,
    ClearFailed {
        task_id: String,
    },
    ClearPending {
        task_id: String,
    },
    Retry {
        task_id: String,
    },
}
