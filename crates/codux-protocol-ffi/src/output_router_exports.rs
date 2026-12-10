//! FFI surface for `RemoteTerminalOutputRouter`. The mobile app drives the
//! terminal output orchestration + render-path screen ops through this single
//! opaque handle instead of re-implementing the state machine in Dart.

use crate::common::{c_to_string, string_to_c};
use codux_terminal_core::RemoteTerminalOutputRouter;
use serde_json::{Value, json};
use codux_protocol::{TerminalHistoryProof, validate_terminal_history_proof};
use std::collections::{HashMap, HashSet, BTreeMap};
use std::ops::{Deref, DerefMut};
use std::ffi::c_char;
use std::ptr;

pub struct FfiOutputRouter {
    router: RemoteTerminalOutputRouter,
    pending: HashMap<String, ProofRecovery>,
    rejected: HashSet<String>,
    /// Sessions whose host explicitly refused to prove a baseline. They keep an
    /// empty screen plus authoritative live output instead of dying forever.
    degraded: HashSet<String>,
    max_buffer: usize,
    watermarks: HashMap<String, (usize, i64)>,
}

struct ProofRecovery {
    assembler: codux_terminal_core::TerminalBufferAssembler,
    proof: Option<TerminalHistoryProof>,
    snapshot_id: Option<String>,
    chunks: BTreeMap<u64, Value>,
    chunk_chars: usize,
    held: BTreeMap<i64, Value>,
}

impl ProofRecovery {
    fn new(max_buffer: usize) -> Self {
        Self { assembler: codux_terminal_core::TerminalBufferAssembler::new(max_buffer),
            proof: None, snapshot_id: None, chunks: BTreeMap::new(), chunk_chars: 0, held: BTreeMap::new() }
    }

    fn assemble(&mut self, session: &str, request: &str, payload: &Value) -> Result<Option<(TerminalHistoryProof, Value)>, &'static str> {
        if payload["baselineFailed"] == true { return Err("Host rejected terminal history recovery"); }
        let proof = validate_terminal_history_proof(session, request, payload)?;
        let snapshot_id = payload["snapshotId"].as_str().map(str::to_owned);
        if self.proof.as_ref().is_some_and(|p| p != &proof || self.snapshot_id != snapshot_id) {
            return Err("Mixed terminal history baseline proofs");
        }
        self.proof = Some(proof.clone());
        self.snapshot_id = snapshot_id;
        if payload["chunked"] == true {
            let index = payload["chunkIndex"].as_u64().ok_or("Invalid history chunk index")?;
            let count = payload["chunkCount"].as_u64().ok_or("Invalid history chunk count")?;
            let offset = payload["offset"].as_u64().ok_or("Invalid history chunk offset")?;
            if count == 0 || count > 512 || index >= count || offset > proof.buffer_length as u64
                || self.snapshot_id.as_deref().is_none_or(str::is_empty)
                || self.chunks.values().next().is_some_and(|old| old["chunkCount"] != payload["chunkCount"])
                || self.chunks.get(&index).is_some_and(|old| old != payload)
            { return Err("Conflicting history chunks"); }
            if index != 0 && (payload.get("screenData").is_some() || payload.get("screenWrappedRows").is_some()) {
                return Err("History keyframe must belong to the first chunk");
            }
            if !self.chunks.contains_key(&index) {
                self.chunk_chars = self.chunk_chars.saturating_add(payload["data"].as_str().unwrap_or_default().chars().count());
                if self.chunk_chars > proof.buffer_length { return Err("History chunks exceed the proven window"); }
                self.chunks.insert(index, payload.clone());
            }
        } else if !self.chunks.is_empty() || payload["offset"].as_u64() != Some(0) {
            return Err("Invalid terminal history offset");
        }
        let Some(result) = self.assembler.accept(session, payload.clone()).payload else { return Ok(None); };
        let mut offset = 0;
        for chunk in self.chunks.values() {
            if chunk["offset"].as_u64() != Some(offset) { return Err("Noncontiguous history chunks"); }
            offset += chunk["data"].as_str().unwrap_or_default().chars().count() as u64;
        }
        if result["data"].as_str().map(|s| s.chars().count()) != Some(proof.buffer_length) {
            return Err("Incomplete terminal history export");
        }
        Ok(Some((proof, result)))
    }
}

impl Deref for FfiOutputRouter {
    type Target = RemoteTerminalOutputRouter;
    fn deref(&self) -> &Self::Target { &self.router }
}
impl DerefMut for FfiOutputRouter {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.router }
}

impl FfiOutputRouter {
    fn reject_history(&mut self, session: &str, error: &str) -> Vec<Value> {
        self.pending.remove(session);
        self.rejected.insert(session.to_owned());
        self.degraded.remove(session);
        self.router.reject_proven_history(session);
        vec![json!({"kind":"historyRecoveryFailed", "sessionId":session, "error":error})]
    }

    /// The host explicitly refused to prove this baseline. Degrade to an empty
    /// screen plus live output instead of a permanently dead session: no
    /// unproven history is ever rendered, but authoritative live frames keep
    /// flowing and the host's real refusal reason reaches the viewer.
    fn degrade_history(&mut self, session: &str, message: &Value, active: Option<&str>) -> Vec<Value> {
        let payload = &message["payload"];
        let Some(recovery) = self.pending.remove(session) else {
            return self.reject_history(session, "Terminal history request expired");
        };
        // A refusal must never carry renderable history. Anything else stays a
        // hard integrity rejection.
        let refused_clean = payload["data"].as_str().is_some_and(str::is_empty)
            && payload.get("screenData").and_then(Value::as_str).map(str::is_empty).unwrap_or(true)
            && payload["chunked"] != true;
        if !refused_clean {
            return self.reject_history(session, "Refused terminal history carried renderable data");
        }
        let error = payload["baselineError"].as_str()
            .unwrap_or("Host rejected terminal history recovery").to_owned();
        // Seed the live watermark from the refused baseline so later frames
        // keep their continuity checks.
        if let (Some(end), Some(sequence)) = (
            payload["bufferEnd"].as_u64().and_then(|end| usize::try_from(end).ok()),
            payload["outputSeq"].as_i64(),
        ) {
            self.watermarks.insert(session.to_owned(), (end, sequence));
        }
        self.degraded.insert(session.to_owned());
        let mut effects: Vec<Value> = self.router.accept(message, active)
            .iter().map(|effect| effect.to_json()).collect();
        for (_, held) in recovery.held {
            effects.extend(self.router.accept(&held, active)
                .iter().map(|effect| effect.to_json()).collect::<Vec<Value>>());
        }
        // The host already refused this baseline. A resync cannot succeed, and
        // every attempt re-exports the whole history on the host.
        effects.retain(|effect| effect["kind"] != "requestBaselineResync");
        if active == Some(session) {
            effects.push(json!({"kind":"sessionUpdated", "sessionId":session}));
        }
        effects.push(json!({
            "kind":"historyRecoveryFailed", "sessionId":session, "error":error, "degraded":true,
        }));
        effects
    }

    /// Drop a live frame that cannot be proven continuous. A degraded session
    /// has no repair path, so it keeps its screen instead of blacking out.
    fn refuse_live(&mut self, session: &str, payload: &Value, error: &'static str) -> Vec<Value> {
        if self.degraded.contains(session) {
            return vec![json!({
                "kind":"ack", "sessionId":session,
                "outputSeq": payload["outputSeq"], "bufferLength": payload["bufferLength"],
            })];
        }
        self.reject_history(session, error)
    }

    fn start_buffer_request(&mut self, session: &str, request: &str, require: bool, reset: bool, replace: bool) -> bool {
        if !self.router.start_buffer_request(session, request, require, reset, replace) { return false; }
        self.pending.insert(session.to_owned(), ProofRecovery::new(self.max_buffer));
        self.rejected.remove(session);
        self.degraded.remove(session);
        true
    }

    fn bind_session(&mut self, session: &str, require: bool) {
        self.pending.remove(session);
        self.degraded.remove(session);
        self.router.bind_session(session, require);
    }

    fn remove_session(&mut self, session: &str) {
        self.pending.remove(session);
        self.rejected.remove(session);
        self.degraded.remove(session);
        self.watermarks.remove(session);
        self.router.remove_session(session);
    }

    fn reset_transient(&mut self) {
        for session in self.pending.keys() { self.rejected.insert(session.clone()); }
        self.pending.clear();
        self.router.reset_transient();
    }

    fn reset_session_transient(&mut self, session: &str, reset: bool) {
        if self.pending.remove(session).is_some() {
            self.rejected.insert(session.to_owned());
            self.router.reject_proven_history(session);
        } else {
            self.router.reset_session_transient(session, reset);
        }
    }

    fn reset_all(&mut self) {
        self.pending.clear();
        self.rejected.clear();
        self.degraded.clear();
        self.watermarks.clear();
        self.router.reset_all();
    }

    fn evict_inactive_sessions(&mut self, active: &str, max: usize) -> Vec<String> {
        let evicted = self.router.evict_inactive_sessions(active, max);
        for session in &evicted {
            self.pending.remove(session);
            self.rejected.remove(session);
            self.degraded.remove(session);
            self.watermarks.remove(session);
        }
        evicted
    }

    fn accept(&mut self, message: &Value, active: Option<&str>) -> Vec<Value> {
        let Some(session) = message["sessionId"].as_str() else { return Vec::new(); };
        let payload = &message["payload"];
        if payload["buffer"] != true {
            if let Some(recovery) = self.pending.get_mut(session) {
                if payload["data"].as_str().unwrap_or_default().is_empty() { return Vec::new(); }
                let Some(seq) = payload["outputSeq"].as_i64() else {
                    return self.reject_history(session, "Live output sequence unknown during history recovery");
                };
                if recovery.held.get(&seq).is_some_and(|old| old != message)
                    || recovery.held.len() >= 2048 && !recovery.held.contains_key(&seq) {
                    return self.reject_history(session, "Live output queue conflict during history recovery");
                }
                recovery.held.entry(seq).or_insert_with(|| message.clone());
                return Vec::new();
            }
            if self.rejected.contains(session) { return Vec::new(); }
            // A baseline-required binding may not yet have issued its request.
            if self.router.session_ref(session).is_some_and(|s| s.is_restoring_baseline()) {
                return Vec::new();
            }
            if let Some(&(previous, sequence)) = self.watermarks.get(session) {
                let data = payload["data"].as_str().unwrap_or_default();
                if !data.is_empty() {
                    let (Some(next), Some(seq)) = (
                        payload["bufferEnd"].as_u64().and_then(|n| usize::try_from(n).ok()),
                        payload["outputSeq"].as_i64(),
                    ) else { return self.refuse_live(session, payload, "Live output authority unavailable"); };
                    if next <= previous { return Vec::new(); }
                    if seq <= sequence || next.checked_sub(data.chars().count()).is_none_or(|start| start > previous) {
                        return self.refuse_live(session, payload, "Live output interval is discontinuous");
                    }
                    self.watermarks.insert(session.to_owned(), (next, seq));
                }
            }
            return self.router.accept(message, active).iter().map(|e| e.to_json()).collect();
        }
        let Some(request) = self.router.active_buffer_request_id(session).map(str::to_owned) else {
            if payload["requestId"].as_str().is_some() || self.rejected.contains(session) {
                return Vec::new(); // Expired or unsolicited correlated response.
            }
            return self.reject_history(session, "Unrequested terminal history");
        };
        if payload["requestId"].as_str().is_some_and(|id| id != request) { return Vec::new(); }
        // A host-declared refusal degrades instead of killing the session.
        if payload["baselineFailed"] == true {
            return self.degrade_history(session, message, active);
        }
        let Some(recovery) = self.pending.get_mut(session) else {
            return self.reject_history(session, "Terminal history request expired");
        };
        let (proof, assembled) = match recovery.assemble(session, &request, payload) {
            Ok(Some(value)) => value,
            Ok(None) => return if active == Some(session) {
                vec![json!({"kind":"loading","loading":true,"phase":"receiving"})]
            } else { Vec::new() },
            Err(error) => return self.reject_history(session, error),
        };
        let held = std::mem::take(&mut recovery.held);
        // A malformed held batch must not allow even the baseline to be installed.
        let mut end = proof.buffer_end;
        let mut sequence = proof.output_seq;
        for (seq, message) in &held {
            let data = message["payload"]["data"].as_str().unwrap_or_default();
            let Some(next) = message["payload"]["bufferEnd"].as_u64().and_then(|n| usize::try_from(n).ok()) else {
                return self.reject_history(session, "Live output watermark unknown during history recovery");
            };
            if next <= end { continue; }
            if *seq <= sequence || next.checked_sub(data.chars().count()).is_none_or(|start| start > end) {
                return self.reject_history(session, "Live output gap during history recovery");
            }
            sequence = *seq;
            end = next;
        }
        let Some(keyframe) = assembled["screenData"].as_str().filter(|key| !key.is_empty()) else {
            return self.reject_history(session, "Terminal history keyframe missing");
        };
        let Some(wraps) = assembled["screenWrappedRows"].as_array().and_then(|rows| rows.iter().map(Value::as_bool).collect::<Option<Vec<_>>>()) else {
            return self.reject_history(session, "Terminal history wrapped rows missing");
        };
        if proof.margin_rows != 0 || proof.margin_rows_below != 0 || wraps.len() != proof.rows {
            return self.reject_history(session, "Terminal history geometry mismatch");
        }
        let data = assembled["data"].as_str().unwrap_or_default();
        let screen_only = proof.history_scope == codux_protocol::TerminalHistoryScope::Screen;
        if screen_only && !data.is_empty() {
            return self.reject_history(session, "Screen-scoped terminal history carried data");
        }
        let installed = if screen_only {
            self.router.install_proven_screen(session, active, keyframe, &wraps,
                proof.buffer_end, proof.output_seq, proof.cols, proof.rows, &proof.session_instance_id)
        } else {
            self.router.install_proven_history(session, active, data, keyframe, &wraps,
                proof.buffer_end, proof.output_seq, proof.cols, proof.rows, &proof.session_instance_id)
        };
        let mut effects: Vec<Value> = match installed {
            Ok(effects) => effects.iter().map(|effect| effect.to_json()).collect(),
            Err(error) => return self.reject_history(session, error),
        };
        self.pending.remove(session);
        self.watermarks.insert(session.to_owned(), (end, sequence));
        let mut end = proof.buffer_end;
        for (_, message) in held {
            let next = message["payload"]["bufferEnd"].as_u64().unwrap() as usize;
            if next <= end { continue; }
            end = next;
            effects.extend(self.router.accept(&message, active).iter().map(|e| e.to_json()));
        }
        if screen_only {
            // The screen is installed and usable; only the history behind it
            // is missing. Report that without failing the session.
            effects.push(json!({
                "kind":"historyRecoveryFailed", "sessionId":session, "degraded":true, "screenOnly":true,
                "error": payload["historyNotice"].as_str()
                    .unwrap_or("Terminal history recovery unavailable: baseline missing, unsupported or incomplete"),
            }));
        }
        effects
    }
}

fn router_ref<'a>(router: *const FfiOutputRouter) -> Option<&'a FfiOutputRouter> {
    if router.is_null() {
        return None;
    }
    unsafe { router.as_ref() }
}

fn router_mut<'a>(router: *mut FfiOutputRouter) -> Option<&'a mut FfiOutputRouter> {
    if router.is_null() {
        return None;
    }
    unsafe { router.as_mut() }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_new(
    max_buffer_chars: i64,
    max_cached_chars: i64,
) -> *mut FfiOutputRouter {
    let max_buffer = usize::try_from(max_buffer_chars).unwrap_or(200_000);
    let max_cached = usize::try_from(max_cached_chars).unwrap_or(2_000_000);
    Box::into_raw(Box::new(FfiOutputRouter {
        router: RemoteTerminalOutputRouter::new(max_buffer, max_cached),
        pending: HashMap::new(), rejected: HashSet::new(), degraded: HashSet::new(),
        max_buffer, watermarks: HashMap::new(),
    }))
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_free(router: *mut FfiOutputRouter) {
    if router.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(router));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_accept(
    router: *mut FfiOutputRouter,
    message_json: *const c_char,
    active_session_id: *const c_char,
) -> *mut c_char {
    let Some(router) = router_mut(router) else {
        return string_to_c("[]");
    };
    let Some(message_json) = c_to_string(message_json) else {
        return string_to_c("[]");
    };
    let Ok(message) = serde_json::from_str::<Value>(&message_json) else {
        return string_to_c("[]");
    };
    let active = c_to_string(active_session_id);
    let effects = router.accept(&message, active.as_deref());
    string_to_c(Value::Array(effects).to_string())
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_bind_session(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
    require_baseline: bool,
) {
    if let (Some(router), Some(session_id)) = (router_mut(router), c_to_string(session_id)) {
        router.bind_session(&session_id, require_baseline);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_remove_session(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
) {
    if let (Some(router), Some(session_id)) = (router_mut(router), c_to_string(session_id)) {
        router.remove_session(&session_id);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_start_buffer_request(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
    request_id: *const c_char,
    require_baseline: bool,
    reset_assembler: bool,
    replace_active: bool,
) -> bool {
    let (Some(router), Some(session_id), Some(request_id)) = (
        router_mut(router),
        c_to_string(session_id),
        c_to_string(request_id),
    ) else {
        return false;
    };
    router.start_buffer_request(
        &session_id,
        &request_id,
        require_baseline,
        reset_assembler,
        replace_active,
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_evict_inactive(
    router: *mut FfiOutputRouter,
    active_session_id: *const c_char,
    max_sessions: i64,
) -> *mut c_char {
    let (Some(router), Some(active)) = (router_mut(router), c_to_string(active_session_id)) else {
        return string_to_c("[]");
    };
    let max = usize::try_from(max_sessions).unwrap_or(8);
    let evicted = router.evict_inactive_sessions(&active, max);
    string_to_c(Value::Array(evicted.into_iter().map(Value::String).collect()).to_string())
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_reset_transient(router: *mut FfiOutputRouter) {
    if let Some(router) = router_mut(router) {
        router.reset_transient();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_reset_session_transient(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
    reset_sequence: bool,
) {
    if let (Some(router), Some(session_id)) = (router_mut(router), c_to_string(session_id)) {
        router.reset_session_transient(&session_id, reset_sequence);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_reset_all(router: *mut FfiOutputRouter) {
    if let Some(router) = router_mut(router) {
        router.reset_all();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_content(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> *mut c_char {
    let (Some(router), Some(session_id)) = (router_ref(router), c_to_string(session_id)) else {
        return ptr::null_mut();
    };
    match router.content(&session_id) {
        Some(content) => string_to_c(content),
        None => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_has_cached_output(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> bool {
    match (router_ref(router), c_to_string(session_id)) {
        (Some(router), Some(session_id)) => router.has_cached_output(&session_id),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_buffer_offset(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> i64 {
    match (router_ref(router), c_to_string(session_id)) {
        (Some(router), Some(session_id)) => router.buffer_offset(&session_id) as i64,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_has_sequence_gap(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> bool {
    match (router_ref(router), c_to_string(session_id)) {
        (Some(router), Some(session_id)) => router.has_sequence_gap(&session_id),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_output_sequence(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> i64 {
    match (router_ref(router), c_to_string(session_id)) {
        (Some(router), Some(session_id)) => router.output_sequence(&session_id),
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_active_buffer_request_id(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> *mut c_char {
    let (Some(router), Some(session_id)) = (router_ref(router), c_to_string(session_id)) else {
        return ptr::null_mut();
    };
    match router.active_buffer_request_id(&session_id) {
        Some(request_id) => string_to_c(request_id),
        None => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_has_active_buffer_request(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> bool {
    match (router_ref(router), c_to_string(session_id)) {
        (Some(router), Some(session_id)) => router.has_active_buffer_request(&session_id),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_render_generation(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> i64 {
    match (router_ref(router), c_to_string(session_id)) {
        (Some(router), Some(session_id)) => router.render_generation(&session_id) as i64,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_screen_snapshot_json(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) -> *mut c_char {
    let (Some(router), Some(session_id)) = (router_ref(router), c_to_string(session_id)) else {
        return ptr::null_mut();
    };
    match router.screen_snapshot_json(&session_id) {
        Some(json) => string_to_c(json),
        None => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_request_images(
    router: *const FfiOutputRouter,
    session_id: *const c_char,
) {
    if let (Some(router), Some(session_id)) = (router_ref(router), c_to_string(session_id)) {
        router.request_images(&session_id);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_resize_screen(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
    cols: i64,
    rows: i64,
) {
    if let (Some(router), Some(session_id)) = (router_mut(router), c_to_string(session_id)) {
        let cols = usize::try_from(cols).unwrap_or(0);
        let rows = usize::try_from(rows).unwrap_or(0);
        router.resize_screen(&session_id, cols, rows);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_scroll_screen_pixels(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
    pixels: f64,
    cell_height: f64,
) {
    if let (Some(router), Some(session_id)) = (router_mut(router), c_to_string(session_id)) {
        router.scroll_screen_pixels(&session_id, pixels, cell_height);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn codux_output_router_settle_screen_pixel_scroll(
    router: *mut FfiOutputRouter,
    session_id: *const c_char,
) {
    if let (Some(router), Some(session_id)) = (router_mut(router), c_to_string(session_id)) {
        router.settle_screen_pixel_scroll(&session_id);
    }
}

#[cfg(test)]
mod history_proof_tests {
    use super::*;
    use serde_json::json;
    use std::ffi::CString;

    fn accept(router: *mut FfiOutputRouter, payload: Value) -> Value {
        let wire = CString::new(json!({"type":"terminal.output","sessionId":"s","payload":payload}).to_string()).unwrap();
        let session = CString::new("s").unwrap();
        let out = codux_output_router_accept(router, wire.as_ptr(), session.as_ptr());
        let result = serde_json::from_str(&c_to_string(out).unwrap()).unwrap();
        drop(unsafe { CString::from_raw(out) });
        result
    }

    #[test]
    fn mobile_history_proof_rejects_legacy_baseline_without_installing() {
        let router = codux_output_router_new(200000, 200000);
        let session = CString::new("s").unwrap();
        let request = CString::new("req").unwrap();
        assert!(codux_output_router_start_buffer_request(router, session.as_ptr(), request.as_ptr(), true, true, true));
        let effects = accept(router, json!({"buffer":true,"tail":true,"requestId":"req","data":"unknown","screenData":"key","bufferLength":7,"bufferEnd":7,"outputSeq":1}));
        assert!(effects.as_array().unwrap().iter().any(|e| e["kind"] == "historyRecoveryFailed"));
        assert!(router_ref(router).unwrap().content("s").is_none());
        codux_output_router_free(router);
    }
    fn window(host: &mut codux_terminal_core::HeadlessTerminalScreen, request: &str, raw_end: usize) -> codux_protocol::RemoteTerminalBufferWindow {
        let sample = host.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
        let history = sample.history.unwrap();
        let screen = sample.snapshot;
        let length = history.data.chars().count();
        codux_protocol::RemoteTerminalBufferWindow {
            history_proof: Some(TerminalHistoryProof {
                version: 1, session_id: "s".into(), session_instance_id: "instance".into(),
                request_id: request.into(), baseline_id: request.into(), cols: screen.cols, rows: screen.rows,
                margin_rows: screen.margin_rows, margin_rows_below: screen.margin_rows_below,
                buffer_end: raw_end, buffer_length: length, output_seq: 1,
                primary_origin_complete: sample.primary_origin_complete,
                line_limit_truncated: Some(history.line_limit_truncated), char_limit_truncated: Some(history.char_limit_truncated),
                history_scope: Default::default(),
            }),
            data: history.data, screen_data: Some(screen.data), screen_wrapped_rows: Some(screen.wrapped_rows),
            offset: 0, total_characters: length, buffer_end: Some(raw_end), truncated: false,
            output_seq: Some(1), request_id: Some(request.into()), tail: true, has_previous: false, baseline_failed: false,
        }
    }

    fn start(router: *mut FfiOutputRouter, request: &str) {
        let session = CString::new("s").unwrap();
        let request = CString::new(request).unwrap();
        assert!(codux_output_router_start_buffer_request(router, session.as_ptr(), request.as_ptr(), true, true, true));
    }

    fn has_effect(effects: &Value, kind: &str) -> bool {
        effects.as_array().unwrap().iter().any(|e| e["kind"] == kind)
    }

    #[test]
    fn mobile_history_proof_production_serialization_peer_matrix() {
        use codux_protocol::{protect_terminal_history, terminal_buffer_payloads};
        let mut host = codux_terminal_core::HeadlessTerminalScreen::new(80, 24, 2000);
        let raw = "RPT\r\n".repeat(42);
        host.process_replay(raw.as_bytes());

        // New host / legacy peer: no renderable history leaves the host gate.
        let mut unnegotiated = window(&mut host, "legacy", raw.chars().count());
        protect_terminal_history(&mut unnegotiated, None);
        let failed = terminal_buffer_payloads(&unnegotiated, 1, Some(64));
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0]["baselineFailed"], true);
        assert_eq!(failed[0]["data"], "");
        assert!(failed[0].get("screenData").is_none());

        // Old host fixture: the legacy serializer/consumer still accepts the
        // historical shape; the protected FFI entry refuses the same shape.
        let mut legacy = window(&mut host, "legacy", raw.chars().count());
        legacy.history_proof = None;
        let legacy_wire = terminal_buffer_payloads(&legacy, 1, Some(200000));
        let mut old = RemoteTerminalOutputRouter::new(200000, 200000);
        assert!(old.start_buffer_request("s", "legacy", true, true, true));
        old.accept(&json!({"type":"terminal.output","sessionId":"s","payload":legacy_wire[0]}), Some("s"));
        assert!(old.content("s").is_some());
        let router = codux_output_router_new(200000, 200000);
        start(router, "legacy");
        assert!(has_effect(&accept(router, legacy_wire[0].clone()), "historyRecoveryFailed"));
        assert!(router_ref(router).unwrap().content("s").is_none());

        // New/new: positive, chunked, held overlap/live and old request isolation.
        start(router, "req");
        let mut complete = window(&mut host, "req", raw.chars().count());
        protect_terminal_history(&mut complete, Some(1));
        assert!(!complete.baseline_failed);
        let payloads = terminal_buffer_payloads(&complete, 1, Some(64));
        assert!(payloads.len() > 1);
        assert_eq!(accept(router, legacy_wire[0].clone()), json!([]));
        assert_eq!(accept(router, json!({"data":"LIVE","outputSeq":2,"bufferEnd":raw.chars().count()+4})), json!([]));
        for (index, payload) in payloads.iter().rev().enumerate() {
            let effects = accept(router, payload.clone());
            if index + 1 < payloads.len() {
                assert!(!has_effect(&effects, "markBufferReceived"));
            } else {
                assert!(has_effect(&effects, "markBufferReceived"));
            }
        }
        let router_state = router_mut(router).unwrap();
        assert!(router_state.content("s").unwrap().contains("LIVE"));
        router_state.scroll_screen_pixels("s", 100.0, 20.0);
        let before = router_state.screen_snapshot_json("s").unwrap();
        let before_content = router_state.content("s").unwrap().to_owned();

        // A conflicting proof from another chunk cannot alter the old screen.
        start(router, "again");
        let mut another = window(&mut host, "again", raw.chars().count()+4);
        protect_terminal_history(&mut another, Some(1));
        let mut chunks = terminal_buffer_payloads(&another, 1, Some(64));
        assert!(chunks.len() > 1);
        accept(router, chunks[0].clone());
        chunks[1]["historyProof"]["baselineId"] = json!("wrong");
        let effects = accept(router, chunks[1].clone());
        assert!(has_effect(&effects, "historyRecoveryFailed"));
        assert!(!has_effect(&effects, "markBufferReceived"));
        assert!(!has_effect(&effects, "ack"));
        assert_eq!(router_ref(router).unwrap().screen_snapshot_json("s").unwrap(), before);
        assert_eq!(router_ref(router).unwrap().content("s").unwrap(), before_content);
        codux_output_router_free(router);
    }

    #[test]
    fn mobile_host_refusal_degrades_to_live_output() {
        let router = codux_output_router_new(200000, 200000);
        start(router, "req");
        let refused = json!({
            "buffer": true, "tail": true, "requestId": "req",
            "data": "", "offset": 0, "startOffset": 0, "bufferLength": 0,
            "truncated": false, "hasPrevious": false,
            "outputSeq": 5, "bufferEnd": 40,
            "baselineFailed": true,
            "baselineError": "Terminal history recovery unavailable: the host VT backend cannot prove retained history origin",
            "historyProof": {
                "version": 1, "sessionId": "s", "sessionInstanceId": "instance",
                "requestId": "req", "baselineId": "baseline", "cols": 80, "rows": 24,
                "marginRows": 0, "marginRowsBelow": 0, "bufferEnd": 40, "bufferLength": 0,
                "outputSeq": 5, "primaryOriginComplete": false,
                "lineLimitTruncated": false, "charLimitTruncated": false,
            },
        });
        let effects = accept(router, refused.clone());
        let failure = effects.as_array().unwrap().iter()
            .find(|effect| effect["kind"] == "historyRecoveryFailed")
            .expect("a host refusal must still be reported");
        assert_eq!(failure["degraded"], true);
        assert_eq!(
            failure["error"],
            "Terminal history recovery unavailable: the host VT backend cannot prove retained history origin"
        );
        // The host already refused; asking again only re-exports its history.
        assert!(!has_effect(&effects, "requestBaselineResync"));

        // Authoritative live output keeps flowing on the degraded session.
        accept(router, json!({"data":"LIVE-1","outputSeq":6,"bufferEnd":46}));
        assert!(router_ref(router).unwrap().content("s").unwrap().contains("LIVE-1"));

        // A frame that cannot be proven continuous is dropped, never fatal.
        let dropped = accept(router, json!({"data":"GAP","outputSeq":9,"bufferEnd":200}));
        assert!(has_effect(&dropped, "ack"));
        assert!(!has_effect(&dropped, "historyRecoveryFailed"));
        assert!(router_ref(router).unwrap().content("s").unwrap().contains("LIVE-1"));

        // A refusal that carries renderable history stays a hard rejection.
        start(router, "again");
        let mut dirty = refused.clone();
        dirty["requestId"] = json!("again");
        dirty["data"] = json!("unproven");
        let effects = accept(router, dirty);
        assert!(has_effect(&effects, "historyRecoveryFailed"));
        assert!(effects.as_array().unwrap().iter().all(|effect| effect["degraded"] != true));
        codux_output_router_free(router);
    }

    #[test]
    fn mobile_screen_only_baseline_installs_the_current_grid() {
        let router = codux_output_router_new(200000, 200000);
        start(router, "req");
        let payload = json!({
            "buffer": true, "tail": true, "requestId": "req",
            "data": "", "offset": 0, "startOffset": 0, "bufferLength": 0,
            "truncated": false, "hasPrevious": false,
            "outputSeq": 5, "bufferEnd": 40,
            "historyScope": "screen",
            "historyNotice": "Terminal history recovery unavailable: the host VT backend cannot prove retained history origin",
            "screenData": "\u{1b}[2J\u{1b}[HSCREEN-ONLY",
            "screenWrappedRows": [false, false, false, false],
            "historyProof": {
                "version": 1, "sessionId": "s", "sessionInstanceId": "instance",
                "requestId": "req", "baselineId": "baseline", "cols": 20, "rows": 4,
                "marginRows": 0, "marginRowsBelow": 0, "bufferEnd": 40, "bufferLength": 0,
                "outputSeq": 5, "primaryOriginComplete": false,
                "lineLimitTruncated": false, "charLimitTruncated": false,
                "historyScope": "screen",
            },
        });
        let effects = accept(router, payload.clone());
        assert!(has_effect(&effects, "markBufferReceived"));
        let notice = effects.as_array().unwrap().iter()
            .find(|effect| effect["kind"] == "historyRecoveryFailed")
            .expect("the missing history is still reported");
        assert_eq!(notice["degraded"], true);
        assert_eq!(notice["screenOnly"], true);
        assert!(notice["error"].as_str().unwrap().contains("cannot prove retained history origin"));

        // The host grid is authoritative and installed, at the host geometry.
        let snapshot: Value = serde_json::from_str(
            &router_ref(router).unwrap().screen_snapshot_json("s").unwrap()
        ).unwrap();
        let text: String = snapshot["cells"].as_array().unwrap().iter()
            .map(|cell| cell["text"].as_str().unwrap_or_default()).collect();
        assert!(text.contains("SCREEN-ONLY"), "the host grid is installed: {text}");
        assert_eq!(snapshot["cols"], 20);
        assert_eq!(snapshot["rows"], 4);
        // No history travelled, so none may be installed.
        assert!(router_ref(router).unwrap().content("s").is_none());

        // Live output keeps flowing on top of the installed screen.
        accept(router, json!({"data":"LIVE","outputSeq":6,"bufferEnd":44}));
        assert!(router_ref(router).unwrap().content("s").unwrap().contains("LIVE"));

        // A screen-scoped baseline that smuggles history stays a hard rejection.
        start(router, "again");
        let mut dirty = payload.clone();
        dirty["requestId"] = json!("again");
        dirty["historyProof"]["requestId"] = json!("again");
        dirty["data"] = json!("unproven");
        dirty["bufferLength"] = json!(8);
        dirty["historyProof"]["bufferLength"] = json!(8);
        let effects = accept(router, dirty);
        assert!(has_effect(&effects, "historyRecoveryFailed"));
        assert!(effects.as_array().unwrap().iter().all(|effect| effect["degraded"] != true));
        codux_output_router_free(router);
    }

}
