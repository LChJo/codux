use super::terminal_dispatch::sanitized_remote_upload_name;
use super::*;
use codux_protocol::RemotePeerRoute;
use codux_remote_transport::RemotePeerEvent;

// Only terminal operations share a FIFO. Git, files and other synchronous
// control handlers must not block terminal input or transport.ping.
#[derive(Default)]
pub(super) struct IncomingMessages {
    state: Mutex<IncomingState>,
}

#[derive(Default)]
struct IncomingState {
    queues: HashMap<(u64, String, u64), VecDeque<RemoteEnvelope>>,
    device_epochs: HashMap<String, u64>,
}

impl IncomingMessages {
    fn epoch(&self, device: &str) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .device_epochs
            .get(device)
            .copied()
            .unwrap_or_default()
    }

    fn current(&self, device: &str, epoch: u64) -> bool {
        self.epoch(device) == epoch
    }

    fn push(&self, generation: u64, device: &str, epoch: u64, envelope: RemoteEnvelope) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if state.device_epochs.get(device).copied().unwrap_or_default() != epoch {
            return false;
        }
        let key = (generation, device.to_owned(), epoch);
        let start = !state.queues.contains_key(&key);
        state.queues.entry(key).or_default().push_back(envelope);
        start
    }

    fn pop(&self, generation: u64, device: &str, epoch: u64) -> Option<RemoteEnvelope> {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let key = (generation, device.to_owned(), epoch);
        let value = state.queues.get_mut(&key).and_then(VecDeque::pop_front);
        if value.is_none() {
            state.queues.remove(&key);
        }
        value
    }

    fn discard_device(&self, device: &str) {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let epoch = state.device_epochs.entry(device.to_owned()).or_default();
        *epoch = epoch.wrapping_add(1);
        state
            .queues
            .retain(|(_, queued_device, _), _| queued_device != device);
    }
}

impl RemoteHostRuntime {
    pub(super) fn enqueue_transport_message(
        self: &Arc<Self>,
        generation: u64,
        device: String,
        data: Vec<u8>,
    ) {
        self.enqueue_peer_message(generation, device, data, None)
    }

    fn handle_peer(self: &Arc<Self>, generation: u64, event: RemotePeerEvent) {
        let route = |peer_id| RemotePeerRoute {
            transport_generation: generation,
            peer_id,
        };
        match event {
            RemotePeerEvent::Message {
                peer_id,
                device_id,
                data,
            } => self.enqueue_peer_message(generation, device_id, data, Some(route(peer_id))),
            RemotePeerEvent::Closed { peer_id, device_id } => {
                let route = route(peer_id);
                {
                    let mut registry = self.managed_desktop.lock().unwrap();
                    registry.retire(&device_id, Some(route));
                    self.publish_desktop_counts(&registry);
                }
                if let Ok(mut guard) = self.receive_seq_by_device.lock() {
                    guard.remove(&(device_id.clone(), Some(route)));
                }
            }
        }
    }

    pub(super) fn route_active(&self, request: &RemoteEnvelope) -> bool {
        request
            .route
            .is_none_or(|r| self.peer_active(r, request.device_id.as_deref().unwrap_or_default()))
    }

    pub(super) fn peer_active(&self, route: RemotePeerRoute, device: &str) -> bool {
        route.transport_generation == self.connection_generation.load(Ordering::SeqCst)
            && self
                .transport
                .lock()
                .ok()
                .and_then(|t| t.clone())
                .is_some_and(|t| t.peer_active(route.peer_id, device))
    }

    pub(crate) fn retire_device(&self, device: &str) {
        self.authorization.refresh_after_persisted_write();
        self.managed_desktop.lock().unwrap().retire(device, None);
        let transport = self.transport.lock().ok().and_then(|t| t.clone());
        if let Some(t) = transport {
            t.retire_device(device)
        }
    }

    fn enqueue_peer_message(
        self: &Arc<Self>,
        generation: u64,
        device: String,
        data: Vec<u8>,
        route: Option<RemotePeerRoute>,
    ) {
        if generation != self.connection_generation.load(Ordering::SeqCst)
            || route.is_some_and(|r| !self.peer_active(r, &device))
        {
            return;
        }
        let epoch = self.incoming_messages.epoch(&device);
        // Apply the receive guard before independent handlers can overtake one
        // another. Terminal frames are then enqueued before any task is spawned.
        let Some(envelope) = self.prepare_transport_message(&device, &data, route) else {
            return;
        };
        let runtime = Arc::clone(self);
        if !is_terminal_kind(&envelope.kind) {
            crate::async_runtime::spawn_blocking(move || {
                if generation == runtime.connection_generation.load(Ordering::SeqCst)
                    && runtime.incoming_messages.current(&device, epoch)
                {
                    runtime.dispatch_transport_envelope(&device, envelope);
                }
            });
            return;
        }
        if !self
            .incoming_messages
            .push(generation, &device, epoch, envelope)
        {
            return;
        }
        crate::async_runtime::spawn_blocking(move || {
            while let Some(envelope) = runtime.incoming_messages.pop(generation, &device, epoch) {
                if generation == runtime.connection_generation.load(Ordering::SeqCst)
                    && runtime.incoming_messages.current(&device, epoch)
                {
                    runtime.dispatch_transport_envelope(&device, envelope);
                }
            }
        });
    }

    pub fn send_transport(
        &self,
        kind: &str,
        device_id: Option<&str>,
        session_id: Option<&str>,
        payload: Value,
    ) -> bool {
        self.send_transport_with_request_id(kind, device_id, session_id, None, payload)
    }

    pub(super) fn send_transport_with_request_id(
        &self,
        kind: &str,
        device_id: Option<&str>,
        session_id: Option<&str>,
        request_id: Option<&str>,
        payload: Value,
    ) -> bool {
        self.send_on_route(None, kind, device_id, session_id, request_id, payload)
    }

    pub(super) fn send_on_route(
        &self,
        route: Option<RemotePeerRoute>,
        kind: &str,
        device_id: Option<&str>,
        session_id: Option<&str>,
        request_id: Option<&str>,
        payload: Value,
    ) -> bool {
        let Some(data) =
            self.outgoing_transport_text(kind, device_id, session_id, request_id, payload)
        else {
            crate::runtime_trace::runtime_trace(
                "remote",
                &format!(
                    "send drop kind={kind} device={} reason=encode",
                    device_id.unwrap_or("")
                ),
            );
            return false;
        };
        let transport = self.transport.lock().ok().and_then(|value| value.clone());
        let Some(transport) = transport else {
            crate::runtime_trace::runtime_trace(
                "remote",
                &format!(
                    "send drop kind={kind} device={} reason=no_transport",
                    device_id.unwrap_or("")
                ),
            );
            return false;
        };
        let bytes = data.into_bytes();
        if bytes.len() > codux_remote_transport::IROH_MAX_FRAME_BYTES {
            crate::runtime_trace::runtime_trace(
                "remote",
                &format!("large_message kind={kind} bytes={}", bytes.len()),
            );
        }
        let ok = if let Some(route) = route {
            route.transport_generation == self.connection_generation.load(Ordering::SeqCst)
                && device_id.is_some_and(|d| {
                    transport.send_peer(
                        route.peer_id,
                        d,
                        bytes,
                        codux_protocol::is_terminal_stream_message(kind),
                    )
                })
        } else if codux_protocol::is_terminal_stream_message(kind) {
            transport.send_terminal(bytes, device_id)
        } else {
            transport.send(bytes, device_id)
        };
        if matches!(
            kind,
            REMOTE_PROJECT_SELECTED | REMOTE_PROJECT_LIST | REMOTE_TERMINAL_LIST | REMOTE_ERROR
        ) {
            crate::runtime_trace::runtime_trace(
                "remote",
                &format!(
                    "send kind={kind} device={} session={} ok={ok}",
                    device_id.unwrap_or(""),
                    session_id.unwrap_or("")
                ),
            );
        }
        ok
    }

    pub(super) fn spawn_transport_start(self: &Arc<Self>, generation: u64) {
        let runtime = Arc::clone(self);
        crate::async_runtime::spawn(async move {
            if let Err(error) = runtime.ensure_transport_ready(generation).await {
                if generation != runtime.connection_generation.load(Ordering::SeqCst) {
                    return;
                }
                let mut status = runtime.service().summary();
                status.status = "failed".to_string();
                status.message = error;
                status.pairing = runtime.snapshot().pairing;
                runtime.update_snapshot(status);
            }
        });
    }

    pub(super) fn spawn_transport_restart(
        self: &Arc<Self>,
        transport: Option<Arc<dyn RemoteTransport>>,
        generation: u64,
    ) {
        let runtime = Arc::clone(self);
        crate::async_runtime::spawn(async move {
            if let Some(transport) = transport {
                transport.shutdown().await;
            }
            if let Err(error) = runtime.ensure_transport_ready(generation).await {
                if generation != runtime.connection_generation.load(Ordering::SeqCst) {
                    return;
                }
                let mut status = runtime.service().summary();
                status.status = "failed".to_string();
                status.message = error;
                status.pairing = runtime.snapshot().pairing;
                runtime.update_snapshot(status);
            }
        });
    }

    pub(super) fn prepare_transport_reconnect_after_disconnect(
        &self,
        state_generation: u64,
    ) -> Option<(Option<Arc<dyn RemoteTransport>>, u64)> {
        let restart_generation = state_generation.checked_add(1)?;
        if self
            .connection_generation
            .compare_exchange(
                state_generation,
                restart_generation,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_err()
        {
            return None;
        }

        let transport = self.take_transport();
        let mut status = self.service().summary();
        status.pairing = self.snapshot().pairing;
        if !status.enabled {
            status.status = "stopped".to_string();
            status.message = "Remote Host stopped.".to_string();
            self.update_snapshot(status);
            return None;
        }
        status.status = "connecting".to_string();
        status.message = "Remote transport disconnected. Reconnecting...".to_string();
        self.update_snapshot(status);
        Some((transport, restart_generation))
    }

    pub(super) fn prepare_transport_for_pairing(
        &self,
    ) -> Result<(Option<Arc<dyn RemoteTransport>>, u64), String> {
        let mut status = self.service().summary();
        if !status.enabled {
            return Err("Remote Host is disabled.".to_string());
        }
        let generation = self.connection_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let transport = self.take_transport();
        status.status = "connecting".to_string();
        status.message = "Connecting remote transport...".to_string();
        status.pairing = None;
        status.pending_pairing_list.clear();
        status.pending_pairings = 0;
        self.update_snapshot(status);
        Ok((transport, generation))
    }

    pub(super) fn handle_transport_state(
        self: &Arc<Self>,
        state_generation: u64,
        device_id: String,
        state: String,
    ) {
        if state_generation != self.connection_generation.load(Ordering::SeqCst) {
            return;
        }
        if !device_id.trim().is_empty() {
            if state == "connected" {
                self.update_device_online(Some(&device_id), true);
            } else if matches!(state.as_str(), "closed" | "failed" | "disconnected") {
                self.incoming_messages.discard_device(&device_id);
                self.update_device_online(Some(&device_id), false);
                self.clear_remote_project_scope(Some(&device_id));
                self.remove_terminal_viewer(Some(&device_id));
            }
            return;
        }
        if matches!(state.as_str(), "closed" | "failed" | "disconnected") {
            crate::runtime_trace::runtime_trace(
                "remote",
                &format!("host_transport_disconnected state={state} generation={state_generation}"),
            );
            self.release_all_remote_viewports();
            if let Some((transport, restart_generation)) =
                self.prepare_transport_reconnect_after_disconnect(state_generation)
            {
                self.spawn_transport_restart(transport, restart_generation);
            }
        }
    }

    pub(super) fn take_transport(&self) -> Option<Arc<dyn RemoteTransport>> {
        {
            let mut registry = self.managed_desktop.lock().unwrap();
            registry.stop_transport();
            self.publish_desktop_counts(&registry);
        }
        self.transport
            .lock()
            .ok()
            .and_then(|mut value| value.take())
    }

    async fn ensure_transport_ready(self: &Arc<Self>, generation: u64) -> Result<(), String> {
        if self
            .transport
            .lock()
            .ok()
            .and_then(|value| value.clone())
            .is_some()
        {
            return Ok(());
        }

        let _guard = self.transport_start_lock.lock().await;
        if self
            .transport
            .lock()
            .ok()
            .and_then(|value| value.clone())
            .is_some()
        {
            return Ok(());
        }

        let mut summary = self.service().summary();
        if !summary.enabled {
            return Err("Remote Host is disabled.".to_string());
        }
        summary.status = "connecting".to_string();
        summary.message = "Connecting remote transport...".to_string();
        summary.pairing = self.snapshot().pairing;
        self.update_snapshot(summary);

        self.start_remote_transport(generation).await
    }

    pub(super) fn transport_candidates_snapshot(&self) -> Vec<RemoteTransportCandidate> {
        let settings = super::remote_settings_from_raw(&self.service().raw_settings());
        let relay = self
            .resolved_relay
            .lock()
            .ok()
            .and_then(|value| value.clone())
            .unwrap_or_else(|| remote_relay_url(&settings.relay_url));
        let transport = self.transport.lock().ok().and_then(|value| value.clone());
        transport
            .as_ref()
            .and_then(|transport| {
                let ticket = transport.iroh_endpoint_ticket().unwrap_or_default();
                transport
                    .iroh_candidate()
                    .map(|(node_id, relay_url)| (node_id, relay_url, ticket))
            })
            .map(|(node_id, relay_url, ticket)| {
                vec![
                    codux_protocol::iroh_transport_candidate_with_ticket_and_authentication(
                        relay,
                        node_id,
                        relay_url,
                        ticket,
                        settings.relay_authentication.trim(),
                    ),
                ]
            })
            .unwrap_or_default()
    }

    pub(super) async fn transport_candidates(&self) -> Vec<RemoteTransportCandidate> {
        self.transport_candidates_snapshot()
    }

    pub(super) async fn start_remote_transport(
        self: &Arc<Self>,
        generation: u64,
    ) -> Result<(), String> {
        crate::runtime_trace::runtime_trace(
            "remote",
            &format!("transport_start kind=iroh generation={generation}"),
        );
        let mut raw = self.service().raw_settings();
        let settings = self.service().register_host_in_raw_async(&mut raw).await?;
        self.service().save_raw_settings(&raw)?;
        if let Ok(mut resolved) = self.resolved_relay.lock() {
            *resolved = Some(settings.relay_url.clone());
        }
        let _ = self.service().refresh_devices_async().await;
        if generation != self.connection_generation.load(Ordering::SeqCst) {
            return Ok(());
        }
        let weak_for_message = Arc::downgrade(self);
        let weak_for_peer = Arc::downgrade(self);
        let weak_for_upload = Arc::downgrade(self);
        let weak_for_state = Arc::downgrade(self);
        let weak_for_pairing = Arc::downgrade(self);
        let weak_for_authorize = Arc::downgrade(self);
        let weak_for_web_tunnel = Arc::downgrade(self);
        let state_generation = generation;
        let transport = RemoteTransportFactory::connect_host(
            &settings,
            #[cfg(feature = "smoke-loopback")]
            self.smoke_loopback,
            Arc::new(move |device_id, data| {
                if let Some(runtime) = weak_for_message.upgrade() {
                    runtime.enqueue_transport_message(generation, device_id, data);
                }
            }),
            Arc::new(move |event| {
                if let Some(runtime) = weak_for_peer.upgrade() {
                    runtime.handle_peer(generation, event);
                }
            }),
            Arc::new(move |upload| {
                let Some(runtime) = weak_for_upload.upgrade() else {
                    return Err("remote runtime is not available".to_string());
                };
                runtime.handle_transport_upload(upload)
            }),
            Arc::new(move |device_id, state| {
                if let Some(runtime) = weak_for_state.upgrade() {
                    runtime.handle_transport_state(state_generation, device_id, state);
                }
            }),
            Arc::new(move |handshake| {
                weak_for_pairing
                    .upgrade()
                    .and_then(|runtime| runtime.handle_transport_pairing_request(handshake))
            }),
            Arc::new(move |device_id, device_token| {
                weak_for_authorize.upgrade().is_some_and(|runtime| {
                    runtime.is_authorized_device_token(Some(device_id), Some(device_token))
                })
            }),
            Some(Arc::new(move |request| {
                if let Some(runtime) = weak_for_web_tunnel.upgrade() {
                    runtime.authorize_web_tunnel_tcp_connect(request)
                } else {
                    Err("remote runtime is not available".to_string())
                }
            })),
        )
        .await?;
        if generation != self.connection_generation.load(Ordering::SeqCst) {
            transport.shutdown().await;
            return Ok(());
        }
        let transport_kind = transport.kind().as_str();
        if let Ok(mut current) = self.transport.lock() {
            *current = Some(transport);
        }
        let mut connected = self.service().summary();
        connected.status = "connected".to_string();
        connected.message = "Remote transport connected.".to_string();
        connected.pairing = self.snapshot().pairing;
        self.update_snapshot(connected);
        crate::runtime_trace::runtime_trace(
            "remote",
            &format!("transport_connected kind={transport_kind}"),
        );
        Ok(())
    }

    pub(super) fn handle_transport_message(self: Arc<Self>, device_id: String, data: Vec<u8>) {
        let Some(envelope) = self.prepare_transport_message(&device_id, &data, None) else {
            return;
        };
        self.dispatch_transport_envelope(&device_id, envelope);
    }

    fn prepare_transport_message(
        &self,
        device_id: &str,
        data: &[u8],
        route: Option<RemotePeerRoute>,
    ) -> Option<RemoteEnvelope> {
        let Ok(mut raw) = serde_json::from_slice::<RemoteEnvelope>(data) else {
            crate::runtime_trace::runtime_trace(
                "remote",
                &format!(
                    "drop incoming reason=decode device={device_id} bytes={}",
                    data.len()
                ),
            );
            return None;
        };
        // The transport has authenticated this identity. Never let an envelope
        // choose another device's input ledger, ownership lease, or reply route.
        if !device_id.trim().is_empty() {
            raw.device_id = Some(device_id.to_owned());
        }
        raw.route = route;
        let envelope = {
            if let Some(seq) = raw.seq {
                let Ok(mut received) = self.receive_seq_by_device.lock() else {
                    crate::runtime_trace::runtime_trace(
                        "remote",
                        &format!(
                            "drop incoming reason=sequence_lock device={device_id} kind={}",
                            raw.kind
                        ),
                    );
                    return None;
                };
                let guard = received
                    .entry((device_id.to_owned(), route))
                    .or_insert_with(|| RemoteSequenceGuard::new(128));
                if !guard.accept(&raw.kind, raw.session_id.as_deref(), Some(seq)) {
                    crate::runtime_trace::runtime_trace(
                        "remote",
                        &format!(
                            "drop incoming reason=duplicate_seq device={device_id} kind={} seq={seq}",
                            raw.kind
                        ),
                    );
                    return None;
                }
            }
            raw
        };
        Some(envelope)
    }

    fn dispatch_transport_envelope(self: &Arc<Self>, device_id: &str, envelope: RemoteEnvelope) {
        if !self.route_active(&envelope) {
            return;
        }
        crate::runtime_trace::runtime_trace(
            "remote",
            &format!(
                "recv kind={} transport_device={} envelope_device={} session={}",
                envelope.kind,
                device_id,
                envelope.device_id.as_deref().unwrap_or(""),
                envelope.session_id.as_deref().unwrap_or("")
            ),
        );
        self.update_device_online(envelope.device_id.as_deref(), true);
        self.handle_remote_envelope(envelope);
    }

    pub(super) fn handle_transport_upload(
        &self,
        upload: RemoteTransportUpload,
    ) -> Result<(), String> {
        let device_id = upload.device_id.trim();
        crate::runtime_trace::runtime_trace(
            "remote",
            &format!(
                "upload recv device={} session={} name={} bytes={}",
                device_id,
                upload.session_id,
                upload.name,
                upload.bytes.len()
            ),
        );
        if upload.session_id.trim().is_empty() {
            return Err("Terminal session is required.".to_string());
        }
        if upload.bytes.is_empty() || upload.bytes.len() > codux_protocol::REMOTE_BLOB_MAX_BYTES {
            return Err("Upload size is not supported.".to_string());
        }
        let name = sanitized_remote_upload_name(&upload.name);
        let kind = if upload.kind.trim().eq_ignore_ascii_case("image") {
            "image"
        } else {
            "file"
        };
        let path = self.write_terminal_upload_file(&upload.session_id, &name, &upload.bytes)?;
        crate::runtime_trace::runtime_trace(
            "remote",
            &format!(
                "upload stored device={} session={} path={}",
                device_id,
                upload.session_id,
                path.to_string_lossy()
            ),
        );
        self.finish_terminal_upload(Some(device_id), &upload.session_id, path, kind);
        Ok(())
    }

    pub(super) fn authorize_web_tunnel_tcp_connect(
        &self,
        request: WebTunnelTcpConnectRequest,
    ) -> Result<(), String> {
        if self.is_authorized_device_token(Some(&request.device_id), Some(&request.device_token)) {
            Ok(())
        } else {
            Err("device is not authorized".to_string())
        }
    }
}

#[cfg(test)]
mod incoming_tests {
    use super::*;

    fn message(kind: &str) -> RemoteEnvelope {
        serde_json::from_value(json!({"type": kind, "payload": {}})).unwrap()
    }

    #[test]
    fn terminal_input_ingress_is_fifo_with_one_worker_per_device() {
        let queues = IncomingMessages::default();
        assert!(queues.push(1, "phone", 0, message("text")));
        assert!(!queues.push(1, "phone", 0, message("left")));
        assert!(!queues.push(1, "phone", 0, message("text-after-left")));
        assert!(queues.push(1, "other", 0, message("independent")));
        for kind in ["text", "left", "text-after-left"] {
            assert_eq!(queues.pop(1, "phone", 0).unwrap().kind, kind);
        }
        assert!(queues.pop(1, "phone", 0).is_none());
        assert!(queues.push(1, "phone", 0, message("old-queued")));
        queues.discard_device("phone");
        assert!(!queues.current("phone", 0));
        assert!(queues.pop(1, "phone", 0).is_none());
        assert!(!queues.push(1, "phone", 0, message("old-worker")));
        assert!(queues.push(1, "phone", 1, message("new-worker")));
        // Completion of the old worker cannot remove or drain the new queue.
        assert!(queues.pop(1, "phone", 0).is_none());
        assert_eq!(queues.pop(1, "phone", 1).unwrap().kind, "new-worker");
        assert_eq!(queues.pop(1, "other", 0).unwrap().kind, "independent");
    }
}
