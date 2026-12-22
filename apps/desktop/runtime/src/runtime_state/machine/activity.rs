use super::*;
use crate::favorite_commands::{FavoriteCommand, FavoriteCommandStore};
use codux_protocol::workspace::*;

#[derive(Clone)]
pub struct WorkspaceCommandStore {
    local: Option<(FavoriteCommandStore, Arc<RemoteHostRuntime>)>,
    machine: Option<Arc<MachineWorkspace>>,
}

impl WorkspaceCommandStore {
    pub fn revision(&self) -> u64 {
        match &self.local {
            Some((store, _)) => store.revision(),
            None => self
                .machine
                .as_ref()
                .map(|m| m.favorites.read().0)
                .unwrap_or_default(),
        }
    }
    pub fn remote(&self) -> bool {
        self.machine.is_some()
    }
    pub fn list(&self, project_id: Option<&str>) -> Vec<FavoriteCommand> {
        if let Some((store, _)) = &self.local {
            return store.list(project_id);
        }
        let Some(machine) = &self.machine else {
            return Vec::new();
        };
        let mut commands: Vec<_> = machine
            .favorites
            .read()
            .1
            .iter()
            .filter(|c| c.project_id.is_none() || c.project_id.as_deref() == project_id)
            .cloned()
            .collect();
        commands.sort_by_key(|c| c.project_id.is_none());
        commands
    }
    pub fn upsert(&self, command: FavoriteCommand) -> Result<FavoriteCommand, String> {
        if let Some((store, host)) = &self.local {
            let result = store.upsert(command)?;
            host.notify_activity_changed(true);
            return Ok(result);
        }
        self.call(FavoriteAction::Upsert { command })
    }
    pub fn remove(&self, id: &str) -> Result<bool, String> {
        if let Some((store, host)) = &self.local {
            let result = store.remove(id)?;
            host.notify_activity_changed(true);
            return Ok(result);
        }
        self.call(FavoriteAction::Remove { id: id.to_owned() })
    }
    fn call<T: serde::de::DeserializeOwned>(
        &self,
        action: FavoriteAction<FavoriteCommand>,
    ) -> Result<T, String> {
        let m = self.machine.as_ref().ok_or("No active computer")?;
        let mut response: Value =
            m.request("favorites", FAVORITES_CALL, FAVORITES_RESULT, action)?;
        let revision = response["revision"]
            .as_u64()
            .ok_or("Invalid command version")?;
        let list =
            serde_json::from_value(response["commands"].take()).map_err(|e| e.to_string())?;
        let mut cache = m.favorites.write();
        if revision >= cache.0 {
            *cache = (revision, list)
        }
        serde_json::from_value(response["result"].take()).map_err(|e| e.to_string())
    }
}

impl RuntimeService {
    pub fn favorite_command_store(&self) -> Result<WorkspaceCommandStore, String> {
        let local = if let Some(m) = &self.machine {
            if !m.identity.supports("favorites") {
                return Err("favorite.message.not_found".into());
            }
            None
        } else {
            Some((
                FavoriteCommandStore::open(self.support_dir.clone())?,
                self.remote_host.clone(),
            ))
        };
        Ok(WorkspaceCommandStore {
            local,
            machine: self.machine.clone(),
        })
    }
    pub fn refresh_machine_commands(&self) -> Result<(), String> {
        self.favorite_command_store()?.call(FavoriteAction::List)
    }
    pub fn machine_activity(&self) -> Result<Value, String> {
        self.machine.as_ref().ok_or("No active computer")?.request(
            "activity",
            ACTIVITY_GET,
            ACTIVITY_SNAPSHOT,
            EmptyQuery {},
        )
    }
    pub fn notify_machine_activity(&self) {
        if self.machine.is_none() {
            self.remote_host.notify_activity_changed(false)
        }
    }
}
