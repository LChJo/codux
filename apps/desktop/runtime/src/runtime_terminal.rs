use crate::terminal_pty::TerminalPtyConfig;
use codux_terminal_core::TerminalEvent;
use serde_json::Value;
pub use codux_protocol::{TerminalHistoryProof, TerminalHistoryScope};

pub type RuntimeTerminalOutputForwarder = Box<dyn Fn(Vec<u8>) + Send + Sync>;
/// An explicitly requested, completely assembled authority snapshot.
pub struct RuntimeTerminalBaseline {
    pub history_proof: Option<TerminalHistoryProof>,
    pub screen_data: String,
    pub wrapped_rows: Vec<bool>,
    pub buffer_end: usize,
    pub has_previous: bool,
}

/// In-process acceptance gate. Cancellation and application share one lock,
/// so an expired transaction cannot mutate the screen later.
#[derive(Default)]
pub struct RuntimeTerminalRecoveryAck {
    state: std::sync::Mutex<Option<Result<(), String>>>,
}

impl RuntimeTerminalRecoveryAck {
    pub fn apply(&self, apply: impl FnOnce() -> Result<(), String>) -> Option<Result<(), String>> {
        let mut state = self.state.lock().unwrap();
        if state.is_some() { return None; }
        let result = apply();
        *state = Some(result.clone());
        Some(result)
    }

    pub(crate) fn result(&self) -> Option<Result<(), String>> {
        self.state.lock().unwrap().clone()
    }

    pub(crate) fn cancel(&self) {
        let mut state = self.state.lock().unwrap();
        if state.is_none() { *state = Some(Err("Hosted recovery expired".into())); }
    }
}

pub struct RuntimeTerminalOutput {
    pub bytes: Vec<u8>,
    pub replay: bool,
    pub baseline: Option<Result<RuntimeTerminalBaseline, String>>,
    pub recovery_ack: Option<std::sync::Arc<RuntimeTerminalRecoveryAck>>,
}
pub type RuntimeTerminalFrameForwarder = Box<dyn Fn(RuntimeTerminalOutput) + Send + Sync>;
pub type RuntimeTerminalEventForwarder = Box<dyn Fn(TerminalEvent) + Send + Sync>;

pub trait RuntimeTerminalController: Send + Sync {
    fn open_terminal(&self, config: &TerminalPtyConfig) -> Result<String, String>;
    fn list_terminals(&self) -> Result<Value, String>;
    fn terminal_input(&self, session_id: &str, bytes: &[u8]) -> bool;
    fn terminal_resize(&self, session_id: &str, cols: u16, rows: u16) -> bool;
    fn close_terminal(&self, session_id: &str) -> Result<(), String>;
    fn close_terminal_fire(&self, session_id: &str) -> bool;
    fn register_terminal_output(&self, session_id: &str, forwarder: RuntimeTerminalOutputForwarder);
    fn register_terminal_frames(&self, session_id: &str, forwarder: RuntimeTerminalFrameForwarder) {
        self.register_terminal_output(session_id, Box::new(move |bytes| {
            forwarder(RuntimeTerminalOutput { bytes, replay: false, baseline: None, recovery_ack: None });
        }));
    }
    fn register_terminal_recovery(&self, session_id: &str, forwarder: RuntimeTerminalFrameForwarder) {
        self.register_terminal_frames(session_id, forwarder);
    }
    fn unregister_terminal_output(&self, session_id: &str);
    // One registration belongs to one connection and shared model, not a
    // project tab. Only that registration can release its output or viewport.
    fn bind_terminal_stream(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
    ) -> Option<u64> {
        self.register_terminal_recovery(session_id, forwarder);
        None
    }
    fn bind_initial_stream(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
    ) -> Option<u64> {
        self.bind_terminal_stream(session_id, forwarder)
    }
    fn unbind_terminal_stream(&self, session_id: &str, _token: u64) {
        self.unregister_terminal_output(session_id);
    }
    fn release_stream_viewport(&self, _session_id: &str, _token: u64) {}
    fn register_terminal_events(
        &self,
        _session_id: &str,
        _forwarder: RuntimeTerminalEventForwarder,
    ) {
    }
    fn unregister_terminal_events(&self, _session_id: &str) {}
}

impl RuntimeTerminalController for crate::remote::RemoteController {
    fn open_terminal(&self, config: &TerminalPtyConfig) -> Result<String, String> {
        crate::remote::RemoteController::open_terminal(self, config)
    }

    fn list_terminals(&self) -> Result<Value, String> {
        crate::remote::RemoteController::list_terminals(self)
    }

    fn terminal_input(&self, session_id: &str, bytes: &[u8]) -> bool {
        crate::remote::RemoteController::terminal_input(
            self,
            session_id,
            &String::from_utf8_lossy(bytes),
        )
    }

    fn terminal_resize(&self, session_id: &str, cols: u16, rows: u16) -> bool {
        crate::remote::RemoteController::terminal_resize(self, session_id, cols, rows)
    }

    fn close_terminal(&self, session_id: &str) -> Result<(), String> {
        crate::remote::RemoteController::close_terminal(self, session_id).map(|_| ())
    }

    fn close_terminal_fire(&self, session_id: &str) -> bool {
        crate::remote::RemoteController::close_terminal_fire(self, session_id)
    }

    fn register_terminal_output(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalOutputForwarder,
    ) {
        crate::remote::RemoteController::register_terminal_output(self, session_id, forwarder);
    }

    fn unregister_terminal_output(&self, session_id: &str) {
        crate::remote::RemoteController::unregister_terminal_output(self, session_id);
    }

    fn bind_terminal_stream(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
    ) -> Option<u64> {
        Some(self.bind_shared_stream(session_id, forwarder))
    }
    fn bind_initial_stream(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
    ) -> Option<u64> {
        Some(self.bind_stream(session_id, forwarder, true))
    }
    fn unbind_terminal_stream(&self, session_id: &str, token: u64) {
        self.release_shared_stream(session_id, token, true);
    }
    fn release_stream_viewport(&self, session_id: &str, token: u64) {
        self.release_shared_stream(session_id, token, false);
    }
    fn register_terminal_frames(&self, session_id: &str, forwarder: RuntimeTerminalFrameForwarder) {
        crate::remote::RemoteController::register_terminal_frames(self, session_id, forwarder);
    }
    fn register_terminal_recovery(&self, session_id: &str, forwarder: RuntimeTerminalFrameForwarder) {
        crate::remote::RemoteController::register_terminal_recovery(self, session_id, forwarder);
    }

}
