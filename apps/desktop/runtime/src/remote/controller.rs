//! Desktop-as-controller runtime: dial OUT to a remote host (another desktop's
//! `RemoteHostRuntime` or a headless agent) and drive its domains over Iroh.
//! This is the inverse of `RemoteHostRuntime`.
//!
//! Replies are correlated by top-level `requestId`; reply-type matching remains
//! only for older hosts that omit it. The request path is synchronous (send,
//! then block on a channel that the transport callback feeds) so it composes
//! with the synchronous `RuntimeService` domain methods that route through it.

use base64::Engine;
use codux_protocol::{
    REMOTE_AI_SESSION, REMOTE_AI_SESSION_RESULT, REMOTE_AI_STATE, REMOTE_AI_STATS, REMOTE_ERROR,
    REMOTE_FILE_BLOB, REMOTE_FILE_BYTES_WRITTEN, REMOTE_FILE_COPIED, REMOTE_FILE_COPY,
    REMOTE_FILE_CREATE_DIRECTORY, REMOTE_FILE_DELETE, REMOTE_FILE_DELETED,
    REMOTE_FILE_DIRECTORY_CREATED, REMOTE_FILE_LIST, REMOTE_FILE_MOVE, REMOTE_FILE_MOVED,
    REMOTE_FILE_READ, REMOTE_FILE_READ_BLOB, REMOTE_FILE_RENAME, REMOTE_FILE_RENAMED,
    REMOTE_FILE_WRITE, REMOTE_FILE_WRITE_BLOB, REMOTE_FILE_WRITTEN, REMOTE_GIT_INVOKE,
    REMOTE_GIT_READ, REMOTE_GIT_STATUS, REMOTE_HOST_INFO, REMOTE_HOST_METRICS,
    REMOTE_MEMORY_EXTRACT, REMOTE_MEMORY_READ, REMOTE_MEMORY_RESULT, REMOTE_PAIRING_CONFIRMED,
    REMOTE_PAIRING_REJECTED, REMOTE_PAIRING_REQUEST, REMOTE_PROJECT_LIST, REMOTE_TERMINAL_BUFFER,
    REMOTE_TERMINAL_BUFFER_MAX_CHARS, REMOTE_TERMINAL_CLOSE, REMOTE_TERMINAL_CLOSED,
    REMOTE_TERMINAL_CREATE, REMOTE_TERMINAL_CREATED, REMOTE_TERMINAL_INPUT, REMOTE_TERMINAL_LIST,
    REMOTE_TERMINAL_OUTPUT, REMOTE_TERMINAL_STATUS, REMOTE_TERMINAL_VIEWPORT_RESIZE,
    REMOTE_TRANSPORT_IROH, REMOTE_WORKTREE_CREATE, REMOTE_WORKTREE_LIST, REMOTE_WORKTREE_MERGE,
    REMOTE_WORKTREE_REMOVE, REMOTE_WORKTREE_UPDATED, RemoteHostMetrics,
};
use codux_remote_transport::{
    RemoteControllerTransportConfig, RemoteTransport, RemoteTransportCandidate,
    RemoteTransportStateHandler, WebTunnelIoStream, WebTunnelTcpConnectRequest,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::controller_store::{SavedRemoteHost, SavedRemoteTransport};
use super::transport_factory::RemoteTransportFactory;
use crate::runtime_terminal::{RuntimeTerminalBaseline, RuntimeTerminalFrameForwarder, RuntimeTerminalOutput, RuntimeTerminalRecoveryAck};

pub(super) const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const CONTROLLER_EVENT_LIMIT: usize = 1024;
/// Memory reads run inside the project-switch load on the single blocking
/// worker. A host that doesn't implement memory (e.g. a desktop host) never
/// replies, so the default 20s wait would freeze that worker — starving every
/// other project's terminal load. Bound it tightly: memory is non-critical for
/// a switch, fall back to local/empty fast.
const MEMORY_READ_TIMEOUT: Duration = Duration::from_secs(3);
pub const PAIRING_REJECTED_MESSAGE: &str =
    "The host rejected this link. It may have expired, been revoked or already been used. Ask the host to share a new link.";
const PAIRING_TIMEOUT: Duration = Duration::from_secs(90);

/// Everything needed to dial a remote host — produced from a pairing ticket.
#[derive(Clone, Debug)]
pub struct RemoteControllerTarget {
    pub host_id: String,
    pub device_id: String,
    pub device_token: String,
    pub relay_url: String,
    pub node_id: String,
    pub ticket: String,
    pub relay_authentication: String,
}

/// A pairing ticket pasted by the user: the host emits a `codux://pair?payload=`
/// URL whose base64url payload is `{code, secret, pairingId, transports[]}`.
/// Each iroh transport carries either a full `ticket`, or a `node_id` +
/// `relay_url` pair (the slim QR form) — either is enough to dial.
#[derive(Clone, Debug)]
pub struct PairingTicket {
    pub code: String,
    pub secret: String,
    pub pairing_id: String,
    pub transports: Vec<TicketTransport>,
}

#[derive(Clone, Debug)]
pub struct TicketTransport {
    pub kind: String,
    pub ticket: String,
    pub node_id: String,
    pub relay_url: String,
    pub relay_authentication: String,
}

impl TicketTransport {
    /// Whether this transport carries enough to dial: a full ticket, or a node
    /// id + relay url pair (the slim QR form).
    fn is_dialable_iroh(&self) -> bool {
        self.kind == REMOTE_TRANSPORT_IROH
            && (!self.ticket.is_empty() || (!self.node_id.is_empty() && !self.relay_url.is_empty()))
    }
}

/// A directory listing on a remote host, parsed from the `file.list` payload so
/// the UI never has to touch the wire JSON.
#[derive(Clone, Debug, Default)]
pub struct RemoteDirectoryListing {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<RemoteDirectoryEntry>,
}

#[derive(Clone, Debug, Default)]
pub struct RemoteDirectoryEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

/// Parse a pasted `codux://pair?payload=<base64url>` ticket (or a bare base64url
/// payload) into its fields.
pub fn parse_pairing_ticket(input: &str) -> Result<PairingTicket, String> {
    let trimmed = input.trim();
    let encoded = if let Some(rest) = trimmed.strip_prefix("codux://pair") {
        url::Url::parse(&format!("codux://pair{rest}"))
            .map_err(|error| error.to_string())?
            .query_pairs()
            .find(|(key, _)| key == "payload")
            .map(|(_, value)| value.into_owned())
            .ok_or_else(|| "Pairing ticket is missing its payload.".to_string())?
    } else {
        trimmed.to_string()
    };
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(encoded.as_bytes())
        .map_err(|error| format!("Pairing ticket is not valid base64url: {error}"))?;
    let payload: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Pairing ticket is not valid: {error}"))?;

    let field = |key: &str| {
        payload
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let transports = payload
        .get("transports")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| TicketTransport {
                    kind: item
                        .get("kind")
                        .and_then(Value::as_str)
                        .unwrap_or(REMOTE_TRANSPORT_IROH)
                        .to_string(),
                    ticket: item
                        .get("ticket")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    node_id: item
                        .get("nodeId")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    relay_url: item
                        .get("relayUrl")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    relay_authentication: item
                        .get("relayAuthentication")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let ticket = PairingTicket {
        code: field("code"),
        secret: field("secret"),
        pairing_id: field("pairingId"),
        transports,
    };
    if ticket.code.is_empty() || ticket.secret.is_empty() || ticket.pairing_id.is_empty() {
        return Err("Pairing ticket is missing its code, secret, or pairing id.".to_string());
    }
    if !ticket
        .transports
        .iter()
        .any(TicketTransport::is_dialable_iroh)
    {
        return Err("Pairing ticket has no usable iroh transport.".to_string());
    }
    Ok(ticket)
}

pub(super) fn new_device_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

struct Waiter {
    require_id: bool,
    request_id: String,
    expect: String,
    tx: Sender<Result<Value, String>>,
}

type TerminalSink = Box<dyn Fn(Value) + Send + Sync>;
type TerminalOutputForwarder = Box<dyn Fn(Vec<u8>) + Send + Sync>;

struct MachineListener {
    sender: flume::Sender<(String, Value)>,
    resources: std::collections::HashSet<(String, Option<String>)>,
}

impl MachineListener {
    fn new(sender: flume::Sender<(String, Value)>) -> Self {
        Self {
            sender,
            resources: Default::default(),
        }
    }
}

struct PendingResponse {
    id: String,
    receiver: mpsc::Receiver<Result<Value, String>>,
}

#[derive(Default)]
struct ControllerInner {
    waiters: Mutex<Vec<Waiter>>,
    // Independent listeners keep machine windows from draining events owned by
    // hosted projects, pairing dialogs or another window.
    machine_listeners: Mutex<HashMap<u64, MachineListener>>,
    events: Mutex<VecDeque<(String, Value)>>,
    // Raw full-envelope sink (used by tests that drive a RemoteOutputRouter).
    terminal_sink: Mutex<Option<TerminalSink>>,
    // Per-session byte forwarders for terminal.output — the desktop terminal UI
    // registers one per remote session and the model parses the bytes itself.
    terminal_outputs: Mutex<HashMap<String, RuntimeTerminalFrameForwarder>>,
    shared_streams: Mutex<HashMap<String, u64>>,
    terminal_recoveries: Mutex<HashMap<String, TerminalRecovery>>,
}

// A tail snapshot has an atomic raw character watermark, whereas its ANSI
// replay stream may be compact. Only live data is trimmed using the watermark.
struct TerminalRecovery {
    generation: String,
    wake: Arc<tokio::sync::Notify>,
    ack: Option<Arc<RuntimeTerminalRecoveryAck>>,
    request_id: Option<String>,
    assembler: codux_terminal_core::TerminalBufferAssembler,
    held: BTreeMap<u64, Value>,
    end: Option<usize>,
    sequence: u64,
    failed: bool,
    committed: bool,
    fresh_screen: bool,
    #[cfg(feature = "smoke-loopback")]
    commits: u64,
    history_proof: Option<codux_protocol::TerminalHistoryProof>,
    snapshot_id: Option<String>,
    chunks: BTreeMap<u64, Value>,
    chunk_chars: usize,
}

impl TerminalRecovery {
    fn new(request_id: &str) -> Self {
        Self {
            generation: request_id.to_owned(),
            wake: Arc::new(tokio::sync::Notify::new()),
            ack: None,
            request_id: Some(request_id.to_owned()),
            assembler: codux_terminal_core::TerminalBufferAssembler::new(REMOTE_TERMINAL_BUFFER_MAX_CHARS),
            held: BTreeMap::new(),
            end: None,
            sequence: 0,
            failed: false,
            committed: false,
            fresh_screen: false,
            #[cfg(feature = "smoke-loopback")]
            commits: 0,
            history_proof: None,
            snapshot_id: None,
            chunks: BTreeMap::new(),
            chunk_chars: 0,
        }
    }

    fn fail(&mut self, message: &str, forward: &RuntimeTerminalFrameForwarder) {
        if let Some(ack) = self.ack.take() { ack.cancel(); }
        self.request_id = None;
        self.failed = true;
        self.held.clear();
        self.assembler.reset();
        self.chunks.clear();
        self.wake.notify_one();
        forward(RuntimeTerminalOutput {
            bytes: Vec::new(), replay: true, baseline: Some(Err(message.to_owned())), recovery_ack: None,
        });
    }

    fn live(&mut self, payload: Value, forward: &RuntimeTerminalFrameForwarder) {
        if payload["data"].as_str().unwrap_or_default().is_empty() { return; }
        if self.request_id.is_some() {
            let Some(sequence) = payload["outputSeq"].as_u64() else {
                self.fail("Hosted recovery live frame lacks sequence", forward);
                return;
            };
            if self.held.get(&sequence).is_some_and(|old| old != &payload) {
                self.fail("Hosted recovery conflicting live sequence", forward);
            } else if self.held.len() >= 512 && !self.held.contains_key(&sequence) {
                self.fail("Hosted recovery live queue exceeded its limit", forward);
            } else {
                self.held.entry(sequence).or_insert(payload);
            }
            return;
        }
        match self.trim_live(&payload) {
            Ok(Some(frame)) => forward(frame),
            Ok(None) => {},
            Err(error) => self.fail(error, forward),
        }
    }

    fn trim_live(&mut self, payload: &Value) -> Result<Option<RuntimeTerminalOutput>, &'static str> {
        Self::trim_live_interval(&mut self.end, &mut self.sequence, payload)
    }

    fn trim_live_interval(
        previous_end: &mut Option<usize>, previous_sequence: &mut u64, payload: &Value,
    ) -> Result<Option<RuntimeTerminalOutput>, &'static str> {
        let data = payload["data"].as_str().unwrap_or_default();
        if data.is_empty() { return Ok(None); }
        let (Some(sequence), Some(end)) = (payload["outputSeq"].as_u64(), payload["bufferEnd"].as_u64().and_then(|n| usize::try_from(n).ok())) else {
            return Err("Hosted recovery live frame lacks watermark or sequence");
        };
        let Some(previous) = *previous_end else { return Ok(None); };
        if end <= previous { return Ok(None); }
        if sequence <= *previous_sequence {
            return Err("Hosted recovery live watermark advanced with an expired sequence");
        }
        let chars = data.chars().count();
        let Some(start) = end.checked_sub(chars) else {
            return Err("Hosted recovery invalid live interval");
        };
        if start > previous {
            return Err("Hosted recovery live interval has a gap");
        }
        let covered = previous.saturating_sub(start).min(chars);
        let index = data.char_indices().nth(covered).map(|(i, _)| i).unwrap_or(data.len());
        *previous_end = Some(end);
        *previous_sequence = sequence;
        Ok(Some(RuntimeTerminalOutput { bytes: data.as_bytes()[index..].to_vec(), replay: false, baseline: None, recovery_ack: None }))
    }

    fn accept(&mut self, session_id: &str, payload: Value, forward: &RuntimeTerminalFrameForwarder) {
        self.poll_ack(forward);
        if self.failed { return; }
        if payload["buffer"].as_bool() != Some(true) {
            self.live(payload, forward);
            return;
        }
        if self.ack.is_some() { return; }
        let Some(request_id) = self.request_id.as_deref() else { return; };
        if payload["requestId"].as_str() != Some(request_id) || payload["tail"].as_bool() != Some(true) {
            return;
        }
        if payload["baselineFailed"].as_bool() == Some(true) {
            self.fail(payload["baselineError"].as_str().unwrap_or("Host rejected terminal history recovery"), forward);
            return;
        }
        let proof =
            match codux_protocol::validate_paired_history_proof(session_id, request_id, &payload) {
                Ok(proof) => proof,
                Err(message) => {
                    self.fail(message, forward);
                    return;
                }
            };
        if proof.history_scope == codux_protocol::TerminalHistoryScope::Screen && !self.fresh_screen
        {
            // This viewer keeps its retained history and cannot merge a
            // screen-only baseline with it, so it stays a reported failure.
            #[cfg(feature = "smoke-loopback")]
            if std::env::var_os("CODUX_T36_HOSTED_ROOT").is_some()
                && std::env::var_os("CODUX_T36_RETENTION").is_some()
            {
                println!(
                    "retention refusal generation={} scope=screen",
                    self.generation
                );
            }
            self.fail("Hosted recovery received a screen-only baseline; this viewer requires proven history", forward);
            return;
        }
        let snapshot_id = payload["snapshotId"].as_str().map(str::to_owned);
        if self.history_proof.as_ref().is_some_and(|previous| previous != &proof || self.snapshot_id != snapshot_id) {
            self.fail("Hosted recovery mixed baseline proofs", forward);
            return;
        }
        self.history_proof = Some(proof.clone());
        self.snapshot_id = snapshot_id;
        if payload["chunked"].as_bool() == Some(true) {
            let (Some(index), Some(count), Some(offset)) = (
                payload["chunkIndex"].as_u64(), payload["chunkCount"].as_u64(), payload["offset"].as_u64()
            ) else { self.fail("Hosted recovery invalid chunk metadata", forward); return; };
            if self.snapshot_id.as_deref().is_none_or(str::is_empty)
                || count == 0 || count > 512 || index >= count
                || offset > proof.buffer_length as u64
                || self.chunks.values().next().is_some_and(|old| old["chunkCount"] != payload["chunkCount"])
                || self.chunks.get(&index).is_some_and(|old| old != &payload)
            {
                self.fail("Hosted recovery conflicting chunk metadata", forward);
                return;
            }
            if index != 0 && (payload.get("screenData").is_some() || payload.get("screenWrappedRows").is_some()) {
                self.fail("Hosted recovery keyframe belongs to first chunk", forward);
                return;
            }
            if !self.chunks.contains_key(&index) {
                self.chunk_chars = self.chunk_chars.saturating_add(payload["data"].as_str().unwrap_or_default().chars().count());
                if self.chunk_chars > proof.buffer_length {
                    self.fail("Hosted recovery chunks exceed proven window", forward);
                    return;
                }
                self.chunks.insert(index, payload.clone());
            }
        } else if !self.chunks.is_empty() || payload["offset"].as_u64() != Some(0) {
            self.fail("Hosted recovery invalid baseline offset", forward);
            return;
        }
        let Some(payload) = self.assembler.accept(session_id, payload).payload else { return; };
        let mut offset = 0;
        for chunk in self.chunks.values() {
            if chunk["offset"].as_u64() != Some(offset) {
                self.fail("Hosted recovery non-contiguous chunks", forward);
                return;
            }
            offset += chunk["data"].as_str().unwrap_or_default().chars().count() as u64;
        }
        self.chunks.clear();
        if payload["data"].as_str().map(|data| data.chars().count()) != Some(proof.buffer_length) {
            self.fail("Hosted recovery incomplete compact export", forward);
            return;
        }
        let (Some(end), Some(sequence), Some(screen_data)) = (
            payload["bufferEnd"].as_u64().and_then(|n| usize::try_from(n).ok()),
            payload["outputSeq"].as_u64(),
            payload["screenData"].as_str(),
        ) else {
            self.fail("Hosted recovery baseline lacks authority metadata", forward);
            return;
        };
        let mut held_end = Some(end);
        let mut held_sequence = sequence;
        if let Some(error) = self.held.values().find_map(|live| {
            Self::trim_live_interval(&mut held_end, &mut held_sequence, live).err()
        }) {
            self.fail(error, forward);
            return;
        }
        let wrapped_rows = payload["screenWrappedRows"].as_array().map(|rows| rows.iter().filter_map(Value::as_bool).collect()).unwrap_or_default();
        let ack = Arc::new(RuntimeTerminalRecoveryAck::default());
        self.ack = Some(ack.clone());
        self.end = Some(end);
        self.sequence = sequence;
        forward(RuntimeTerminalOutput {
            bytes: payload["data"].as_str().unwrap_or_default().as_bytes().to_vec(),
            replay: true,
            baseline: Some(Ok(RuntimeTerminalBaseline {
                history_proof: Some(proof),
                screen_data: screen_data.to_owned(),
                wrapped_rows,
                buffer_end: end,
                has_previous: payload["hasPrevious"].as_bool().unwrap_or(false),
            })),
            recovery_ack: Some(ack),
        });
    }

    fn poll_ack(&mut self, forward: &RuntimeTerminalFrameForwarder) {
        let Some(result) = self.ack.as_ref().and_then(|ack| ack.result()) else { return; };
        #[cfg(feature = "smoke-loopback")]
        if std::env::var_os("CODUX_T36_HOSTED_ROOT").is_some() && std::env::var_os("CODUX_T36_RETENTION").is_some() {
            println!("retention ack generation={} result={result:?}", self.generation);
        }
        self.ack = None;
        if let Err(error) = result {
            self.fail(&error, forward);
            return;
        }
        self.request_id = None;
        // Validate the whole held batch before exposing any of its live bytes.
        let mut frames = Vec::new();
        for (_, live) in std::mem::take(&mut self.held) {
            match self.trim_live(&live) {
                Ok(Some(frame)) => frames.push(frame),
                Ok(None) => {},
                Err(error) => {
                    self.fail(error, forward);
                    return;
                }
            }
        }
        self.committed = true;
        self.fresh_screen = false;
        #[cfg(feature = "smoke-loopback")]
        {
            self.commits += 1;
        }
        for frame in frames {
            forward(frame);
        }
    }
}

impl Drop for TerminalRecovery {
    fn drop(&mut self) {
        if let Some(ack) = self.ack.take() { ack.cancel(); }
        self.wake.notify_one();
    }
}

impl ControllerInner {
    #[cfg(test)]
    fn begin_terminal_recovery(&self, session_id: &str, request_id: &str) {
        self.terminal_recoveries.lock().unwrap().insert(session_id.to_owned(), TerminalRecovery::new(request_id));
    }

    /// Route one inbound envelope by request id. Replies from older hosts that
    /// omit it fall back to reply-type matching.
    fn route(&self, data: &[u8]) {
        let Ok(envelope) = serde_json::from_slice::<Value>(data) else {
            return;
        };
        let kind = envelope
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let payload = envelope.get("payload").cloned().unwrap_or(Value::Null);
        let request_id = envelope.get("requestId").and_then(Value::as_str);
        // Terminal output never goes through the waiter/event path. A raw sink
        // (tests) gets the full envelope; otherwise demux by sessionId to the
        // per-session byte forwarder (the desktop terminal UI).
        if kind == REMOTE_TERMINAL_OUTPUT {
            if let Ok(sink) = self.terminal_sink.lock()
                && let Some(sink) = sink.as_ref()
            {
                sink(envelope);
                return;
            }
            let session_id = envelope.get("sessionId").and_then(Value::as_str);
            let data = payload.get("data").and_then(Value::as_str).unwrap_or("");
            #[cfg(feature = "smoke-loopback")]
            if session_id == Some("t36-hosted-session")
                && let Some(root) = std::env::var_os("CODUX_T36_HOSTED_ROOT")
            {
                use std::io::Write;
                let path = std::path::PathBuf::from(root).join("reattach-wire.jsonl");
                let mut out = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                writeln!(out, "{}", payload).unwrap();
            }
            // Independent resize keyframes are not replay streams. Only an
            // explicitly correlated baseline transaction may replace the grid.
            if let Some(session_id) = session_id
                && let Ok(forwarders) = self.terminal_outputs.lock()
                && let Some(forwarder) = forwarders.get(session_id)
                && let Ok(mut recoveries) = self.terminal_recoveries.lock()
                && let Some(recovery) = recoveries.get_mut(session_id)
            {
                recovery.accept(session_id, payload, forwarder);
                return;
            }
            let is_buffer = payload
                .get("buffer")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut delivered = false;
            if let Some(session_id) = session_id {
                if !data.is_empty()
                    && let Ok(forwarders) = self.terminal_outputs.lock()
                    && let Some(forwarder) = forwarders.get(session_id)
                {
                    forwarder(RuntimeTerminalOutput {
                        bytes: data.as_bytes().to_vec(),
                        replay: is_buffer,
                        baseline: None,
                        recovery_ack: None,
                    });
                    delivered = true;
                }
                // Baseline chunks and dropped output are rare; live output with a
                // forwarder stays untraced.
                if is_buffer || (!delivered && !data.is_empty()) {
                    crate::runtime_trace::runtime_trace(
                        "remote-controller",
                        &format!(
                            "terminal_output buffer={is_buffer} delivered={delivered} bytes={} session={session_id}",
                            data.len()
                        ),
                    );
                }
            }
            return;
        }
        {
            let mut waiters = self.waiters.lock().unwrap();
            if kind == REMOTE_ERROR {
                let index = request_id
                    .and_then(|request_id| {
                        waiters
                            .iter()
                            .position(|waiter| waiter.request_id == request_id)
                    })
                    .or_else(|| {
                        if request_id.is_none() {
                            waiters.iter().position(|waiter| !waiter.require_id)
                        } else {
                            None
                        }
                    });
                if let Some(index) = index {
                    let waiter = waiters.remove(index);
                    let message = payload
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("remote host error")
                        .to_string();
                    let _ = waiter.tx.send(Err(message));
                    return;
                }
            } else if let Some(index) = waiters.iter().position(|waiter| {
                request_id.map_or_else(
                    || !waiter.require_id && waiter.expect == kind,
                    |request_id| waiter.request_id == request_id && waiter.expect == kind,
                )
            }) {
                let waiter = waiters.remove(index);
                let _ = waiter.tx.send(Ok(payload));
                return;
            }
        }
        // A late one-time credential must never enter generic event queues.
        if kind == codux_protocol::desktop::DESKTOP_OPENED {
            return;
        }
        if request_id.is_none()
            && matches!(
                kind.as_str(),
                REMOTE_PROJECT_LIST
                    | REMOTE_TERMINAL_LIST
                    | REMOTE_TERMINAL_STATUS
                    | REMOTE_WORKTREE_LIST
                    | REMOTE_WORKTREE_UPDATED
                    | REMOTE_AI_STATS
                    | "desktop.revoked"
                    | "trigger.changed"
                    | "workspace.stats.changed"
                    | codux_protocol::workspace::SESSIONS_CHANGED
                    | "workspace.profiles.changed"
                    | "workspace.activity.changed"
                    | "workspace.favorites.changed"
            )
        {
            let listeners = self.machine_listeners.lock().unwrap();
            for listener in listeners.values() {
                let _ = listener.sender.send((kind.clone(), payload.clone()));
            }
            if !listeners.is_empty()
                && matches!(
                    kind.as_str(),
                    REMOTE_PROJECT_LIST
                        | "desktop.revoked"
                        | "trigger.changed"
                        | "workspace.stats.changed"
                        | codux_protocol::workspace::SESSIONS_CHANGED
                        | "workspace.profiles.changed"
                        | "workspace.activity.changed"
                        | "workspace.favorites.changed"
                )
            {
                return;
            }
        }
        self.push_event(kind, payload);
    }

    fn push_event(&self, kind: String, payload: Value) {
        let Ok(mut events) = self.events.lock() else {
            return;
        };
        if events.len() >= CONTROLLER_EVENT_LIMIT {
            let removable = events
                .iter()
                .position(|(event_kind, _)| !is_pairing_event(event_kind));
            match removable {
                Some(index) => {
                    events.remove(index);
                }
                None if is_pairing_event(&kind) => {
                    events.pop_front();
                }
                None => return,
            }
        }
        events.push_back((kind, payload));
    }

    fn remove_waiter(&self, request_id: &str) {
        self.waiters
            .lock()
            .unwrap()
            .retain(|waiter| waiter.request_id != request_id);
    }
}

fn is_pairing_event(kind: &str) -> bool {
    matches!(kind, REMOTE_PAIRING_CONFIRMED | REMOTE_PAIRING_REJECTED)
}

fn required_remote_result(value: Value, operation: &str) -> Result<Value, String> {
    value
        .get("result")
        .cloned()
        .ok_or_else(|| format!("Remote {operation} reply is missing result."))
}

pub struct RemoteController {
    transport: Arc<dyn RemoteTransport>,
    device_id: String,
    inner: Arc<ControllerInner>,
    next_id: AtomicU64,
}

impl RemoteController {
    pub async fn connect(
        target: &RemoteControllerTarget,
        on_state: RemoteTransportStateHandler,
    ) -> Result<Self, String> {
        Self::connect_with_mode(target, on_state, false).await
    }

    #[cfg(feature = "smoke-loopback")]
    pub async fn connect_smoke_loopback(
        target: &RemoteControllerTarget,
        on_state: RemoteTransportStateHandler,
    ) -> Result<Self, String> {
        Self::connect_with_mode(target, on_state, true).await
    }

    async fn connect_with_mode(
        target: &RemoteControllerTarget,
        on_state: RemoteTransportStateHandler,
        smoke_loopback: bool,
    ) -> Result<Self, String> {
        let inner = Arc::new(ControllerInner::default());
        let config = RemoteControllerTransportConfig {
            relay_url: target.relay_url.clone(),
            host_id: target.host_id.clone(),
            device_id: target.device_id.clone(),
            device_token: target.device_token.clone(),
            transports: vec![RemoteTransportCandidate {
                kind: REMOTE_TRANSPORT_IROH.to_string(),
                url: String::new(),
                node_id: target.node_id.clone(),
                relay_url: target.relay_url.clone(),
                ticket: target.ticket.clone(),
                relay_authentication: target.relay_authentication.clone(),
            }],
        };
        let message_inner = Arc::clone(&inner);
        let handler: codux_remote_transport::RemoteTransportMessageHandler =
            Arc::new(move |_source: String, data: Vec<u8>| message_inner.route(&data));
        let transport = if smoke_loopback {
            #[cfg(feature = "smoke-loopback")]
            {
                codux_remote_transport::RemoteTransportFactory::connect_controller_smoke_loopback(
                    &config, handler, on_state, Some(Arc::new(|message| eprintln!("{message}"))),
                ).await?
            }
            #[cfg(not(feature = "smoke-loopback"))]
            return Err("Loopback fixture is not compiled.".into());
        } else {
            RemoteTransportFactory::connect_controller(&config, handler, on_state).await?
        };
        Ok(Self {
            transport,
            device_id: target.device_id.clone(),
            inner,
            next_id: AtomicU64::new(1),
        })
    }

    /// Reconnect to a previously paired host (no fresh handshake — the host
    /// caches our `device_id`). Uses the saved iroh `node_id` + `relay_url`,
    /// since the original pairing ticket is single-use.
    pub async fn connect_saved(
        host: &SavedRemoteHost,
        on_state: RemoteTransportStateHandler,
    ) -> Result<Self, String> {
        let iroh = host
            .transports
            .iter()
            .find(|transport| transport.kind == REMOTE_TRANSPORT_IROH)
            .ok_or_else(|| "Saved host has no iroh transport.".to_string())?;
        Self::connect(
            &RemoteControllerTarget {
                host_id: host.host_id.clone(),
                device_id: host.device_id.clone(),
                device_token: host.device_token.clone(),
                relay_url: iroh.relay_url.clone(),
                node_id: iroh.node_id.clone(),
                ticket: String::new(),
                relay_authentication: iroh.relay_authentication.clone(),
            },
            on_state,
        )
        .await
    }

    /// Drive the pairing handshake against a host that has an active pairing:
    /// connect unpaired (self-minted device id, empty token, ticket-only iroh
    /// candidate), send `pairing.request`, and wait for the host to confirm.
    /// On success returns the live controller plus the persistable host record.
    pub async fn pair(
        ticket: &PairingTicket,
        device_name: &str,
        device_id: String,
        on_state: RemoteTransportStateHandler,
    ) -> Result<(Self, SavedRemoteHost), String> {
        let iroh = ticket
            .transports
            .iter()
            .find(|transport| transport.is_dialable_iroh())
            .ok_or_else(|| "Pairing ticket has no usable iroh transport.".to_string())?;
        let controller = Self::connect(
            &RemoteControllerTarget {
                host_id: String::new(),
                device_id: device_id.clone(),
                device_token: String::new(),
                // Carry whichever the ticket provided — a full ticket, or a
                // node id + relay url pair (slim QR). `connect` hands all of them
                // to the transport candidate, which dials with the ticket if
                // present and otherwise from node id + relay url.
                relay_url: iroh.relay_url.clone(),
                node_id: iroh.node_id.clone(),
                ticket: iroh.ticket.clone(),
                relay_authentication: iroh.relay_authentication.clone(),
            },
            on_state,
        )
        .await?;

        controller
            .complete_pairing(ticket, device_name, std::env::consts::OS)
            .await
    }

    pub(crate) async fn complete_pairing(
        self,
        ticket: &PairingTicket,
        device_name: &str,
        platform: &str,
    ) -> Result<(Self, SavedRemoteHost), String> {
        let device_id = &self.device_id;
        let request = json!({
            "type": REMOTE_PAIRING_REQUEST,
            "deviceId": device_id,
            "payload": {
                "pairingId": ticket.pairing_id,
                "code": ticket.code,
                "secret": ticket.secret,
                "deviceName": device_name,
                "deviceId": device_id,
                "platform": platform,
            },
        });
        let bytes = serde_json::to_vec(&request).map_err(|error| error.to_string())?;
        if !self.transport.send(bytes, None) {
            self.shutdown().await;
            return Err("Failed to send the pairing request to the host.".to_string());
        }

        let deadline = Instant::now() + PAIRING_TIMEOUT;
        loop {
            for (kind, payload) in self.drain_events() {
                if kind == REMOTE_PAIRING_CONFIRMED {
                    let saved = saved_host_from_confirmed(device_id, &payload);
                    if !self
                        .transport
                        .set_device_credentials(&saved.device_id, &saved.device_token)
                    {
                        self.shutdown().await;
                        return Err("Failed to activate paired device credentials.".to_string());
                    }
                    return Ok((self, saved));
                }
                if kind == REMOTE_PAIRING_REJECTED {
                    self.shutdown().await;
                    return Err(PAIRING_REJECTED_MESSAGE.to_string());
                }
            }
            if Instant::now() >= deadline {
                self.shutdown().await;
                return Err("Timed out waiting for the host to confirm pairing.".to_string());
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    /// Send a request and block until a reply of type `expect` arrives (or the
    /// host returns an error, or the request times out).
    pub fn request(&self, expect: &str, kind: &str, payload: Value) -> Result<Value, String> {
        self.request_with_timeout(expect, kind, payload, DEFAULT_REQUEST_TIMEOUT)
    }

    pub fn request_with_timeout(
        &self,
        expect: &str,
        kind: &str,
        payload: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        self.request_inner(expect, kind, payload, timeout, false)
    }

    pub(crate) fn machine_request(
        &self,
        expect: &str,
        kind: &str,
        payload: Value,
    ) -> Result<Value, String> {
        self.request_inner(expect, kind, payload, DEFAULT_REQUEST_TIMEOUT, true)
    }

    fn request_inner(
        &self,
        expect: &str,
        kind: &str,
        payload: Value,
        timeout: Duration,
        require_id: bool,
    ) -> Result<Value, String> {
        let pending = self.start_request(expect, kind, payload, require_id)?;
        self.finish_request(pending, expect, timeout)
    }

    fn start_request(
        &self,
        expect: &str,
        kind: &str,
        payload: Value,
        require_id: bool,
    ) -> Result<PendingResponse, String> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let request_id = id.to_string();
        let (tx, rx) = mpsc::channel();
        self.inner.waiters.lock().unwrap().push(Waiter {
            require_id,
            request_id: request_id.clone(),
            expect: expect.to_string(),
            tx,
        });
        let envelope = self.envelope_with_request_id(kind, payload, Some(&request_id));
        let bytes = match serde_json::to_vec(&envelope) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.inner.remove_waiter(&request_id);
                return Err(error.to_string());
            }
        };
        if !self.transport.send(bytes, None) {
            self.inner.remove_waiter(&request_id);
            return Err(format!("failed to send {kind} to remote host"));
        }
        Ok(PendingResponse {
            id: request_id,
            receiver: rx,
        })
    }

    fn finish_request(
        &self,
        pending: PendingResponse,
        expect: &str,
        timeout: Duration,
    ) -> Result<Value, String> {
        match pending.receiver.recv_timeout(timeout) {
            Ok(result) => result,
            Err(_) => {
                self.inner.remove_waiter(&pending.id);
                Err(format!("timed out waiting for {expect} from remote host"))
            }
        }
    }

    /// Drain unsolicited messages (resource updates, terminal output, broadcasts).
    pub fn drain_events(&self) -> Vec<(String, Value)> {
        self.inner.events.lock().unwrap().drain(..).collect()
    }

    /// Drain unsolicited `ai.stats` payloads the host pushed (live runtime
    /// updates), leaving any other queued events in place. Returns them oldest
    /// first; callers apply the latest.
    pub fn drain_pushed_ai_stats(&self) -> Vec<Value> {
        let mut events = self.inner.events.lock().unwrap();
        let mut payloads = Vec::new();
        events.retain(|(kind, payload)| {
            if kind == REMOTE_AI_STATS {
                payloads.push(payload.clone());
                false
            } else {
                true
            }
        });
        payloads
    }

    /// Drain unsolicited `terminal.status` pushes (the host's live agent dots),
    /// leaving any other queued events in place.
    pub fn drain_pushed_terminal_status(&self) -> Vec<Value> {
        let mut events = self.inner.events.lock().unwrap();
        let mut payloads = Vec::new();
        events.retain(|(kind, payload)| {
            if kind == REMOTE_TERMINAL_STATUS {
                payloads.push(payload.clone());
                false
            } else {
                true
            }
        });
        payloads
    }

    /// Drain unsolicited hosted worktree/terminal-list resource updates while
    /// leaving every other controller event untouched.
    pub fn drain_hosted_workspace_updates(&self) -> Vec<(String, Value)> {
        let mut events = self.inner.events.lock().unwrap();
        let mut updates = Vec::new();
        events.retain(|(kind, payload)| {
            if matches!(
                kind.as_str(),
                REMOTE_WORKTREE_LIST | REMOTE_WORKTREE_UPDATED | REMOTE_TERMINAL_LIST
            ) {
                updates.push((kind.clone(), payload.clone()));
                false
            } else {
                true
            }
        });
        updates
    }

    pub async fn shutdown(&self) {
        self.transport.shutdown().await;
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn web_tunnel_tcp_connect(
        &self,
        request: WebTunnelTcpConnectRequest,
    ) -> Result<Box<dyn WebTunnelIoStream>, String> {
        crate::async_runtime::block_on(self.transport.web_tunnel_tcp_connect(request))
    }

    // ---- Typed domain helpers -----------------------------------------------

    pub fn host_info(&self) -> Result<Value, String> {
        self.request(REMOTE_HOST_INFO, REMOTE_HOST_INFO, json!({}))
    }

    pub fn host_metrics(&self) -> Result<RemoteHostMetrics, String> {
        let value = self.request(REMOTE_HOST_METRICS, REMOTE_HOST_METRICS, json!({}))?;
        serde_json::from_value(value).map_err(|error| error.to_string())
    }

    pub fn file_list(
        &self,
        path: Option<&str>,
        purpose: Option<&str>,
        show_hidden: bool,
    ) -> Result<Value, String> {
        let mut payload = json!({});
        if let Some(path) = path {
            payload["path"] = json!(path);
        }
        if let Some(purpose) = purpose {
            payload["purpose"] = json!(purpose);
        }
        // Only sent when true: older hosts ignore the field and keep their
        // dot-entry filtering, so the toggle degrades to "hidden" there.
        if show_hidden {
            payload["showHidden"] = json!(true);
        }
        self.request(REMOTE_FILE_LIST, REMOTE_FILE_LIST, payload)
    }

    /// List a remote directory and parse it into a typed listing.
    pub fn browse_directory(
        &self,
        path: Option<&str>,
        purpose: Option<&str>,
        show_hidden: bool,
    ) -> Result<RemoteDirectoryListing, String> {
        let value = self.file_list(path, purpose.or(Some("projectFiles")), show_hidden)?;
        Ok(RemoteDirectoryListing {
            path: value
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            parent: value
                .get("parent")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            entries: value
                .get("entries")
                .and_then(Value::as_array)
                .map(|entries| {
                    entries
                        .iter()
                        .map(|entry| RemoteDirectoryEntry {
                            name: entry
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            path: entry
                                .get("path")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            is_dir: entry
                                .get("isDirectory")
                                .and_then(Value::as_bool)
                                .unwrap_or(false),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    pub fn read_file(&self, path: &str) -> Result<Value, String> {
        self.request(REMOTE_FILE_READ, REMOTE_FILE_READ, json!({ "path": path }))
    }

    /// Read a file's bytes binary-safely: ask the host to publish them to its
    /// blob store, then fetch the blob over iroh-blobs (content-addressed, the
    /// same path the terminal upload uses). For cross-device file copy.
    pub fn read_file_bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        let reply = self.request(
            REMOTE_FILE_BLOB,
            REMOTE_FILE_READ_BLOB,
            json!({ "path": path }),
        )?;
        if let Some(error) = reply.get("error").and_then(Value::as_str) {
            return Err(error.to_string());
        }
        let ticket = reply
            .get("ticket")
            .and_then(Value::as_str)
            .ok_or_else(|| "host did not return a blob ticket".to_string())?
            .to_string();
        let transport = self.transport.clone();
        crate::async_runtime::block_on(async move { transport.fetch_blob(&ticket).await })
    }

    pub fn create_directory(&self, path: &str) -> Result<Value, String> {
        self.request(
            REMOTE_FILE_DIRECTORY_CREATED,
            REMOTE_FILE_CREATE_DIRECTORY,
            json!({ "path": path }),
        )
    }

    fn reply_path(value: Value) -> String {
        value
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    }

    /// Copy a file/dir into `target_dir` on the host; returns the new path.
    pub fn copy_path(&self, path: &str, target_dir: &str) -> Result<String, String> {
        self.request(
            REMOTE_FILE_COPIED,
            REMOTE_FILE_COPY,
            json!({ "path": path, "targetDir": target_dir }),
        )
        .map(Self::reply_path)
    }

    pub fn move_path(
        &self,
        path: &str,
        target_dir: &str,
        overwrite: bool,
    ) -> Result<String, String> {
        self.request(
            REMOTE_FILE_MOVED,
            REMOTE_FILE_MOVE,
            json!({ "path": path, "targetDir": target_dir, "overwrite": overwrite }),
        )
        .map(Self::reply_path)
    }

    /// Write raw bytes as `name` in `directory` on the host. Binary-safe over
    /// iroh-blobs: publish the bytes, then ask the host to fetch + write them
    /// (the same content-addressed path as the file read and terminal upload).
    pub fn write_bytes(&self, directory: &str, name: &str, bytes: &[u8]) -> Result<String, String> {
        let transport = self.transport.clone();
        let bytes = bytes.to_vec();
        let ticket =
            crate::async_runtime::block_on(async move { transport.publish_blob(bytes).await })?;
        self.request(
            REMOTE_FILE_BYTES_WRITTEN,
            REMOTE_FILE_WRITE_BLOB,
            json!({ "directory": directory, "name": name, "ticket": ticket }),
        )
        .map(Self::reply_path)
    }

    pub fn write_file(&self, path: &str, content: &str) -> Result<Value, String> {
        self.request(
            REMOTE_FILE_WRITTEN,
            REMOTE_FILE_WRITE,
            json!({ "path": path, "content": content }),
        )
    }

    pub fn delete_path(&self, path: &str) -> Result<Value, String> {
        self.request(
            REMOTE_FILE_DELETED,
            REMOTE_FILE_DELETE,
            json!({ "path": path }),
        )
    }

    pub fn rename_path(&self, path: &str, new_path: &str) -> Result<Value, String> {
        self.request(
            REMOTE_FILE_RENAMED,
            REMOTE_FILE_RENAME,
            json!({ "path": path, "newPath": new_path }),
        )
    }

    pub fn git_status(&self, project_id: &str, project_path: &str) -> Result<Value, String> {
        self.request(
            REMOTE_GIT_STATUS,
            REMOTE_GIT_STATUS,
            json!({ "projectId": project_id, "projectPath": project_path }),
        )
    }

    pub fn git_status_with_fingerprint(
        &self,
        project_id: &str,
        project_path: &str,
    ) -> Result<Value, String> {
        self.request(
            REMOTE_GIT_STATUS, REMOTE_GIT_STATUS,
            json!({"projectId": project_id, "projectPath": project_path, "includeFingerprint": true}),
        )
    }

    /// Generic git mutation — replies with the refreshed `git.status` payload.
    pub fn git_invoke(
        &self,
        project_id: &str,
        op: &str,
        project_path: &str,
        args: Value,
    ) -> Result<Value, String> {
        self.request(
            REMOTE_GIT_STATUS,
            REMOTE_GIT_INVOKE,
            json!({ "projectId": project_id, "projectPath": project_path, "op": op, "args": args }),
        )
    }

    /// Generic git read — returns the `result` payload for `op`.
    pub fn git_read(
        &self,
        project_id: &str,
        op: &str,
        project_path: &str,
        args: Value,
    ) -> Result<Value, String> {
        let reply = self.request(
            REMOTE_GIT_READ,
            REMOTE_GIT_READ,
            json!({ "projectId": project_id, "projectPath": project_path, "op": op, "args": args }),
        )?;
        Ok(reply.get("result").cloned().unwrap_or(Value::Null))
    }

    pub fn ai_stats(&self, project_id: &str, worktree_id: &str) -> Result<Value, String> {
        self.request(
            REMOTE_AI_STATS,
            REMOTE_AI_STATS,
            json!({ "projectId": project_id, "worktreeId": worktree_id }),
        )
    }

    /// Full `AIHistoryProjectState` for a hosted project (the desktop AI panel's
    /// shape), indexed on the host from the project path we send.
    pub fn ai_state(
        &self,
        project_id: &str,
        project_name: &str,
        project_path: &str,
        refresh: bool,
    ) -> Result<codux_ai_history::indexer::AIHistoryProjectState, String> {
        let value = self.request(
            REMOTE_AI_STATE,
            REMOTE_AI_STATE,
            json!({
                "projectId": project_id,
                "projectName": project_name,
                "projectPath": project_path,
                "refresh": refresh,
            }),
        )?;
        serde_json::from_value(value).map_err(|error| error.to_string())
    }

    /// Run a memory read query on the host. `args` is merged with `op`; the
    /// host replies `{op, result}` and this returns the `result` JSON.
    pub fn memory_read(&self, op: &str, args: Value) -> Result<Value, String> {
        let mut payload = match args {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        payload.insert("op".to_string(), Value::String(op.to_string()));
        let value = self.request_with_timeout(
            REMOTE_MEMORY_RESULT,
            REMOTE_MEMORY_READ,
            Value::Object(payload),
            MEMORY_READ_TIMEOUT,
        )?;
        required_remote_result(value, "memory")
    }

    /// Trigger a memory extraction run on the host with a forwarded provider
    /// config. The config (incl. its API key) is used for the run and not
    /// persisted on the host. Returns the refreshed extraction status JSON.
    /// Allows a long timeout — extraction runs an LLM over the host's sessions.
    pub fn memory_extract(&self, config: Value, output_locale: &str) -> Result<Value, String> {
        let value = self.request_with_timeout(
            REMOTE_MEMORY_RESULT,
            REMOTE_MEMORY_EXTRACT,
            json!({ "config": config, "outputLocale": output_locale }),
            std::time::Duration::from_secs(300),
        )?;
        required_remote_result(value, "memory extraction")
    }

    /// Run an AI-session op on the host (`detail`/`rename`/`remove`/`fork`).
    /// `args` is merged with `op`; returns the `result` JSON.
    pub fn ai_session(&self, op: &str, args: Value) -> Result<Value, String> {
        let mut payload = match args {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        payload.insert("op".to_string(), Value::String(op.to_string()));
        let value = self.request(
            REMOTE_AI_SESSION_RESULT,
            REMOTE_AI_SESSION,
            Value::Object(payload),
        )?;
        required_remote_result(value, "AI session")
    }

    pub(crate) fn listen_machine(&self) -> (u64, flume::Receiver<(String, Value)>) {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = flume::unbounded();
        self.inner
            .machine_listeners
            .lock()
            .unwrap()
            .insert(id, MachineListener::new(tx));
        (id, rx)
    }

    /// The host owns a subscription per resource key and device. Serialize only
    /// the enqueue with detach so an old window cannot unsubscribe a newer one.
    pub(crate) fn subscribe_machine(
        &self,
        id: u64,
        resource: &str,
        project: Option<&str>,
        expect: &str,
        mut payload: Value,
    ) -> Result<Value, String> {
        let pending = {
            let mut listeners = self.inner.machine_listeners.lock().unwrap();
            let view = listeners.get_mut(&id).ok_or("Computer view has closed.")?;
            payload["resource"] = json!(resource);
            if let Some(project) = project {
                payload["projectId"] = json!(project);
            }
            let pending = self.start_request(
                expect,
                codux_protocol::REMOTE_RESOURCE_SUBSCRIBE,
                payload,
                true,
            )?;
            view.resources
                .insert((resource.to_owned(), project.map(str::to_owned)));
            pending
        };
        self.finish_request(pending, expect, DEFAULT_REQUEST_TIMEOUT)
    }

    pub(crate) fn unlisten_machine(&self, id: u64) {
        let mut listeners = self.inner.machine_listeners.lock().unwrap();
        let Some(view) = listeners.remove(&id) else {
            return;
        };
        for key in view.resources {
            if listeners
                .values()
                .any(|other| other.resources.contains(&key))
            {
                continue;
            }
            self.fire(
                codux_protocol::REMOTE_RESOURCE_UNSUBSCRIBE,
                json!({"resource":key.0,"projectId":key.1}),
            );
        }
    }

    pub fn project_list(&self) -> Result<Value, String> {
        self.request(REMOTE_PROJECT_LIST, REMOTE_PROJECT_LIST, json!({}))
    }

    /// List a project's worktrees on the host.
    pub fn worktree_list(&self, project_id: &str, project_path: &str) -> Result<Value, String> {
        self.request(
            REMOTE_WORKTREE_LIST,
            REMOTE_WORKTREE_LIST,
            json!({ "projectId": project_id, "projectPath": project_path }),
        )
    }

    pub fn worktree_create(
        &self,
        project_id: &str,
        project_path: &str,
        branch_name: &str,
        base_branch: Option<&str>,
        task_title: Option<&str>,
    ) -> Result<Value, String> {
        self.request(
            REMOTE_WORKTREE_UPDATED,
            REMOTE_WORKTREE_CREATE,
            json!({
                "projectId": project_id,
                "projectPath": project_path,
                "branchName": branch_name,
                "baseBranch": base_branch,
                "taskTitle": task_title,
            }),
        )
    }

    pub fn worktree_remove(
        &self,
        project_id: &str,
        project_path: &str,
        worktree_path: &str,
        remove_branch: bool,
    ) -> Result<Value, String> {
        self.request(
            REMOTE_WORKTREE_UPDATED,
            REMOTE_WORKTREE_REMOVE,
            json!({
                "projectId": project_id,
                "projectPath": project_path,
                "worktreePath": worktree_path,
                "removeBranch": remove_branch,
            }),
        )
    }

    pub fn worktree_merge(
        &self,
        project_id: &str,
        project_path: &str,
        worktree_path: &str,
        base_branch: Option<&str>,
        remove_branch: bool,
    ) -> Result<Value, String> {
        self.request(
            REMOTE_WORKTREE_UPDATED,
            REMOTE_WORKTREE_MERGE,
            json!({
                "projectId": project_id,
                "projectPath": project_path,
                "worktreePath": worktree_path,
                "baseBranch": base_branch,
                "removeBranch": remove_branch,
            }),
        )
    }

    // ---- Terminal -----------------------------------------------------------

    /// Register where `terminal.output` frames are delivered (a RemoteOutputRouter
    /// feed). Replaces any previous sink.
    pub fn set_terminal_sink(&self, sink: TerminalSink) {
        if let Ok(mut guard) = self.inner.terminal_sink.lock() {
            *guard = Some(sink);
        }
    }

    /// Forward this session's `terminal.output` bytes to `forwarder` (the desktop
    /// terminal model's byte channel).
    pub fn register_terminal_output(&self, session_id: &str, forwarder: TerminalOutputForwarder) {
        self.register_terminal_frames(session_id, Box::new(move |frame| forwarder(frame.bytes)));
    }

    pub fn register_terminal_frames(&self, session_id: &str, forwarder: RuntimeTerminalFrameForwarder) {
        if let Ok(mut guard) = self.inner.terminal_outputs.lock() {
            self.inner.terminal_recoveries.lock().unwrap().remove(session_id);
            guard.insert(session_id.to_string(), forwarder);
        }
    }

    #[cfg(feature = "smoke-loopback")]
    pub fn smoke_stream(&self, id: &str) -> Option<(u64, String, u64, u64)> {
        let token = self.inner.shared_streams.lock().ok()?.get(id).copied()?;
        let recoveries = self.inner.terminal_recoveries.lock().ok()?;
        let recovery = recoveries.get(id)?;
        Some((
            token,
            recovery.generation.clone(),
            recovery.commits,
            recovery.sequence,
        ))
    }

    pub(crate) fn bind_shared_stream(
        &self,
        id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
    ) -> u64 {
        self.bind_stream(id, forwarder, false)
    }

    pub(crate) fn bind_stream(
        &self,
        id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
        fresh: bool,
    ) -> u64 {
        let mut streams = self.inner.shared_streams.lock().unwrap();
        let token = self.next_id.fetch_add(1, Ordering::SeqCst);
        streams.insert(id.into(), token);
        self.recover_stream(id, forwarder, fresh);
        token
    }

    pub(crate) fn release_shared_stream(&self, id: &str, token: u64, detach: bool) {
        let mut streams = self.inner.shared_streams.lock().unwrap();
        if streams.get(id) != Some(&token) {
            return;
        }
        self.fire(
            codux_protocol::REMOTE_TERMINAL_VIEWPORT_RELEASE,
            json!({"sessionId":id}),
        );
        if detach {
            streams.remove(id);
            self.unregister_terminal_output(id);
            self.fire(
                codux_protocol::REMOTE_RESOURCE_UNSUBSCRIBE,
                json!({"resource":codux_protocol::REMOTE_RESOURCE_TERMINALS,"sessionId":id}),
            );
        }
    }

    pub fn register_terminal_recovery(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
    ) {
        self.recover_stream(session_id, forwarder, false)
    }

    fn recover_stream(
        &self,
        session_id: &str,
        forwarder: RuntimeTerminalFrameForwarder,
        fresh: bool,
    ) {
        let request_id = uuid::Uuid::new_v4().to_string();
        {
            let mut guard = self.inner.terminal_outputs.lock().unwrap();
            let mut recovery = TerminalRecovery::new(&request_id);
            recovery.fresh_screen = fresh;
            self.inner
                .terminal_recoveries
                .lock()
                .unwrap()
                .insert(session_id.to_owned(), recovery);
            guard.insert(session_id.to_owned(), forwarder);
        }
        let transport = Arc::downgrade(&self.transport);
        let inner = Arc::downgrade(&self.inner);
        let session_id = session_id.to_owned();
        let mut request = self.envelope_with_request_id(
            REMOTE_TERMINAL_BUFFER, json!({
                "sessionId": session_id, "offset": 0, "maxChars": REMOTE_TERMINAL_BUFFER_MAX_CHARS,
                "tail": true, "requestId": request_id, "chunkChars": 16384,
                "historyProofVersion": codux_protocol::TERMINAL_HISTORY_PROOF_VERSION,
                "retainedGridVersion": codux_protocol::RETAINED_GRID_VERSION,
            }),
            None,
        );
        crate::async_runtime::spawn(async move {
            let mut id = request_id;
            let mut attempt = 0;
            loop {
                let sent = match transport.upgrade() {
                    Some(transport) => transport.send(serde_json::to_vec(&request).unwrap(), None),
                    None => return,
                };
                let deadline = Instant::now() + Duration::from_secs(10);
                let (ready, committed) = loop {
                    let (failed, ready, committed) = {
                        let Some(inner) = inner.upgrade() else { return; };
                        let outputs = inner.terminal_outputs.lock().unwrap();
                        let mut recoveries = inner.terminal_recoveries.lock().unwrap();
                        let (Some(recovery), Some(forwarder)) =
                            (recoveries.get_mut(&session_id), outputs.get(&session_id)) else { return; };
                        if recovery.generation != id { return; }
                        recovery.poll_ack(forwarder);
                        if !recovery.failed && recovery.request_id.is_some() && (!sent || Instant::now() >= deadline) {
                            recovery.fail("Hosted baseline request did not complete", forwarder);
                        }
                        (recovery.failed, (!recovery.failed && recovery.request_id.is_none()).then(|| recovery.wake.clone()), recovery.committed)
                    };
                    if failed || ready.is_some() { break (ready, committed); }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                };
                if let Some(wake) = ready {
                    // An accepted session stays idle until a live gap or cancellation.
                    // Every new gap has its own bounded recovery budget.
                    attempt = 0;
                    wake.notified().await;
                } else if committed {
                    // A live gap may follow the commit before the task sees the idle state.
                    attempt = 0;
                } else if attempt == 0 {
                    attempt = 1;
                } else {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
                let Some(inner) = inner.upgrade() else { return; };
                let outputs = inner.terminal_outputs.lock().unwrap();
                let mut recoveries = inner.terminal_recoveries.lock().unwrap();
                if !outputs.contains_key(&session_id) ||
                    !recoveries.get(&session_id).is_some_and(|r| r.generation == id && r.failed) {
                    return;
                }
                id = uuid::Uuid::new_v4().to_string();
                request["payload"]["requestId"] = json!(id);
                let mut next = TerminalRecovery::new(&id);
                next.fresh_screen = recoveries
                    .get(&session_id)
                    .is_some_and(|prior| prior.fresh_screen && !prior.committed);
                recoveries.insert(session_id.clone(), next);
            }
        });
    }

    pub fn unregister_terminal_output(&self, session_id: &str) {
        if let Ok(mut guard) = self.inner.terminal_outputs.lock() {
            self.inner.terminal_recoveries.lock().unwrap().remove(session_id);
            guard.remove(session_id);
        }
    }

    pub fn list_terminals(&self) -> Result<Value, String> {
        self.request(REMOTE_TERMINAL_LIST, REMOTE_TERMINAL_LIST, json!({}))
    }

    /// Typed terminal create (keeps `serde_json` out of the UI crate).
    pub fn open_terminal(
        &self,
        config: &crate::terminal_pty::TerminalPtyConfig,
    ) -> Result<String, String> {
        let terminal_env = config.env.as_ref();
        let osc_fg = terminal_env.and_then(|env| env.get("DMUX_TERMINAL_OSC_FG"));
        let osc_bg = terminal_env.and_then(|env| env.get("DMUX_TERMINAL_OSC_BG"));
        // Pass our stable terminal id so the host keys the session by it and
        // RE-ATTACHES to the still-running shell on a later open (persistent
        // remote terminals) instead of spawning a fresh one each switch.
        self.create_terminal(json!({
            "cwd": config.cwd,
            "command": config.command,
            "cols": config.cols,
            "rows": config.rows,
            "projectId": config.root_project_id,
            "rootProjectPath": config.root_project_path,
            "worktreeId": config.worktree_id,
            "title": config.title,
            "terminalId": config.terminal_id,
            "oscFg": osc_fg,
            "oscBg": osc_bg,
            "projectEnv": config.project_env,
        }))
    }

    /// Create a terminal on the host; returns its session id.
    pub fn create_terminal(&self, config: Value) -> Result<String, String> {
        let reply = self.request(REMOTE_TERMINAL_CREATED, REMOTE_TERMINAL_CREATE, config)?;
        // The host carries the session id at the envelope top level, but the
        // waiter only sees `payload` — where the host puts the new terminal object
        // keyed by `id` (and the bare fallback is `{ "id": … }`). Accept `id` as
        // well as `sessionId` so the attach doesn't fail with "missing sessionId"
        // even though the host did create the terminal.
        reply
            .get("sessionId")
            .or_else(|| reply.get("id"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "terminal.created reply missing sessionId".to_string())
    }

    /// Send keystrokes (fire-and-forget — input is high-frequency).
    pub fn terminal_input(&self, session_id: &str, data: &str) -> bool {
        self.fire(
            REMOTE_TERMINAL_INPUT,
            json!({ "sessionId": session_id, "data": data }),
        )
    }

    pub fn terminal_resize(&self, session_id: &str, cols: u16, rows: u16) -> bool {
        self.terminal_viewport_resize(session_id, cols, rows)
    }

    pub fn terminal_viewport_resize(&self, session_id: &str, cols: u16, rows: u16) -> bool {
        self.fire(
            REMOTE_TERMINAL_VIEWPORT_RESIZE,
            json!({ "sessionId": session_id, "cols": cols, "rows": rows }),
        )
    }

    pub fn terminal_buffer_tail(&self, session_id: &str) -> bool {
        self.fire(
            REMOTE_TERMINAL_BUFFER,
            json!({
                "sessionId": session_id,
                "offset": 0,
                "maxChars": REMOTE_TERMINAL_BUFFER_MAX_CHARS,
                "tail": true,
            }),
        )
    }

    pub fn close_terminal(&self, session_id: &str) -> Result<Value, String> {
        self.request(
            REMOTE_TERMINAL_CLOSED,
            REMOTE_TERMINAL_CLOSE,
            json!({ "sessionId": session_id }),
        )
    }

    /// Fire-and-forget terminal close, for reaping a host PTY on a user-initiated
    /// close. Cleanup doesn't need the ack, and this is called on the UI thread —
    /// so it must not block on a request round-trip.
    pub fn close_terminal_fire(&self, session_id: &str) -> bool {
        self.fire(REMOTE_TERMINAL_CLOSE, json!({ "sessionId": session_id }))
    }

    /// Send an envelope without awaiting a reply.
    pub(crate) fn fire(&self, kind: &str, payload: Value) -> bool {
        let envelope = self.envelope_with_request_id(kind, payload, None);
        match serde_json::to_vec(&envelope) {
            Ok(bytes) => self.transport.send(bytes, None),
            Err(_) => false,
        }
    }

    fn envelope_with_request_id(
        &self,
        kind: &str,
        payload: Value,
        request_id: Option<&str>,
    ) -> Value {
        let session_id = payload.get("sessionId").cloned();
        let mut envelope = json!({ "type": kind, "deviceId": self.device_id, "payload": payload });
        if let Some(request_id) = request_id {
            envelope["requestId"] = json!(request_id);
        }
        // The host reads sessionId from the envelope top level (`RemoteEnvelope`),
        // not from payload. Request and fire must stay identical for all
        // session-keyed terminal operations.
        if let Some(session_id) = session_id {
            envelope["sessionId"] = session_id;
        }
        envelope
    }
}

impl crate::host_browser::HostBrowserController for RemoteController {
    fn tcp_connect(
        &self,
        request: WebTunnelTcpConnectRequest,
    ) -> Result<Box<dyn WebTunnelIoStream>, String> {
        self.web_tunnel_tcp_connect(request)
    }
}

/// Build the persistable host record from a `pairing.confirmed` payload.
fn saved_host_from_confirmed(device_id: &str, payload: &Value) -> SavedRemoteHost {
    let field = |key: &str| {
        payload
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let transports = payload
        .get("transports")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| SavedRemoteTransport {
                    kind: item
                        .get("kind")
                        .and_then(Value::as_str)
                        .unwrap_or(REMOTE_TRANSPORT_IROH)
                        .to_string(),
                    node_id: item
                        .get("nodeId")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    relay_url: item
                        .get("relayUrl")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    relay_authentication: item
                        .get("relayAuthentication")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    SavedRemoteHost {
        device_id: device_id.to_string(),
        host_id: field("hostId"),
        host_name: field("hostName"),
        device_token: field("token"),
        platform: field("platform"),
        transports,
    }
}

#[cfg(test)]
mod e2e {
    //! End-to-end: pair the controller against a real in-process host over iroh,
    //! then drive a domain request. Ignored by default (iroh endpoint setup is
    //! slow and needs no network for direct dial); run with `--ignored`.
    use super::*;
    use codux_remote_transport::{
        RemoteHostTransportConfig, RemoteHostTransportHandlers, RemoteTransportFactory as Shared,
    };

    #[test]
    #[ignore = "in-process iroh round trip; run with: cargo test -p codux-runtime -- --ignored controller"]
    fn controller_pairs_and_drives_real_host() {
        crate::async_runtime::block_on(async {
            // A minimal host: auto-confirm pairing and answer host.info, replying
            // through its own transport handle (filled in after connect).
            let host_slot: Arc<Mutex<Option<Arc<dyn RemoteTransport>>>> =
                Arc::new(Mutex::new(None));
            let reply_slot = Arc::clone(&host_slot);
            let on_message = Arc::new(move |_source: String, data: Vec<u8>| {
                let Ok(envelope) = serde_json::from_slice::<Value>(&data) else {
                    return;
                };
                let kind = envelope
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let device_id = envelope.get("deviceId").and_then(Value::as_str);
                let reply = match kind {
                    REMOTE_HOST_INFO => Some((
                        REMOTE_HOST_INFO,
                        json!({ "hostId": "host-it", "name": "IT Host" }),
                    )),
                    _ => None,
                };
                if let Some((reply_kind, reply_payload)) = reply {
                    let mut envelope = json!({ "type": reply_kind, "payload": reply_payload });
                    if let Some(device_id) = device_id {
                        envelope["deviceId"] = json!(device_id);
                    }
                    if let (Ok(bytes), Ok(guard)) =
                        (serde_json::to_vec(&envelope), reply_slot.lock())
                        && let Some(transport) = guard.as_ref()
                    {
                        transport.send(bytes, device_id);
                    }
                }
            });

            let config = RemoteHostTransportConfig {
                relay_url: "https://relay.example".to_string(),
                relay_preset: "global".to_string(),
                iroh_relay_url: String::new(),
                iroh_relay_authentication: String::new(),
                host_id: "host-it".to_string(),
                host_token: "token-it".to_string(),
            };
            let host = Shared::connect_host(
                &config,
                RemoteHostTransportHandlers {
                    on_peer: None,
                    on_message,
                    on_upload: Arc::new(|_| Ok(())),
                    on_state: Arc::new(|_, _| {}),
                    on_pairing: Arc::new(|handshake| {
                        Some(json!({
                            "hostId": "host-it",
                            "deviceId": handshake.device_id,
                            "token": "device-token-it",
                            "hostName": "IT Host",
                            "transports": [],
                        }))
                    }),
                    on_authorize: Arc::new(|_, _| true),
                    on_web_tunnel_tcp_connect: None,
                    on_log: None,
                },
            )
            .await
            .expect("host connects");
            *host_slot.lock().unwrap() = Some(Arc::clone(&host));
            let endpoint_ticket = host.iroh_endpoint_ticket().expect("host ticket");

            let ticket = PairingTicket {
                code: "c".to_string(),
                secret: "s".to_string(),
                pairing_id: "p".to_string(),
                transports: vec![TicketTransport {
                    kind: REMOTE_TRANSPORT_IROH.to_string(),
                    ticket: endpoint_ticket,
                    node_id: String::new(),
                    relay_url: String::new(),
                    relay_authentication: String::new(),
                }],
            };
            let (controller, saved) = RemoteController::pair(
                &ticket,
                "test-desktop",
                new_device_id(),
                Arc::new(|_, _| {}),
            )
            .await
            .expect("pairing succeeds");
            assert_eq!(saved.host_id, "host-it");
            assert_eq!(saved.host_name, "IT Host");

            // A real domain request over the same paired connection.
            let info = crate::async_runtime::spawn_blocking(move || {
                let info = controller.host_info();
                (controller, info)
            })
            .await
            .unwrap();
            assert_eq!(
                info.1
                    .expect("host.info reply")
                    .get("hostId")
                    .and_then(Value::as_str),
                Some("host-it")
            );

            info.0.shutdown().await;
            host.shutdown().await;
        });
    }

    #[test]
    #[ignore = "in-process iroh round trip; run with: cargo test -p codux-runtime -- --ignored controller"]
    fn manager_pairs_from_ticket_and_browses() {
        use super::super::controller_manager::RemoteControllerManager;

        // Host: auto-confirm pairing, answer file.list with one fixed entry.
        let host_slot: Arc<Mutex<Option<Arc<dyn RemoteTransport>>>> = Arc::new(Mutex::new(None));
        let reply_slot = Arc::clone(&host_slot);
        let on_message = Arc::new(move |_source: String, data: Vec<u8>| {
            let Ok(envelope) = serde_json::from_slice::<Value>(&data) else {
                return;
            };
            let kind = envelope
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let device_id = envelope.get("deviceId").and_then(Value::as_str);
            let reply = match kind {
                REMOTE_FILE_LIST => Some((
                    REMOTE_FILE_LIST,
                    json!({ "path": "/remote", "parent": "/",
                            "entries": [{ "name": "src", "path": "/remote/src", "isDirectory": true }] }),
                )),
                _ => None,
            };
            if let Some((reply_kind, reply_payload)) = reply {
                let mut envelope = json!({ "type": reply_kind, "payload": reply_payload });
                if let Some(device_id) = device_id {
                    envelope["deviceId"] = json!(device_id);
                }
                if let (Ok(bytes), Ok(guard)) = (serde_json::to_vec(&envelope), reply_slot.lock())
                    && let Some(transport) = guard.as_ref()
                {
                    transport.send(bytes, device_id);
                }
            }
        });

        // Stand up the host and mint a pasteable ticket from its endpoint ticket.
        let ticket_url = crate::async_runtime::block_on(async {
            let config = codux_remote_transport::RemoteHostTransportConfig {
                relay_url: "https://relay.example".to_string(),
                relay_preset: "global".to_string(),
                iroh_relay_url: String::new(),
                iroh_relay_authentication: String::new(),
                host_id: "host-it".to_string(),
                host_token: "token-it".to_string(),
            };
            let host = codux_remote_transport::RemoteTransportFactory::connect_host(
                &config,
                RemoteHostTransportHandlers {
                    on_peer: None,
                    on_message,
                    on_upload: Arc::new(|_| Ok(())),
                    on_state: Arc::new(|_, _| {}),
                    on_pairing: Arc::new(|handshake| {
                        Some(json!({
                            "hostId": "host-it",
                            "deviceId": handshake.device_id,
                            "token": "device-token-it",
                            "hostName": "IT Host",
                            "transports": [],
                        }))
                    }),
                    on_authorize: Arc::new(|_, _| true),
                    on_web_tunnel_tcp_connect: None,
                    on_log: None,
                },
            )
            .await
            .expect("host connects");
            *host_slot.lock().unwrap() = Some(Arc::clone(&host));
            let endpoint_ticket = host.iroh_endpoint_ticket().expect("host ticket");
            // Keep the host alive for the duration of the test.
            std::mem::forget(host);
            let payload = json!({
                "code": "c", "secret": "s", "pairingId": "p",
                "transports": [{ "kind": REMOTE_TRANSPORT_IROH, "ticket": endpoint_ticket }],
            });
            let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .encode(serde_json::to_vec(&payload).unwrap());
            format!("codux://pair?payload={encoded}")
        });

        // The full user path: paste ticket -> pair (persists + caches) -> browse.
        let support = std::env::temp_dir().join(format!(
            "codux-controller-mgr-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&support).unwrap();
        let manager = RemoteControllerManager::new(support.clone());

        let saved = manager
            .pair(&ticket_url, "test-desktop")
            .expect("pair via manager");
        assert_eq!(saved.host_id, "host-it");
        // Persisted to the store.
        assert_eq!(manager.saved_hosts().len(), 1);

        let listing = manager
            .controller_for(&saved.device_id)
            .expect("cached controller")
            .file_list(Some("/remote"), Some("projectFiles"), false)
            .expect("remote browse");
        assert_eq!(
            listing["entries"][0]["name"].as_str(),
            Some("src"),
            "remote directory listing routed through the manager"
        );

        std::fs::remove_dir_all(support).ok();
    }

    #[test]
    #[ignore = "in-process iroh round trip; run with: cargo test -p codux-runtime -- --ignored controller"]
    fn controller_streams_terminal_output_into_the_router() {
        use codux_protocol::terminal_live_output_payload;
        use codux_terminal_core::RemoteTerminalOutputRouter;

        // Host: reply terminal.created, then echo terminal.input back as a
        // terminal.output frame (a fake PTY).
        let host_slot: Arc<Mutex<Option<Arc<dyn RemoteTransport>>>> = Arc::new(Mutex::new(None));
        let reply_slot = Arc::clone(&host_slot);
        let on_message = Arc::new(move |_source: String, data: Vec<u8>| {
            let Ok(envelope) = serde_json::from_slice::<Value>(&data) else {
                return;
            };
            let kind = envelope
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let device_id = envelope.get("deviceId").and_then(Value::as_str);
            let send = |value: Value| {
                if let (Ok(bytes), Ok(guard)) = (serde_json::to_vec(&value), reply_slot.lock())
                    && let Some(transport) = guard.as_ref()
                {
                    transport.send(bytes, device_id);
                }
            };
            match kind {
                REMOTE_TERMINAL_CREATE => send(json!({
                    "type": REMOTE_TERMINAL_CREATED, "deviceId": device_id,
                    "payload": { "sessionId": "t1" },
                })),
                REMOTE_TERMINAL_INPUT => {
                    let text = envelope
                        .get("payload")
                        .and_then(|payload| payload.get("data"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    send(json!({
                        "type": REMOTE_TERMINAL_OUTPUT,
                        "sessionId": "t1",
                        "deviceId": device_id,
                        "payload": terminal_live_output_payload(
                            text.clone(),
                            text.len(),
                            text.len(),
                            1,
                        ),
                    }));
                }
                _ => {}
            }
        });

        crate::async_runtime::block_on(async {
            let config = codux_remote_transport::RemoteHostTransportConfig {
                relay_url: "https://relay.example".to_string(),
                relay_preset: "global".to_string(),
                iroh_relay_url: String::new(),
                iroh_relay_authentication: String::new(),
                host_id: "h".to_string(),
                host_token: "t".to_string(),
            };
            let host = codux_remote_transport::RemoteTransportFactory::connect_host(
                &config,
                RemoteHostTransportHandlers {
                    on_peer: None,
                    on_message,
                    on_upload: Arc::new(|_| Ok(())),
                    on_state: Arc::new(|_, _| {}),
                    on_pairing: Arc::new(|handshake| {
                        Some(json!({
                            "hostId": "h",
                            "deviceId": handshake.device_id,
                            "token": "device-token-it",
                            "transports": [],
                        }))
                    }),
                    on_authorize: Arc::new(|_, _| true),
                    on_web_tunnel_tcp_connect: None,
                    on_log: None,
                },
            )
            .await
            .expect("host");
            *host_slot.lock().unwrap() = Some(Arc::clone(&host));
            let ticket = PairingTicket {
                code: "c".to_string(),
                secret: "s".to_string(),
                pairing_id: "p".to_string(),
                transports: vec![TicketTransport {
                    kind: REMOTE_TRANSPORT_IROH.to_string(),
                    ticket: host.iroh_endpoint_ticket().expect("ticket"),
                    node_id: String::new(),
                    relay_url: String::new(),
                    relay_authentication: String::new(),
                }],
            };
            let (controller, _saved) =
                RemoteController::pair(&ticket, "test", new_device_id(), Arc::new(|_, _| {}))
                    .await
                    .expect("pair");
            let controller = Arc::new(controller);

            // The router assembles terminal output, just like mobile does.
            let router = Arc::new(Mutex::new(RemoteTerminalOutputRouter::new(
                100_000, 100_000,
            )));
            let router_for_sink = Arc::clone(&router);
            controller.set_terminal_sink(Box::new(move |envelope| {
                if let Ok(mut router) = router_for_sink.lock() {
                    router.accept(&envelope, Some("t1"));
                }
            }));

            let controller_for_calls = Arc::clone(&controller);
            let assembled = crate::async_runtime::spawn_blocking(move || {
                let session = controller_for_calls
                    .create_terminal(json!({ "command": "echo", "cwd": "/tmp" }))
                    .expect("create terminal");
                router.lock().unwrap().bind_session(&session, false);
                controller_for_calls.terminal_input(&session, "hello-remote-term");
                // Poll until the echoed output is assembled by the router.
                for _ in 0..50 {
                    if let Some(content) = router.lock().unwrap().content(&session)
                        && content.contains("hello-remote-term")
                    {
                        return true;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                false
            })
            .await
            .unwrap();
            assert!(assembled, "router assembled the remote terminal output");

            controller.shutdown().await;
            host.shutdown().await;
        });
    }

    /// A dropped controller reconnecting with the SAME device id resumes the
    /// SAME host terminal session: the host keeps the session and routes its
    /// output by device id to whichever connection is current, so re-registering
    /// the per-session forwarder on the fresh controller (the desktop's rebind)
    /// is enough to resume — no new session, no host-side change.
    #[test]
    #[ignore = "in-process iroh round trip; run with: cargo test -p codux-runtime -- --ignored controller"]
    fn controller_reconnect_resumes_same_terminal_session() {
        use codux_protocol::terminal_live_output_payload;

        // Fake host: echo terminal.input back as terminal.output(sessionId=t1),
        // routed to the sender's device id — i.e. to whichever connection holds
        // that device id now (the real host's peer map behaves the same).
        let host_slot: Arc<Mutex<Option<Arc<dyn RemoteTransport>>>> = Arc::new(Mutex::new(None));
        let reply_slot = Arc::clone(&host_slot);
        let on_message = Arc::new(move |_source: String, data: Vec<u8>| {
            let Ok(envelope) = serde_json::from_slice::<Value>(&data) else {
                return;
            };
            let kind = envelope
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let device_id = envelope.get("deviceId").and_then(Value::as_str);
            let send = |value: Value| {
                if let (Ok(bytes), Ok(guard)) = (serde_json::to_vec(&value), reply_slot.lock())
                    && let Some(transport) = guard.as_ref()
                {
                    transport.send(bytes, device_id);
                }
            };
            match kind {
                REMOTE_TERMINAL_CREATE => send(json!({
                    "type": REMOTE_TERMINAL_CREATED, "deviceId": device_id,
                    "payload": { "sessionId": "t1" },
                })),
                REMOTE_TERMINAL_INPUT => {
                    let text = envelope
                        .get("payload")
                        .and_then(|payload| payload.get("data"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    send(json!({
                        "type": REMOTE_TERMINAL_OUTPUT,
                        "sessionId": "t1",
                        "deviceId": device_id,
                        "payload": terminal_live_output_payload(
                            text.clone(),
                            text.len(),
                            text.len(),
                            1,
                        ),
                    }));
                }
                _ => {}
            }
        });

        fn wait_for_marker(rx: &mpsc::Receiver<Vec<u8>>, marker: &str) -> bool {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut accumulated = String::new();
            while Instant::now() < deadline {
                if let Ok(bytes) = rx.recv_timeout(Duration::from_millis(200)) {
                    accumulated.push_str(&String::from_utf8_lossy(&bytes));
                    if accumulated.contains(marker) {
                        return true;
                    }
                }
            }
            false
        }

        crate::async_runtime::block_on(async {
            let config = codux_remote_transport::RemoteHostTransportConfig {
                relay_url: "https://relay.example".to_string(),
                relay_preset: "global".to_string(),
                iroh_relay_url: String::new(),
                iroh_relay_authentication: String::new(),
                host_id: "h".to_string(),
                host_token: "t".to_string(),
            };
            let host = codux_remote_transport::RemoteTransportFactory::connect_host(
                &config,
                RemoteHostTransportHandlers {
                    on_peer: None,
                    on_message,
                    on_upload: Arc::new(|_| Ok(())),
                    on_state: Arc::new(|_, _| {}),
                    on_pairing: Arc::new(|_| None),
                    on_authorize: Arc::new(|_, _| true),
                    on_web_tunnel_tcp_connect: None,
                    on_log: None,
                },
            )
            .await
            .expect("host");
            *host_slot.lock().unwrap() = Some(Arc::clone(&host));

            // Same device id + ticket for both connections — a reconnect, not a
            // new device.
            let device_id = new_device_id();
            let target = RemoteControllerTarget {
                host_id: "h".to_string(),
                device_id: device_id.clone(),
                device_token: String::new(),
                relay_url: String::new(),
                node_id: String::new(),
                ticket: host.iroh_endpoint_ticket().expect("ticket"),
                relay_authentication: String::new(),
            };

            // Controller A: create the session and verify output flows.
            let controller_a = Arc::new(
                RemoteController::connect(&target, Arc::new(|_, _| {}))
                    .await
                    .expect("A"),
            );
            let (tx_a, rx_a) = mpsc::channel::<Vec<u8>>();
            controller_a.register_terminal_output(
                "t1",
                Box::new(move |bytes| {
                    let _ = tx_a.send(bytes);
                }),
            );
            let ca = Arc::clone(&controller_a);
            let got_a = crate::async_runtime::spawn_blocking(move || {
                let session = ca
                    .create_terminal(json!({ "command": "echo", "cwd": "/tmp" }))
                    .expect("create");
                assert_eq!(session, "t1");
                ca.terminal_input("t1", "before-drop");
                wait_for_marker(&rx_a, "before-drop")
            })
            .await
            .unwrap();
            assert!(got_a, "controller A receives the session output");
            controller_a.shutdown().await;

            // Controller B: reconnect with the same device id, re-register the
            // forwarder for the SAME session (the desktop's rebind), and verify
            // the host routes the resumed session's output to this new connection.
            let controller_b = Arc::new(
                RemoteController::connect(&target, Arc::new(|_, _| {}))
                    .await
                    .expect("B"),
            );
            let (tx_b, rx_b) = mpsc::channel::<Vec<u8>>();
            controller_b.register_terminal_output(
                "t1",
                Box::new(move |bytes| {
                    let _ = tx_b.send(bytes);
                }),
            );
            let cb = Arc::clone(&controller_b);
            let got_b = crate::async_runtime::spawn_blocking(move || {
                cb.terminal_input("t1", "after-reconnect");
                wait_for_marker(&rx_b, "after-reconnect")
            })
            .await
            .unwrap();
            assert!(
                got_b,
                "reconnected controller B resumes the same session without re-creating it"
            );

            controller_b.shutdown().await;
            host.shutdown().await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use codux_protocol::RemoteTransportKind;

    struct NoopTransport;
    struct CapturingReplyTransport {
        inner: Arc<ControllerInner>,
        sent: Mutex<Vec<Value>>,
    }

    impl CapturingReplyTransport {
        fn new(inner: Arc<ControllerInner>) -> Self {
            Self {
                inner,
                sent: Mutex::new(Vec::new()),
            }
        }

        fn sent(&self) -> Vec<Value> {
            self.sent.lock().unwrap().clone()
        }
    }

    #[async_trait]
    impl RemoteTransport for NoopTransport {
        fn kind(&self) -> RemoteTransportKind {
            RemoteTransportKind::Iroh
        }

        fn send(&self, _data: Vec<u8>, _device_id: Option<&str>) -> bool {
            false
        }

        async fn shutdown(&self) {}
    }

    #[async_trait]
    impl RemoteTransport for CapturingReplyTransport {
        fn kind(&self) -> RemoteTransportKind {
            RemoteTransportKind::Iroh
        }

        fn send(&self, data: Vec<u8>, _device_id: Option<&str>) -> bool {
            let Ok(envelope) = serde_json::from_slice::<Value>(&data) else {
                return false;
            };
            self.sent.lock().unwrap().push(envelope.clone());
            let request_id = envelope.get("requestId").cloned();
            let reply = |kind: &str, payload: Value| {
                let mut response = json!({ "type": kind, "payload": payload });
                if let Some(request_id) = request_id.as_ref() {
                    response["requestId"] = request_id.clone();
                }
                self.inner.route(&serde_json::to_vec(&response).unwrap());
            };
            match envelope.get("type").and_then(Value::as_str) {
                Some(codux_protocol::REMOTE_RESOURCE_SUBSCRIBE) => {
                    reply(
                        REMOTE_WORKTREE_LIST,
                        json!({"projectId":envelope["payload"]["projectId"]}),
                    );
                }
                Some(REMOTE_TERMINAL_CREATE) => {
                    reply(REMOTE_TERMINAL_CREATED, json!({ "sessionId": "session-1" }));
                }
                Some(REMOTE_TERMINAL_LIST) => {
                    reply(
                        REMOTE_TERMINAL_LIST,
                        json!({ "terminals": [{ "id": "session-1" }] }),
                    );
                }
                Some(REMOTE_TERMINAL_CLOSE) => {
                    reply(REMOTE_TERMINAL_CLOSED, json!({ "id": "session-1" }));
                }
                Some(REMOTE_AI_STATS) => {
                    reply(REMOTE_AI_STATS, json!({ "sessions": [] }));
                }
                Some(REMOTE_MEMORY_READ) => {
                    reply(
                        REMOTE_MEMORY_RESULT,
                        json!({ "op": "summary", "result": {} }),
                    );
                }
                Some(REMOTE_AI_SESSION) => {
                    reply(
                        REMOTE_AI_SESSION_RESULT,
                        json!({ "op": "detail", "result": {} }),
                    );
                }
                _ => {}
            }
            true
        }

        async fn shutdown(&self) {}
    }

    fn waiter(inner: &ControllerInner, expect: &str) -> mpsc::Receiver<Result<Value, String>> {
        let (tx, rx) = mpsc::channel();
        inner.waiters.lock().unwrap().push(Waiter {
            require_id: false,
            request_id: "1".to_string(),
            expect: expect.to_string(),
            tx,
        });
        rx
    }

    #[test]
    fn project_push_never_completes_a_machine_request_or_steals_another_view() {
        let inner = ControllerInner::default();
        let (response, rx) = mpsc::channel();
        inner.waiters.lock().unwrap().push(Waiter {
            request_id: "id".into(),
            require_id: true,
            expect: REMOTE_PROJECT_LIST.into(),
            tx: response,
        });
        let (a, a_rx) = flume::unbounded();
        let (b, b_rx) = flume::unbounded();
        inner
            .machine_listeners
            .lock()
            .unwrap()
            .extend([(1, MachineListener::new(a)), (2, MachineListener::new(b))]);
        inner.route(br#"{"type":"project.list","payload":{"version":3}}"#);
        assert!(rx.try_recv().is_err());
        assert_eq!(a_rx.try_recv().unwrap().1["version"], 3);
        assert_eq!(b_rx.try_recv().unwrap().1["version"], 3);
        inner.route(br#"{"type":"project.list","requestId":"id","payload":{"version":2}}"#);
        assert_eq!(rx.try_recv().unwrap().unwrap()["version"], 2);
        assert!(a_rx.try_recv().is_err());
    }

    #[test]
    fn machine_listeners_release_only_their_last_resource_and_drop_unmatched_tickets() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(inner.clone()));
        let controller = RemoteController {
            device_id: "paired".into(),
            inner: inner.clone(),
            transport: transport.clone(),
            next_id: AtomicU64::new(1),
        };
        let (a, first) = controller.listen_machine();
        let (b, second) = controller.listen_machine();
        for (view, project) in [(a, "p"), (a, "p"), (a, "q"), (b, "p")] {
            let snapshot = controller
                .subscribe_machine(
                    view,
                    codux_protocol::REMOTE_RESOURCE_WORKTREES,
                    Some(project),
                    REMOTE_WORKTREE_LIST,
                    json!({}),
                )
                .unwrap();
            assert_eq!(snapshot["projectId"], project);
        }
        let dropped = || {
            transport
                .sent()
                .into_iter()
                .filter(|e| e["type"] == codux_protocol::REMOTE_RESOURCE_UNSUBSCRIBE)
                .map(|e| e["payload"]["projectId"].clone())
                .collect::<Vec<_>>()
        };
        controller.unlisten_machine(a);
        controller.unlisten_machine(a);
        assert_eq!(dropped(), [json!("q")]);
        assert!(
            controller
                .subscribe_machine(
                    a,
                    codux_protocol::REMOTE_RESOURCE_WORKTREES,
                    Some("q"),
                    REMOTE_WORKTREE_LIST,
                    json!({})
                )
                .is_err()
        );
        inner.route(
            br#"{"type":"desktop.opened","requestId":"expired","payload":{"ticket":"discard"}}"#,
        );
        assert!(controller.drain_events().is_empty() && second.is_empty());
        inner.route(br#"{"type":"worktree.list","payload":{"projectId":"p"}}"#);
        assert!(first.is_disconnected());
        assert_eq!(second.try_recv().unwrap().0, REMOTE_WORKTREE_LIST);
        controller.unlisten_machine(b);
        assert_eq!(dropped(), [json!("q"), json!("p")]);
    }

    #[test]
    fn route_resolves_waiter_by_reply_type() {
        let inner = ControllerInner::default();
        let rx = waiter(&inner, REMOTE_GIT_STATUS);
        inner.route(br#"{"type":"git.status","payload":{"isRepository":true}}"#);
        let result = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(result.unwrap()["isRepository"], json!(true));
    }

    #[test]
    fn route_error_fails_oldest_waiter() {
        let inner = ControllerInner::default();
        let rx = waiter(&inner, REMOTE_FILE_LIST);
        inner.route(br#"{"type":"error","payload":{"message":"nope"}}"#);
        let result = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(result, Err("nope".to_string()));
    }

    #[test]
    fn route_matches_errors_by_request_id() {
        let inner = ControllerInner::default();
        let (tx1, rx1) = mpsc::channel();
        let (tx2, rx2) = mpsc::channel();
        {
            let mut waiters = inner.waiters.lock().unwrap();
            waiters.push(Waiter {
                require_id: false,
                request_id: "request-1".to_string(),
                expect: REMOTE_MEMORY_RESULT.to_string(),
                tx: tx1,
            });
            waiters.push(Waiter {
                require_id: false,
                request_id: "request-2".to_string(),
                expect: REMOTE_MEMORY_RESULT.to_string(),
                tx: tx2,
            });
        }

        inner.route(
            br#"{"type":"error","requestId":"request-2","payload":{"message":"second failed"}}"#,
        );
        inner.route(
            br#"{"type":"memory.result","requestId":"request-1","payload":{"result":{"available":true}}}"#,
        );

        assert_eq!(
            rx1.recv_timeout(Duration::from_secs(1)).unwrap().unwrap()["result"]["available"],
            json!(true)
        );
        assert_eq!(
            rx2.recv_timeout(Duration::from_secs(1)).unwrap(),
            Err("second failed".to_string())
        );
    }

    #[test]
    fn required_remote_result_rejects_malformed_success_payload() {
        assert_eq!(
            required_remote_result(json!({ "op": "summary" }), "memory"),
            Err("Remote memory reply is missing result.".to_string())
        );
        assert_eq!(
            required_remote_result(json!({ "result": null }), "memory").unwrap(),
            Value::Null
        );
    }

    #[test]
    fn route_unmatched_reply_is_queued_as_event() {
        let inner = ControllerInner::default();
        // An unsolicited message with no waiter (here a broadcast) is queued for
        // `drain_events`. `terminal.output` is the one exception — it is demuxed
        // to a per-session forwarder and never queued (see below).
        inner.route(br#"{"type":"pairing.confirmed","payload":{"hostId":"h"}}"#);
        let events = inner.events.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].0, "pairing.confirmed");
    }

    #[test]
    fn route_bounds_unsolicited_events_and_preserves_pairing_result() {
        let inner = ControllerInner::default();
        inner.route(br#"{"type":"pairing.confirmed","payload":{"hostId":"h"}}"#);
        for index in 0..CONTROLLER_EVENT_LIMIT {
            inner.route(
                json!({
                    "type": REMOTE_TERMINAL_STATUS,
                    "payload": { "index": index },
                })
                .to_string()
                .as_bytes(),
            );
        }

        let events = inner.events.lock().unwrap();
        assert_eq!(events.len(), CONTROLLER_EVENT_LIMIT);
        assert!(
            events
                .iter()
                .any(|(kind, _)| kind == REMOTE_PAIRING_CONFIRMED)
        );
    }

    #[test]
    fn route_terminal_output_is_not_queued_as_event() {
        let inner = ControllerInner::default();
        // No sink, no matching forwarder: the frame is dropped, never queued.
        inner.route(br#"{"type":"terminal.output","payload":{"data":"x"}}"#);
        assert!(inner.events.lock().unwrap().is_empty());
    }

    #[test]
    fn unregister_terminal_output_stops_forwarding_session_bytes() {
        let inner = Arc::new(ControllerInner::default());
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "device-1".to_string(),
            inner: Arc::clone(&inner),
            next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_output(
            "session-1",
            Box::new(move |bytes| {
                let _ = tx.send(bytes);
            }),
        );

        inner
            .route(br#"{"type":"terminal.output","sessionId":"session-1","payload":{"data":"x"}}"#);
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), b"x");

        controller.unregister_terminal_output("session-1");
        inner
            .route(br#"{"type":"terminal.output","sessionId":"session-1","payload":{"data":"y"}}"#);
        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err());
    }

    #[test]
    fn stale_stream_token_cannot_remove_a_new_recovery_or_viewport() {
        let inner = Arc::new(ControllerInner::default());
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "paired".into(),
            inner: inner.clone(),
            next_id: AtomicU64::new(1),
        };
        let a = controller.bind_shared_stream("x", Box::new(|_| {}));
        let b = controller.bind_shared_stream("x", Box::new(|_| {}));
        assert_ne!(a, b);
        controller.release_shared_stream("x", a, true);
        controller.release_shared_stream("x", a, false);
        assert_eq!(inner.shared_streams.lock().unwrap()["x"], b);
        assert!(inner.terminal_outputs.lock().unwrap().contains_key("x"));
        assert!(inner.terminal_recoveries.lock().unwrap().contains_key("x"));
        controller.release_shared_stream("x", b, false);
        assert!(inner.terminal_recoveries.lock().unwrap().contains_key("x"));
        controller.release_shared_stream("x", b, true);
        assert!(inner.terminal_outputs.lock().unwrap().is_empty());
        assert!(inner.terminal_recoveries.lock().unwrap().is_empty());
    }

    #[test]
    fn terminal_output_distinguishes_replay_from_live_without_keyframes() {
        let inner = Arc::new(ControllerInner::default());
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "device-1".to_string(),
            inner: Arc::clone(&inner),
            next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_frames("session-1", Box::new(move |frame| {
            tx.send(frame).unwrap();
        }));
        inner.route(br#"{"type":"terminal.output","sessionId":"session-1","payload":{"buffer":true,"data":"history","screenData":"ignored"}}"#);
        inner.route(br#"{"type":"terminal.output","sessionId":"session-1","payload":{"data":"live","screenData":"ignored"}}"#);
        inner.route(br#"{"type":"terminal.output","sessionId":"session-2","payload":{"buffer":true,"data":"other"}}"#);
        inner.route(br#"{"type":"terminal.output","sessionId":"session-1","payload":{"data":"","screenData":"ignored"}}"#);
        let replay = rx.try_recv().unwrap();
        let live = rx.try_recv().unwrap();
        assert!(replay.replay);
        assert_eq!(replay.bytes, b"history");
        assert!(!live.replay);
        assert_eq!(live.bytes, b"live");
        assert!(rx.try_recv().is_err());
    }

    fn proven_history(mut payload: Value) -> Value {
        if payload["buffer"] != true || payload["tail"] != true { return payload; }
        let length = if payload["chunked"] == true { 3 } else {
            payload["data"].as_str().unwrap_or_default().chars().count()
        };
        payload["bufferLength"] = json!(length);
        payload["startOffset"] = json!(0);
        payload["offset"] = json!(if payload["chunkIndex"] == 1 { 2 } else { 0 });
        payload["hasPrevious"] = json!(false);
        payload["truncated"] = json!(false);
        payload["historyProof"] = json!({
            "version":1,"sessionId":"session-1","sessionInstanceId":"instance",
            "requestId":payload["requestId"],"baselineId":payload["requestId"],
            "cols":20,"rows":4,"marginRows":0,"marginRowsBelow":0,
            "bufferEnd":payload["bufferEnd"],"bufferLength":length,"outputSeq":payload["outputSeq"],
            "primaryOriginComplete":true,"lineLimitTruncated":false,"charLimitTruncated":false
        });
        payload
    }

    #[test]
    fn terminal_output_recovery_rejects_unknown_history_before_ack() {
        let mut recovery = TerminalRecovery::new("req");
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        recovery.accept("session-1", json!({
            "buffer":true,"tail":true,"requestId":"req","data":"history",
            "screenData":"key","bufferEnd":7,"outputSeq":1
        }), &forward);
        let frame = rx.try_recv().unwrap();
        assert!(frame.baseline.unwrap().is_err());
        assert!(frame.bytes.is_empty());
        assert!(frame.recovery_ack.is_none());
    }

    #[test]
    fn terminal_output_recovery_protected_serialization_and_conflicting_chunks() {
        use codux_protocol::{RemoteTerminalBufferWindow, protect_terminal_history, terminal_buffer_payloads};
        let proof: codux_protocol::TerminalHistoryProof = serde_json::from_value(proven_history(json!({
            "buffer":true,"tail":true,"requestId":"req","data":"history","bufferEnd":7,"outputSeq":1
        }))["historyProof"].clone()).unwrap();
        let window = || RemoteTerminalBufferWindow {
            history_proof: Some(proof.clone()),
            data: "history".into(), screen_data: Some("key".into()), screen_wrapped_rows: Some(vec![false; 4]),
            offset: 0, total_characters: 7, buffer_end: Some(7), truncated: false, output_seq: Some(1),
            request_id: Some("req".into()), tail: true, has_previous: false, baseline_failed: false,
        };
        let mut unnegotiated = window();
        protect_terminal_history(&mut unnegotiated, None);
        assert!(unnegotiated.baseline_failed && unnegotiated.data.is_empty());
        let mut valid = window();
        protect_terminal_history(&mut valid, Some(1));
        assert!(!valid.baseline_failed);
        let payloads = terminal_buffer_payloads(&valid, 1, Some(3));
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        let mut recovery = TerminalRecovery::new("req");
        for payload in payloads.iter().rev() { recovery.accept("session-1", payload.clone(), &forward); }
        let frame = rx.try_recv().unwrap();
        assert_eq!(frame.bytes, b"history");
        assert_eq!(frame.baseline.unwrap().unwrap().history_proof.unwrap(), proof);
        assert!(frame.recovery_ack.is_some());
        let mut recovery = TerminalRecovery::new("req");
        recovery.accept("session-1", payloads[0].clone(), &forward);
        let mut mixed = payloads[1].clone();
        mixed["historyProof"]["baselineId"] = json!("wrong");
        recovery.accept("session-1", mixed, &forward);
        let frame = rx.try_recv().unwrap();
        assert!(frame.baseline.unwrap().is_err());
        assert!(frame.recovery_ack.is_none());
        assert!(frame.bytes.is_empty());
    }

    #[test]
    fn terminal_output_recovery_transaction() {
        let inner = Arc::new(ControllerInner::default());
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "device-1".into(),
            inner: Arc::clone(&inner),
            next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_frames("session-1", Box::new(move |frame| {
            tx.send(frame).unwrap();
        }));
        inner.begin_terminal_recovery("session-1", "req");
        let route = |payload: Value| inner.route(&serde_json::to_vec(&json!({
            "type": "terminal.output", "sessionId": "session-1", "payload": proven_history(payload)
        })).unwrap());
        route(json!({"buffer":true,"tail":true,"requestId":"old","data":"stale"}));
        route(json!({"data":"重重界","bufferEnd":12,"outputSeq":8}));
        route(json!({"buffer":true,"tail":true,"requestId":"req","chunked":true,"snapshotId":"s","chunkIndex":1,"chunkCount":2,"data":"界","bufferEnd":11,"outputSeq":7}));
        route(json!({"buffer":true,"tail":true,"requestId":"req","chunked":true,"snapshotId":"s","chunkIndex":1,"chunkCount":2,"data":"界","bufferEnd":11,"outputSeq":7}));
        assert!(rx.try_recv().is_err());
        route(json!({"buffer":true,"tail":true,"requestId":"req","chunked":true,"snapshotId":"s","chunkIndex":0,"chunkCount":2,"data":"重重","screenData":"key","bufferEnd":11,"outputSeq":7}));
        let baseline = rx.try_recv().unwrap();
        assert_eq!(baseline.bytes, "重重界".as_bytes());
        assert_eq!(baseline.baseline.unwrap().unwrap().screen_data, "key");
        assert!(rx.try_recv().is_err(), "held live must wait for model acceptance");
        baseline.recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        inner.terminal_recoveries.lock().unwrap().get_mut("session-1").unwrap()
            .poll_ack(inner.terminal_outputs.lock().unwrap().get("session-1").unwrap());
        assert_eq!(rx.try_recv().unwrap().bytes, "界".as_bytes());
        route(json!({"data":"重重界","bufferEnd":12,"outputSeq":8}));
        route(json!({"buffer":true,"tail":true,"requestId":"req","data":"duplicate"}));
        route(json!({"data":"","screenData":"resize","bufferEnd":12,"outputSeq":9}));
        assert!(rx.try_recv().is_err());
        route(json!({"data":"界","bufferEnd":13,"outputSeq":10}));
        assert_eq!(rx.try_recv().unwrap().bytes, "界".as_bytes());
        route(json!({"data":"x","bufferEnd":14,"outputSeq":9}));
        let error = rx.try_recv().unwrap();
        assert!(matches!(error.baseline, Some(Err(_))));
    }

    #[test]
    fn terminal_output_recovery_retries_rejected_application_in_same_session() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(Arc::clone(&inner)));
        let controller = RemoteController {
            transport: transport.clone(), device_id: "device-1".into(),
            inner: inner.clone(), next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_recovery("session-1", Box::new(move |frame| {
            tx.send(frame).unwrap();
        }));
        let wait_request = |count: usize| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                let sent = transport.sent();
                if sent.len() >= count {
                    assert_eq!(sent[count - 1]["sessionId"], "session-1");
                    return sent[count - 1]["payload"]["requestId"].as_str().unwrap().to_owned();
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let route = |payload: Value| inner.route(&serde_json::to_vec(&json!({
            "type": "terminal.output", "sessionId": "session-1", "payload": proven_history(payload)
        })).unwrap());
        let baseline = |id: &str, end: u64, seq: u64| json!({
            "buffer":true, "tail":true, "requestId":id, "data":"history",
            "screenData":"key", "bufferEnd":end, "outputSeq":seq
        });
        let first = wait_request(1);
        route(baseline(&first, 10, 1));
        route(json!({"data":"old","bufferEnd":13,"outputSeq":2}));
        let first_frame = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        let first_ack = first_frame.recovery_ack.unwrap();
        assert!(rx.try_recv().is_err());
        assert!(first_ack.apply(|| Err("candidate rejected".into())).unwrap().is_err());
        assert!(rx.recv_timeout(Duration::from_secs(1)).unwrap().baseline.unwrap().is_err());
        route(json!({"data":"late","bufferEnd":17,"outputSeq":3}));
        let second = wait_request(2);
        assert_ne!(first, second);
        route(baseline(&first, 17, 3));
        route(json!({"data":"old","bufferEnd":13,"outputSeq":2}));
        route(baseline(&second, 17, 3));
        route(json!({"data":"new","bufferEnd":20,"outputSeq":4}));
        let frame = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(frame.baseline.unwrap().unwrap().buffer_end, 17);
        assert!(rx.try_recv().is_err());
        assert!(first_ack.apply(|| panic!("expired acceptance")).is_none());
        frame.recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap().bytes, b"new");
        assert!(rx.try_recv().is_err());
        assert_eq!(transport.sent().len(), 2);
        controller.unregister_terminal_output("session-1");
    }

    #[test]
    fn terminal_output_recovery_rejects_known_live_gap_before_candidate() {
        let mut recovery = TerminalRecovery::new("req");
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        recovery.accept("session-1", json!({"data":"gap","bufferEnd":20,"outputSeq":2}), &forward);
        recovery.accept("session-1", proven_history(json!({
            "buffer":true,"tail":true,"requestId":"req","data":"history",
            "screenData":"key","bufferEnd":7,"outputSeq":1
        })), &forward);
        let frame = rx.try_recv().unwrap();
        assert!(frame.baseline.unwrap().is_err());
        assert!(frame.recovery_ack.is_none());
    }

    #[test]
    fn t41_live_gap_after_accepted_baseline_requests_resync() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(inner.clone()));
        let controller = RemoteController {
            transport: transport.clone(), device_id: "device-1".into(),
            inner: inner.clone(), next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_recovery("session-1", Box::new(move |frame| tx.send(frame).unwrap()));
        let request = |index: usize| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(sent) = transport.sent().get(index) {
                    return sent["payload"]["requestId"].as_str().unwrap().to_owned();
                }
                assert!(Instant::now() < deadline, "missing recovery request {index}");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let route = |payload: Value| inner.route(&serde_json::to_vec(&json!({
            "type":"terminal.output", "sessionId":"session-1", "payload":proven_history(payload)
        })).unwrap());
        let first = request(0);
        route(json!({"buffer":true,"tail":true,"requestId":first,"data":"initial","screenData":"key","bufferEnd":7,"outputSeq":1}));
        rx.recv_timeout(Duration::from_secs(1)).unwrap().recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        route(json!({"data":"live","bufferEnd":11,"outputSeq":2}));
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap().bytes, b"live");
        route(json!({"data":"after","bufferEnd":23,"outputSeq":4}));
        let failed = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(failed.baseline.unwrap().is_err());
        assert!(failed.bytes.is_empty());
        let second = request(1);
        assert_ne!(first, second);
        route(json!({"buffer":true,"tail":true,"requestId":second,"data":"initiallivemissingafter","screenData":"key","bufferEnd":23,"outputSeq":4}));
        let recovered = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(recovered.bytes, b"initiallivemissingafter");
        recovered.recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        route(json!({"data":"after","bufferEnd":23,"outputSeq":4}));
        route(json!({"data":"new","bufferEnd":26,"outputSeq":5}));
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap().bytes, b"new");
        assert!(rx.try_recv().is_err());
        std::thread::sleep(Duration::from_millis(100));
        route(json!({"data":"end","bufferEnd":35,"outputSeq":7}));
        assert!(rx.recv_timeout(Duration::from_secs(1)).unwrap().baseline.unwrap().is_err());
        let third = request(2);
        assert_ne!(second, third);
        route(json!({"buffer":true,"tail":true,"requestId":third,"baselineFailed":true}));
        assert!(rx.recv_timeout(Duration::from_secs(1)).unwrap().baseline.unwrap().is_err());
        let fourth = request(3);
        assert_ne!(third, fourth);
        route(json!({"buffer":true,"tail":true,"requestId":fourth,"data":"initiallivemissingafternewmissedend","screenData":"key","bufferEnd":35,"outputSeq":7}));
        rx.recv_timeout(Duration::from_secs(1)).unwrap().recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        // A gap can arrive before the background task observes the accepted retry.
        route(json!({"data":"x","bufferEnd":40,"outputSeq":9}));
        assert!(rx.recv_timeout(Duration::from_secs(1)).unwrap().baseline.unwrap().is_err());
        let fifth = request(4);
        route(json!({"buffer":true,"tail":true,"requestId":fifth,"data":"initiallivemissingafternewmissedendmissx","screenData":"key","bufferEnd":40,"outputSeq":9}));
        rx.recv_timeout(Duration::from_secs(1)).unwrap().recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        controller.unregister_terminal_output("session-1");
        std::thread::sleep(Duration::from_millis(350));
        assert_eq!(transport.sent().len(), 5, "unregister must cancel idle recovery");
    }

    #[test]
    fn terminal_output_recovery_rejects_entire_inconsistent_held_batch() {
        let mut recovery = TerminalRecovery::new("req");
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        recovery.accept("session-1", proven_history(json!({
            "buffer":true,"tail":true,"requestId":"req","data":"history",
            "screenData":"key","bufferEnd":7,"outputSeq":1
        })), &forward);
        recovery.accept("session-1", json!({"data":"ok","bufferEnd":9,"outputSeq":2}), &forward);
        recovery.accept("session-1", json!({"data":"gap","bufferEnd":20,"outputSeq":3}), &forward);
        rx.try_recv().unwrap().recovery_ack.unwrap().apply(|| Ok(())).unwrap().unwrap();
        recovery.poll_ack(&forward);
        assert!(rx.try_recv().unwrap().baseline.unwrap().is_err());
        assert!(rx.try_recv().is_err(), "no prefix of an inconsistent held batch may escape");
    }

    #[test]
    fn terminal_output_recovery_fresh_model_accepts_proven_screen_once() {
        let mut recovery = TerminalRecovery::new("req");
        recovery.fresh_screen = true;
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        let mut screen = proven_history(json!({
            "buffer":true,"tail":true,"requestId":"req","data":"",
            "screenData":"key","bufferEnd":7,"outputSeq":1
        }));
        screen["historyScope"] = json!("screen");
        screen["historyProof"]["historyScope"] = json!("screen");
        screen["historyProof"]["primaryOriginComplete"] = json!(false);
        recovery.accept("session-1", screen.clone(), &forward);
        recovery.accept("session-1", screen, &forward);
        let frame = rx.try_recv().unwrap();
        assert!(frame.baseline.unwrap().is_ok());
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn terminal_output_recovery_refuses_a_screen_only_baseline() {
        let mut recovery = TerminalRecovery::new("req");
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        let mut payload = proven_history(json!({
            "buffer":true,"tail":true,"requestId":"req","data":"",
            "screenData":"key","bufferEnd":7,"outputSeq":1
        }));
        payload["historyScope"] = json!("screen");
        payload["historyProof"]["historyScope"] = json!("screen");
        payload["historyProof"]["primaryOriginComplete"] = json!(false);
        recovery.accept("session-1", payload, &forward);
        let frame = rx.try_recv().unwrap();
        let error = match frame.baseline.unwrap() {
            Ok(_) => panic!("a screen-only baseline is not installable here"),
            Err(error) => error,
        };
        assert!(error.contains("screen-only"), "{error}");
        assert!(frame.bytes.is_empty());
        assert!(rx.try_recv().is_err(), "nothing is installed or forwarded");
    }

    #[test]
    fn terminal_output_recovery_superseded_timer_and_queued_candidate_are_inert() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(inner.clone()));
        let controller = RemoteController {
            transport: transport.clone(), device_id: "device-1".into(),
            inner: inner.clone(), next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        let forward = tx.clone();
        controller.register_terminal_recovery("session-1", Box::new(move |frame| forward.send(frame).unwrap()));
        let request_id = |n: usize| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                let sent = transport.sent();
                if sent.len() > n {
                    return sent[n]["payload"]["requestId"].as_str().unwrap().to_owned();
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let route = |id: &str| inner.route(&serde_json::to_vec(&json!({
            "type":"terminal.output","sessionId":"session-1","payload":proven_history(json!({
                "buffer":true,"tail":true,"requestId":id,"data":"history",
                "screenData":"key","bufferEnd":7,"outputSeq":1
            }))
        })).unwrap());
        let first = request_id(0);
        route(&first);
        let expired = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        controller.register_terminal_recovery("session-1", Box::new(move |frame| tx.send(frame).unwrap()));
        let second = request_id(1);
        assert!(expired.recovery_ack.unwrap().apply(|| panic!("superseded baseline applied")).is_none());
        route(&first);
        assert!(rx.try_recv().is_err());
        route(&second);
        rx.recv_timeout(Duration::from_secs(1)).unwrap().recovery_ack.unwrap()
            .apply(|| Ok(())).unwrap().unwrap();
        // The original ten-second deadline must not fail or retry the second generation.
        assert!(rx.recv_timeout(Duration::from_millis(10_300)).is_err());
        assert_eq!(transport.sent().len(), 2);
        assert!(!inner.terminal_recoveries.lock().unwrap()["session-1"].failed);
        controller.unregister_terminal_output("session-1");
    }

    #[test]
    fn terminal_output_recovery_retry_budget_is_bounded() {
        let controller = RemoteController {
            transport: Arc::new(NoopTransport), device_id: "device-1".into(),
            inner: Arc::new(ControllerInner::default()), next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_recovery("session-1", Box::new(move |frame| tx.send(frame).unwrap()));
        for _ in 0..2 {
            assert!(rx.recv_timeout(Duration::from_secs(2)).unwrap().baseline.unwrap().is_err());
        }
        assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
        assert!(controller.inner.terminal_recoveries.lock().unwrap()["session-1"].failed);
        controller.unregister_terminal_output("session-1");
    }

    #[test]
    fn terminal_output_recovery_replacement_cancels_queued_baseline() {
        let mut first = TerminalRecovery::new("first");
        let (tx, rx) = mpsc::channel();
        let forward: RuntimeTerminalFrameForwarder = Box::new(move |frame| tx.send(frame).unwrap());
        first.accept("session-1", proven_history(json!({
            "buffer":true,"tail":true,"requestId":"first","data":"history",
            "screenData":"key","bufferEnd":7,"outputSeq":1
        })), &forward);
        let frame = rx.try_recv().unwrap();
        drop(first);
        assert!(frame.recovery_ack.unwrap().apply(|| panic!("cancelled transaction applied")).is_none());
    }

    #[test]
    fn terminal_output_ignores_screen_data_when_live_data_is_empty() {
        let inner = Arc::new(ControllerInner::default());
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "device-1".to_string(),
            inner: Arc::clone(&inner),
            next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_output(
            "session-1",
            Box::new(move |bytes| {
                let _ = tx.send(bytes);
            }),
        );

        inner.route(
            br#"{"type":"terminal.output","sessionId":"session-1","payload":{"data":"","screenData":"\u001b[2J\u001b[Hready"}}"#,
        );

        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err());
    }

    #[test]
    fn terminal_output_forwards_live_data_without_screen_data() {
        let inner = Arc::new(ControllerInner::default());
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "device-1".to_string(),
            inner: Arc::clone(&inner),
            next_id: AtomicU64::new(1),
        };
        let (tx, rx) = mpsc::channel();
        controller.register_terminal_output(
            "session-1",
            Box::new(move |bytes| {
                let _ = tx.send(bytes);
            }),
        );

        inner.route(
            br#"{"type":"terminal.output","sessionId":"session-1","payload":{"data":"history\n","screenData":"\u001b[2J\u001b[Htui"}}"#,
        );

        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            b"history\n"
        );
    }

    #[test]
    fn open_terminal_sends_project_and_worktree_scope() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(Arc::clone(&inner)));
        let controller = RemoteController {
            transport: transport.clone(),
            device_id: "device-1".to_string(),
            inner,
            next_id: AtomicU64::new(1),
        };

        let session_id = controller
            .open_terminal(&crate::terminal_pty::TerminalPtyConfig {
                vt_backend: codux_terminal_core::VtBackendKind::Ghostty,
                cwd: Some("/repo/worktree".to_string()),
                cols: Some(120),
                rows: Some(32),
                root_project_id: Some("project-1".to_string()),
                worktree_id: Some("worktree-1".to_string()),
                title: Some("Shell".to_string()),
                terminal_id: Some("terminal-1".to_string()),
                project_env: Some(HashMap::from([(
                    "API_BASE".to_string(),
                    "https://example.test".to_string(),
                )])),
                ..Default::default()
            })
            .expect("terminal created");

        assert_eq!(session_id, "session-1");
        let sent = transport.sent();
        let payload = sent[0].get("payload").expect("payload");
        assert!(payload.get("vtBackend").is_none());
        assert!(payload.get("vt_backend").is_none());
        assert!(!payload.to_string().contains("ghostty"));
        assert_eq!(
            sent[0].get("type").and_then(Value::as_str),
            Some(REMOTE_TERMINAL_CREATE)
        );
        assert_eq!(
            payload.get("projectId").and_then(Value::as_str),
            Some("project-1")
        );
        assert_eq!(
            payload.get("worktreeId").and_then(Value::as_str),
            Some("worktree-1")
        );
        assert_eq!(
            payload
                .get("projectEnv")
                .and_then(|env| env.get("API_BASE"))
                .and_then(Value::as_str),
            Some("https://example.test")
        );
    }

    #[test]
    fn list_terminals_requests_terminal_list() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(Arc::clone(&inner)));
        let controller = RemoteController {
            transport: transport.clone(),
            device_id: "device-1".to_string(),
            inner,
            next_id: AtomicU64::new(1),
        };

        let payload = controller.list_terminals().expect("terminal list");

        assert_eq!(
            payload
                .get("terminals")
                .and_then(Value::as_array)
                .and_then(|terminals| terminals.first())
                .and_then(|terminal| terminal.get("id"))
                .and_then(Value::as_str),
            Some("session-1")
        );
        let sent = transport.sent();
        assert_eq!(
            sent[0].get("type").and_then(Value::as_str),
            Some(REMOTE_TERMINAL_LIST)
        );
    }

    #[test]
    fn ai_stats_requests_project_and_worktree_scope() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(Arc::clone(&inner)));
        let controller = RemoteController {
            transport: transport.clone(),
            device_id: "device-1".to_string(),
            inner,
            next_id: AtomicU64::new(1),
        };

        controller
            .ai_stats("project-1", "worktree-1")
            .expect("AI stats");

        let sent = transport.sent();
        let payload = sent[0].get("payload").expect("payload");
        assert_eq!(
            sent[0].get("type").and_then(Value::as_str),
            Some(REMOTE_AI_STATS)
        );
        assert_eq!(
            payload.get("projectId").and_then(Value::as_str),
            Some("project-1")
        );
        assert_eq!(
            payload.get("worktreeId").and_then(Value::as_str),
            Some("worktree-1")
        );
    }

    #[test]
    fn close_terminal_lifts_session_id_to_envelope() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(Arc::clone(&inner)));
        let controller = RemoteController {
            transport: transport.clone(),
            device_id: "device-1".to_string(),
            inner,
            next_id: AtomicU64::new(1),
        };

        controller
            .close_terminal("session-1")
            .expect("terminal closed");

        let sent = transport.sent();
        assert_eq!(
            sent[0].get("type").and_then(Value::as_str),
            Some(REMOTE_TERMINAL_CLOSE)
        );
        assert_eq!(
            sent[0].get("sessionId").and_then(Value::as_str),
            Some("session-1")
        );
        assert_eq!(
            sent[0]
                .get("payload")
                .and_then(|payload| payload.get("sessionId"))
                .and_then(Value::as_str),
            Some("session-1")
        );
    }

    #[test]
    fn parse_pairing_ticket_decodes_host_payload() {
        // Mirror the host's `remote_pairing_payload` shape exactly.
        let payload = json!({
            "code": "1234",
            "secret": "s3cr3t",
            "pairingId": "pair-abc",
            "transports": [{ "kind": "iroh", "ticket": "ticket-blob", "relayAuthentication": "auth" }],
        });
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&payload).unwrap());
        let url = format!("codux://pair?payload={encoded}");

        let ticket = parse_pairing_ticket(&url).unwrap();
        assert_eq!(ticket.code, "1234");
        assert_eq!(ticket.secret, "s3cr3t");
        assert_eq!(ticket.pairing_id, "pair-abc");
        assert_eq!(ticket.transports.len(), 1);
        assert_eq!(ticket.transports[0].ticket, "ticket-blob");
        assert_eq!(ticket.transports[0].relay_authentication, "auth");

        // The bare base64url payload (no codux:// prefix) parses too.
        assert!(parse_pairing_ticket(&encoded).is_ok());
    }

    #[test]
    fn parse_pairing_ticket_rejects_incomplete() {
        let payload = json!({ "code": "1", "secret": "", "pairingId": "p", "transports": [] });
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&payload).unwrap());
        assert!(parse_pairing_ticket(&encoded).is_err());
    }

    #[test]
    fn parse_pairing_ticket_accepts_node_and_relay_without_ticket() {
        // The slim QR form: node id + relay url, no iroh endpoint ticket.
        let payload = json!({
            "code": "1234",
            "secret": "s3cr3t",
            "pairingId": "pair-abc",
            "transports": [{ "kind": "iroh", "nodeId": "node-x", "relayUrl": "https://relay.example/" }],
        });
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&payload).unwrap());
        let ticket = parse_pairing_ticket(&encoded).expect("slim ticket should parse");
        assert_eq!(ticket.transports[0].node_id, "node-x");
        assert_eq!(ticket.transports[0].relay_url, "https://relay.example/");
        assert!(ticket.transports[0].ticket.is_empty());
    }

    #[test]
    fn saved_host_from_confirmed_maps_reply() {
        // Mirror the host's `pairing.confirmed` payload shape.
        let payload = json!({
            "hostId": "host-1",
            "deviceId": "dev-1",
            "token": "device-token-1",
            "hostName": "Studio",
            "transports": [{ "kind": "iroh", "nodeId": "node-x", "relayUrl": "https://relay", "relayAuthentication": "" }],
        });
        let saved = saved_host_from_confirmed("dev-1", &payload);
        assert_eq!(saved.host_id, "host-1");
        assert_eq!(saved.host_name, "Studio");
        assert_eq!(saved.device_id, "dev-1");
        assert_eq!(saved.device_token, "device-token-1");
        assert_eq!(saved.transports.len(), 1);
        assert_eq!(saved.transports[0].node_id, "node-x");
        assert_eq!(saved.transports[0].relay_url, "https://relay");
    }

    #[test]
    fn route_matches_same_type_waiters_fifo() {
        let inner = ControllerInner::default();
        let (tx1, rx1) = mpsc::channel();
        let (tx2, rx2) = mpsc::channel();
        {
            let mut waiters = inner.waiters.lock().unwrap();
            waiters.push(Waiter {
                require_id: false,
                request_id: "1".to_string(),
                expect: REMOTE_FILE_LIST.to_string(),
                tx: tx1,
            });
            waiters.push(Waiter {
                require_id: false,
                request_id: "2".to_string(),
                expect: REMOTE_FILE_LIST.to_string(),
                tx: tx2,
            });
        }
        inner.route(br#"{"type":"file.list","payload":{"n":1}}"#);
        inner.route(br#"{"type":"file.list","payload":{"n":2}}"#);
        assert_eq!(
            rx1.recv_timeout(Duration::from_secs(1)).unwrap().unwrap()["n"],
            json!(1)
        );
        assert_eq!(
            rx2.recv_timeout(Duration::from_secs(1)).unwrap().unwrap()["n"],
            json!(2)
        );
    }

    #[test]
    fn route_matches_same_type_waiters_by_request_id() {
        let inner = ControllerInner::default();
        let (tx1, rx1) = mpsc::channel();
        let (tx2, rx2) = mpsc::channel();
        {
            let mut waiters = inner.waiters.lock().unwrap();
            waiters.push(Waiter {
                require_id: false,
                request_id: "request-1".to_string(),
                expect: REMOTE_FILE_LIST.to_string(),
                tx: tx1,
            });
            waiters.push(Waiter {
                require_id: false,
                request_id: "request-2".to_string(),
                expect: REMOTE_FILE_LIST.to_string(),
                tx: tx2,
            });
        }
        inner.route(br#"{"type":"file.list","requestId":"request-2","payload":{"n":2}}"#);
        inner.route(br#"{"type":"file.list","requestId":"request-1","payload":{"n":1}}"#);
        assert_eq!(
            rx1.recv_timeout(Duration::from_secs(1)).unwrap().unwrap()["n"],
            json!(1)
        );
        assert_eq!(
            rx2.recv_timeout(Duration::from_secs(1)).unwrap().unwrap()["n"],
            json!(2)
        );
    }

    #[test]
    fn memory_and_ai_session_send_correct_request_types() {
        let inner = Arc::new(ControllerInner::default());
        let transport = Arc::new(CapturingReplyTransport::new(Arc::clone(&inner)));
        let controller = RemoteController {
            transport: transport.clone(),
            device_id: "device-1".to_string(),
            inner,
            next_id: AtomicU64::new(1),
        };

        controller.memory_read("summary", json!({})).unwrap();
        controller.ai_session("detail", json!({})).unwrap();

        let sent = transport.sent();
        assert_eq!(sent[0]["type"], REMOTE_MEMORY_READ);
        assert_eq!(sent[1]["type"], REMOTE_AI_SESSION);
        assert!(
            sent.iter()
                .all(|envelope| envelope["requestId"].is_string())
        );
    }

    #[test]
    fn hosted_workspace_drain_leaves_unrelated_events_queued() {
        let inner = Arc::new(ControllerInner::default());
        inner.push_event(
            REMOTE_AI_STATS.to_string(),
            json!({ "projectId": "project-1" }),
        );
        inner.push_event(
            REMOTE_WORKTREE_UPDATED.to_string(),
            json!({ "projectId": "project-1" }),
        );
        inner.push_event(
            REMOTE_TERMINAL_STATUS.to_string(),
            json!({ "terminalId": "terminal-1" }),
        );
        inner.push_event(REMOTE_TERMINAL_LIST.to_string(), json!({ "terminals": [] }));
        let controller = RemoteController {
            transport: Arc::new(NoopTransport),
            device_id: "device-1".to_string(),
            inner,
            next_id: AtomicU64::new(1),
        };

        let updates = controller.drain_hosted_workspace_updates();

        assert_eq!(
            updates
                .iter()
                .map(|(kind, _)| kind.as_str())
                .collect::<Vec<_>>(),
            [REMOTE_WORKTREE_UPDATED, REMOTE_TERMINAL_LIST]
        );
        assert_eq!(controller.drain_pushed_ai_stats().len(), 1);
        assert_eq!(controller.drain_pushed_terminal_status().len(), 1);
    }
}
