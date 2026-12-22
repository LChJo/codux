//! Editors are bound to the initiating view and its original connection.
//! A late result updates the editor itself, never the next window's modal.
use super::*;
use codux_runtime::remote::{
    DbExecute, DbQuery, MemoQuery, MemoUpdate, OperationQuery, OperationState, TaskMemo,
    WriteResult,
};
use gpui::{Entity, WeakEntity};
use gpui_component::WindowExt as _;

enum Document {
    Memo {
        target: MemoQuery,
        base: TaskMemo,
        newer: Option<TaskMemo>,
    },
    Sql {
        project: String,
        profile: String,
        read_only: bool,
    },
}

struct WorkspaceEditor {
    app: WeakEntity<CoduxApp>,
    service: RuntimeService,
    document: Document,
    input: Entity<InputState>,
    pending: Option<OperationQuery>,
    response: String,
    busy: bool,
    language: String,
}

impl CoduxApp {
    pub(super) fn show_task_memo(
        &mut self,
        project_id: String,
        task_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = MemoQuery {
            project_id,
            task_id,
        };
        let handle = window.window_handle();
        let service = self.runtime_service.clone();
        let generation = self.project_switch_generation;
        let task = target.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let result =
                codux_runtime::async_runtime::spawn_blocking(move || service.task_memo(task))
                    .await
                    .map_err(|e| e.to_string())
                    .and_then(|r| r);
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |app, cx| {
                    if app.machine.inactive()
                        || app.machine.disconnected
                        || app.project_switch_generation != generation
                    {
                        return;
                    }
                    match result {
                        Ok(base) => {
                            let title = app.text("remote.task.memo", "Task memo");
                            app.open_workspace_editor(
                                title,
                                Document::Memo {
                                    target,
                                    base,
                                    newer: None,
                                },
                                window,
                                cx,
                            );
                        }
                        Err(message) => app.show_toast(message, cx),
                    }
                });
            });
        })
        .detach();
    }

    pub(super) fn show_workspace_sql(
        &mut self,
        profile: DBProfileSummary,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .state
            .selected_project
            .as_ref()
            .is_none_or(|p| p.id != profile.project_id)
        {
            return;
        }
        self.open_workspace_editor(
            format!("SQL · {}", profile.name),
            Document::Sql {
                project: profile.project_id,
                profile: profile.id,
                read_only: profile.read_only,
            },
            window,
            cx,
        );
    }

    fn open_workspace_editor(
        &mut self,
        label: String,
        document: Document,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = format!("{label} · {}", self.machine_name());
        let initial = match &document {
            Document::Memo { base, .. } => base.text.clone(),
            Document::Sql { .. } => String::new(),
        };
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .default_value(initial)
        });
        let app = cx.weak_entity();
        let editor = cx.new(|_| WorkspaceEditor {
            app,
            service: self.runtime_service.clone(),
            document,
            input: input.clone(),
            pending: None,
            response: String::new(),
            busy: false,
            language: self.state.settings.language.clone(),
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title(title.clone())
                .w(px(640.))
                .overlay_closable(false)
                .on_ok(|_, _, _| false)
                .child(editor.clone())
        });
        input.update(cx, |s, cx| s.focus(window, cx));
    }
}

struct Outcome {
    result: Option<WriteResult>,
    state: OperationState,
    content: Option<String>,
    newer: Option<TaskMemo>,
}

impl WorkspaceEditor {
    fn text(&self, key: &str, fallback: &str) -> String {
        translate(&locale_from_language_setting(&self.language), key, fallback)
    }

    fn submit(&mut self, write: bool, cx: &mut Context<Self>) {
        use OperationState::*;
        if self.busy {
            return;
        }
        let Some(app) = self.app.upgrade() else {
            return;
        };
        if app.read(cx).machine.inactive() || app.read(cx).machine.disconnected {
            self.response = self.text("remote.machine.disconnected", "Connection lost");
            cx.notify();
            return;
        }
        let text = self.input.read(cx).value().to_string();
        let service = self.service.clone();
        let id = uuid::Uuid::new_v4().to_string();
        let mut check = None;
        let run: Box<dyn FnOnce() -> Result<Outcome, String> + Send> =
            if let Some(q) = self.pending.clone() {
                check = Some(q.clone());
                Box::new(move || service.operation_status(q).map(Outcome::write))
            } else {
                match &self.document {
                    Document::Memo {
                        target,
                        base,
                        newer,
                    } => {
                        if newer.is_some() {
                            return;
                        }
                        let target = target.clone();
                        let patch = MemoUpdate {
                            operation_id: id.clone(),
                            expected_revision: base.revision,
                            project_id: target.project_id.clone(),
                            task_id: target.task_id.clone(),
                            text: text.clone(),
                        };
                        check = Some(OperationQuery {
                            kind: "task.memo.update".into(),
                            project_id: target.project_id.clone(),
                            resource_id: target.task_id.clone(),
                            operation_id: id,
                        });
                        Box::new(move || {
                            let mut outcome = Outcome::write(service.update_task_memo(patch)?);
                            if outcome.state == Conflict {
                                outcome.newer = service.task_memo(target).ok()
                            }
                            Ok(outcome)
                        })
                    }
                    Document::Sql {
                        project,
                        profile,
                        read_only,
                    } => {
                        if text.trim().is_empty() || (write && *read_only) {
                            return;
                        }
                        let query = DbQuery {
                            project_id: project.clone(),
                            profile_id: profile.clone(),
                            statement: text.clone(),
                            params: vec![],
                        };
                        if write {
                            check = Some(OperationQuery {
                                kind: "db.execute".into(),
                                project_id: project.clone(),
                                resource_id: profile.clone(),
                                operation_id: id.clone(),
                            });
                            Box::new(move || {
                                service
                                    .workspace_db_execute(DbExecute {
                                        operation_id: id,
                                        query,
                                    })
                                    .map(Outcome::write)
                            })
                        } else {
                            Box::new(move || {
                                let result = service.workspace_db_query(query)?;
                                let content = if result.state == Applied {
                                    let mut lines = vec![result.columns.join("\t")];
                                    lines.extend(result.rows.into_iter().map(|row| {
                                        row.into_iter()
                                            .map(|cell| {
                                                cell.as_str()
                                                    .map(str::to_string)
                                                    .unwrap_or_else(|| cell.to_string())
                                            })
                                            .collect::<Vec<_>>()
                                            .join("\t")
                                    }));
                                    Some(lines.join("\n"))
                                } else {
                                    None
                                };
                                Ok(Outcome {
                                    result: None,
                                    state: result.state,
                                    content,
                                    newer: None,
                                })
                            })
                        }
                    }
                }
            };
        self.busy = true;
        self.response.clear();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(run)
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                let state = result
                    .as_ref()
                    .map(|r| r.state)
                    .unwrap_or(if check.is_some() { Unknown } else { Failed });
                let Some(app) = view.app.upgrade() else {
                    return;
                };
                view.response = app.read(cx).operation_feedback(state);
                if matches!(state, Unknown | Pending) {
                    view.pending = check
                } else {
                    view.pending = None
                }
                if let Ok(outcome) = result {
                    if let Some(content) = outcome.content {
                        view.response = content
                    }
                    if let Some(ack) = outcome.result {
                        if let Some(count) = ack.affected_rows {
                            view.response = view
                                .text("remote.db.affected", "Rows affected · %@")
                                .replace("%@", &count.to_string());
                        }
                        if let Document::Memo { base, newer, .. } = &mut view.document {
                            *newer = outcome.newer;
                            if state == Applied
                                && let Some(revision) = ack.revision
                            {
                                *base = TaskMemo { text, revision }
                            }
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Outcome {
    fn write(result: WriteResult) -> Self {
        Outcome {
            state: result.state,
            result: Some(result),
            content: None,
            newer: None,
        }
    }
}

impl Render for WorkspaceEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut ui = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(Input::new(&self.input).h(px(148.)).disabled(self.busy));
        if !self.response.is_empty() {
            ui = ui.child(
                div()
                    .id("workspace-operation-result")
                    .max_h(px(182.))
                    .overflow_y_scroll()
                    .text_sm()
                    .child(self.response.clone()),
            );
        }
        let mut footer = div().flex().items_center().justify_end().gap_2().child(
            Button::new("dismiss-workspace-document")
                .ghost()
                .label(self.text("common.close", "Close"))
                .on_click(|_, window, cx| window.close_dialog(cx)),
        );
        if self.busy {
            footer = footer.child(Spinner::new())
        } else if self.pending.is_some() {
            footer = footer.child(
                Button::new("check-workspace-write")
                    .label(self.text("remote.operation.check", "Check result"))
                    .on_click(cx.listener(|this, _, _, cx| this.submit(false, cx))),
            );
        } else {
            match &self.document {
                Document::Memo {
                    newer: Some(latest),
                    ..
                } => {
                    ui = ui.child(
                        div()
                            .id("latest-memo")
                            .max_h(px(128.))
                            .overflow_y_scroll()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!(
                                "{} · v{}\n{}",
                                self.text("remote.task.latest", "Latest memo"),
                                latest.revision,
                                latest.text
                            )),
                    );
                    footer = footer.child(
                        Button::new("compare-memo")
                            .label(self.text(
                                "remote.task.rebase",
                                "Keep draft and edit against this version",
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Document::Memo { base, newer, .. } = &mut this.document
                                    && let Some(latest) = newer.take()
                                {
                                    *base = latest;
                                    this.response.clear();
                                    cx.notify();
                                }
                            })),
                    );
                }
                Document::Memo { .. } => {
                    footer = footer.child(
                        Button::new("save-memo")
                            .primary()
                            .label(self.text("common.save", "Save"))
                            .on_click(cx.listener(|this, _, _, cx| this.submit(true, cx))),
                    );
                }
                Document::Sql { read_only, .. } => {
                    footer = footer.child(
                        Button::new("query-database")
                            .primary()
                            .label(self.text("remote.db.query", "Read-only query"))
                            .on_click(cx.listener(|this, _, _, cx| this.submit(false, cx))),
                    );
                    if !read_only {
                        footer = footer.child(
                            Button::new("execute-database")
                                .danger()
                                .label(self.text("remote.db.execute", "Execute write"))
                                .on_click(cx.listener(|this, _, _, cx| this.submit(true, cx))),
                        );
                    }
                }
            }
        }
        ui.child(footer)
    }
}
