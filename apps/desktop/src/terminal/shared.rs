// The GPUI app owns weak references only. A single model consumes the recovery
// transaction and live stream. Secondary views attach synchronously to its
// current state and have independent focus, selection and scroll positions.
#[derive(Default)]
struct HostedModelPool {
    entries: HashMap<(String, String), HostedModelRef>,
}
impl gpui::Global for HostedModelPool {}

struct HostedModelRef {
    model: WeakEntity<TerminalModel>,
    session: std::sync::Weak<Mutex<TerminalSessionBindingInner>>,
    connecting: Option<std::sync::Weak<dyn RuntimeTerminalController>>,
}

impl HostedModelRef {
    fn join(
        &self,
        controller: Option<&Arc<dyn RuntimeTerminalController>>,
    ) -> Option<(Entity<TerminalModel>, TerminalSessionBinding)> {
        let model = self.model.upgrade()?;
        let inner = self.session.upgrade()?;
        let mut current = inner.lock();
        let bound = current
            .hosted
            .as_ref()
            .map(|h| h.controller.clone())
            .or_else(|| self.connecting.as_ref()?.upgrade());
        if !matches!((&bound,controller), (Some(current),Some(next)) if Arc::ptr_eq(current,next)) {
            // A different authenticated connection must get a fresh baseline.
            return None;
        }
        if current.views.positions.is_empty() {
            return None;
        }
        let view = current.views.add();
        drop(current);
        Some((
            model,
            TerminalSessionBinding {
                inner,
                view: Some(view),
            },
        ))
    }
}

impl TerminalPane {
    pub(crate) fn pending_for_workspace(
        cx: &mut App,
        service: &codux_runtime::runtime_state::RuntimeService,
        config: TerminalPtyConfig,
        prefs: TerminalConfig,
        restored: Option<TerminalOutputSnapshot>,
    ) -> (Self, PendingTerminalAttach) {
        let Some((device, id)) = config
            .runtime_target
            .remote_device_id()
            .zip(config.terminal_id.as_deref())
        else {
            return Self::pending_with_restored_output(cx, config, prefs, restored);
        };
        let key = (device.to_string(), id.to_string());
        let controller = service
            .terminal_controller_for_target(&config.runtime_target)
            .ok()
            .flatten();
        let pool = cx.default_global::<HostedModelPool>();
        pool.entries.retain(|_, v| v.session.strong_count() != 0);
        if let Some((model, session)) = pool
            .entries
            .get(&key)
            .and_then(|v| v.join(controller.as_ref()))
        {
            let view = cx.new(|cx| TerminalView::from_model(model, session.clone(), prefs, cx));
            let pending = PendingTerminalAttach {
                joined: true,
                existing_only: true,
                session: session.clone(),
                output_tx: flume::unbounded().0,
                session_event_tx: flume::unbounded().0,
                session_event_wake_tx: flume::unbounded().0,
                terminal_id: Some(key.1),
                initial_layout_rx: mpsc::channel().1,
            };
            return (Self { view, session }, pending);
        }
        let (pane, pending) = Self::pending_with_restored_output(cx, config, prefs, restored);
        let entry = HostedModelRef {
            session: Arc::downgrade(&pane.session.inner),
            model: pane.view.read(cx).model.downgrade(),
            connecting: controller.as_ref().map(Arc::downgrade),
        };
        cx.default_global::<HostedModelPool>()
            .entries
            .insert(key, entry);
        (pane, pending)
    }

    pub(crate) fn pending_for_workspace_pty(
        cx: &mut App,
        service: &codux_runtime::runtime_state::RuntimeService,
        config: TerminalPtyConfig,
        prefs: TerminalConfig,
    ) -> (Self, PendingTerminalAttach) {
        Self::pending_for_workspace(cx, service, config, prefs, None)
    }
}

#[derive(Default)]
struct HostedPosition {
    selection: SelectionState,
    text: Option<String>,
    offset: usize,
    visible: bool,
}
#[derive(Default)]
struct HostedViewSet {
    positions: HashMap<uuid::Uuid, HostedPosition>,
    displayed: Option<uuid::Uuid>,
    owner: Option<uuid::Uuid>,
}
impl HostedViewSet {
    fn add(&mut self) -> uuid::Uuid {
        let id = uuid::Uuid::new_v4();
        self.positions.insert(
            id,
            HostedPosition {
                visible: true,
                ..Default::default()
            },
        );
        self.displayed.get_or_insert(id);
        id
    }
}

impl TerminalSessionBinding {
    fn stream_visible(&self, visible: bool) -> bool {
        let Some(id) = self.view else { return visible };
        let mut inner = self.inner.lock();
        if let Some(p) = inner.views.positions.get_mut(&id) {
            p.visible = visible
        }
        let any = inner.views.positions.values().any(|p| p.visible);
        drop(inner);
        if !visible {
            self.release_viewport();
        }
        any
    }

    fn take_viewport(&self, model: &mut TerminalModel) {
        let Some(id) = self.view else { return };
        let mut inner = self.inner.lock();
        if !inner.views.positions.contains_key(&id) {
            return;
        }
        inner.views.owner = Some(id);
        let previous = inner.views.displayed.replace(id);
        if previous == Some(id) {
            return;
        }
        if let Some(previous) = previous.and_then(|p| inner.views.positions.get_mut(&p)) {
            previous.selection = std::mem::take(&mut model.selection);
            previous.text = model.selection_text.take();
            previous.offset = model.handle.screen.lock().display_offset();
        }
        if let Some(next) = inner.views.positions.get_mut(&id) {
            model.selection = std::mem::take(&mut next.selection);
            model.selection_text = next.text.take();
            model.handle.screen.lock().scroll_to_offset(next.offset);
            model.snapshot_dirty = true;
        }
    }

    fn release_viewport(&self) {
        let Some(id) = self.view else { return };
        let mut inner = self.inner.lock();
        if inner.views.owner != Some(id) {
            return;
        }
        inner.views.owner = None;
        if let Some(hosted) = &inner.hosted
            && let Some(token) = hosted.stream
        {
            hosted
                .controller
                .release_stream_viewport(&hosted.session_id, token);
        }
    }

    fn may_resize(&self) -> bool {
        let Some(id) = self.view else { return true };
        let inner = self.inner.lock();
        inner.views.owner == Some(id)
            || (inner.views.owner.is_none()
                && inner.views.displayed == Some(id)
                && (inner.hosted.is_none() || inner.last_resize.is_none()))
    }

    fn inactive_position(&self) -> Option<(usize, Option<SelectionRange>)> {
        let id = self.view?;
        let inner = self.inner.lock();
        if inner.views.displayed == Some(id) {
            return None;
        }
        let p = inner.views.positions.get(&id)?;
        Some((p.offset, p.selection.range()))
    }

    fn remove_view(&self) {
        let Some(id) = self.view else { return };
        self.release_viewport();
        let mut inner = self.inner.lock();
        inner.views.positions.remove(&id);
        if inner.views.positions.is_empty() {
            if let Some(hosted) = inner.hosted.as_mut()
                && let Some(token) = hosted.stream.take()
            {
                hosted
                    .controller
                    .unbind_terminal_stream(&hosted.session_id, token);
            }
        }
    }
}

#[cfg(all(test, feature = "smoke-loopback"))]
impl TerminalPane {
    pub(crate) fn smoke_focus(&self, cx: &mut App, cols: u16, rows: u16) {
        let model = self.view.read(cx).model.clone();
        model.update(cx, |m, _| self.session.take_viewport(m));
        self.session.resize(cols, rows).unwrap();
    }
    pub(crate) fn smoke_view_count(&self) -> usize {
        self.session.inner.lock().views.positions.len()
    }
}

impl Drop for TerminalView {
    fn drop(&mut self) {
        self.session.remove_view();
    }
}

impl Drop for TerminalSessionBindingInner {
    fn drop(&mut self) {
        if let Some(hosted) = &self.hosted
            && let Some(token) = hosted.stream
        {
            hosted
                .controller
                .unbind_terminal_stream(&hosted.session_id, token);
        }
    }
}
