use super::*;
use crate::ai_runtime::{TerminalStatusEvent, TerminalStatusState};

pub(super) fn attach_ai_runtime_terminal_output_watcher(
    session: &TerminalPtySession,
    ai_runtime: Arc<AIRuntimeBridge>,
) {
    let binding = session.ai_runtime_binding();
    let mut watcher = AIRuntimeTerminalOutputWatcher::new(binding, ai_runtime);
    let writer = Arc::clone(&session.stdin_writer);
    watcher.program_status_responder = Some(Arc::new(move |bytes| {
        let mut writer = writer.lock();
        let _ = writer.write_all(bytes);
        let _ = writer.flush();
    }));
    let watcher = Arc::new(parking_lot::Mutex::new(watcher));
    session.subscribe_events(Arc::new(move |event| {
        watcher.lock().handle_terminal_event(&event);
        true
    }));
}

pub(super) struct AIRuntimeTerminalOutputWatcher {
    binding: AIRuntimeTerminalBinding,
    ai_runtime: Arc<AIRuntimeBridge>,
    parser: TerminalOscParser,
    last_activity_at: f64,
    last_screen_signal_at: f64,
    // Titles repeat every spinner frame; only signal TRANSITIONS become status.
    last_title_signal: Option<TerminalTitleAgentSignal>,
    pub(super) program_status_responder: Option<TerminalPtyResponder>,
    // Explicit program lifecycle is authoritative over older visual hints.
    has_program_status: bool,
}

/// Throttle output heartbeats so a chatty turn does not lock the state store on
/// every byte while still keeping AI runtime session liveness current.
const OUTPUT_ACTIVITY_THROTTLE_SECONDS: f64 = 1.0;
const SCREEN_SIGNAL_THROTTLE_SECONDS: f64 = 0.25;

impl AIRuntimeTerminalOutputWatcher {
    pub(super) fn new(binding: AIRuntimeTerminalBinding, ai_runtime: Arc<AIRuntimeBridge>) -> Self {
        Self {
            binding,
            ai_runtime,
            parser: TerminalOscParser::default(),
            last_activity_at: 0.0,
            last_screen_signal_at: 0.0,
            last_title_signal: None,
            program_status_responder: None,
            has_program_status: false,
        }
    }

    pub(super) fn handle_terminal_event(&mut self, event: &TerminalEvent) {
        let (session_id, bytes) = match event {
            TerminalEvent::Output {
                session_id, bytes, ..
            } => (session_id, bytes),
            TerminalEvent::Exit { session_id, .. } => {
                if session_id == &self.binding.terminal_id {
                    self.clear_terminal_status(
                        crate::ai_runtime::terminal_status::TERMINAL_LIFECYCLE_SOURCE,
                    );
                }
                return;
            }
            _ => return,
        };
        if session_id != &self.binding.terminal_id {
            return;
        }
        let now = now_seconds();
        if now - self.last_activity_at >= OUTPUT_ACTIVITY_THROTTLE_SECONDS {
            self.last_activity_at = now;
            // Keeps an in-flight AI turn alive; it never fabricates terminal
            // status, which is driven by OSC events below.
            self.ai_runtime
                .note_output_activity(&self.binding.terminal_id, now);
        }
        if now - self.last_screen_signal_at >= SCREEN_SIGNAL_THROTTLE_SECONDS {
            self.last_screen_signal_at = now;
            self.ai_runtime
                .refresh_screen_signal(&self.binding.terminal_id);
        }
        for progress in self.parser.push(bytes) {
            match progress {
                TerminalOscEvent::ProgramStatusQuery => {
                    if let Some(respond) = &self.program_status_responder {
                        respond(PROGRAM_STATUS_REPLY);
                    }
                }
                TerminalOscEvent::ProgramStatus(status) => {
                    self.has_program_status = status != TerminalProgramStatus::Clear;
                    self.last_title_signal = None;
                    let state = match status {
                        TerminalProgramStatus::Idle | TerminalProgramStatus::Clear => {
                            TerminalStatusState::Idle
                        }
                        TerminalProgramStatus::Working => TerminalStatusState::Working,
                        TerminalProgramStatus::Blocked => TerminalStatusState::Waiting,
                        TerminalProgramStatus::Done => TerminalStatusState::Completed,
                        TerminalProgramStatus::Error => TerminalStatusState::Error,
                    };
                    self.submit_terminal_status(
                        state,
                        crate::ai_runtime::terminal_status::TERMINAL_PROGRAM_STATUS_OSC_SOURCE,
                    );
                }
                TerminalOscEvent::Progress(_)
                | TerminalOscEvent::Notification(_)
                | TerminalOscEvent::Title(_)
                    if self.has_program_status => {}
                TerminalOscEvent::Progress(state) => self.submit_terminal_status(
                    terminal_status_state_for_progress(state),
                    crate::ai_runtime::terminal_status::TERMINAL_PROGRESS_OSC_SOURCE,
                ),
                TerminalOscEvent::Notification(TerminalNotificationKind::ApprovalRequested)
                | TerminalOscEvent::Notification(TerminalNotificationKind::PlanModePrompt) => {
                    self.submit_terminal_status(
                        TerminalStatusState::Waiting,
                        crate::ai_runtime::terminal_status::TERMINAL_NOTIFICATION_OSC_SOURCE,
                    );
                }
                TerminalOscEvent::Command(TerminalCommandOscState::Started) => self
                    .submit_terminal_status(
                        TerminalStatusState::Working,
                        crate::ai_runtime::terminal_status::TERMINAL_COMMAND_OSC_SOURCE,
                    ),
                TerminalOscEvent::Command(
                    TerminalCommandOscState::Prompt | TerminalCommandOscState::Finished,
                ) => self.clear_terminal_status(
                    crate::ai_runtime::terminal_status::TERMINAL_COMMAND_OSC_SOURCE,
                ),
                TerminalOscEvent::Title(signal) => self.handle_title_signal(signal),
            }
        }
    }

    // codex paints turn state into its OSC 0 title (braille spinner while
    // responding, "Action Required" while blocked); transitions map onto the
    // status channel. A plain title only withdraws the visible hint. The
    // runtime lifecycle, rather than the title, confirms completion.
    fn handle_title_signal(&mut self, signal: TerminalTitleAgentSignal) {
        let previous = self.last_title_signal.replace(signal);
        if previous == Some(signal) {
            return;
        }
        let state = match signal {
            TerminalTitleAgentSignal::Working => TerminalStatusState::Working,
            TerminalTitleAgentSignal::Waiting => TerminalStatusState::Waiting,
            TerminalTitleAgentSignal::Plain => match previous {
                Some(TerminalTitleAgentSignal::Working | TerminalTitleAgentSignal::Waiting) => {
                    TerminalStatusState::Idle
                }
                _ => return,
            },
        };
        self.submit_terminal_status(
            state,
            crate::ai_runtime::terminal_status::TERMINAL_TITLE_OSC_SOURCE,
        );
    }

    fn clear_terminal_status(&mut self, source: &str) {
        self.last_title_signal = None;
        self.has_program_status = false;
        self.submit_terminal_status(TerminalStatusState::Idle, source);
    }

    fn submit_terminal_status(&self, state: TerminalStatusState, source: &str) {
        let status = TerminalStatusEvent {
            terminal_id: self.binding.terminal_id.clone(),
            terminal_instance_id: self.binding.terminal_instance_id.clone(),
            project_id: self
                .binding
                .root_project_id
                .clone()
                .or_else(|| Some(self.binding.project_id.clone())),
            worktree_id: self.binding.worktree_id.clone(),
            state,
            updated_at: now_seconds(),
            source: source.to_string(),
        };
        if let Err(error) = self.ai_runtime.submit_terminal_status(status) {
            crate::ai_runtime::runtime_log_line(
                "terminal-ai-runtime",
                &format!(
                    "submit terminal status failed terminal={} source={} error={}",
                    self.binding.terminal_id, source, error
                ),
            );
        }
    }
}

fn terminal_status_state_for_progress(state: TerminalProgressOscState) -> TerminalStatusState {
    match state {
        TerminalProgressOscState::Completed => TerminalStatusState::Completed,
        TerminalProgressOscState::Working => TerminalStatusState::Working,
        TerminalProgressOscState::Error => TerminalStatusState::Error,
        TerminalProgressOscState::Warning => TerminalStatusState::Warning,
    }
}
