//! A window-scoped projection. There is no implicit "current host" in the
//! shared controller pool. Clones captured by background jobs keep their
//! original authenticated connection and never resolve against a later view.
use super::*;
mod activity;
mod desktop;
mod profiles;
mod projects;
pub use activity::WorkspaceCommandStore;
pub(super) use profiles::Action as ProfileAction;
mod memory;
mod workspace;
use crate::remote::{RemoteController, SavedRemoteHost};
use codux_protocol::{
    REMOTE_PROJECT_LIST, REMOTE_RESOURCE_PROJECTS, REMOTE_RESOURCE_TERMINALS, REMOTE_TERMINAL_LIST,
};
pub use desktop::DesktopViewer;
use parking_lot::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MachineKey {
    Local,
    Remote { device_id: String, host_id: String },
}

/// Deliberately excludes the pairing token, transports and relay credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineHost {
    pub device_id: String,
    pub host_id: String,
    pub name: String,
    pub platform: String,
}

impl MachineHost {
    pub fn key(&self) -> MachineKey {
        MachineKey::Remote {
            device_id: self.device_id.clone(),
            host_id: self.host_id.clone(),
        }
    }
}

impl From<SavedRemoteHost> for MachineHost {
    fn from(host: SavedRemoteHost) -> Self {
        Self {
            device_id: host.device_id,
            host_id: host.host_id,
            name: host.host_name,
            platform: host.platform,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MachineIdentity {
    pub host: MachineHost,
    pub instance: String,
    capabilities: Value,
}

impl MachineIdentity {
    fn verify(mut host: MachineHost, info: &Value) -> Result<Self, String> {
        if host.device_id.is_empty()
            || host.host_id.is_empty()
            || info["hostId"].as_str() != Some(host.host_id.as_str())
        {
            return Err("The remote host identity has changed. Pair this computer again.".into());
        }
        let field = |name: &str| info[name].as_str().map(str::trim).filter(|s| !s.is_empty());
        let instance = field("runtimeInstanceId")
            .ok_or("Missing remote runtime identity.")?
            .to_string();
        if let Some(name) = field("name") {
            host.name = name.into();
        }
        if let Some(os) = field("platform") {
            host.platform = os.into();
        }
        // Retain only capability flags. Never cache the entire host.info.
        Ok(Self {
            host,
            instance,
            capabilities: info["capabilities"].clone(),
        })
    }

    pub fn supports(&self, domain: &str) -> bool {
        let workspace = &self.capabilities["machineWorkspace"];
        workspace["version"].as_u64() == Some(1)
            && workspace["domains"]
                .as_array()
                .is_some_and(|domains| domains.iter().any(|d| d == domain))
    }

    fn subscribes(&self, resource: &str) -> bool {
        self.capabilities["resourceSubscriptions"]
            .as_array()
            .is_some_and(|resources| resources.iter().any(|r| r == resource))
    }
}

#[derive(Default)]
pub(super) struct MachineIndex {
    pub(super) projects: Vec<ProjectInfo>,
    pub(super) wsl_projects: HashSet<String>,
    selected: Option<String>,
    version: Option<u64>,
    pub(super) worktrees: HashMap<String, WorktreeSummary>,
    pub(super) layouts: HashMap<String, TerminalLayoutSummary>,
    pub(super) records: HashMap<String, TerminalLayoutRecord>,
    pub(super) file_layouts: HashMap<String, FileEditorLayoutSummary>,
    pub(super) revisions: HashMap<String, u64>,
    terminal_version: Option<u64>,
    worktree_versions: HashMap<String, u64>,
    live: HashSet<String>,
    host_layouts: HashMap<String, Value>,
}

impl MachineIndex {
    /// Build and validate a whole candidate before replacing visible data.
    fn install(&mut self, host: &MachineHost, value: Value) -> Result<bool, String> {
        let version = value["version"].as_u64();
        if self
            .version
            .is_some_and(|v| version.is_some_and(|next| next < v))
        {
            return Ok(false);
        }
        let rows = value["projects"]
            .as_array()
            .ok_or("Missing project list.")?;
        let wsl = value["wslProjects"].as_array().into_iter().flatten();
        let wsl_projects = wsl
            .clone()
            .filter_map(|p| p["id"].as_str().map(str::to_owned))
            .collect();
        let mut rows = rows.iter().chain(wsl).collect::<Vec<_>>();
        if let Some(order) = value["workspaceOrder"].as_array() {
            let order = order
                .iter()
                .enumerate()
                .filter_map(|(i, k)| Some((k.as_str()?, i)))
                .collect::<HashMap<_, _>>();
            rows.sort_by_key(|row| {
                order
                    .get(row["id"].as_str().unwrap_or_default())
                    .copied()
                    .unwrap_or(usize::MAX)
            });
        }
        let mut ids = HashSet::new();
        let mut projects = Vec::new();
        for &row in &rows {
            let project: codux_runtime_core::project::ProjectListItem =
                serde_json::from_value(row.clone()).map_err(|e| e.to_string())?;
            if project.id.trim().is_empty()
                || project.path.trim().is_empty()
                || !ids.insert(project.id.clone())
            {
                return Err("Invalid remote project identity or path.".into());
            }
            let name = project.name;
            projects.push(ProjectInfo {
                id: project.id,
                path: project.path,
                exists: row["exists"].as_bool().unwrap_or(true),
                badge: row["badge"]
                    .as_str()
                    .map(String::from)
                    .unwrap_or_else(|| crate::project_store::badge_from_name(&name)),
                badge_symbol: row["badgeSymbol"].as_str().map(String::from),
                badge_color_hex: row["badgeColorHex"].as_str().map(String::from),
                git_default_push_remote_name: row["gitDefaultPushRemoteName"]
                    .as_str()
                    .map(String::from),
                name,
                environment_variables: Default::default(),
                runtime_target: ProjectRuntimeTarget::Remote {
                    device_id: host.device_id.clone(),
                },
            });
        }
        let selected = self
            .selected
            .clone()
            .filter(|id| ids.contains(id))
            .or_else(|| {
                value["workspaceSelectedProjectId"]
                    .as_str()
                    .or_else(|| value["selectedProjectId"].as_str())
                    .filter(|id| ids.contains(*id))
                    .map(String::from)
            })
            .or_else(|| projects.first().map(|p| p.id.clone()));
        let mut worktrees = HashMap::<String, WorktreeSummary>::new();
        for row in value["worktrees"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(value["wslWorktrees"].as_array().into_iter().flatten())
        {
            let wt: codux_runtime_core::project::ProjectWorktreeListItem =
                serde_json::from_value(row.clone()).map_err(|e| e.to_string())?;
            if !ids.contains(&wt.project_id) {
                continue;
            }
            let list = worktrees.entry(wt.project_id.clone()).or_default();
            list.available = true;
            list.worktrees.push(WorktreeInfo {
                id: wt.id,
                project_id: wt.project_id,
                name: wt.name,
                branch: wt.branch,
                path: wt.path,
                status: wt.status,
                is_default: wt.is_default,
                exists: wt.exists,
                git_summary: Default::default(),
            });
        }
        for (id, summary) in &mut worktrees {
            let valid = |key: &str| summary.worktrees.iter().any(|wt| wt.id == key);
            let old = self.worktrees.get(id);
            summary.selected_worktree_id = old
                .and_then(|s| s.selected_worktree_id.clone())
                .filter(|k| valid(k))
                .or_else(|| {
                    rows.iter()
                        .find(|row| row["id"] == id.as_str())
                        .and_then(|row| row["selectedWorktreeId"].as_str())
                        .filter(|k| valid(k))
                        .map(String::from)
                })
                .or_else(|| {
                    value["selectedWorktreeId"]
                        .as_str()
                        .filter(|k| valid(k))
                        .map(String::from)
                })
                .or_else(|| {
                    summary
                        .worktrees
                        .iter()
                        .find(|wt| wt.is_default)
                        .or_else(|| summary.worktrees.first())
                        .map(|wt| wt.id.clone())
                });
            if let Some(old) = old {
                summary.tasks = old
                    .tasks
                    .iter()
                    .filter(|t| valid(&t.worktree_id))
                    .cloned()
                    .collect();
                summary.active_git = old.active_git.clone();
                summary.base_branches = old.base_branches.clone();
                summary.default_base_branch = old.default_base_branch.clone();
            }
        }
        self.wsl_projects = wsl_projects;
        self.projects = projects;
        self.selected = selected;
        self.version = version.or(self.version);
        self.worktrees = worktrees;
        Ok(true)
    }

    pub(super) fn apply_worktrees(
        &mut self,
        id: &str,
        snapshot: &WorktreeSnapshot,
        prefer_host: bool,
    ) -> Result<(), String> {
        if id != snapshot.project_id
            || !self.projects.iter().any(|p| p.id == id)
            || snapshot.worktrees.iter().any(|w| w.project_id != id)
        {
            return Err("Unknown project in worktree update.".into());
        }
        let summary = self.worktrees.entry(id.to_owned()).or_default();
        summary.available = true;
        summary.worktrees = snapshot
            .worktrees
            .iter()
            .map(|w| WorktreeInfo {
                id: w.id.clone(),
                project_id: w.project_id.clone(),
                name: w.name.clone(),
                path: w.path.clone(),
                branch: w.branch.clone(),
                status: w.status.clone(),
                is_default: w.is_default,
                exists: true,
                git_summary: w.git_summary.clone(),
            })
            .collect();
        summary.tasks = snapshot
            .tasks
            .iter()
            .map(|t| crate::worktree::WorktreeTaskInfo {
                worktree_id: t.worktree_id.clone(),
                title: t.title.clone(),
                base_branch: t.base_branch.clone(),
                status: t.status.clone(),
            })
            .collect();
        let valid = |id: &String| snapshot.worktrees.iter().any(|w| &w.id == id);
        summary.selected_worktree_id = summary
            .selected_worktree_id
            .take()
            .filter(|id| !prefer_host && valid(id))
            .or_else(|| Some(snapshot.selected_worktree_id.clone()).filter(valid))
            .or_else(|| {
                snapshot
                    .worktrees
                    .iter()
                    .find(|w| w.is_default)
                    .or_else(|| snapshot.worktrees.first())
                    .map(|w| w.id.clone())
            });
        Ok(())
    }

    pub(super) fn select(&mut self, id: &str) -> Result<(), String> {
        if !self.projects.iter().any(|p| p.id == id) {
            return Err("Project not found on this computer.".into());
        }
        self.selected = Some(id.into());
        Ok(())
    }

    pub(super) fn select_worktree(
        &mut self,
        project_id: &str,
        worktree_id: &str,
    ) -> Result<(), String> {
        let wt = self
            .worktrees
            .get_mut(project_id)
            .filter(|s| s.worktrees.iter().any(|w| w.id == worktree_id))
            .ok_or("Worktree not found on this computer.")?;
        wt.selected_worktree_id = Some(worktree_id.into());
        Ok(())
    }

    pub(super) fn project_for_path(
        &self,
        path: &str,
        project_id: Option<&str>,
    ) -> Option<&ProjectInfo> {
        // Host paths are opaque. In particular, never canonicalize them on A.
        let matches = |p: &&ProjectInfo| {
            p.path == path
                || self
                    .worktrees
                    .get(&p.id)
                    .is_some_and(|s| s.worktrees.iter().any(|w| w.path == path))
        };
        let mut candidates = self
            .projects
            .iter()
            .filter(matches)
            .filter(|p| project_id.is_none_or(|id| p.id == id));
        let project = candidates.next()?;
        candidates.next().is_none().then_some(project)
    }

    pub(super) fn list(&self) -> ProjectListSnapshot {
        ProjectListSnapshot {
            selected_project_id: self.selected.clone(),
            selected_worktree_id_by_project: self
                .worktrees
                .iter()
                .filter_map(|(id, s)| Some((id.clone(), s.selected_worktree_id.clone()?)))
                .collect(),
            projects: self
                .projects
                .iter()
                .map(|p| crate::project_store::ProjectSummary {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    path: p.path.clone(),
                    badge: p.badge.clone(),
                    status: if p.exists { "ready" } else { "missing" }.into(),
                    branch: String::new(),
                    changes: 0,
                    badge_symbol: p.badge_symbol.clone(),
                    badge_color_hex: p.badge_color_hex.clone(),
                    git_default_push_remote_name: p.git_default_push_remote_name.clone(),
                    environment_variables: Default::default(),
                    runtime_target: p.runtime_target.clone(),
                })
                .collect(),
        }
    }
}

pub(super) struct MachineWorkspace {
    pub(super) identity: MachineIdentity,
    controller: Arc<RemoteController>,
    pool: Arc<crate::remote::RemoteControllerManager>,
    active: AtomicBool,
    listener: u64,
    inbox: flume::Receiver<(String, Value)>,
    favorites: RwLock<(u64, Vec<crate::favorite_commands::FavoriteCommand>)>,
    pub(super) profiles: RwLock<profiles::Profiles>,
    pub(super) index: RwLock<MachineIndex>,
}

impl MachineWorkspace {
    pub(super) fn controller(&self) -> Result<Arc<RemoteController>, String> {
        if !self.active.load(Ordering::Acquire) || !self.pool.is_current(&self.controller) {
            return Err("The computer connection has ended. Reconnect to continue.".into());
        }
        Ok(self.controller.clone())
    }

    pub(super) fn request<T: serde::Serialize, R: serde::de::DeserializeOwned>(
        &self,
        domain: &str,
        kind: &str,
        expect: &str,
        body: T,
    ) -> Result<R, String> {
        if !self.identity.supports(domain) {
            return Err(format!(
                "Unsupported on this computer ({domain}). Update Codux on the host."
            ));
        }
        let payload = serde_json::to_value(codux_protocol::workspace::Targeted {
            host_id: self.identity.host.host_id.clone(),
            runtime_instance_id: self.identity.instance.clone(),
            body,
        })
        .map_err(|e| e.to_string())?;
        let reply = self.controller()?.machine_request(expect, kind, payload)?;
        self.controller()?;
        serde_json::from_value(reply).map_err(|e| format!("Invalid {domain} response: {e}"))
    }

    pub(super) fn runtime_for_path(
        self: &Arc<Self>,
        path: &str,
        project_id: Option<&str>,
    ) -> Result<HostedProjectRuntime, String> {
        let controller = self.controller()?;
        let index = self.index.read();
        let project = index
            .project_for_path(path, project_id)
            .ok_or("Unknown project or worktree on the selected computer.")?;
        if index.wsl_projects.contains(&project.id) {
            Ok(HostedProjectRuntime::Wsl(HostedWsl::Paired {
                machine: self.clone(),
                project_id: project.id.clone(),
            }))
        } else {
            Ok(HostedProjectRuntime::Remote(controller))
        }
    }

    pub(super) fn load(
        &self,
        resource: &str,
        project: Option<&str>,
        kind: &str,
        data: Value,
    ) -> Result<Value, String> {
        let controller = self.controller()?;
        let value = if self.identity.subscribes(resource) {
            controller.subscribe_machine(self.listener, resource, project, kind, data)?
        } else {
            // Older peers may not echo requestId.
            controller.request(kind, kind, data)?
        };
        self.controller()?;
        Ok(value)
    }

    fn detach(&self) {
        if self.active.swap(false, Ordering::AcqRel) {
            self.controller.unlisten_machine(self.listener);
        }
    }
}

impl Drop for MachineWorkspace {
    fn drop(&mut self) {
        self.detach();
    }
}

impl RuntimeService {
    #[cfg(feature = "smoke-loopback")]
    pub fn for_machine_host_fixture(host: Arc<RemoteHostRuntime>) -> Self {
        let _ = host.smoke_loopback_ticket();
        let mut service = Self::new(host.support_dir.clone());
        service.remote_host = host;
        service
    }

    #[cfg(feature = "smoke-loopback")]
    pub fn connect_machine_fixture(
        &self,
        target: &crate::remote::RemoteControllerTarget,
    ) -> Result<(), String> {
        self.remote_controllers.connect_fixture(target)
    }

    pub fn machine_hosts(&self) -> Vec<MachineHost> {
        self.saved_remote_hosts()
            .into_iter()
            .map(MachineHost::from)
            .collect()
    }

    pub fn machine_identity(&self) -> Option<&MachineIdentity> {
        self.machine.as_ref().map(|m| &m.identity)
    }

    pub fn same_workspace(&self, other: &Self) -> bool {
        match (&self.machine, &other.machine) {
            (None, None) => self.support_dir == other.support_dir,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) && a.controller().is_ok(),
            _ => false,
        }
    }
    /// Retain the original project even when a picker or background worker
    /// outlives the selected tab. A None target denotes the host's native filesystem.
    pub fn bind_machine_project(&mut self, id: Option<&str>) {
        self.machine_project_id = self.machine.as_ref().and(id).map(str::to_owned);
    }

    pub fn machine_target(&self) -> Option<ProjectRuntimeTarget> {
        self.machine_identity()
            .map(|i| ProjectRuntimeTarget::Remote {
                device_id: i.host.device_id.clone(),
            })
    }
    pub fn machine_connected(&self) -> bool {
        self.machine.as_ref().is_none_or(|m| m.controller().is_ok())
    }

    pub fn detach_machine(&self) {
        if let Some(machine) = &self.machine {
            machine.detach()
        }
    }

    /// The caller runs this on the blocking pool. Merely entering a computer
    /// must never send project.select (which may launch a terminal).
    pub fn connect_machine(&self, host: MachineHost) -> Result<Self, String> {
        let saved = self
            .machine_hosts()
            .into_iter()
            .find(|h| h.key() == host.key())
            .ok_or("This computer is no longer paired.")?;
        let controller = self
            .remote_controllers
            .controller_for_blocking(&saved.device_id, REMOTE_CONNECT_TIMEOUT)?;
        let identity = MachineIdentity::verify(saved, &controller.host_info()?)?;
        let (listener, inbox) = controller.listen_machine();
        let machine = MachineWorkspace {
            identity,
            controller,
            pool: self.remote_controllers.clone(),
            active: AtomicBool::new(true),
            listener,
            inbox,
            favorites: Default::default(),
            profiles: Default::default(),
            index: Default::default(),
        };
        let projects = machine.load(
            REMOTE_RESOURCE_PROJECTS,
            None,
            REMOTE_PROJECT_LIST,
            json!({}),
        )?;
        machine
            .index
            .write()
            .install(&machine.identity.host, projects)?;
        // Subscribe even when there are no projects yet. This is a list
        // request, never project.select or terminal.create.
        if let Ok(terminals) = machine.load(
            REMOTE_RESOURCE_TERMINALS,
            None,
            REMOTE_TERMINAL_LIST,
            json!({}),
        ) {
            machine.index.write().apply_terminals(&terminals);
        }
        machine.controller()?;
        let mut service = self.clone();
        // A late WSL/remote AI snapshot must never be consumed by the local
        // application's global indexer, or by another connection to this host.
        service.hosted_ai_history_events = Default::default();
        service.machine = Some(Arc::new(machine));
        service.machine_project_id = None;
        Ok(service)
    }

    /// Distinguish an absent local PTY from a remote dormant pane.
    pub fn machine_terminal_running(&self, id: Option<&str>) -> Option<bool> {
        self.machine
            .as_ref()
            .map(|m| id.is_some_and(|id| m.index.read().live.contains(id)))
    }

    pub fn machine_projects(&self) -> Vec<ProjectInfo> {
        self.machine
            .as_ref()
            .map(|m| m.index.read().projects.clone())
            .unwrap_or_default()
    }

    pub fn machine_workspace_state(&self, local: &RuntimeState) -> RuntimeState {
        self.project_machine_state(
            local.settings.clone(),
            local.update.clone(),
            local.power.clone(),
        )
    }

    pub(super) fn project_machine_state(
        &self,
        settings: SettingsSummary,
        update: UpdateSummary,
        power: PowerSummary,
    ) -> RuntimeState {
        let machine = self.machine.as_ref().expect("verified machine service");
        let index = machine.index.read();
        let selected_project = index
            .projects
            .iter()
            .find(|p| Some(&p.id) == index.selected.as_ref())
            .cloned();
        let worktrees = index
            .selected
            .as_ref()
            .and_then(|id| index.worktrees.get(id))
            .cloned()
            .unwrap_or_default();
        RuntimeState {
            support_dir: self.support_dir.clone(),
            settings,
            projects: index.projects.clone(),
            selected_project,
            worktrees,
            git: Default::default(),
            git_review: Default::default(),
            files: Vec::new(),
            ai_global_history: Default::default(),
            daily_level: Default::default(),
            ai_history: Default::default(),
            ai_history_stats: Default::default(),
            ai_history_stats_fingerprint: 0,
            ai_session_detail: None,
            memory: Default::default(),
            memory_manager: Default::default(),
            notifications: Default::default(),
            ssh: Default::default(),
            db: Default::default(),
            terminal_layout: Default::default(),
            terminal_runtime: Default::default(),
            update,
            runtime_activity: Default::default(),
            runtime_events: Default::default(),
            ai_runtime_state: Default::default(),
            remote_ai_current_sessions: Vec::new(),
            remote: Default::default(),
            pet: Default::default(),
            power,
            performance: Default::default(),
        }
    }

    /// No disk reads, dialing or blocking receives in the GPUI event loop.
    pub fn poll_machine_updates(&self) -> MachineUpdates {
        let mut out = MachineUpdates::default();
        let Some(m) = &self.machine else { return out };
        if !self.machine_connected() {
            return out;
        }
        for (kind, payload) in m.inbox.try_iter() {
            match kind.as_str() {
                REMOTE_PROJECT_LIST => {
                    let mut index = m.index.write();
                    if let Ok(true) = index.install(&m.identity.host, payload) {
                        out.worktrees |= index
                            .selected
                            .as_ref()
                            .is_some_and(|id| index.wsl_projects.contains(id));
                        out.projects = true;
                    }
                }
                REMOTE_TERMINAL_LIST => {
                    out.terminals |= m.index.write().apply_terminals(&payload);
                }
                codux_protocol::REMOTE_WORKTREE_LIST | codux_protocol::REMOTE_WORKTREE_UPDATED => {
                    let Some(id) = payload["projectId"].as_str() else {
                        continue;
                    };
                    let mut index = m.index.write();
                    if !index.projects.iter().any(|p| p.id == id) {
                        continue;
                    }
                    if let Some(version) = payload["version"].as_u64() {
                        if index
                            .worktree_versions
                            .get(id)
                            .is_some_and(|v| version <= *v)
                        {
                            continue;
                        }
                        index.worktree_versions.insert(id.into(), version);
                    }
                    // Pull the selected project again. A push from a different
                    // project must never replace the window's active task list.
                    out.worktrees |= index.selected.as_deref() == Some(id);
                }
                _ => out.events.push((kind, payload)),
            }
        }
        out
    }
}

#[derive(Default)]
pub struct MachineUpdates {
    pub projects: bool,
    pub terminals: bool,
    pub worktrees: bool,
    pub events: Vec<(String, Value)>,
}

impl MachineIndex {
    fn apply_terminals(&mut self, payload: &Value) -> bool {
        let Some(rows) = payload["terminals"].as_array() else {
            return false;
        };
        let version = payload["version"].as_u64();
        if self
            .terminal_version
            .is_some_and(|v| version.is_some_and(|n| n <= v))
        {
            return false;
        }
        self.terminal_version = version.or(self.terminal_version);
        let mut changed = false;
        let mut live = HashSet::new();
        if let Some(layouts) = payload["layouts"].as_object() {
            for (key, value) in layouts {
                if self.host_layouts.get(key) == Some(value) {
                    continue;
                }
                let Ok(layout) = serde_json::from_value::<TerminalLayoutSummary>(value.clone())
                else {
                    continue;
                };
                // Retain the user's active pane when the host adds a split.
                let mut layout = layout;
                if let Some(old) = self.layouts.get(key) {
                    layout.active_terminal_id = old.active_terminal_id.clone();
                }
                self.layouts.insert(key.clone(), layout);
                self.host_layouts.insert(key.clone(), value.clone());
                *self.revisions.entry(key.clone()).or_default() += 1;
                changed = true;
            }
            self.host_layouts.retain(|key, _| layouts.contains_key(key));
        }
        for row in rows
            .iter()
            .chain(payload["wslTerminals"].as_array().into_iter().flatten())
        {
            let Some(project) = row["projectId"].as_str() else {
                continue;
            };
            if !self.projects.iter().any(|p| p.id == project) {
                continue;
            }
            let Some(id) = row["id"]
                .as_str()
                .or_else(|| row["sessionId"].as_str())
                .filter(|v| !v.is_empty())
            else {
                continue;
            };
            if row["isRunning"] == true {
                live.insert(id.to_owned());
            }
            let worktree = row["worktreeId"]
                .as_str()
                .filter(|v| !v.is_empty())
                .unwrap_or(project);
            let key = crate::terminal_layout::terminal_layout_storage_key(project, worktree);
            let layout = self
                .layouts
                .entry(key.clone())
                .or_insert_with(|| TerminalLayoutSummary {
                    bottom_ratio: 0.5,
                    ..Default::default()
                });
            if layout.tabs.iter().any(|p| p.terminal_id == id)
                || layout
                    .top_panes
                    .iter()
                    .chain(&layout.collapsed_panes)
                    .any(|p| p.terminal_id == id)
            {
                continue;
            }
            let title = row["title"].as_str().unwrap_or("Terminal").to_string();
            layout
                .tabs
                .push(crate::terminal_layout::TerminalTabSummary {
                    label: title,
                    terminal_id: id.into(),
                });
            *self.revisions.entry(key).or_default() += 1;
            changed = true;
        }
        if self.live != live {
            self.live = live;
            for key in self.layouts.keys() {
                *self.revisions.entry(key.clone()).or_default() += 1;
            }
            changed = true;
        }
        changed
    }
}

#[cfg(all(test, feature = "smoke-loopback"))]
mod loopback;
#[cfg(test)]
mod tests;
