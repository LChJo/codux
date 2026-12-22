use super::RuntimeStdioWriter;
use codux_runtime_core::runtime_stdio::RuntimeStdioFrame;
use codux_runtime_live::ai_runtime::AIRuntimeBridge;
use codux_runtime_live::terminal_pty::{TerminalManager, TerminalPtyConfig};
use codux_terminal_core::TerminalEvent;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct RuntimeStdioTerminals {
    manager: Arc<TerminalManager>,
    data_dir: PathBuf,
    writer: RuntimeStdioWriter,
}

impl RuntimeStdioTerminals {
    pub(super) fn new(
        data_dir: PathBuf,
        writer: RuntimeStdioWriter,
        ai_runtime: Arc<AIRuntimeBridge>,
    ) -> Self {
        Self {
            manager: Arc::new(TerminalManager::with_ai_runtime(ai_runtime)),
            data_dir,
            writer,
        }
    }

    pub(super) fn manager(&self) -> Arc<TerminalManager> {
        Arc::clone(&self.manager)
    }

    pub(super) fn list(&self) -> Result<Value, String> {
        serde_json::to_value(self.manager.list()).map_err(|error| error.to_string())
    }

    pub(super) fn create(&self, params: &Value) -> Result<Value, String> {
        let config = serde_json::from_value::<TerminalPtyConfig>(params.clone())
            .map_err(|error| format!("invalid terminal config: {error}"))?;
        let terminal = self.create_config(config)?;
        serde_json::to_value(terminal).map_err(|error| error.to_string())
    }

    pub(super) fn create_config(
        &self,
        mut config: TerminalPtyConfig,
    ) -> Result<codux_terminal_core::TerminalSessionSnapshot, String> {
        let runtime_root = self.data_dir.join("runtime-root");
        config.support_dir = Some(self.data_dir.clone());
        config.runtime_root = Some(runtime_root.clone());
        crate::memory::prepare_terminal_launch_context(&mut config, &self.data_dir, &runtime_root)?;
        if config.terminal_id.is_none() {
            config.terminal_id = Some(uuid::Uuid::new_v4().to_string());
        }
        let project_id = config.root_project_id.clone().or(config.project_id.clone());
        let writer = self.writer.clone();
        let session_id = self
            .manager
            .create(config, move |event| emit_terminal_event(&writer, event))
            .map_err(|error| error.to_string())?;
        let terminal = self
            .manager
            .list()
            .into_iter()
            .find(|terminal| terminal.id == session_id)
            .ok_or_else(|| "created terminal is unavailable".to_string())?;
        self.writer.write(&RuntimeStdioFrame::Event {
            method: "terminal.started".into(),
            params: json!({"sessionId":terminal.id,"projectId":project_id,
                "worktreeId":terminal.worktree_id,"title":terminal.title,"isRunning":terminal.is_running}),
        })?;
        Ok(terminal)
    }

    // Only the owning desktop speaks this local stdio method. Keep viewport
    // ownership, ordered input and the atomic grid in the PTY's own process.
    pub(super) fn paired(&self, params: &Value) -> Result<Value, String> {
        let id = required_str(params, "sessionId")?;
        let action = required_str(params, "action")?;
        if action == "snapshot" {
            let max = params["maxChars"].as_u64().ok_or("Missing history size")? as usize;
            let seq = params["outputSeq"]
                .as_i64()
                .ok_or("Missing output sequence")?;
            let request = required_str(params, "requestId")?;
            let snapshot = self
                .manager
                .paired_baseline_snapshot(id, max)
                .map_err(|e| e.to_string())?;
            return serde_json::to_value(snapshot.into_history_window(
                id,
                Some(request.into()),
                seq,
            ))
            .map_err(|e| e.to_string());
        }
        let owner = required_str(params, "owner")?;
        match action {
            "input" => {
                if self
                    .manager
                    .claim_viewport_auto(id, owner)
                    .map_err(|e| e.to_string())?
                    .owner
                    != owner
                {
                    return Ok(json!({"ok":false,"accepted":false,"status":"rejected",
                        "error":"Terminal control belongs to another viewer."}));
                }
                self.manager.touch_viewport_lease(id, owner);
                let data = params["data"].as_str().ok_or("Missing terminal input")?;
                self.manager
                    .write(id, data.as_bytes())
                    .map_err(|e| e.to_string())?;
                return Ok(json!({"ok":true,"accepted":true,"status":"written"}));
            }
            "release" => {
                self.manager
                    .release_viewport(id, owner)
                    .map_err(|e| e.to_string())?;
            }
            "claim" => {
                self.manager
                    .claim_viewport(id, owner)
                    .map_err(|e| e.to_string())?;
            }
            "resize" => {
                let (cols, rows) = (required_u16(params, "cols")?, required_u16(params, "rows")?);
                self.manager
                    .claim_viewport_auto(id, owner)
                    .map_err(|e| e.to_string())?;
                self.manager
                    .resize_viewport(id, owner, cols, rows)
                    .map_err(|e| e.to_string())?;
            }
            _ => return Err("Unsupported paired terminal action".into()),
        }
        let state = self.manager.viewport_state(id).map_err(|e| e.to_string())?;
        Ok(
            json!({"owner":state.owner,"cols":state.cols,"rows":state.rows,"generation":state.generation}),
        )
    }

    pub(super) fn input(&self, params: &Value) -> Result<Value, String> {
        use base64::Engine;
        let session_id = required_str(params, "sessionId")?;
        let data = base64::engine::general_purpose::STANDARD
            .decode(required_str(params, "bytes")?)
            .map_err(|error| error.to_string())?;
        self.manager
            .write(session_id, &data)
            .map_err(|error| error.to_string())?;
        Ok(json!({ "sessionId": session_id }))
    }

    pub(super) fn resize(&self, params: &Value) -> Result<Value, String> {
        let session_id = required_str(params, "sessionId")?;
        let cols = required_u16(params, "cols")?;
        let rows = required_u16(params, "rows")?;
        self.manager
            .resize(session_id, cols, rows)
            .map_err(|error| error.to_string())?;
        Ok(json!({ "sessionId": session_id, "cols": cols, "rows": rows }))
    }

    pub(super) fn close(&self, params: &Value) -> Result<Value, String> {
        let session_id = required_str(params, "sessionId")?;
        self.manager
            .kill(session_id)
            .map_err(|error| error.to_string())?;
        Ok(json!({ "sessionId": session_id }))
    }
}

fn emit_terminal_event(writer: &RuntimeStdioWriter, event: TerminalEvent) {
    use base64::Engine;
    let (method, params) = match event {
        TerminalEvent::Output {
            session_id,
            bytes,
            text,
            buffer_length,
            buffer_end,
        } => (
            "terminal.output",
            json!({
                "sessionId": session_id,
                "bytes": base64::engine::general_purpose::STANDARD.encode(bytes),
                "text":text, "bufferLength":buffer_length, "bufferEnd":buffer_end,
            }),
        ),
        TerminalEvent::Exit {
            session_id,
            exit_code,
        } => (
            "terminal.exit",
            json!({ "sessionId": session_id, "exitCode": exit_code }),
        ),
        TerminalEvent::Error {
            session_id,
            message,
        } => (
            "terminal.error",
            json!({ "sessionId": session_id, "message": message }),
        ),
        TerminalEvent::Viewport {
            session_id,
            owner,
            cols,
            rows,
            generation,
        } => (
            "terminal.viewport",
            json!({
                "sessionId": session_id,
                "owner": owner,
                "cols": cols,
                "rows": rows,
                "generation": generation,
            }),
        ),
    };
    let _ = writer.write(&RuntimeStdioFrame::Event {
        method: method.to_string(),
        params,
    });
}

fn number(params: &Value, key: &str) -> Option<u16> {
    params
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .filter(|value| *value > 0)
}

fn required_str<'a>(params: &'a Value, key: &str) -> Result<&'a str, String> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{key} is required"))
}

fn required_u16(params: &Value, key: &str) -> Result<u16, String> {
    number(params, key).ok_or_else(|| format!("{key} must be a positive integer"))
}
