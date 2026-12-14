use super::*;
use codux_runtime::{
    ai_history::runtime_session_restore_command,
    ai_runtime::{AIRuntimeTerminalState, AISessionSnapshot},
    config::ConfigStore,
};
use serde::{Deserialize, Serialize};

const KEY: &str = "terminalResumeSessions";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SavedSession {
    owner: String,
    cwd: String,
    tool: String,
    session_id: String,
}

impl SavedSession {
    fn capture(terminal: &AIRuntimeTerminalState, agent: &AISessionSnapshot) -> Option<Self> {
        if terminal.terminal_id != agent.terminal_id
            || terminal.project_id != agent.project_id
            || !terminal_id_belongs_to_owner(&terminal.terminal_id, &terminal.project_id)
            || agent
                .terminal_instance_id
                .as_ref()
                .is_some_and(|id| terminal.terminal_instance_id.as_ref() != Some(id))
        {
            return None;
        }
        let session_id = agent.ai_session_id.as_deref()?;
        runtime_session_restore_command(&agent.tool, session_id)?;
        Some(Self {
            owner: terminal.project_id.clone(),
            cwd: terminal.cwd.clone(),
            tool: agent.tool.clone(),
            session_id: session_id.to_owned(),
        })
    }

    fn matches_workspace(&self, id: &str, context: &TerminalLaunchContext) -> bool {
        context.runtime_target.is_local()
            && context.project_id == self.owner
            && terminal_id_belongs_to_owner(id, &self.owner)
            && context
                .runtime_target
                .paths_equal(&context.project_path.to_string_lossy(), &self.cwd)
            && context.project_path.is_dir()
    }

    fn matches_agent(&self, id: &str, instance: Option<&str>, agent: &AISessionSnapshot) -> bool {
        agent.terminal_id == id
            && agent
                .terminal_instance_id
                .as_deref()
                .is_none_or(|value| Some(value) == instance)
            && agent.project_id == self.owner
            && agent.tool == self.tool
            && agent.ai_session_id.as_deref() == Some(&self.session_id)
    }
}

// Do not include the shell prompt, command echo or login banner in a pane error.
fn resume_error_detail(screen: &str) -> String {
    let Some((_, output)) = screen.rsplit_once("exit 1") else {
        return String::new();
    };
    output
        .lines()
        .skip(1)
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .chars()
        .take(180)
        .collect()
}

#[derive(Default)]
pub(super) struct TerminalResumeState {
    saved: HashMap<String, SavedSession>,
    pending: HashMap<String, String>,
    pub(super) errors: HashMap<String, String>,
}

impl TerminalResumeState {
    pub(super) fn load(support: &Path) -> Self {
        let mut state = Self::default();
        if let Some(serde_json::Value::Object(records)) =
            ConfigStore::for_support_dir(support).get(KEY)
        {
            for (id, value) in records {
                // A damaged entry must not discard the other splits.
                if let Ok(record) = serde_json::from_value(value) {
                    state.saved.insert(id, record);
                }
            }
        }
        state
    }

    pub(super) fn forget(&mut self, id: &str) {
        self.saved.remove(id);
        self.pending.remove(id);
        self.errors.remove(id);
    }

    pub(super) fn available(&self, id: &str) -> bool {
        self.saved.contains_key(id)
    }

    pub(super) fn remember(&mut self, id: &str, session: SavedSession) {
        self.saved.insert(id.to_owned(), session);
    }
}

impl CoduxApp {
    pub(super) fn session_before_stop(&self, id: &str) -> Option<SavedSession> {
        // A resume in progress still owns its original session until confirmation.
        if let Some(saved) = self.terminal_resume.saved.get(id) {
            return Some(saved.clone());
        }
        if !terminal_state::terminal_session_is_live(&self.terminal_manager, Some(id)) {
            return None;
        }
        let runtime = self.runtime_service.ai_runtime_bridge();
        let terminal = runtime
            .registry()
            .snapshot()
            .into_iter()
            .find(|terminal| terminal.terminal_id == id)?;
        runtime
            .runtime_state_snapshot()
            .sessions
            .iter()
            .find_map(|agent| SavedSession::capture(&terminal, agent))
    }

    pub(super) fn save_terminal_resumes(&mut self) {
        // Snapshot all local worktrees before kill_if_present removes their bindings.
        // Dormant panes retain their last session across another open/quit cycle.
        let runtime = self.runtime_service.ai_runtime_bridge();
        let live_ids = self
            .terminal_manager
            .list()
            .into_iter()
            .filter(|terminal| terminal.is_running)
            .map(|terminal| terminal.id)
            .collect::<HashSet<_>>();
        let terminals = runtime
            .registry()
            .snapshot()
            .into_iter()
            .filter(|t| live_ids.contains(&t.terminal_id))
            .map(|t| (t.terminal_id.clone(), t))
            .collect::<HashMap<_, _>>();
        for agent in runtime.runtime_state_snapshot().sessions {
            let id = &agent.terminal_id;
            if let Some(terminal) = terminals.get(id)
                && let Some(record) = SavedSession::capture(terminal, &agent)
            {
                self.terminal_resume
                    .saved
                    .entry(id.clone())
                    .or_insert(record);
            }
        }
        let store = ConfigStore::for_support_dir(&self.state.support_dir);
        if let Err(error) = store.set_as(KEY, &self.terminal_resume.saved) {
            self.runtime_trace("terminal-restore", &error);
        }
    }

    pub(super) fn continue_terminal_work(
        &mut self,
        index: usize,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The deferred click may arrive after a project change or a split reorder.
        if !self
            .main_terminal()
            .and_then(|tab| tab.panes.get(index))
            .is_some_and(|slot| slot.pane.is_none() && slot.terminal_id.as_deref() == Some(id))
            || self.terminal_attach_in_flight.contains(id)
            || self.terminal_pane_registry.contains_key(id)
        {
            return;
        }
        let Some(saved) = self.terminal_resume.saved.remove(id) else {
            return;
        };
        let command = self
            .current_terminal_launch_context()
            .filter(|context| saved.matches_workspace(id, context))
            .filter(|_| !terminal_state::terminal_session_is_live(&self.terminal_manager, Some(id)))
            .and_then(|_| runtime_session_restore_command(&saved.tool, &saved.session_id));
        let Some(command) = command else {
            let message = self.text(
                "terminal.resume.unavailable",
                "The original workspace or session is unavailable.",
            );
            self.terminal_resume.errors.insert(id.to_owned(), message);
            self.invalidate_terminal_workspace(cx);
            return;
        };

        self.select_terminal_pane(index, window, cx);
        // Mounting a fresh shell normally forgets the old binding. During resume
        // retain it until the agent checks in, including if Codux quits mid-launch.
        self.terminal_resume.saved.insert(id.to_owned(), saved);
        self.terminal_resume.pending.insert(id.to_owned(), command);
    }

    pub(super) fn finish_resume_attach(
        &mut self,
        id: &str,
        error: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let Some(command) = self.terminal_resume.pending.remove(id) else {
            return;
        };
        let Some(saved) = self.terminal_resume.saved.get(id).cloned() else {
            return;
        };
        let Some(pane) = self.terminal_pane_registry.get(id).cloned() else {
            return;
        };
        let Some(terminal) = self.terminal_manager.list().into_iter().find(|t| {
            t.id == id
                && t.project_id == saved.owner
                && t.is_running
                && error.is_none()
                && ProjectRuntimeTarget::Local.paths_equal(&t.cwd, &saved.cwd)
        }) else {
            self.resume_failed(id, error.unwrap_or_default(), cx);
            return;
        };
        // Make a failed CLI invocation observable even when the interactive shell
        // would normally return to its prompt (missing binary, deleted session).
        let command = match Path::new(&terminal.shell)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "pwsh" | "powershell" => format!("{command}; if (-not $?) {{ exit 1 }}"),
            "cmd" => format!("call {command} & if errorlevel 1 exit 1"),
            "fish" => format!("{command}; or exit 1"),
            _ => format!("{command} || exit 1"),
        };
        if let Err(error) = pane.send_text(&terminal_command_text(&command)) {
            self.resume_failed(id, &error.to_string(), cx);
            return;
        }
        self.watch_terminal_resume(id.to_owned(), pane, saved, cx);
    }

    fn watch_terminal_resume(
        &self,
        id: String,
        pane: TerminalPane,
        saved: SavedSession,
        cx: &mut Context<Self>,
    ) {
        let started = Instant::now();
        let instance = pane.terminal_instance_id();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let mut confirmed = false;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(400))
                    .await;
                let keep_waiting = this
                    .update(cx, |app, cx| {
                        // A stop/restart or another view taking the slot cancels this attempt.
                        if app.is_exiting
                            || !app
                                .terminal_pane_registry
                                .get(&id)
                                .is_some_and(|current| current.view == pane.view)
                        {
                            return false;
                        }
                        let elapsed = started.elapsed();
                        if pane.view.read(cx).terminal_has_exited(cx) {
                            let screen = app
                                .runtime_service
                                .ai_runtime_bridge()
                                .registry()
                                .screen_text(&id);
                            let detail = resume_error_detail(screen.as_deref().unwrap_or_default());
                            app.resume_failed(&id, &detail, cx);
                            return false;
                        }
                        // Wrappers announce the id before the CLI validates it, so
                        // keep watching for early process exit even after a match.
                        if !confirmed {
                            confirmed = app
                                .runtime_service
                                .ai_runtime_state_snapshot()
                                .sessions
                                .iter()
                                .any(|agent| saved.matches_agent(&id, instance.as_deref(), agent));
                            if confirmed {
                                app.terminal_resume.saved.remove(&id);
                            }
                        }
                        if elapsed >= Duration::from_secs(30) {
                            if confirmed {
                                return false;
                            }
                            let message = app.text(
                                "terminal.resume.timeout",
                                "The agent did not confirm the saved session in time.",
                            );
                            app.resume_failed(&id, &message, cx);
                            return false;
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep_waiting {
                    break;
                }
            }
        })
        .detach();
    }

    fn resume_failed(&mut self, id: &str, detail: &str, cx: &mut Context<Self>) {
        let mut message = self.text(
            "terminal.resume.failed",
            "Could not resume the previous session.",
        );
        if !detail.is_empty() {
            message.push(' ');
            message.push_str(detail);
        }
        let cleanup = match self.kill_terminal_session_if_present(id) {
            Ok(cleanup) => cleanup,
            Err(error) => {
                self.show_system_error_alert(message, error, cx);
                return;
            }
        };
        let mut mounted = false;
        for slot in self
            .terminals
            .iter_mut()
            .flat_map(|tab| &mut tab.panes)
            .chain(&mut self.collapsed_terminal_panes)
            .filter(|slot| slot.terminal_id.as_deref() == Some(id))
        {
            mounted = true;
            slot.pane = None;
            slot.restored_output_tail.clear();
            slot.restored_output_bytes = 0;
        }
        if mounted {
            self.sync_terminal_state_after_layout_change(cx);
        }
        if cleanup.lifecycle_removed {
            self.sync_project_lifecycle_state(cx);
            self.invalidate_task_column(cx);
        }
        self.terminal_resume.errors.insert(id.to_owned(), message);
        self.invalidate_terminal_workspace(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codux_runtime::ai_runtime::{
        AIRuntimeRegistry, AIRuntimeStateStore, AIRuntimeTerminalBinding,
    };

    #[test]
    fn only_the_matching_terminal_instance_can_save_or_confirm_a_session() {
        let id = "gpui-term-tree-1";
        let registry = AIRuntimeRegistry::default();
        registry.upsert(AIRuntimeTerminalBinding {
            terminal_id: id.into(),
            project_id: "tree".into(),
            terminal_instance_id: Some("current".into()),
            ..Default::default()
        });
        let terminal = registry.snapshot().pop().unwrap();
        let runtime = AIRuntimeStateStore::default();
        runtime.apply_hook(
            serde_json::from_value(serde_json::json!({
                "kind": "sessionStarted", "terminalID": id, "terminalInstanceID": "current",
                "projectID": "tree", "projectName": "Project", "sessionTitle": "Task",
                "tool": "codex", "aiSessionID": "task-1", "updatedAt": 10.0
            }))
            .unwrap(),
        );
        let mut agent = runtime.snapshot().sessions.pop().unwrap();
        let saved = SavedSession::capture(&terminal, &agent).unwrap();
        assert!(saved.matches_agent(id, Some("current"), &agent));
        assert!(!saved.matches_agent("gpui-term-tree-2", Some("current"), &agent));
        agent.project_id = "another-tree".into();
        assert!(SavedSession::capture(&terminal, &agent).is_none());
        agent.project_id = "tree".into();
        agent.terminal_instance_id = Some("previous".into());
        assert!(SavedSession::capture(&terminal, &agent).is_none());
        assert!(!saved.matches_agent(id, Some("current"), &agent));
        agent.terminal_instance_id = Some("current".into());
        agent.ai_session_id = None;
        assert!(SavedSession::capture(&terminal, &agent).is_none());
        assert!(!saved.matches_agent(id, Some("current"), &agent));
    }

    #[test]
    fn error_detail_excludes_the_wrapped_command_and_login_banner() {
        assert_eq!(
            resume_error_detail("Welcome\n>codex resume original ||\nexit 1\n"),
            ""
        );
        assert_eq!(
            resume_error_detail(
                "PS> codex resume original; if (-not $?) { exit 1 }\nMissing session\n"
            ),
            "Missing session"
        );
    }
}
