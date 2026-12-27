#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FavoriteCommandPasteError {
    Unavailable,
    MultilineUnsupported,
}

struct TerminalModel {
    handle: TerminalStateHandle,
    stdin_writer: Arc<Mutex<Box<dyn Write + Send>>>,
    session_event_rx: flume::Receiver<TerminalUiEvent>,
    events: VecDeque<TerminalInternalEvent>,
    pending_output: VecDeque<RuntimeTerminalOutput>,
    scrollback: usize,
    hosted_recovery_failed: bool,
    hosted_recovery_instance: Option<String>,
    hosted_recovery_watermark: Option<usize>,
    hosted_grid_generation: Option<u64>,
    received_output: bool,
    #[cfg(all(test, feature = "smoke-loopback"))]
    truncate_next_recovery_for_test: bool,
    output_flush_pending: bool,
    snapshot_dirty: bool,
    snapshot_publish_pending: bool,
    sync_output_depth: usize,
    sync_output_pending_notify: bool,
    sync_output_scan_tail: Vec<u8>,
    restored_bootstrap_active: bool,
    // A remote client (mobile, always dark-themed) owns the viewport; color
    // scheme queries must be answered for the renderer the user is actually
    // looking at, not the desktop theme.
    remote_viewer: bool,
    viewport_generation: u64,
    render_visible: bool,
    last_paint_sync: Option<Instant>,
    last_engine_resize_at: Option<Instant>,
    engine_resize_flush_pending: bool,
    color_scheme_state: TerminalColorSchemeState,
    notify_scan_tail: Vec<u8>,
    last_bell_at: Option<Instant>,
    title: Option<String>,
    exited: bool,
    focused: bool,
    colors: ColorPalette,
    paste_images_as_paths: bool,
    window_size: TerminalWindowSize,
    selection: SelectionState,
    // The text the user selected, independent of subsequent TUI redraws.
    // Only an explicit selection change replaces or clears this snapshot.
    selection_text: Option<String>,
    #[cfg(test)]
    written_bytes: Option<Arc<Mutex<Vec<u8>>>>,
    _reader_task: Task<()>,
}

#[derive(Clone)]
struct TerminalStateHandle {
    screen: Arc<Mutex<HeadlessTerminalScreen>>,
    snapshot: Arc<Mutex<TerminalContent>>,
    // Last dimensions requested from the screen engine. The published
    // snapshot lags behind the engine while publishes are queued, so resize
    // dedup must not compare against it.
    engine_dims: Arc<Mutex<(usize, usize)>>,
}

#[derive(Clone, Copy, Debug)]
enum TerminalInternalEvent {
    Resize { cols: usize, rows: usize },
    Scroll { lines: i32 },
    ScrollAbsolute { offset: usize },
}

impl TerminalModel {
    fn new<W>(
        stdin_writer: W,
        bytes_rx: TerminalOutputReceiver,
        session_event_rx: flume::Receiver<TerminalUiEvent>,
        session_event_wake_rx: flume::Receiver<()>,
        config: &TerminalConfig,
        restored_output: Option<TerminalOutputSnapshot>,
        cx: &mut Context<Self>,
    ) -> Self
    where
        W: Write + Send + 'static,
    {
        let stdin_writer: Arc<Mutex<Box<dyn Write + Send>>> =
            Arc::new(Mutex::new(Box::new(stdin_writer)));
        let screen = HeadlessTerminalScreen::new_with_backend(
            config.vt_backend,
            config.cols,
            config.rows,
            config.scrollback,
            None,
        );
        if let Some(reason) = screen.backend_fallback_reason() {
            codux_runtime::ai_runtime::runtime_log_line(
                "terminal",
                &format!(
                    "VT backend fallback source=desktop actual={:?} reason={}",
                    screen.backend_kind(),
                    reason.replace(['\r', '\n'], " ")
                ),
            );
        }
        let screen = Arc::new(Mutex::new(screen));
        // Transient engine events (OSC 52 stores, BEL) hop from the worker
        // thread to the UI thread, where clipboard and bell live.
        let (engine_event_tx, engine_event_rx) =
            flume::unbounded::<codux_terminal_core::TerminalScreenEvent>();
        screen.lock().set_event_sink(Arc::new(
            move |event: codux_terminal_core::TerminalScreenEvent| {
                let _ = engine_event_tx.send(event);
            },
        ));
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            while let Ok(event) = engine_event_rx.recv_async().await {
                if this
                    .update(cx, |model, cx| model.handle_engine_event(event, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let restored_bootstrap_active = restored_output
            .as_ref()
            .is_some_and(|restored_output| !restored_output.tail.is_empty());
        if let Some(restored_output) = restored_output.as_ref()
            && !restored_output.tail.is_empty()
        {
            screen
                .lock()
                .process_replay(restored_output.tail.as_bytes());
            codux_runtime::runtime_trace::runtime_trace(
                "terminal-restore",
                &format!(
                    "restored_bootstrap tail_bytes={} total_bytes={}",
                    restored_output.tail.len(),
                    restored_output.bytes
                ),
            );
        }
        // Seed the published content with correct dimensions only; blocking
        // here for a real snapshot would stall the UI thread behind the
        // restored-tail processing for every pane on a project switch. The
        // first paint publishes the real content asynchronously.
        let snapshot = TerminalContent::from_screen_snapshot(TerminalScreenSnapshot {
            cols: config.cols,
            rows: config.rows,
            total_lines: config.rows,
            ..TerminalScreenSnapshot::default()
        });
        let reader_task = cx.spawn(async move |this: WeakEntity<Self>, cx| {
            while let Ok(bytes) = bytes_rx.recv().await {
                if this
                    .update(cx, |model, cx| model.receive_output(bytes, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        // Owner-change / exit / error events arrive on a channel separate from
        // PTY output. The wake channel carries only a unit notification so the
        // foreground task is woken only for real UI events; the model then
        // drains the event queue synchronously, preserving resize-before-output
        // ordering without competing consumers on the event receiver.
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            while session_event_wake_rx.recv_async().await.is_ok() {
                if this
                    .update(cx, |model, cx| model.process_event_wake(cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        // Publish the real engine content (restored tail) right away: the
        // seeded published content is dimensions-only, and if any later
        // publish path stalls (no output, deferred sync state) the pane
        // must not sit on a blank seed.
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let _ = this.update(cx, |model, cx| model.schedule_snapshot_publish(cx));
        })
        .detach();

        Self {
            handle: TerminalStateHandle {
                screen,
                snapshot: Arc::new(Mutex::new(snapshot)),
                engine_dims: Arc::new(Mutex::new((config.cols, config.rows))),
            },
            stdin_writer,
            session_event_rx,
            events: VecDeque::new(),
            pending_output: VecDeque::new(),
            scrollback: config.scrollback,
            hosted_recovery_failed: false,
            hosted_recovery_instance: None,
            hosted_recovery_watermark: None,
            hosted_grid_generation: None,
            received_output: false,
            #[cfg(all(test, feature = "smoke-loopback"))]
            truncate_next_recovery_for_test: false,
            output_flush_pending: false,
            // The seeded published content is dimensions-only; the first
            // paint publishes the real screen.
            snapshot_dirty: true,
            snapshot_publish_pending: false,
            sync_output_depth: 0,
            sync_output_pending_notify: false,
            sync_output_scan_tail: Vec::new(),
            restored_bootstrap_active,
            remote_viewer: false,
            viewport_generation: 0,
            render_visible: false,
            last_paint_sync: None,
            last_engine_resize_at: None,
            engine_resize_flush_pending: false,
            color_scheme_state: TerminalColorSchemeState::default(),
            notify_scan_tail: Vec::new(),
            last_bell_at: None,
            title: None,
            exited: false,
            focused: false,
            colors: config.colors.clone(),
            paste_images_as_paths: config.paste_images_as_paths,
            window_size: TerminalWindowSize {
                num_lines: config.rows as u16,
                num_cols: config.cols as u16,
                cell_width: 1,
                cell_height: 1,
            },
            selection: SelectionState::default(),
            selection_text: None,
            #[cfg(test)]
            written_bytes: None,
            _reader_task: reader_task,
        }
    }

    fn enqueue_output(&mut self, frame: RuntimeTerminalOutput) {
        if frame.bytes.is_empty() && frame.baseline.is_none() {
            return;
        }
        if let Some(last) = self.pending_output.back_mut()
            && last.baseline.is_none() && frame.baseline.is_none()
            && last.replay == frame.replay
        {
            last.bytes.extend(frame.bytes);
        } else {
            self.pending_output.push_back(frame);
        }
    }

    fn take_pending_output(&mut self) -> Option<RuntimeTerminalOutput> {
        let mut frame = self.pending_output.pop_front()?;
        if frame.baseline.is_none() && frame.bytes.len() > TERMINAL_OUTPUT_MAX_BYTES_PER_FLUSH {
            let rest = frame.bytes.split_off(TERMINAL_OUTPUT_MAX_BYTES_PER_FLUSH);
            self.pending_output.push_front(RuntimeTerminalOutput {
                bytes: rest,
                replay: frame.replay,
                baseline: None,
                recovery_ack: None,
            });
        }
        Some(frame)
    }

    fn receive_output(&mut self, frame: RuntimeTerminalOutput, cx: &mut Context<Self>) {
        self.enqueue_output(frame);
        if self.output_flush_pending {
            return;
        }

        self.output_flush_pending = true;
        // Append to the pending buffer and drain at most one capped chunk now;
        // a large burst (session restore) keeps the remainder for the next
        // frame instead of processing everything synchronously.
        self.drain_pending_output(cx);
        self.schedule_pending_output_flush(cx);
    }

    /// Process up to [`TERMINAL_OUTPUT_MAX_BYTES_PER_FLUSH`] of the pending
    /// output. Returns true if bytes remained unprocessed (caller should keep
    /// the flush armed so the rest drains on the next frame).
    fn drain_pending_output(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(frame) = self.take_pending_output() else {
            return false;
        };
        if let Some(baseline) = frame.baseline {
            let apply = || {
                self.process_pending_events(cx);
                self.apply_model_events();
                baseline.and_then(|baseline| self.apply_verified_hosted_baseline(&frame.bytes, &baseline))
            };
            let result = if let Some(ack) = frame.recovery_ack {
                let Some(result) = ack.apply(apply) else { return !self.pending_output.is_empty(); };
                result
            } else {
                apply()
            };
            let was_failed = self.hosted_recovery_failed;
            self.hosted_recovery_failed = result.is_err();
            if let Err(error) = result {
                codux_runtime::runtime_trace::runtime_trace("terminal-restore", &error);
                self.title = Some(format!("Terminal recovery: {error}"));
            } else if was_failed {
                self.title = None;
            }
            self.snapshot_dirty = true;
            self.request_snapshot_publish(cx);
            self.notify_if_render_visible(cx);
        } else if !self.hosted_recovery_failed {
            self.process_output_bytes(&frame.bytes, frame.replay, cx);
        }
        !self.pending_output.is_empty()
    }

    fn apply_verified_hosted_baseline(
        &mut self,
        history: &[u8],
        baseline: &codux_runtime::runtime_terminal::RuntimeTerminalBaseline,
    ) -> Result<(), String> {
        let proof = baseline.history_proof.as_ref().ok_or("Host history integrity proof missing")?;
        let geometry = self.handle.screen.lock().snapshot();
        // A new empty model may install an independently proven current
        // grid. A rebind or retained bootstrap must prove all previous rows.
        let pristine = self.hosted_recovery_instance.is_none()
            && self.hosted_recovery_watermark.is_none()
            && !self.received_output
            && !self.restored_bootstrap_active
            && !geometry.input_mode.alternate_screen
            && geometry.total_lines == geometry.rows;
        let fresh_grid = proof.history_scope
            == codux_runtime::runtime_terminal::TerminalHistoryScope::Screen
            && pristine
            && history.is_empty()
            && proof.buffer_length == 0;
        let full_history = proof.history_scope
            == codux_runtime::runtime_terminal::TerminalHistoryScope::Full
            && proof.primary_origin_complete
            && proof.line_limit_truncated == Some(false)
            && proof.char_limit_truncated == Some(false);
        let retained = match proof.history_scope {
            codux_runtime::runtime_terminal::TerminalHistoryScope::Retained {
                generation,
                alternate,
            } => {
                if generation == 0
                    || proof.line_limit_truncated != Some(false)
                    || proof.char_limit_truncated != Some(false)
                    || !history.starts_with(b"\x1b[?1049l\x1b[0m\x1b[H")
                    || !baseline.screen_data.starts_with(if alternate {
                        "\x1b[?1049h"
                    } else {
                        "\x1b[?1049l"
                    })
                {
                    return Err("Incomplete or mismatched paired terminal grid".into());
                }
                Some(generation)
            }
            _ => None,
        };
        // The PTY resize and the initial snapshot can cross in flight. A new,
        // empty pane can adopt the host grid, but an existing pane must keep
        // its coordinate space for the retained-prefix checks below.
        if (proof.cols, proof.rows) != (geometry.cols, geometry.rows) {
            if !pristine {
                return Err(format!(
                    "Terminal grid mismatch: host {}x{}, pane {}x{}",
                    proof.cols, proof.rows, geometry.cols, geometry.rows
                ));
            }
            // Bound allocations before constructing a grid from peer dimensions.
            if !(2..=4096).contains(&proof.cols)
                || proof.rows == 0
                || proof.rows >= codux_runtime::terminal_pty::REMOTE_SCREEN_SCROLLBACK_CAP
                || proof.cols * proof.rows > 1_048_576
            {
                return Err("Host terminal grid exceeds supported dimensions".into());
            }
        }
        let history_chars = std::str::from_utf8(history)
            .map_err(|_| "Invalid baseline UTF-8")?
            .chars()
            .count();
        let same_instance = self.hosted_recovery_instance.as_ref()
            .is_none_or(|id| id == &proof.session_instance_id);
        let watermark_ok = self.hosted_recovery_watermark.is_none_or(|end| end <= proof.buffer_end);
        if proof.version != 1
            || !(fresh_grid || full_history || retained.is_some())
            || (self.hosted_recovery_instance.is_some() && retained != self.hosted_grid_generation)
            || proof.session_instance_id.is_empty()
            || proof.buffer_end != baseline.buffer_end || baseline.has_previous
            || history_chars != proof.buffer_length
            || baseline.screen_data.is_empty() || baseline.wrapped_rows.len() != proof.rows
            || proof.margin_rows != 0 || proof.margin_rows_below != 0
            || !same_instance || !watermark_ok
        {
            codux_runtime::runtime_trace::runtime_trace(
                "terminal-restore",
                &format!(
                    "proof rejected v={} scope={:?} pristine={pristine} pane={}x{} host={}x{} wraps={} empty_screen={} margins={}/{} history_chars={history_chars}/{} previous={} end_match={} origin={} truncated={:?}/{:?} instance_ok={} watermark_ok={watermark_ok} prior_generation={:?}",
                    proof.version, proof.history_scope, geometry.cols, geometry.rows, proof.cols,
                    proof.rows, baseline.wrapped_rows.len(), baseline.screen_data.is_empty(),
                    proof.margin_rows, proof.margin_rows_below, proof.buffer_length, baseline.has_previous,
                    proof.buffer_end == baseline.buffer_end, proof.primary_origin_complete,
                    proof.line_limit_truncated, proof.char_limit_truncated,
                    same_instance && !proof.session_instance_id.is_empty(), self.hosted_grid_generation,
                ),
            );
            return Err("Host history integrity proof is incomplete or mismatched".into());
        }
        self.apply_hosted_baseline(history, baseline)?;
        if fresh_grid {
            codux_runtime::runtime_trace::runtime_trace(
                "terminal-restore",
                &format!(
                    "installed visible grid only host={}x{} alternate={} history_unavailable=true",
                    proof.cols, proof.rows, baseline.screen_data.starts_with("\x1b[?1049h"),
                ),
            );
        }
        self.hosted_grid_generation = retained;
        self.hosted_recovery_instance = Some(proof.session_instance_id.clone());
        self.hosted_recovery_watermark = Some(proof.buffer_end);
        Ok(())
    }

    fn apply_hosted_baseline(
        &mut self,
        history: &[u8],
        baseline: &codux_runtime::runtime_terminal::RuntimeTerminalBaseline,
    ) -> Result<(), String> {
        #[cfg(all(test, feature = "smoke-loopback"))]
        let history = if std::mem::take(&mut self.truncate_next_recovery_for_test) {
            &[][..]
        } else { history };
        // Match TerminalStateHandle::resize's lock order and publish the new
        // dimensions only after the candidate passes every recovery check.
        let mut engine_dims = self.handle.engine_dims.lock();
        let mut screen = self.handle.screen.lock();
        let before = screen.snapshot();
        let (cols, rows) = baseline.history_proof.as_ref()
            .map(|proof| (proof.cols, proof.rows))
            .unwrap_or((before.cols, before.rows));
        // The verified entry point admits Screen only once, on a pristine
        // pane. The host intentionally omitted the hidden primary and all
        // history. buffer_end still identifies the next live byte interval.
        let screen_only = baseline.history_proof.as_ref().is_some_and(|proof| {
            proof.history_scope == codux_runtime::runtime_terminal::TerminalHistoryScope::Screen
                && proof.buffer_length == 0 && history.is_empty() && !baseline.has_previous
        });
        let mut candidate = HeadlessTerminalScreen::new_with_backend(
            screen.backend_kind(), cols, rows, self.scrollback, None,
        );
        candidate.rebuild_from_baseline(history, baseline.screen_data.as_bytes(), &baseline.wrapped_rows);
        if candidate.backend_kind() != screen.backend_kind() {
            return Err("Host baseline candidate backend changed".into());
        }
        if !screen_only && screen.backend_kind() == codux_terminal_core::VtBackendKind::Ghostty {
            // A host origin proof attests the input, not the capacity of the
            // receiving engine. Require the complete canonical export to
            // round-trip before installing a Ghostty recovery candidate.
            let replayed = candidate
                .baseline_snapshot_request(200000, 2000, None)
                .snapshot_with_integrity();
            if !replayed.history.is_some_and(|export| {
                !export.line_limit_truncated && !export.char_limit_truncated
                    && export.data.as_bytes() == history
            }) {
                return Err("Host baseline history cannot be retained exactly by Ghostty".into());
            }
        }
        let after = candidate.snapshot();
        if (after.cols, after.rows) != (cols, rows) {
            return Err("Host baseline could not be replayed at the requested dimensions".into());
        }
        let retained_alternate = baseline.history_proof.as_ref().is_some_and(|proof| {
            matches!(
                proof.history_scope,
                codux_runtime::runtime_terminal::TerminalHistoryScope::Retained {
                    alternate: true,
                    ..
                }
            )
        });
        let visible_alternate = screen_only && baseline.screen_data.starts_with("\x1b[?1049h");
        if baseline.history_proof.is_some()
            && after.input_mode.alternate_screen != (retained_alternate || visible_alternate)
        {
            return Err("Alternate-screen raw history is not proved".into());
        }
        let old_history = before.total_lines.saturating_sub(before.rows);
        let new_history = after.total_lines.saturating_sub(after.rows);
        // A saturated export or replay grid can have discarded its oldest
        // rows. Equal content at the new origin cannot prove continuity.
        let ambiguous_origin = after.total_lines >= codux_runtime::terminal_pty::REMOTE_SCREEN_SCROLLBACK_CAP
            || new_history >= self.scrollback;
        if baseline.history_proof.is_some() && ambiguous_origin {
            return Err("Host baseline exceeds the pane's provable history capacity".into());
        }
        let mut hidden_offset = None;
        let offset = if screen_only {
            if old_history != 0 || new_history != 0
                || candidate.primary_history().is_some_and(|(_, rows)| !rows.is_empty())
            {
                return Err("Screen-only baseline cannot carry scrollback".into());
            }
            0
        } else if retained_alternate {
            let (old_offset, old_rows) =
                screen.primary_history().ok_or("Missing primary history")?;
            let (_, rows) = candidate
                .primary_history()
                .ok_or("Missing paired primary grid")?;
            if rows.len() >= self.scrollback
                || rows.len().saturating_add(after.rows)
                    >= codux_runtime::terminal_pty::REMOTE_SCREEN_SCROLLBACK_CAP
                || !rows.starts_with(&old_rows)
            {
                return Err(
                    "Host baseline cannot preserve hidden primary scrollback prefix".into(),
                );
            }
            if old_offset != 0 {
                hidden_offset = Some(old_offset + rows.len() - old_rows.len());
            }
            0
        } else if after.input_mode.alternate_screen {
            // The host uses raw replay for alt-screen baselines. A suffix alone
            // cannot prove the hidden primary screen is reconstructible.
            if baseline.has_previous || std::str::from_utf8(history).map_err(|_| "Invalid baseline UTF-8")?.chars().count() != baseline.buffer_end {
                return Err("Host alternate-screen baseline does not retain the complete raw history".into());
            }
            0
        } else if before.input_mode.alternate_screen {
            let (old_offset, old_rows) = screen.primary_history()
                .ok_or("Cannot verify hidden primary history")?;
            let (_, new_rows) = candidate.primary_history()
                .ok_or("Cannot verify candidate primary history")?;
            if !old_rows.is_empty() && ambiguous_origin {
                return Err("Host baseline may have discarded the hidden primary scrollback origin".into());
            }
            if !new_rows.starts_with(&old_rows) {
                return Err("Host baseline no longer contains the hidden primary scrollback prefix".into());
            }
            if old_offset == 0 { 0 } else { old_offset + new_rows.len() - old_rows.len() }
        } else {
            if old_history > 0 && ambiguous_origin {
                return Err("Host baseline may have discarded the pane's scrollback origin".into());
            }
            if new_history < old_history {
                return Err("Host baseline retains less scrollback than the pane".into());
            }
            // Compare retained historical rows by position, never use text to
            // deduplicate output or select between repeated matching lines.
            for top in (0..old_history).step_by(before.rows.max(1)) {
                let old = screen.snapshot_at_offset_request(old_history - top).snapshot();
                let new = candidate.snapshot_at_offset_request(new_history - top).snapshot();
                let rows = before.rows.min(old_history - top);
                if !old.cells.iter().filter(|cell| cell.row < rows as i32)
                    .eq(new.cells.iter().filter(|cell| cell.row < rows as i32))
                    || old.wrapped_rows.get(..rows) != new.wrapped_rows.get(..rows)
                {
                    return Err("Host baseline no longer contains the pane's retained scrollback prefix".into());
                }
            }
            if before.display_offset == 0 { 0 } else {
                before.display_offset + new_history - old_history
            }
        };
        // Install into the existing screen/engine identity only after checking
        // the complete candidate. The screen lock excludes snapshot readers.
        if (before.cols, before.rows) != (cols, rows) {
            screen.resize(cols, rows);
            *engine_dims = (cols, rows);
            self.window_size.num_cols = cols as u16;
            self.window_size.num_lines = rows as u16;
            // Discard a throttled pre-attach resize. The next paint can
            // negotiate the local layout again if this pane owns the PTY.
            self.events.retain(|event| !matches!(event, TerminalInternalEvent::Resize { .. }));
            self.last_engine_resize_at = None;
        }
        screen.rebuild_with_primary_anchor(
            history,
            baseline.screen_data.as_bytes(),
            &baseline.wrapped_rows,
            hidden_offset.unwrap_or_default(),
        );
        screen.scroll_to_offset(offset);
        drop(screen);
        drop(engine_dims);
        if (before.cols, before.rows) != (cols, rows) {
            codux_runtime::runtime_trace::runtime_trace(
                "terminal-restore",
                &format!("initial host grid adopted pane={}x{} host={cols}x{rows}", before.cols, before.rows),
            );
        }
        self.restored_bootstrap_active = false;
        self.sync_output_depth = 0;
        self.sync_output_pending_notify = false;
        self.sync_output_scan_tail.clear();
        self.color_scheme_state.scan_tail.clear();
        self.notify_scan_tail.clear();
        self.snapshot_dirty = true;
        Ok(())
    }

    fn schedule_pending_output_flush(&mut self, cx: &mut Context<Self>) {
        let timer = cx.background_executor().clone();
        cx.spawn(async move |model: WeakEntity<Self>, cx| {
            timer.timer(TERMINAL_OUTPUT_FRAME_INTERVAL).await;
            let _ = model.update(cx, |model, cx| {
                model.output_flush_pending = false;
                model.flush_output(cx);
            });
        })
        .detach();
    }

    fn flush_output(&mut self, cx: &mut Context<Self>) {
        if self.pending_output.is_empty() {
            if self.process_pending_events(cx) || self.snapshot_dirty {
                self.request_snapshot_publish(cx);
                self.notify_if_render_visible(cx);
            }
            return;
        }

        let has_backlog = self.drain_pending_output(cx);
        if has_backlog {
            // More than one capped chunk is queued (e.g. a session restore);
            // keep the flush armed so the rest drains on subsequent frames
            // without blocking this one.
            self.output_flush_pending = true;
            self.schedule_pending_output_flush(cx);
        }
    }

    fn process_output_bytes(&mut self, bytes: &[u8], replay: bool, cx: &mut Context<Self>) {
        // Apply any pending viewport resize before parsing this output. A mobile
        // handoff resizes the PTY and the running TUI repaints for the new grid,
        // but the viewport event and the output bytes arrive on separate
        // channels. alacritty does not reflow the alt screen, so a repaint
        // parsed while our screen is still the old size lands misplaced (the
        // intermittently garbled TUI input box). Draining the viewport event and
        // flushing the resize first keeps our grid in lockstep with the PTY
        // before the bytes are parsed.
        let pending_event_notify = self.process_pending_events(cx);
        self.apply_model_events();
        let (sync_update, color_scheme_update, notifications) = self.process_output_data(bytes, replay);
        for notification in notifications {
            self.show_osc_notification(notification, cx);
        }
        trace_terminal_protocol_bytes(
            bytes,
            sync_update,
            self.sync_output_depth,
            color_scheme_update,
            self.color_scheme_state.updates_enabled,
        );
        self.trace_terminal_state_after_output(bytes.len());
        let event_should_notify = pending_event_notify | self.process_pending_events(cx);

        if self.sync_output_depth > 0 {
            self.sync_output_pending_notify = true;
            return;
        }

        let should_publish =
            sync_update.should_notify || event_should_notify || self.sync_output_pending_notify;
        self.sync_output_pending_notify = false;
        if should_publish || self.snapshot_dirty {
            self.request_snapshot_publish(cx);
        }
    }

    fn process_output_data(
        &mut self,
        bytes: &[u8],
        replay: bool,
    ) -> (SyncOutputUpdate, TerminalColorSchemeUpdate, Vec<TerminalOscNotification>) {
        self.replace_restored_bootstrap_before_output(bytes.len());
        if replay {
            // Historical bytes must not reach live query or notification scanners.
            self.received_output |= !bytes.is_empty();
            self.color_scheme_state.scan_tail.clear();
            self.notify_scan_tail.clear();
            self.sync_output_scan_tail.clear();
            self.handle.screen.lock().process_replay(bytes);
            self.snapshot_dirty = true;
            return (SyncOutputUpdate { should_notify: true, ..Default::default() },
                TerminalColorSchemeUpdate::default(), Vec::new());
        }
        let sync_update = self.update_synchronized_output_state(bytes);
        let color_scheme_update =
            update_terminal_color_scheme_state(bytes, &mut self.color_scheme_state);
        self.respond_to_color_scheme_queries(color_scheme_update.query_count);
        let notifications = scan_terminal_osc_notifications(bytes, &mut self.notify_scan_tail);
        self.process_bytes(bytes);
        (sync_update, color_scheme_update, notifications)
    }

    #[cfg(test)]
    fn process_output_bytes_for_test(&mut self, bytes: &[u8]) {
        self.replace_restored_bootstrap_before_output(bytes.len());
        self.process_bytes(bytes);
    }

    fn update_synchronized_output_state(&mut self, bytes: &[u8]) -> SyncOutputUpdate {
        update_synchronized_output_state(
            bytes,
            &mut self.sync_output_depth,
            &mut self.sync_output_scan_tail,
        )
    }

    fn trace_terminal_state_after_output(&self, bytes_len: usize) {
        if !terminal_trace_enabled() {
            return;
        }
        let content = self.live_snapshot();
        terminal_trace(&format!(
            "state bytes={} sync_depth={} cursor_visible={} cursor_row={} cursor_col={} cursor_shape={:?} display_offset={}",
            bytes_len,
            self.sync_output_depth,
            content.cursor.visible,
            content.cursor.row,
            content.cursor.col,
            content.cursor.shape,
            content.display_offset,
        ));
    }

    fn process_pending_events(&mut self, _cx: &mut Context<Self>) -> bool {
        let mut should_notify = false;
        while let Ok(event) = self.session_event_rx.try_recv() {
            if self.apply_ui_event(event) {
                should_notify = true;
            }
        }
        should_notify
    }

    fn process_event_wake(&mut self, cx: &mut Context<Self>) {
        let mut should_notify = self.process_pending_events(cx);
        should_notify |= self.apply_model_events();
        if should_notify {
            self.request_snapshot_publish(cx);
            self.notify_if_render_visible(cx);
        }
    }

    fn apply_ui_event(&mut self, event: TerminalUiEvent) -> bool {
        match event {
            TerminalUiEvent::Viewport {
                remote_owner,
                generation,
                cols,
                rows,
            } => {
                let scheme_changed = self.remote_viewer != remote_owner
                    && self.effective_scheme_is_dark()
                        != scheme_is_dark(remote_owner, &self.colors);
                self.remote_viewer = remote_owner;
                self.viewport_generation = generation;
                // While a remote client owns the viewport, the PTY is sized to
                // its grid and the running TUI repaints for that size. Adopt the
                // remote grid for our own screen so the TUI's repaint renders at
                // the size it was drawn for, instead of being misplaced in our
                // larger desktop grid (input box pushed mid-screen, the rows
                // below it blank). The desktop prepaint keeps our screen at this
                // size while the remote owns (it is no longer the local owner);
                // on release it reclaims and resizes back to the desktop grid.
                if remote_owner && cols > 0 && rows > 0 {
                    let (cols, rows) = (cols as usize, rows as usize);
                    if self.dimensions() != (cols, rows) {
                        self.window_size.num_cols = cols as u16;
                        self.window_size.num_lines = rows as u16;
                        self.events
                            .push_back(TerminalInternalEvent::Resize { cols, rows });
                    }
                }
                if scheme_changed && self.color_scheme_state.updates_enabled {
                    // Let the TUI re-adapt to the renderer that now owns
                    // the viewport (mobile is always dark).
                    self.write_color_scheme_report();
                }
                true
            }
            TerminalUiEvent::Exit => {
                self.exited = true;
                true
            }
            TerminalUiEvent::Error(message) => {
                self.title = Some(format!("Terminal error: {message}"));
                true
            }
            TerminalUiEvent::Reconnected => {
                self.exited = false;
                if !self.hosted_recovery_failed {
                    self.title = None;
                }
                true
            }
        }
    }

    fn process_bytes(&mut self, bytes: &[u8]) {
        self.received_output |= !bytes.is_empty();
        let before_selection = self.selection_range().zip(self.selected_text());
        self.handle.screen.lock().process(bytes);
        if let Some((range, text)) = before_selection {
            let content = self.live_snapshot();
            if selected_text_from_content(&content, range) != text
                && let Some(next_range) = find_selection_text_range(&content, &text)
            {
                self.selection.set_range(next_range);
            }
        }
        self.snapshot_dirty = true;
    }

    fn replace_restored_bootstrap_before_output(&mut self, bytes_len: usize) {
        if !self.restored_bootstrap_active {
            return;
        }
        let cols = self.window_size.num_cols as usize;
        let rows = self.window_size.num_lines as usize;
        self.handle.clear_screen();
        self.restored_bootstrap_active = false;
        self.snapshot_dirty = true;
        codux_runtime::runtime_trace::runtime_trace(
            "terminal-restore",
            &format!(
                "restored_bootstrap_replace first_bytes={} cols={} rows={}",
                bytes_len, cols, rows
            ),
        );
    }

    fn update_colors(&mut self, colors: ColorPalette) {
        let was_dark = self.colors.is_dark();
        let is_dark = colors.is_dark();
        self.colors = colors;
        if self.color_scheme_state.updates_enabled && was_dark != is_dark {
            self.write_color_scheme_report();
        }
    }

    fn update_config(&mut self, colors: ColorPalette, paste_images_as_paths: bool) {
        self.paste_images_as_paths = paste_images_as_paths;
        self.update_colors(colors);
    }

    fn respond_to_color_scheme_queries(&self, query_count: usize) {
        for _ in 0..query_count {
            self.write_color_scheme_report();
        }
    }

    fn write_color_scheme_report(&self) {
        self.write_bytes(terminal_color_scheme_report_for(
            self.effective_scheme_is_dark(),
        ));
    }

    fn handle_engine_event(
        &mut self,
        event: codux_terminal_core::TerminalScreenEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            codux_terminal_core::TerminalScreenEvent::ClipboardStore(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
            codux_terminal_core::TerminalScreenEvent::Bell => self.on_bell(),
        }
    }

    // TUIs can emit BEL bursts (one per rejected keystroke repeat); collapse
    // them to at most two beeps per second.
    fn on_bell(&mut self) {
        const BELL_MIN_INTERVAL: Duration = Duration::from_millis(500);
        if self
            .last_bell_at
            .is_some_and(|at| at.elapsed() < BELL_MIN_INTERVAL)
        {
            return;
        }
        self.last_bell_at = Some(Instant::now());
        terminal_bell_beep();
    }

    fn show_osc_notification(&self, notification: TerminalOscNotification, cx: &mut Context<Self>) {
        cx.defer(move |cx| {
            let Some(window) = cx.active_window() else {
                return;
            };
            let _ = window.update(cx, |_, window, cx| {
                let mut note =
                    gpui_component::notification::Notification::info(notification.body.clone());
                if let Some(title) = notification.title.clone() {
                    note = note.title(title);
                }
                window.push_notification(note, cx);
            });
        });
    }

    fn effective_scheme_is_dark(&self) -> bool {
        scheme_is_dark(self.remote_viewer, &self.colors)
    }

    fn remote_viewer(&self) -> bool {
        self.remote_viewer
    }

    fn viewport_generation(&self) -> u64 {
        self.viewport_generation
    }

    fn sync(&mut self, cx: &mut Context<Self>) -> TerminalContent {
        self.last_paint_sync = Some(Instant::now());
        self.process_pending_events(cx);
        self.apply_model_events();
        self.schedule_deferred_resize_flush(cx);
        self.schedule_snapshot_publish(cx);
        self.handle.snapshot()
    }

    fn set_render_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        if self.render_visible == visible {
            return;
        }
        self.render_visible = visible;
        if visible && self.snapshot_dirty {
            self.schedule_snapshot_publish(cx);
            cx.notify();
        }
    }

    // Output-driven publish requests go through here: snapshots are only
    // computed for terminals that are actually being painted. For hidden
    // panes (background worktrees, occluded windows) the snapshot stays
    // dirty without waking the window; when the view is shown again its
    // visibility transition/prepaint schedules the publish.
    fn request_snapshot_publish(&mut self, cx: &mut Context<Self>) {
        if !self.render_visible {
            return;
        }
        let painted_recently = self
            .last_paint_sync
            .is_some_and(|at| at.elapsed() < TERMINAL_PAINT_RECENCY);
        if painted_recently {
            self.schedule_snapshot_publish(cx);
        } else {
            cx.notify();
        }
    }

    fn apply_model_events(&mut self) -> bool {
        let mut snapshot_dirty = self.snapshot_dirty;
        let mut deferred_resize = None;
        while let Some(event) = self.events.pop_front() {
            match event {
                TerminalInternalEvent::Resize { cols, rows } => {
                    if self.engine_resize_throttled(cols, rows) {
                        deferred_resize = Some(event);
                    } else {
                        let applied = self.handle.resize(cols, rows);
                        if applied {
                            self.last_engine_resize_at = Some(Instant::now());
                        }
                        snapshot_dirty |= applied;
                    }
                }
                TerminalInternalEvent::Scroll { lines } => {
                    snapshot_dirty |= self.handle.scroll_display(lines);
                }
                TerminalInternalEvent::ScrollAbsolute { offset } => {
                    snapshot_dirty |= self.handle.scroll_to_offset(offset);
                }
            }
        }
        if let Some(event) = deferred_resize {
            self.events.push_back(event);
        }
        self.snapshot_dirty = snapshot_dirty;
        snapshot_dirty
    }

    // Column changes rewrap the whole scrollback; split/window drags emit
    // one per frame, so engine resizes are rate-limited. The deferred event
    // stays queued and is flushed by schedule_deferred_resize_flush.
    fn engine_resize_throttled(&self, cols: usize, rows: usize) -> bool {
        if *self.handle.engine_dims.lock() == (cols, rows) {
            return false;
        }
        self.last_engine_resize_at
            .is_some_and(|at| at.elapsed() < TERMINAL_ENGINE_RESIZE_THROTTLE)
    }

    fn schedule_deferred_resize_flush(&mut self, cx: &mut Context<Self>) {
        if self.engine_resize_flush_pending {
            return;
        }
        let has_resize = self
            .events
            .iter()
            .any(|event| matches!(event, TerminalInternalEvent::Resize { .. }));
        if !has_resize {
            return;
        }
        self.engine_resize_flush_pending = true;
        let timer = cx.background_executor().clone();
        cx.spawn(async move |model: WeakEntity<Self>, cx| {
            timer.timer(TERMINAL_ENGINE_RESIZE_THROTTLE).await;
            let _ = model.update(cx, |model, cx| {
                model.engine_resize_flush_pending = false;
                if model.apply_model_events() {
                    model.schedule_snapshot_publish(cx);
                    model.notify_if_render_visible(cx);
                }
                // Still throttled (another resize landed meanwhile): re-arm.
                model.schedule_deferred_resize_flush(cx);
            });
        })
        .detach();
    }

    #[cfg(test)]
    fn publish_snapshot_now(&mut self) -> TerminalContent {
        if self.apply_model_events() {
            self.handle.publish_snapshot();
            self.snapshot_dirty = false;
        }
        self.handle.snapshot()
    }

    fn schedule_snapshot_publish(&mut self, cx: &mut Context<Self>) {
        if !self.snapshot_dirty || self.snapshot_publish_pending || self.snapshot_publish_deferred()
        {
            return;
        }
        let request = self.handle.snapshot_request();
        self.snapshot_dirty = false;
        self.snapshot_publish_pending = true;
        let started_at = Instant::now();
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let snapshot = codux_runtime::async_runtime::spawn_blocking(move || request.snapshot())
                .await
                .ok();
            let _ = this.update(cx, |model, cx| {
                model.snapshot_publish_pending = false;
                let mut content_changed = false;
                if let Some(snapshot) = snapshot {
                    let elapsed = started_at.elapsed();
                    content_changed = model.publish_completed_snapshot(snapshot, elapsed);
                }
                if model.snapshot_dirty {
                    model.request_snapshot_publish(cx);
                }
                if content_changed {
                    model.notify_if_render_visible(cx);
                }
            });
        })
        .detach();
    }

    fn notify_if_render_visible(&self, cx: &mut Context<Self>) {
        if self.render_visible {
            cx.notify();
        }
    }

    fn publish_completed_snapshot(
        &mut self,
        snapshot: TerminalScreenSnapshot,
        elapsed: Duration,
    ) -> bool {
        if !self.events.is_empty() {
            self.apply_model_events();
        }
        let publish_deferred = self.snapshot_publish_deferred();
        let dirty_queued = self.snapshot_dirty;
        if self.should_skip_completed_snapshot(&snapshot, dirty_queued, publish_deferred) {
            self.snapshot_dirty = true;
            trace_snapshot_publish_result(
                "snapshot_publish_skip_stale",
                elapsed,
                snapshot.cols,
                snapshot.rows,
                snapshot.cells.len(),
                dirty_queued,
            );
            return false;
        }

        let (cols, rows, cells, content_changed) = self.handle.publish_screen_snapshot(snapshot);
        trace_snapshot_publish_result(
            "snapshot_publish_slow",
            elapsed,
            cols,
            rows,
            cells,
            dirty_queued,
        );
        content_changed
    }

    fn snapshot_publish_deferred(&self) -> bool {
        self.output_flush_pending
            || !self.pending_output.is_empty()
            || self.sync_output_depth > 0
    }

    fn should_skip_completed_snapshot(
        &self,
        snapshot: &TerminalScreenSnapshot,
        dirty_queued: bool,
        publish_deferred: bool,
    ) -> bool {
        if self.sync_output_depth > 0 {
            return true;
        }

        // Compare against the dims last requested from the engine, not the
        // window's target dims: while an engine resize is throttled during a
        // drag, snapshots at the current engine size are the freshest
        // content available and must keep publishing.
        let engine_dims = *self.handle.engine_dims.lock();
        if dirty_queued && (snapshot.cols, snapshot.rows) != engine_dims {
            return true;
        }

        !self.handle.snapshot.lock().cells.is_empty()
            && snapshot.cells.is_empty()
            && (dirty_queued || publish_deferred)
    }

    fn prepare_input_viewport(&mut self, cx: &mut Context<Self>) {
        if self.prepare_input_viewport_snapshot() {
            self.schedule_snapshot_publish(cx);
        }
    }

    #[cfg(test)]
    fn prepare_input_viewport_for_test(&mut self) {
        if self.prepare_input_viewport_snapshot() {
            self.handle.publish_snapshot();
            self.snapshot_dirty = false;
        }
    }

    fn prepare_input_viewport_snapshot(&mut self) -> bool {
        let mut snapshot_dirty = self.snapshot_dirty;
        let events = std::mem::take(&mut self.events);
        for event in events {
            match event {
                TerminalInternalEvent::Resize { cols, rows } => {
                    // Input preparation applies resizes immediately (typing
                    // implies the drag burst is over); stamp the throttle so
                    // a following frame doesn't double-resize.
                    let applied = self.handle.resize(cols, rows);
                    if applied {
                        self.last_engine_resize_at = Some(Instant::now());
                    }
                    snapshot_dirty |= applied;
                }
                TerminalInternalEvent::Scroll { .. }
                | TerminalInternalEvent::ScrollAbsolute { .. } => {}
            }
        }
        snapshot_dirty |= self.handle.scroll_to_bottom();
        // scroll_to_bottom judges "already at bottom" from the published
        // offset, which lags the engine while a publish is in flight; the
        // in-flight snapshot may capture a scrolled viewport, so republish
        // to be safe.
        snapshot_dirty |= self.snapshot_publish_pending;
        self.snapshot_dirty = snapshot_dirty;
        snapshot_dirty
    }

    #[cfg(test)]
    fn sync_for_test(&mut self) -> TerminalContent {
        self.publish_snapshot_now()
    }

    fn live_snapshot(&self) -> TerminalContent {
        TerminalContent::from_screen_snapshot(self.handle.screen.lock().snapshot())
    }

    fn mode(&self) -> TerminalInputMode {
        self.handle.live_input_mode()
    }

    fn snapshot(&self) -> TerminalContent {
        self.handle.snapshot()
    }

    fn osc_title(&self) -> Option<String> {
        if self.hosted_recovery_failed {
            return self.title.clone();
        }
        self.handle.snapshot.lock().title.clone()
    }

    fn current_ime_cursor_bounds(&self, layout: &TerminalLayoutMetrics) -> Option<Bounds<Pixels>> {
        let content = self.handle.snapshot();
        ime_cursor_bounds_from_content(&content, layout)
    }

    fn dimensions(&self) -> (usize, usize) {
        (
            self.window_size.num_cols as usize,
            self.window_size.num_lines as usize,
        )
    }

    fn scroll_display(&mut self, lines: i32) -> bool {
        self.events
            .push_back(TerminalInternalEvent::Scroll { lines });
        true
    }

    fn apply_pending_scroll_for_selection(&mut self) -> (bool, TerminalContent) {
        let before = self.handle.live_display_offset();
        if self.apply_model_events() {
            self.snapshot_dirty = true;
        }
        let content = self.live_snapshot();
        (content.display_offset != before, content)
    }

    // Absolute scrollbar targets: the delta is resolved on the engine
    // worker against the live offset, so a lagging published offset can't
    // compound the same distance across drag frames.
    fn scroll_to_display_offset(&mut self, offset: usize) -> bool {
        match self.events.back_mut() {
            Some(TerminalInternalEvent::ScrollAbsolute { offset: o }) => *o = offset,
            _ => self
                .events
                .push_back(TerminalInternalEvent::ScrollAbsolute { offset }),
        }
        true
    }

    /// Jump the viewport to the previous (-1) or next (+1) OSC 133 prompt
    /// mark. Returns false when no mark is available in that direction.
    fn jump_to_prompt(&mut self, direction: i32, cx: &mut Context<Self>) -> bool {
        let content = self.handle.snapshot();
        if content.prompt_marks.is_empty() || content.input_mode.alternate_screen {
            return false;
        }
        let history = content.total_lines.saturating_sub(content.screen_lines);
        let top = history.saturating_sub(content.display_offset);
        let target = if direction < 0 {
            content
                .prompt_marks
                .iter()
                .rev()
                .find(|&&mark| mark < top)
                .copied()
        } else {
            content
                .prompt_marks
                .iter()
                .find(|&&mark| mark > top)
                .copied()
        };
        let Some(target) = target else {
            return false;
        };
        self.scroll_to_display_offset(history.saturating_sub(target));
        if self.apply_model_events() {
            self.snapshot_dirty = true;
        }
        self.request_snapshot_publish(cx);
        cx.notify();
        true
    }

    fn start_selection(&mut self, point: TerminalSelectionPoint) {
        self.selection.start(point);
        self.selection_text = None;
    }

    fn update_selection(&mut self, point: TerminalSelectionPoint) {
        if self.selection.update(point) {
            self.capture_selection_text();
        }
    }

    fn extend_selection(&mut self, point: TerminalSelectionPoint) {
        let previous = self.selection_range();
        self.selection.extend(point);
        if self.selection_range() != previous {
            self.capture_selection_text();
        }
    }

    fn clear_selection(&mut self) {
        self.selection.clear();
        self.selection_text = None;
    }

    fn set_selection_range(&mut self, range: SelectionRange) {
        self.selection.set_range(range);
        self.capture_selection_text();
    }

    fn capture_selection_text(&mut self) {
        self.selection_text = self
            .selection_range()
            .map(|range| self.handle.selected_text_for_range(range))
            .filter(|text| !text.is_empty());
    }

    /// Wipe screen and scrollback but keep the prompt row (iTerm-style clear).
    fn clear_screen(&mut self) {
        self.handle.screen.lock().clear_keep_prompt();
        self.clear_selection();
        self.snapshot_dirty = true;
    }

    /// Case-insensitive single-line substring search over the whole buffer
    /// including scrollback, in buffer order.
    fn search_buffer(&self, query: &str, max_matches: usize) -> Vec<SelectionRange> {
        let query: Vec<char> = query.chars().collect();
        if query.is_empty() {
            return Vec::new();
        }
        let content = self.snapshot();
        search_content_ranges(&self.handle.screen, &content, &query, max_matches)
    }

    fn scroll_line_to_center(&mut self, line: i32) {
        let content = self.snapshot();
        let rows = content.screen_lines;
        let total = content.total_lines;
        let max_offset = total.saturating_sub(rows) as i64;
        let offset = (total as i64 - rows as i64 - line as i64 + (rows / 2) as i64)
            .clamp(0, max_offset) as usize;
        self.scroll_to_display_offset(offset);
    }

    /// Select the whole buffer including scrollback; returns the range so the
    /// view can mirror it into its render-side selection state.
    fn select_all(&mut self) -> SelectionRange {
        let content = self.snapshot();
        let range = SelectionRange {
            start: TerminalSelectionPoint { line: 0, col: 0 },
            end: TerminalSelectionPoint {
                line: content.total_lines.saturating_sub(1) as i32,
                col: content.columns,
            },
        };
        self.set_selection_range(range);
        range
    }

    /// Double-click: select the word under the cell. None on a blank cell, so
    /// the caller falls back to a plain caret.
    fn select_word_at(&mut self, point: TerminalSelectionPoint) -> Option<SelectionRange> {
        self.select_span(point, TerminalSelectionSpanKind::Word)
    }

    /// Triple-click: select the whole logical line, following soft wraps.
    fn select_line_at(&mut self, point: TerminalSelectionPoint) -> Option<SelectionRange> {
        self.select_span(point, TerminalSelectionSpanKind::Line)
    }

    // Word/line boundaries come from alacritty's own semantic + line search on
    // the live grid, so we inherit its canonical rules instead of guessing.
    fn select_span(
        &mut self,
        point: TerminalSelectionPoint,
        kind: TerminalSelectionSpanKind,
    ) -> Option<SelectionRange> {
        let span = self
            .handle
            .screen
            .lock()
            .selection_span(point.line, point.col, kind)?;
        let range = SelectionRange {
            start: TerminalSelectionPoint {
                line: span.start_line,
                col: span.start_col,
            },
            end: TerminalSelectionPoint {
                line: span.end_line,
                col: span.end_col,
            },
        };
        self.set_selection_range(range);
        Some(range)
    }

    fn selected_text(&self) -> Option<String> {
        self.selection_range()?;
        self.selection_text.clone()
    }

    fn selection_range(&self) -> Option<SelectionRange> {
        self.selection.range()
    }

    fn resize(&mut self, cols: usize, rows: usize, window_size: TerminalWindowSize) {
        let current = self.dimensions();
        self.window_size = window_size;
        if current == (cols, rows) {
            return;
        }
        match self.events.back_mut() {
            Some(TerminalInternalEvent::Resize { cols: c, rows: r }) => {
                *c = cols;
                *r = rows;
            }
            _ => self
                .events
                .push_back(TerminalInternalEvent::Resize { cols, rows }),
        }
    }

    fn write_bytes(&self, bytes: &[u8]) {
        let mut writer = self.stdin_writer.lock();
        let _ = writer.write_all(bytes);
        let _ = writer.flush();
    }

    #[cfg(test)]
    fn written_bytes_for_test(&self) -> Vec<u8> {
        self.written_bytes
            .as_ref()
            .map(|bytes| bytes.lock().clone())
            .unwrap_or_default()
    }

    fn paste_text(&self, text: &str) {
        // Read bracketed-paste from the live engine: the published snapshot
        // lags it, and an unbracketed multi-line paste into a shell executes
        // every line. Pastes are rare user actions, so the blocking worker
        // round-trip is acceptable.
        self.write_bytes(&codux_terminal_core::terminal_paste_input_bytes(
            text,
            self.handle.live_input_mode().bracketed_paste,
        ));
    }

    fn paste_favorite_command(
        &self,
        text: &str,
        writable: bool,
    ) -> Result<(), FavoriteCommandPasteError> {
        self.write_automation_input(text, writable)
    }

    fn write_automation_input(
        &self,
        text: &str,
        writable: bool,
    ) -> Result<(), FavoriteCommandPasteError> {
        if !writable || self.exited {
            return Err(FavoriteCommandPasteError::Unavailable);
        }
        let mode = self.handle.live_input_mode();
        if (text.contains('\n') || text.contains('\r')) && !mode.bracketed_paste {
            return Err(FavoriteCommandPasteError::MultilineUnsupported);
        }
        let bytes = codux_terminal_core::terminal_paste_input_bytes(text, mode.bracketed_paste);
        self.write_automation_bytes(&bytes)
    }

    fn submit_automation_input(&self, writable: bool) -> Result<(), FavoriteCommandPasteError> {
        if !writable || self.exited {
            return Err(FavoriteCommandPasteError::Unavailable);
        }
        self.write_automation_bytes(b"\r")
    }

    fn write_automation_bytes(&self, bytes: &[u8]) -> Result<(), FavoriteCommandPasteError> {
        let mut writer = self.stdin_writer.lock();
        writer
            .write_all(bytes)
            .and_then(|_| writer.flush())
            .map_err(|_| FavoriteCommandPasteError::Unavailable)?;
        Ok(())
    }

    fn report_focus_change(&self, focused: bool) {
        if !self.mode().focus_in_out {
            return;
        }
        self.write_bytes(if focused { b"\x1b[I" } else { b"\x1b[O" });
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    #[cfg(test)]
    fn new_for_test(cols: usize, rows: usize, scrollback: usize) -> Self {
        let (_session_event_tx, session_event_rx) = flume::unbounded();
        let written_bytes = Arc::new(Mutex::new(Vec::new()));
        let screen = Arc::new(Mutex::new(HeadlessTerminalScreen::new(
            cols, rows, scrollback,
        )));
        let snapshot = TerminalContent::from_screen_snapshot(screen.lock().snapshot());
        Self {
            handle: TerminalStateHandle {
                screen,
                snapshot: Arc::new(Mutex::new(snapshot)),
                engine_dims: Arc::new(Mutex::new((cols, rows))),
            },
            stdin_writer: Arc::new(Mutex::new(Box::new(TestTerminalWriter {
                bytes: written_bytes.clone(),
            }) as Box<dyn Write + Send>)),
            session_event_rx,
            events: VecDeque::new(),
            pending_output: VecDeque::new(),
            scrollback,
            hosted_recovery_failed: false,
            hosted_recovery_instance: None,
            hosted_recovery_watermark: None,
            hosted_grid_generation: None,
            received_output: false,
            #[cfg(all(test, feature = "smoke-loopback"))]
            truncate_next_recovery_for_test: false,
            output_flush_pending: false,
            snapshot_dirty: false,
            snapshot_publish_pending: false,
            sync_output_depth: 0,
            sync_output_pending_notify: false,
            sync_output_scan_tail: Vec::new(),
            restored_bootstrap_active: false,
            remote_viewer: false,
            viewport_generation: 0,
            render_visible: true,
            last_paint_sync: None,
            last_engine_resize_at: None,
            engine_resize_flush_pending: false,
            color_scheme_state: TerminalColorSchemeState::default(),
            notify_scan_tail: Vec::new(),
            last_bell_at: None,
            title: None,
            exited: false,
            focused: false,
            colors: ColorPalette::default(),
            paste_images_as_paths: true,
            window_size: TerminalWindowSize {
                num_lines: rows as u16,
                num_cols: cols as u16,
                cell_width: 1,
                cell_height: 1,
            },
            selection: SelectionState::default(),
            selection_text: None,
            written_bytes: Some(written_bytes),
            _reader_task: Task::ready(()),
        }
    }

    #[cfg(test)]
    fn new_for_test_with_restored_output(
        cols: usize,
        rows: usize,
        scrollback: usize,
        restored_output: TerminalOutputSnapshot,
    ) -> Self {
        let mut model = Self::new_for_test(cols, rows, scrollback);
        if !restored_output.tail.is_empty() {
            model
                .handle
                .screen
                .lock()
                .process_replay(restored_output.tail.as_bytes());
            model.handle.publish_snapshot();
            model.restored_bootstrap_active = true;
        }
        model
    }
}

#[cfg(test)]
struct TestTerminalWriter {
    bytes: Arc<Mutex<Vec<u8>>>,
}

#[cfg(test)]
impl Write for TestTerminalWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.bytes.lock().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl TerminalStateHandle {
    fn display_offset(&self) -> usize {
        self.snapshot.lock().display_offset
    }

    #[cfg(test)]
    fn input_mode(&self) -> TerminalInputMode {
        self.snapshot.lock().input_mode
    }

    fn live_input_mode(&self) -> TerminalInputMode {
        self.screen.lock().input_mode()
    }

    fn live_display_offset(&self) -> usize {
        self.screen.lock().display_offset()
    }

    fn snapshot(&self) -> TerminalContent {
        self.snapshot.lock().clone()
    }

    #[cfg(test)]
    fn publish_snapshot(&self) {
        let snapshot = self.screen.lock().snapshot();
        *self.snapshot.lock() = TerminalContent::from_screen_snapshot(snapshot);
    }

    fn snapshot_request(&self) -> HeadlessTerminalSnapshotRequest {
        // The desktop renderer only consumes cells; skip the ANSI repaint
        // string the worker would otherwise build per snapshot.
        self.screen.lock().snapshot_request(false)
    }

    // Returns (cols, rows, cell count, content changed). Skipping the
    // repaint when the content is unchanged keeps idle-but-noisy terminals
    // from re-shaping the whole viewport every output batch.
    fn publish_screen_snapshot(
        &self,
        snapshot: TerminalScreenSnapshot,
    ) -> (usize, usize, usize, bool) {
        let content = TerminalContent::from_screen_snapshot(snapshot);
        let stats = (content.columns, content.screen_lines, content.cells.len());
        let mut published = self.snapshot.lock();
        let content_changed = *published != content;
        *published = content;
        (stats.0, stats.1, stats.2, content_changed)
    }

    fn resize(&self, cols: usize, rows: usize) -> bool {
        let mut engine_dims = self.engine_dims.lock();
        if *engine_dims == (cols, rows) {
            return false;
        }
        *engine_dims = (cols, rows);
        self.screen.lock().resize(cols, rows);
        true
    }

    fn clear_screen(&self) {
        self.screen.lock().clear();
    }

    fn scroll_display(&self, lines: i32) -> bool {
        if lines == 0 {
            return false;
        }
        let mut screen = self.screen.lock();
        let before = screen.display_offset();
        screen.scroll_lines(lines);
        before != screen.display_offset()
    }

    fn scroll_to_offset(&self, offset: usize) -> bool {
        let mut screen = self.screen.lock();
        let before = screen.display_offset();
        screen.scroll_to_offset(offset);
        before != screen.display_offset()
    }

    fn scroll_to_bottom(&self) -> bool {
        let before = self.display_offset();
        self.screen.lock().scroll_to_bottom();
        before != 0
    }

    fn selected_text_for_range(&self, range: SelectionRange) -> String {
        let content = self.snapshot();
        if content_covers_selection_range(&content, range) {
            selected_text_from_content(&content, range)
        } else {
            selected_text_from_screen_range(&self.screen, &content, range)
        }
    }
}

fn trace_snapshot_publish_result(
    label: &str,
    elapsed: Duration,
    cols: usize,
    rows: usize,
    cells: usize,
    dirty_queued: bool,
) {
    if elapsed < TERMINAL_SNAPSHOT_PUBLISH_SLOW && !terminal_trace_enabled() {
        return;
    }
    codux_runtime::runtime_trace::runtime_trace(
        "terminal-render",
        &format!(
            "{label} elapsed_ms={} cols={} rows={} cells={} dirty_queued={}",
            elapsed.as_millis(),
            cols,
            rows,
            cells,
            dirty_queued
        ),
    );
}

fn selected_text_from_content(content: &TerminalContent, range: SelectionRange) -> String {
    let mut rows = Vec::new();
    for line in range.start.line..=range.end.line {
        let start_col = if line == range.start.line {
            range.start.col
        } else {
            0
        };
        let end_col = if line == range.end.line {
            range.end.col
        } else {
            content.columns
        };
        rows.push((
            selected_line_text(content, line, start_col, end_col),
            content.is_wrapped_line(line),
        ));
    }
    assemble_selected_rows(rows)
}

// Join selected rows, inserting a newline only at a hard line break. A
// soft-wrapped row continues on the next without one, so a visually single
// (wrapped) line copies as one line instead of gaining a stray newline.
fn assemble_selected_rows(rows: Vec<(String, bool)>) -> String {
    let last = rows.len().saturating_sub(1);
    let mut out = String::new();
    for (index, (text, wrapped)) in rows.into_iter().enumerate() {
        out.push_str(&text);
        if index != last && !wrapped {
            out.push('\n');
        }
    }
    out
}

fn selected_text_from_screen_range(
    screen: &Arc<Mutex<HeadlessTerminalScreen>>,
    fallback_content: &TerminalContent,
    range: SelectionRange,
) -> String {
    let mut rows = Vec::new();
    let mut line = range.start.line;
    let mut content = fallback_content.clone();
    while line <= range.end.line {
        if !content.line_in_snapshot(line) {
            let offset = display_offset_for_line(line, content.total_lines, content.screen_lines);
            let request = { screen.lock().snapshot_at_offset_request(offset) };
            content = TerminalContent::from_screen_snapshot(request.snapshot());
        }
        if !content.line_in_snapshot(line) {
            rows.push((String::new(), false));
            line = line.saturating_add(1);
            continue;
        }
        let chunk_end = content
            .last_snapshot_line()
            .unwrap_or(line)
            .min(range.end.line);
        for selected_line in line..=chunk_end {
            let start_col = if selected_line == range.start.line {
                range.start.col
            } else {
                0
            };
            let end_col = if selected_line == range.end.line {
                range.end.col
            } else {
                content.columns
            };
            rows.push((
                selected_line_text(&content, selected_line, start_col, end_col),
                content.is_wrapped_line(selected_line),
            ));
        }
        line = chunk_end.saturating_add(1);
    }
    assemble_selected_rows(rows)
}

fn content_covers_selection_range(content: &TerminalContent, range: SelectionRange) -> bool {
    content.line_in_snapshot(range.start.line) && content.line_in_snapshot(range.end.line)
}

// Walks the buffer chunk-wise like `selected_text_from_screen_range`, pulling
// scrollback snapshots on demand.
fn search_content_ranges(
    screen: &Arc<Mutex<HeadlessTerminalScreen>>,
    fallback_content: &TerminalContent,
    query: &[char],
    max_matches: usize,
) -> Vec<SelectionRange> {
    let mut matches = Vec::new();
    let total_lines = fallback_content.total_lines as i32;
    let mut line: i32 = 0;
    let mut content = fallback_content.clone();
    while line < total_lines && matches.len() < max_matches {
        if !content.line_in_snapshot(line) {
            let offset = display_offset_for_line(line, content.total_lines, content.screen_lines);
            let request = { screen.lock().snapshot_at_offset_request(offset) };
            content = TerminalContent::from_screen_snapshot(request.snapshot());
        }
        if !content.line_in_snapshot(line) {
            line = line.saturating_add(1);
            continue;
        }
        let chunk_end = content
            .last_snapshot_line()
            .unwrap_or(line)
            .min(total_lines - 1);
        for search_line in line..=chunk_end {
            search_line_ranges(&content, search_line, query, max_matches, &mut matches);
            if matches.len() >= max_matches {
                break;
            }
        }
        line = chunk_end.saturating_add(1);
    }
    matches
}

fn search_line_ranges(
    content: &TerminalContent,
    line: i32,
    query: &[char],
    max_matches: usize,
    matches: &mut Vec<SelectionRange>,
) {
    let row_cells = content
        .cells
        .iter()
        .filter(|cell| cell.line() == line)
        .collect::<Vec<_>>();
    let row_text = terminal_row_text(&row_cells);
    if row_text.len() < query.len() {
        return;
    }
    let mut start = 0;
    while start + query.len() <= row_text.len() {
        let hit = query
            .iter()
            .enumerate()
            .all(|(offset, query_char)| chars_eq_fold(row_text[start + offset].1, *query_char));
        if !hit {
            start += 1;
            continue;
        }
        let start_col = row_text[start].0;
        let (last_col, last_char) = row_text[start + query.len() - 1];
        matches.push(SelectionRange {
            start: TerminalSelectionPoint {
                line,
                col: start_col,
            },
            end: TerminalSelectionPoint {
                line,
                col: last_col.saturating_add(terminal_char_width(last_char)),
            },
        });
        if matches.len() >= max_matches {
            return;
        }
        start += query.len();
    }
}

fn chars_eq_fold(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

fn display_offset_for_line(line: i32, total_lines: usize, rows: usize) -> usize {
    let line = usize::try_from(line).unwrap_or(0);
    total_lines.saturating_sub(rows).saturating_sub(line)
}

fn selection_point_from_cell(
    point: TerminalCellPoint,
    content: &TerminalContent,
) -> TerminalSelectionPoint {
    TerminalSelectionPoint {
        line: content.line_for_display_row(point.row),
        col: point.col,
    }
}

fn selected_line_text(
    content: &TerminalContent,
    line: i32,
    start_col: usize,
    end_col: usize,
) -> String {
    let row_cells = content
        .cells
        .iter()
        .filter(|cell| cell.line() == line)
        .collect::<Vec<_>>();
    let row_text = terminal_row_text(&row_cells);
    row_text
        .into_iter()
        .filter(|(col, _)| *col >= start_col && *col < end_col)
        .map(|(_, ch)| ch)
        .collect()
}

fn find_selection_text_range(
    content: &TerminalContent,
    selected_text: &str,
) -> Option<SelectionRange> {
    let mut lines = selected_text.split('\n');
    let first_line = lines.next()?;
    if lines.next().is_some() || first_line.is_empty() {
        return None;
    }

    for line in content.line_for_display_row(0)
        ..=content.line_for_display_row(content.visible_rows().saturating_sub(1))
    {
        let row_cells = content
            .cells
            .iter()
            .filter(|cell| cell.line() == line)
            .collect::<Vec<_>>();
        let row_text = terminal_row_text(&row_cells);
        let chars = row_text.iter().map(|(_, ch)| *ch).collect::<String>();
        if let Some(byte_start) = chars.find(first_line) {
            let start_char = chars[..byte_start].chars().count();
            let end_char = start_char + first_line.chars().count();
            let start_col = row_text.get(start_char).map(|(col, _)| *col)?;
            let end_col = row_text
                .get(end_char.saturating_sub(1))
                .map(|(col, ch)| col.saturating_add(terminal_char_width(*ch)))?;
            return Some(SelectionRange {
                start: TerminalSelectionPoint {
                    line,
                    col: start_col,
                },
                end: TerminalSelectionPoint { line, col: end_col },
            });
        }
    }
    None
}
