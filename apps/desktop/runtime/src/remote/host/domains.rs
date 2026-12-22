use super::*;
use crate::{db::workspace as database, remote::operations::Journal};
use codux_protocol::workspace::*;

impl RemoteHostRuntime {
    pub(super) fn handle_workspace_request(self: &Arc<Self>, request: RemoteEnvelope) {
        let host = self.clone();
        // Do not block the transport receive loop on a document or DB lock.
        crate::async_runtime::spawn_blocking(move || {
            let device = request.device_id.as_deref().unwrap_or_default();
            if !host.route_active(&request) || !host.workspace_device_allowed(device) {
                return;
            }
            let result = host.workspace_response(&request, device);
            if !host.route_active(&request) || !host.workspace_device_allowed(device) {
                return;
            }
            match result {
                Ok((kind, value)) => host.reply(&request, kind, value),
                Err(_) => host.send_error(&request, "Workspace request rejected"),
            }
        });
    }

    fn workspace_response(
        &self,
        req: &RemoteEnvelope,
        device: &str,
    ) -> Result<(&'static str, Value), String> {
        let host = self.snapshot().host_id;
        let store = Journal {
            root: &self.support_dir,
            host: &host,
            instance: &self.runtime_instance_id,
            device,
        };
        Ok(match req.kind.as_str() {
            FAVORITES_CALL => (
                FAVORITES_RESULT,
                self.workspace_commands(self.target_body(req)?)?,
            ),
            PROFILES_CALL => (
                PROFILES_RESULT,
                self.handle_workspace_profiles(&store, self.target_body(req)?)?,
            ),
            MEMO_GET => (
                MEMO_SNAPSHOT,
                json!(store.task_memo(&self.target_body(req)?)?),
            ),
            MEMO_UPDATE => (
                MEMO_RESULT,
                json!(store.update_task_memo(&self.target_body(req)?)?),
            ),
            SETTINGS_GET => {
                self.target_body::<EmptyQuery>(req)?;
                (SETTINGS_SNAPSHOT, json!(store.settings()))
            }
            SETTINGS_PATCH => {
                let result = store.patch_settings(&self.target_body(req)?)?;
                if result.state == OperationState::Applied {
                    self.push_event(RemoteHostEvent::WorkspaceSettingsChanged);
                    self.notify_workspace_change(true, result.revision.unwrap_or_default());
                }
                (SETTINGS_RESULT, json!(result))
            }
            DB_QUERY => {
                let q: DbQuery = self.target_body(req)?;
                (
                    DB_QUERY_RESULT,
                    json!(database::query(
                        store.root,
                        &q,
                        store.project(&q.project_id)
                    )),
                )
            }
            DB_EXECUTE => {
                let op: DbExecute = self.target_body(req)?;
                (
                    DB_EXECUTE_RESULT,
                    json!(database::execute(
                        &store,
                        &op,
                        store.project(&op.query.project_id)
                    )?),
                )
            }
            OPERATION_STATUS => (
                OPERATION_STATE,
                json!(store.permitted_status(&self.target_body(req)?)?),
            ),
            _ => return Err("Unknown workspace operation".into()),
        })
    }
}

use crate::favorite_commands::{FavoriteCommand, FavoriteCommandStore};

impl RemoteHostRuntime {
    pub fn notify_activity_changed(&self, commands: bool) {
        for device in self
            .resource_subscriptions
            .devices_for(REMOTE_RESOURCE_PROJECTS, None, None)
        {
            self.send(
                if commands {
                    FAVORITES_CHANGED
                } else {
                    ACTIVITY_CHANGED
                },
                Some(&device),
                None,
                json!({}),
            );
        }
    }
    fn workspace_commands(&self, action: FavoriteAction<FavoriteCommand>) -> Result<Value, String> {
        let store = FavoriteCommandStore::open(self.support_dir.clone())?;
        let local: HashSet<String> = ProjectStore::new(self.support_dir.clone())
            .projects_snapshot()
            .into_iter()
            .filter(|p| self.workspace_owns(&p.runtime_target))
            .map(|p| p.id)
            .collect();
        let visible = |c: &FavoriteCommand| c.project_id.as_ref().is_none_or(|p| local.contains(p));
        let check = |id: &str| {
            if store.all().iter().any(|c| c.id == id && visible(c)) {
                Ok(())
            } else {
                Err("Unknown command")
            }
        };
        let result = match action {
            FavoriteAction::List => Value::Null,
            FavoriteAction::Upsert { command } => {
                if !visible(&command) {
                    return Err("Unknown project".into());
                }
                if !command.id.is_empty() {
                    check(&command.id)?
                }
                json!(store.upsert(command)?)
            }
            FavoriteAction::Remove { id } => {
                check(&id)?;
                json!(store.remove(&id)?)
            }
        };
        if !result.is_null() {
            self.notify_activity_changed(true)
        }
        let commands: Vec<_> = store.all().into_iter().filter(visible).collect();
        Ok(json!({"commands":commands,"revision":store.revision(),"result":result}))
    }
}
