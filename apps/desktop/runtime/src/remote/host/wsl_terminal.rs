//! Preserve the public terminal stream and recovery protocol when B's PTY
//! belongs to its local WSL agent. Only B resolves the distribution.
use super::*;
use crate::wsl::{WslRuntimeClient, WslSession};
use codux_protocol::{
    REMOTE_TERMINAL_BUFFER, REMOTE_TERMINAL_CLOSE, REMOTE_TERMINAL_RESIZE,
    REMOTE_TERMINAL_VIEWPORT_CLAIM, REMOTE_TERMINAL_VIEWPORT_RELEASE,
    REMOTE_TERMINAL_VIEWPORT_RESIZE,
};

impl RemoteHostRuntime {
    pub(super) fn require_local_execution(&self, id: &str) -> Result<(), String> {
        // Older single-project controllers can send their own id and a host
        // path. A matching B record, however, always decides its own target.
        if ProjectStore::new(self.support_dir.clone())
            .projects_snapshot()
            .into_iter()
            .any(|p| p.id == id && !p.runtime_target.is_local())
        {
            return Err("This project requires its own runtime.".into());
        }
        Ok(())
    }

    pub(super) fn wsl_session(&self, id: &str) -> Option<(Arc<WslRuntimeClient>, WslSession)> {
        self.workspace_wsl.get()?.paired_session(id)
    }

    pub(super) fn check_wsl_session(
        &self,
        client: &Arc<WslRuntimeClient>,
        session: &WslSession,
    ) -> Result<(), String> {
        let project = ProjectStore::new(self.support_dir.clone())
            .projects_snapshot()
            .into_iter()
            .find(|p| p.id == session.project_id)
            .ok_or("The WSL project no longer exists.")?;
        let ProjectRuntimeTarget::Wsl { distribution } = project.runtime_target else {
            return Err("The WSL project changed runtime.".into());
        };
        if !crate::settings::SettingsService::new(self.support_dir.clone())
            .summary()
            .wsl_enabled
            || !self
                .workspace_wsl
                .get()
                .and_then(|m| m.current_client(&distribution))
                .is_some_and(|current| Arc::ptr_eq(&current, client))
        {
            return Err("The WSL session has ended or is disabled.".into());
        }
        Ok(())
    }

    pub(super) fn observe_wsl_terminal(self: &Arc<Self>, id: &str) -> bool {
        let Some((client, session)) = self.wsl_session(id) else {
            return false;
        };
        if self.check_wsl_session(&client, &session).is_err() {
            client.observe_paired_session(id, None);
            return true;
        }
        let runtime = Arc::downgrade(self);
        client.observe_paired_session(
            id,
            Some(Arc::new(move |event| {
                if let Some(host) = runtime.upgrade() {
                    host.handle_terminal_event(event);
                }
            })),
        );
        true
    }

    pub(super) fn try_open_wsl_terminal(
        self: &Arc<Self>,
        envelope: &RemoteEnvelope,
        plan: &RemoteTerminalPlan,
    ) -> bool {
        let store = ProjectStore::new(self.support_dir.clone());
        let target = store
            .projects_snapshot()
            .into_iter()
            .find(|p| p.id == plan.scope.project_id);
        let existing = plan
            .config
            .terminal_id
            .as_deref()
            .and_then(|id| self.wsl_session(id));
        if target.as_ref().is_none_or(|p| p.runtime_target.is_local()) {
            if existing.is_some() {
                self.send_error(envelope, "Terminal belongs to a different runtime.");
                return true;
            }
            return false;
        }
        let project = target.unwrap();
        let open = || -> Result<String, String> {
            let client = self.workspace_wsl_client(&project.runtime_target)?;
            if !client.supports_paired_terminal {
                return Err("Update the Codux WSL agent on the host.".into());
            }
            if let Some((current, session)) = existing {
                if !Arc::ptr_eq(&client, &current)
                    || session.project_id != project.id
                    || session.worktree_id != plan.scope.worktree_id
                {
                    return Err("WSL terminal scope mismatch.".into());
                }
                return Ok(session.id);
            }
            let mut config = plan.config.clone();
            if config
                .terminal_id
                .as_ref()
                .is_some_and(|id| self.terminals.session(id).is_ok())
            {
                return Err("Terminal belongs to another runtime.".into());
            }
            if envelope.payload["worktreeId"]
                .as_str()
                .is_some_and(|id| !id.is_empty() && id != plan.scope.worktree_id)
            {
                return Err("The WSL worktree has changed.".into());
            }
            // Only the distribution owns launch paths and project environment.
            config.support_dir = None;
            config.runtime_root = None;
            config.cwd = Some(plan.scope.project_path.clone());
            let mut variables = project
                .environment_variables
                .into_iter()
                .collect::<HashMap<_, _>>();
            variables.extend(config.project_env.take().unwrap_or_default());
            config.project_env = (!variables.is_empty()).then_some(variables);
            if !self.route_active(envelope) {
                return Err("The paired connection ended.".into());
            }
            crate::runtime_terminal::RuntimeTerminalController::open_terminal(
                client.as_ref(),
                &config,
            )
        };
        match open() {
            Ok(id) => {
                self.persist_remote_terminal_layout(&plan.scope.layout_key, &id, &plan.title);
                self.publish_remote_terminal_layout_changed();
                self.register_terminal_viewer(&id, envelope.device_id.as_deref());
                self.reply_with_session(
                    envelope,
                    Some(&id),
                    REMOTE_TERMINAL_CREATED,
                    json!({"id":id}),
                );
                self.broadcast_terminal_list(envelope.device_id.as_deref());
            }
            Err(error) => self.send_error(envelope, &error),
        }
        true
    }

    pub(super) fn handle_wsl_terminal_control(self: &Arc<Self>, envelope: &RemoteEnvelope) -> bool {
        let Some(id) = envelope.session_id.as_deref() else {
            return false;
        };
        let kind = envelope.kind.as_str();
        if !matches!(
            kind,
            REMOTE_TERMINAL_CLOSE
                | REMOTE_TERMINAL_BUFFER
                | REMOTE_TERMINAL_RESIZE
                | REMOTE_TERMINAL_VIEWPORT_RESIZE
                | REMOTE_TERMINAL_VIEWPORT_RELEASE
                | REMOTE_TERMINAL_VIEWPORT_CLAIM
        ) {
            return false;
        }
        let Some((client, session)) = self.wsl_session(id) else {
            return false;
        };
        let owner = self.remote_viewport_owner(envelope);
        if kind == REMOTE_TERMINAL_VIEWPORT_RELEASE {
            client.release_paired_session(id, &owner);
            return true;
        }
        if let Err(error) = self.check_wsl_session(&client, &session) {
            self.send_error(envelope, &error);
            return true;
        }
        match kind {
            REMOTE_TERMINAL_BUFFER => {
                let options = self.terminal_baseline_options(envelope, false);
                if !options.paired_grid {
                    self.send_error(envelope, "A paired terminal snapshot is required for WSL.");
                } else {
                    self.send_terminal_buffer(id, envelope.device_id.as_deref(), 0, options);
                }
            }
            REMOTE_TERMINAL_CLOSE => {
                match client.request("terminal.close", json!({"sessionId":id})) {
                    Ok(_) => {
                        self.remove_terminal_viewer_for_session(id, envelope.device_id.as_deref());
                        if self.remove_remote_terminal_from_layout(id) {
                            self.publish_remote_terminal_layout_changed();
                        }
                        self.reply_with_session(
                            envelope,
                            Some(id),
                            REMOTE_TERMINAL_CLOSED,
                            json!({"id":id}),
                        );
                        self.broadcast_terminal_list(None);
                    }
                    Err(error) => self.send_error(envelope, &error),
                }
            }
            _ => {
                self.register_terminal_viewer(id, envelope.device_id.as_deref());
                let action = if kind == REMOTE_TERMINAL_VIEWPORT_CLAIM {
                    "claim"
                } else {
                    "resize"
                };
                match client.request("terminal.paired",json!({"action":action,"owner":owner,
                    "sessionId":id,"cols":envelope.payload["cols"],"rows":envelope.payload["rows"]})){
                    Ok(state)=>self.reply_with_session(envelope,Some(id),REMOTE_TERMINAL_VIEWPORT_STATE,state),
                    Err(error)=>self.send_error(envelope,&error),
                }
            }
        }
        true
    }
}
