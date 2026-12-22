use super::*;

impl RemoteHostRuntime {
    pub(super) fn send_terminal_buffer(
        self: &Arc<Self>,
        session_id: &str,
        device_id: Option<&str>,
        offset: usize,
        mut options: TerminalBaselineOptions,
    ) {
        self.register_terminal_viewer(session_id, device_id);
        if !options.tail
            || (options.viewport.is_some()
                && !self.apply_terminal_baseline_viewport(session_id, device_id, options.viewport))
        {
            options.viewport = None;
        }
        if options.history_proof_version == Some(codux_protocol::TERMINAL_HISTORY_PROOF_VERSION) {
            options.viewport = None;
        }
        let fallback_request_id = options.request_id.clone();
        let chunk_chars = options.chunk_chars;
        let tail = options.tail;
        let peer_version = options.history_proof_version;
        let paired = options.paired_grid;
        match self.terminal_buffer_window(session_id, offset, options) {
            Ok(mut window) => {
                codux_protocol::protect_paired_history(&mut window, peer_version, paired);
                crate::runtime_trace::runtime_trace(
                    "remote",
                    &format!(
                        "terminal_baseline_send session={session_id} device={} chars={} tail={} screen={}",
                        device_id.unwrap_or("none"),
                        window.total_characters,
                        window.tail,
                        window.screen_data.is_some()
                    ),
                );
                let output_seq = window
                    .output_seq
                    .unwrap_or_else(|| self.current_terminal_output_seq(session_id));
                for payload in terminal_buffer_payloads(&window, output_seq, chunk_chars) {
                    #[cfg(feature = "smoke-loopback")]
                    if let Some(root) = std::env::var_os("CODUX_T36_HOSTED_ROOT") {
                        if std::env::var_os("CODUX_T36_RETENTION").is_some() {
                            use std::io::Write;
                            let file = std::path::PathBuf::from(root).join("retention-wire.jsonl");
                            let mut out = std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
                            writeln!(out, "{}", serde_json::json!({"sessionId":session_id,"payload":payload})).unwrap();
                        }
                    }
                    self.send_terminal_data(
                        REMOTE_TERMINAL_OUTPUT,
                        device_id,
                        Some(session_id),
                        payload,
                    );
                }
            }
            Err(error) => {
                crate::runtime_trace::runtime_trace(
                    "remote",
                    &format!("terminal_buffer baseline_failed session={session_id} error={error}"),
                );
                let output_seq = self.current_terminal_output_seq(session_id);
                let fallback = RemoteTerminalBufferWindow {
                    data: String::new(),
                    screen_data: None,
                    screen_wrapped_rows: None,
                    offset: 0,
                    total_characters: 0,
                    buffer_end: tail.then_some(0),
                    truncated: false,
                    output_seq: Some(output_seq),
                    request_id: fallback_request_id,
                    tail,
                    has_previous: false,
                    baseline_failed: true,
                    history_proof: None,
                };
                for payload in terminal_buffer_payloads(&fallback, output_seq, chunk_chars) {
                    self.send_terminal_data(
                        REMOTE_TERMINAL_OUTPUT,
                        device_id,
                        Some(session_id),
                        payload,
                    );
                }
            }
        }
    }

    pub(super) fn apply_terminal_baseline_viewport(
        &self,
        session_id: &str,
        device_id: Option<&str>,
        viewport: Option<BaselineViewport>,
    ) -> bool {
        let (Some(device_id), Some(viewport)) = (
            device_id.map(str::trim).filter(|value| !value.is_empty()),
            viewport,
        ) else {
            return false;
        };
        let owner = terminal_viewport_remote_owner(device_id);
        let Ok(state) = self.terminals.claim_viewport_auto(session_id, &owner) else {
            return false;
        };
        if state.owner != owner {
            return false;
        }
        self.terminals.touch_viewport_lease(session_id, &owner);
        self.terminals
            .resize_viewport(session_id, &owner, viewport.cols, viewport.rows)
            .ok()
            .flatten()
            .is_some()
    }

    pub(super) fn send_terminal_viewport_state(&self, session_id: &str, device_id: Option<&str>) {
        if let Ok(state) = self.terminals.viewport_state(session_id) {
            self.send_terminal_viewport_state_payload(session_id, device_id, None, &state);
        }
    }

    pub(super) fn send_terminal_viewport_state_payload(
        &self,
        session_id: &str,
        device_id: Option<&str>,
        request_id: Option<&str>,
        state: &TerminalViewportState,
    ) {
        self.send_transport_with_request_id(
            REMOTE_TERMINAL_VIEWPORT_STATE,
            device_id,
            Some(session_id),
            request_id,
            self.terminal_viewport_state_payload(session_id, device_id, state),
        );
    }

    pub(super) fn terminal_viewport_state_payload(
        &self,
        session_id: &str,
        device_id: Option<&str>,
        state: &TerminalViewportState,
    ) -> Value {
        json!({
            "owner": state.owner,
            "cols": state.cols,
            "rows": state.rows,
            "generation": state.generation,
            "staleOutput": device_id.is_some() && self.terminal_viewer_is_stale(session_id, device_id),
            "outputSeq": self.current_terminal_output_seq(session_id),
        })
    }

    pub(super) fn terminal_buffer_window(
        &self,
        session_id: &str,
        offset: usize,
        options: TerminalBaselineOptions,
    ) -> Result<RemoteTerminalBufferWindow, anyhow::Error> {
        let max_chars = options.max_chars.max(1);
        if options.tail {
            // Read the sequence before the snapshot so the baseline never claims
            // to include a later live frame. The absolute history watermark then
            // removes any prefix that the atomic snapshot already covered.
            let output_seq = self.current_terminal_output_seq(session_id);
            if let Some((client, _)) = self.wsl_session(session_id) {
                if !options.paired_grid {
                    anyhow::bail!("The WSL terminal needs paired recovery");
                }
                let response=client.request("terminal.paired",json!({
                    "action":"snapshot", "sessionId":session_id, "requestId":options.request_id,
                    "maxChars":max_chars,"outputSeq":output_seq,
                })).map_err(anyhow::Error::msg)?;
                return Ok(serde_json::from_value(response)?);
            }
            let viewport_max_lines = options
                .viewport
                .map(|viewport| viewport.rows.max(8) as usize);
            let baseline = if options.paired_grid {
                self.terminals
                    .paired_baseline_snapshot(session_id, max_chars)?
            } else {
                self.terminals
                    .baseline_snapshot(session_id, max_chars, viewport_max_lines)?
            };
            return Ok(baseline.into_history_window(session_id, options.request_id, output_seq));
        }

        let request_id_for_window = options.request_id.clone();
        let frozen = options
            .request_id
            .as_deref()
            .and_then(|request_id| {
                self.terminal_buffer_baseline(session_id, request_id, offset, max_chars)
                    .transpose()
            })
            .transpose()?;
        let (data, start_offset, total_characters, output_seq) = match frozen {
            Some(baseline) => (
                baseline.data,
                baseline.start_offset,
                baseline.total_characters,
                Some(baseline.output_seq),
            ),
            None => {
                let data = self.terminals.snapshot(session_id)?;
                let total_characters = data.chars().count();
                (data, 0, total_characters, None)
            }
        };
        let clamped = offset.max(start_offset).min(total_characters);
        let chunk = data
            .chars()
            .skip(clamped.saturating_sub(start_offset))
            .take(max_chars)
            .collect::<String>();
        let truncated = clamped + chunk.chars().count() < total_characters;
        if !truncated && let Some(request_id) = request_id_for_window.as_deref() {
            self.remove_terminal_buffer_baseline(session_id, request_id);
        }
        Ok(RemoteTerminalBufferWindow {
            data: chunk,
            screen_data: None,
            screen_wrapped_rows: None,
            offset: clamped,
            total_characters,
            buffer_end: None,
            truncated,
            output_seq,
            request_id: request_id_for_window,
            tail: false,
            has_previous: clamped > 0,
            baseline_failed: false,
            history_proof: None,
        })
    }

    pub(super) fn terminal_buffer_baseline(
        &self,
        session_id: &str,
        request_id: &str,
        offset: usize,
        max_chars: usize,
    ) -> Result<Option<RemoteTerminalBufferBaseline>, anyhow::Error> {
        let key = terminal_buffer_baseline_key(session_id, request_id);
        let now = Instant::now();
        if let Ok(mut baselines) = self.terminal_buffer_baselines.lock() {
            baselines.retain(|_, baseline| {
                now.duration_since(baseline.created_at) <= REMOTE_TERMINAL_BUFFER_BASELINE_TTL
            });
            if let Some(baseline) = baselines.get(&key) {
                return Ok(Some(RemoteTerminalBufferBaseline {
                    data: baseline.data.clone(),
                    start_offset: baseline.start_offset,
                    total_characters: baseline.total_characters,
                    output_seq: baseline.output_seq,
                    created_at: baseline.created_at,
                }));
            }
        }
        if offset != 0 {
            return Ok(None);
        }

        let data = self.terminals.snapshot(session_id)?;
        let total_characters = data.chars().count();
        let baseline = RemoteTerminalBufferBaseline {
            data,
            start_offset: 0,
            total_characters,
            output_seq: self.current_terminal_output_seq(session_id),
            created_at: now,
        };
        let returned = RemoteTerminalBufferBaseline {
            data: baseline.data.clone(),
            start_offset: baseline.start_offset,
            total_characters: baseline.total_characters,
            output_seq: baseline.output_seq,
            created_at: baseline.created_at,
        };
        if max_chars < total_characters
            && let Ok(mut baselines) = self.terminal_buffer_baselines.lock()
        {
            baselines.insert(key, baseline);
        }
        Ok(Some(returned))
    }

    pub(super) fn remove_terminal_buffer_baseline(&self, session_id: &str, request_id: &str) {
        if let Ok(mut baselines) = self.terminal_buffer_baselines.lock() {
            baselines.remove(&terminal_buffer_baseline_key(session_id, request_id));
        }
    }

    pub(super) fn remote_terminal_payload(&self, session_id: &str) -> Option<Value> {
        self.remote_terminals()
            .into_iter()
            .find(|value| value.get("id").and_then(Value::as_str) == Some(session_id))
    }

    pub(super) fn remote_terminals(&self) -> Vec<Value> {
        self.remote_terminals_in(&self.remote_terminal_layout_scopes())
    }

    pub(super) fn terminal_list_payload(&self) -> Value {
        let (scopes, mut layouts) = self.terminal_layout_snapshot();
        for layout in layouts.values_mut() {
            layout.error = None;
        }
        let mut result = json!({"terminals":self.remote_terminals_in(&scopes),"layouts":layouts});
        if let Some(manager) = self.workspace_wsl.get() {
            let projects = ProjectStore::new(self.support_dir.clone()).projects_snapshot();
            result["wslTerminals"] = json!(
                manager
                    .paired_sessions()
                    .into_iter()
                    .filter(|s| projects.iter().any(|p| p.id == s.project_id
                        && matches!(p.runtime_target, ProjectRuntimeTarget::Wsl { .. })))
                    .map(
                        |s| json!({"id":s.id,"projectId":s.project_id,"worktreeId":s.worktree_id,
                    "title":s.title,"isRunning":true})
                    )
                    .collect::<Vec<_>>()
            );
        }
        result
    }

    fn remote_terminals_in(
        &self,
        scopes: &HashMap<String, RemoteTerminalLayoutScope>,
    ) -> Vec<Value> {
        let baseline = ProjectStore::new(self.support_dir.clone()).snapshot();
        let mut workspace_scopes = HashMap::new();
        for project in &baseline.projects {
            workspace_scopes.insert(project.id.clone(), (project.id.clone(), project.id.clone()));
        }
        for worktree in &baseline.worktrees {
            workspace_scopes.insert(
                worktree.id.clone(),
                (worktree.project_id.clone(), worktree.id.clone()),
            );
        }
        // Desktop panes restored from a saved layout stay DORMANT until someone
        // clicks "Click to start terminal". They have no PTY session yet, so they
        // must be listed from the layout instead of the session manager --
        // otherwise a controller can neither see nor start them.
        let sessions = self.terminals.list();
        let live_ids = sessions
            .iter()
            .map(|terminal| terminal.id.clone())
            .collect::<HashSet<_>>();
        let local_project_ids = baseline
            .projects
            .iter()
            .filter(|project| project.runtime_target.is_local())
            .map(|project| project.id.as_str())
            .collect::<HashSet<_>>();
        let mut terminals = sessions
            .into_iter()
            .filter(|terminal| terminal.is_running)
            .map(|terminal| {
                let fallback_worktree_id = terminal.project_id.clone();
                let workspace_scope = workspace_scopes.get(&terminal.project_id);
                let layout_scope = scopes.get(&terminal.id);
                let project_id = layout_scope
                    .map(|scope| scope.project_id.as_str())
                    .or_else(|| workspace_scope.map(|(project_id, _)| project_id.as_str()));
                let worktree_id = layout_scope
                    .map(|scope| scope.worktree_id.as_str())
                    .or_else(|| workspace_scope.map(|(_, worktree_id)| worktree_id.as_str()))
                    .or_else(|| {
                        (!fallback_worktree_id.trim().is_empty())
                            .then_some(fallback_worktree_id.as_str())
                    });
                let layout_order = layout_scope.map(|scope| scope.layout_order);
                let mut payload =
                    remote_terminal_snapshot_payload(terminal, worktree_id, layout_order);
                if let Some(project_id) = project_id.filter(|value| !value.trim().is_empty()) {
                    payload["projectId"] = json!(project_id);
                }
                payload
            })
            .collect::<Vec<_>>();
        for (terminal_id, scope) in scopes {
            if live_ids.contains(terminal_id)
                || !local_project_ids.contains(scope.project_id.as_str())
            {
                continue;
            }
            terminals.push(json!({
                "id": terminal_id,
                "title": scope.title,
                "projectId": scope.project_id,
                "worktreeId": scope.worktree_id,
                "layoutOrder": scope.layout_order,
                "status": REMOTE_TERMINAL_STATUS_NOT_STARTED,
                "isRunning": false,
            }));
        }
        terminals.sort_by_key(remote_terminal_order_key);
        terminals
    }

    /// The saved-layout pane for [terminal_id] when it has no PTY session yet
    /// (desktop "Click to start terminal" state). `None` for live sessions.
    pub(super) fn dormant_remote_terminal(
        &self,
        terminal_id: &str,
    ) -> Option<RemoteTerminalLayoutScope> {
        let terminal_id = terminal_id.trim();
        if terminal_id.is_empty() || self.terminals.session(terminal_id).is_ok() {
            return None;
        }
        let scope = self
            .remote_terminal_layout_scopes()
            .get(terminal_id)
            .cloned()?;
        let local = ProjectStore::new(self.support_dir.clone())
            .snapshot()
            .projects
            .into_iter()
            .any(|project| project.id == scope.project_id && project.runtime_target.is_local());
        local.then_some(scope)
    }

    pub(super) fn remote_terminal_layout_scopes(
        &self,
    ) -> HashMap<String, RemoteTerminalLayoutScope> {
        self.terminal_layout_snapshot().0
    }

    fn terminal_layout_snapshot(
        &self,
    ) -> (
        HashMap<String, RemoteTerminalLayoutScope>,
        HashMap<String, crate::terminal_layout::TerminalLayoutSummary>,
    ) {
        let project_store = ProjectStore::new(self.support_dir.clone());
        let baseline = project_store.snapshot();
        let mut keys = Vec::new();
        let mut seen = HashSet::new();
        for project in baseline
            .projects
            .iter()
            .filter(|p| self.workspace_owns(&p.runtime_target))
        {
            let default_key = terminal_layout_storage_key(&project.id, &project.id);
            if seen.insert(default_key.clone()) {
                keys.push(default_key);
            }
            for worktree in baseline
                .worktrees
                .iter()
                .filter(|worktree| worktree.project_id == project.id)
            {
                let worktree_key = terminal_layout_storage_key(&project.id, &worktree.id);
                if seen.insert(worktree_key.clone()) {
                    keys.push(worktree_key);
                }
            }
        }
        let layouts = TerminalLayoutService::new(self.support_dir.clone())
            .load_many(keys.iter().map(String::as_str));
        let mut result = HashMap::new();
        for layout_key in keys {
            let Some(layout) = layouts.get(&layout_key) else {
                continue;
            };
            let Some((project_id, worktree_id)) = runtime_scope_parts(&layout_key) else {
                continue;
            };
            let project_id = project_id.to_string();
            let worktree_id = worktree_id.to_string();
            let mut layout_order = 0;
            for pane in &layout.top_panes {
                result.insert(
                    pane.terminal_id.clone(),
                    RemoteTerminalLayoutScope {
                        layout_key: layout_key.clone(),
                        project_id: project_id.clone(),
                        worktree_id: worktree_id.clone(),
                        layout_order,
                        title: pane.title.clone(),
                    },
                );
                layout_order += 1;
            }
            for tab in &layout.tabs {
                result.insert(
                    tab.terminal_id.clone(),
                    RemoteTerminalLayoutScope {
                        layout_key: layout_key.clone(),
                        project_id: project_id.clone(),
                        worktree_id: worktree_id.clone(),
                        layout_order,
                        title: tab.label.clone(),
                    },
                );
                layout_order += 1;
            }
        }
        (result, layouts)
    }

    pub(super) fn remove_remote_terminal_from_layout(&self, terminal_id: &str) -> bool {
        let scopes = self.remote_terminal_layout_scopes();
        let Some(scope) = scopes.get(terminal_id) else {
            return true;
        };
        let service = TerminalLayoutService::new(self.support_dir.clone());
        match service.remove_runtime_terminal(&scope.layout_key, terminal_id) {
            Ok(removed) => removed,
            Err(error) => {
                crate::runtime_trace::runtime_trace(
                    "terminal-layout",
                    &format!("failed to remove terminal {terminal_id} from layout: {error}"),
                );
                false
            }
        }
    }
}

pub(crate) fn remote_terminal_order_key(value: &Value) -> (String, String) {
    runtime_terminal::terminal_order_key(value)
}

pub(super) fn terminal_buffer_baseline_key(session_id: &str, request_id: &str) -> String {
    format!("{session_id}:{request_id}")
}

pub(crate) fn remote_terminal_snapshot_payload(
    terminal: TerminalSessionSnapshot,
    worktree_id: Option<&str>,
    layout_order: Option<usize>,
) -> Value {
    let mut payload = runtime_terminal::terminal_snapshot_payload(terminal);
    if let Some(worktree_id) = worktree_id.filter(|value| !value.trim().is_empty()) {
        payload["worktreeId"] = json!(worktree_id);
    }
    if let Some(layout_order) = layout_order {
        payload["layoutOrder"] = json!(layout_order);
    }
    payload
}
