use super::*;
use crate::{
    db::{DBProfileUpsertRequest, DBService, DBStore},
    remote::operations::Journal,
    ssh::{SSHProfileUpsertRequest, SSHService, SSHStore},
};
use codux_protocol::workspace::*;

type Action = ProfileAction<SSHProfileUpsertRequest, DBProfileUpsertRequest>;

fn empty(value: &Option<String>) -> bool {
    value.as_deref().is_none_or(|s| s.trim().is_empty())
}

// A blank credential field preserves the host value on a rename. Never carry
// a stored secret to a new endpoint or through a credential-kind change.
fn merge_ssh(root: &Path, draft: &mut SSHProfileUpsertRequest) {
    let Some(id) = draft.id.as_deref() else {
        return;
    };
    let Some(old) = SSHStore::read_profiles(root)
        .into_iter()
        .find(|p| p.id == id)
    else {
        return;
    };
    if old.host != draft.host.trim() || old.port != draft.port {
        return;
    }
    if draft.username.is_empty() {
        draft.username = old.username.clone()
    }
    if draft.username != old.username || draft.credential_kind != old.credential_kind {
        return;
    }
    if old.credential_kind == "password" && empty(&draft.password) {
        draft.password = old.password
    }
    if old.credential_kind == "privateKey" && empty(&draft.private_key_path) {
        draft.private_key_path = Some(old.private_key_path);
        if empty(&draft.key_passphrase) {
            draft.key_passphrase = old.key_passphrase
        }
    }
}

fn merge_db(root: &Path, draft: &mut DBProfileUpsertRequest) {
    let Some(id) = draft.id.as_deref() else {
        return;
    };
    let Some(old) = crate::db::workspace::profile(root, &draft.project_id, id) else {
        return;
    };
    if old.engine != draft.engine
        || old.host != draft.host.as_deref().unwrap_or("localhost")
        || Some(old.port) != draft.port
        || Some(old.ssl_mode.as_str()) != draft.ssl_mode.as_deref()
    {
        return;
    }
    if empty(&draft.username) {
        draft.username = Some(old.username.clone())
    }
    if draft.username.as_deref() == Some(&old.username) && empty(&draft.password) {
        draft.password = old.password
    }
}

impl RemoteHostRuntime {
    pub(super) fn handle_workspace_profiles(
        &self,
        journal: &Journal<'_>,
        action: Action,
    ) -> Result<Value, String> {
        let root = &self.support_dir;
        let assets = crate::runtime_bridge::staged_runtime_root_path();
        let check = |id: &str| {
            if journal.project(id) {
                Ok(())
            } else {
                Err("Invalid root project")
            }
        };
        let test = matches!(&action, Action::SshTest { .. } | Action::DbTest { .. });
        let write = !test && !matches!(&action, Action::List { .. });
        let project_id = match action {
            Action::List { project_id } => {
                if let Some(id) = &project_id {
                    check(id)?
                }
                project_id
            }
            Action::SshRemove { id } => {
                SSHStore::from_support_dir(root.clone()).delete(id)?;
                None
            }
            Action::SshSave { mut draft } | Action::SshTest { mut draft } => {
                merge_ssh(root, &mut draft);
                let store = SSHStore::from_support_dir(root.clone());
                if test {
                    let ok = store.test_profile(draft, &assets).is_ok_and(|r| r.ok);
                    return Ok(json!({"ok":ok}));
                }
                store.upsert(draft)?;
                None
            }
            Action::DbRemove { project_id, id } => {
                check(&project_id)?;
                DBStore::from_support_dir(root.clone()).delete(&project_id, id)?;
                Some(project_id)
            }
            Action::DbSave { mut draft } | Action::DbTest { mut draft } => {
                check(&draft.project_id)?;
                merge_db(root, &mut draft);
                let project_id = draft.project_id.clone();
                let store = DBStore::from_support_dir(root.clone());
                if test {
                    let ok = store.test_profile(draft, &assets).is_ok_and(|r| r.ok);
                    return Ok(json!({"ok":ok}));
                }
                store.upsert(draft)?;
                Some(project_id)
            }
        };
        if write {
            self.push_event(RemoteHostEvent::ProfilesChanged);
            self.notify_profiles_changed();
        }
        // Only public fields have a wire representation. Never serialize
        // a saved profile, private key path, username or wrapper output.
        let ssh_available = SSHService::new(root.clone(), assets.clone())
            .summary()
            .wrapper_available;
        let db_available = DBService::new(root.clone(), assets, project_id.clone())
            .summary()
            .wrapper_available;
        let ssh = SSHStore::read_profiles(root)
            .into_iter()
            .map(|p| PublicSsh {
                id: p.id,
                name: p.name,
                host: p.host,
                port: p.port,
                credential_kind: p.credential_kind,
                updated_at: p.updated_at,
            })
            .collect();
        let db = project_id
            .as_ref()
            .map(|id| {
                DBStore::read_project_profiles(root, id)
                    .into_iter()
                    .map(|p| PublicDb {
                        project_id: p.project_id,
                        id: p.id,
                        name: p.name,
                        host: p.host,
                        port: p.port,
                        engine: p.engine,
                        database: p.database,
                        read_only: p.read_only,
                        ssl_mode: p.ssl_mode,
                        updated_at: p.updated_at,
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(json!(PublicProfiles {
            project_id,
            ssh,
            db,
            ssh_available,
            db_available
        }))
    }

    pub fn notify_profiles_changed(&self) {
        for device in self
            .resource_subscriptions
            .devices_for(REMOTE_RESOURCE_PROJECTS, None, None)
        {
            self.send(PROFILES_CHANGED, Some(&device), None, json!({}));
        }
    }
}
