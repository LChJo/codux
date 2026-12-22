use super::*;
use crate::{
    db::{DBConnectionProfile, DBProfileSummary},
    ssh::{SSHConnectionProfile, SSHProfileSummary},
};
use codux_protocol::workspace::{
    PROFILES_CALL, PROFILES_RESULT, ProfileAction, PublicDb, PublicProfiles, PublicSsh,
};

pub(in crate::runtime_state) type Action =
    ProfileAction<SSHProfileUpsertRequest, DBProfileUpsertRequest>;

#[derive(Default)]
pub(in crate::runtime_state) struct Profiles {
    ssh: Vec<PublicSsh>,
    ssh_available: bool,
    database: HashMap<String, Vec<PublicDb>>,
    db_available: bool,
    version: u64,
}

impl Profiles {
    pub(in crate::runtime_state) fn ssh_summary(&self) -> SSHSummary {
        let mut profiles: Vec<_> = self
            .ssh
            .iter()
            .map(|s| SSHProfileSummary {
                id: s.id.clone(),
                name: if s.name.is_empty() {
                    s.host.clone()
                } else {
                    s.name.clone()
                },
                endpoint: format!("{}:{}", s.host, s.port),
                credential_kind: s.credential_kind.clone(),
                updated_at: s.updated_at,
            })
            .collect();
        profiles.sort_by_key(|p| p.name.to_lowercase());
        SSHSummary {
            profiles,
            wrapper_available: self.ssh_available,
            error: None,
        }
    }

    pub(in crate::runtime_state) fn db_summary(&self, project: Option<&str>) -> DBSummary {
        let mut profiles: Vec<_> = project
            .and_then(|id| self.database.get(id))
            .into_iter()
            .flatten()
            .map(|p| DBProfileSummary {
                id: p.id.clone(),
                project_id: p.project_id.clone(),
                name: if p.name.is_empty() {
                    p.database.clone()
                } else {
                    p.name.clone()
                },
                engine: p.engine.clone(),
                endpoint: if p.engine == "sqlite" {
                    p.database.clone()
                } else {
                    format!("{}:{} / {}", p.host, p.port, p.database)
                },
                database: p.database.clone(),
                read_only: p.read_only,
                updated_at: p.updated_at,
            })
            .collect();
        profiles.sort_by_key(|p| p.name.to_lowercase());
        DBSummary {
            project_id: project.map(str::to_owned),
            profiles,
            wrapper_available: self.db_available,
            error: None,
        }
    }

    pub(in crate::runtime_state) fn ssh_drafts(&self) -> SSHProfilesSnapshot {
        SSHProfilesSnapshot {
            profiles: self
                .ssh
                .iter()
                .map(|s| SSHConnectionProfile {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    host: s.host.clone(),
                    port: s.port,
                    credential_kind: s.credential_kind.clone(),
                    username: String::new(),
                    password: None,
                    key_passphrase: None,
                    private_key_path: String::new(),
                    updated_at: s.updated_at,
                })
                .collect(),
        }
    }

    pub(in crate::runtime_state) fn db_drafts(&self, project: Option<&str>) -> DBProfilesSnapshot {
        DBProfilesSnapshot {
            project_id: project.map(str::to_owned),
            profiles: project
                .and_then(|id| self.database.get(id))
                .into_iter()
                .flatten()
                .map(|p| DBConnectionProfile {
                    id: p.id.clone(),
                    project_id: p.project_id.clone(),
                    name: p.name.clone(),
                    engine: p.engine.clone(),
                    host: p.host.clone(),
                    port: p.port,
                    database: p.database.clone(),
                    ssl_mode: p.ssl_mode.clone(),
                    read_only: p.read_only,
                    username: String::new(),
                    password: None,
                    updated_at: p.updated_at,
                })
                .collect(),
        }
    }

    pub(in crate::runtime_state) fn launch(
        &self,
        id: &str,
        platform: &str,
    ) -> Result<SSHLaunchCommand, String> {
        if !self.ssh.iter().any(|p| p.id == id) {
            return Err("Unknown SSH profile on host.".into());
        }
        let quoted = if platform.to_ascii_lowercase().starts_with("win") {
            format!("'{}'", id.replace('\'', "''"))
        } else {
            format!("'{}'", id.replace('\'', "'\\''"))
        };
        let command = format!("codux-ssh {quoted}");
        Ok(SSHLaunchCommand {
            command: command.clone(),
            log_command: command,
        })
    }
}

impl MachineWorkspace {
    pub(in crate::runtime_state) fn profiles_call(&self, action: Action) -> Result<(), String> {
        let project = match &action {
            ProfileAction::List { project_id } => project_id.clone(),
            ProfileAction::DbSave { draft } => Some(draft.project_id.clone()),
            ProfileAction::DbRemove { project_id, .. } => Some(project_id.clone()),
            _ => None,
        };
        let result: PublicProfiles =
            self.request("workspaceProfiles", PROFILES_CALL, PROFILES_RESULT, action)?;
        if result.project_id != project
            || result
                .db
                .iter()
                .any(|p| Some(&p.project_id) != project.as_ref())
        {
            return Err("Profile scope changed.".into());
        }
        let mut cache = self.profiles.write();
        cache.ssh = result.ssh;
        cache.ssh_available = result.ssh_available;
        cache.db_available = result.db_available;
        if let Some(id) = project {
            cache.database.insert(id, result.db);
        }
        cache.version = cache.version.wrapping_add(1);
        Ok(())
    }
    pub(in crate::runtime_state) fn test_profile(&self, action: Action) -> Result<bool, String> {
        let value: Value =
            self.request("workspaceProfiles", PROFILES_CALL, PROFILES_RESULT, action)?;
        value["ok"]
            .as_bool()
            .ok_or_else(|| "Invalid profile test response.".into())
    }
}

impl RuntimeService {
    pub fn refresh_machine_profiles(&self, project: Option<&str>) -> Result<(), String> {
        let Some(m) = &self.machine else {
            return Ok(());
        };
        m.profiles_call(ProfileAction::List {
            project_id: project.map(str::to_owned),
        })
    }
    pub fn machine_profiles_revision(&self) -> u64 {
        self.machine
            .as_ref()
            .map(|m| m.profiles.read().version)
            .unwrap_or_default()
    }
    pub fn notify_profiles_changed(&self) {
        if self.machine.is_none() {
            self.remote_host.notify_profiles_changed()
        }
    }
}
