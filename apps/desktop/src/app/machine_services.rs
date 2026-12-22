use super::*;
use codux_runtime::remote::WorkspaceCommand;
use serde_json::json;

impl CoduxApp {
    // The local application owns both the trigger scheduler and statistics.
    // A projected window only submits intents and renders received snapshots.
    pub(super) fn listen_for_workspace_requests(&mut self, cx: &mut Context<Self>) {
        let Some(rx) = self.runtime_service.bind_workspace_dispatch() else {
            return;
        };
        cx.spawn(async move|this:gpui::WeakEntity<Self>,cx|{
            while let Ok(call)=rx.recv_async().await{
                if this.update(cx,|app,cx|{
                    if !app.runtime_service.workspace_call_allowed(&call){return}
                    let result=match &call.command{
                        WorkspaceCommand::Memory(_)=>return app.runtime_service.run_memory_request(call),
                        WorkspaceCommand::Activity=>Ok(app.host_activity_snapshot()),
                        WorkspaceCommand::Stats(request)=>{
                            let settings=app.runtime_service.workspace_settings().ok();
                            let use_cache=request.include_cached.or_else(||settings.as_ref().map(|s|s.statistics_mode==codux_runtime::remote::StatisticsMode::IncludingCache));
                            let snapshot=app.host_stats_snapshot(request.range,use_cache);
                            Ok(json!({"range":request.range,"settings":settings,"revision":snapshot.fingerprint,
                                "timezone":chrono::Local::now().offset().to_string(),"snapshot":snapshot}))
                        }
                        WorkspaceCommand::TriggerList(query)=>app.host_trigger_snapshot(&query.project_id),
                        WorkspaceCommand::TriggerApply(request)=>app.apply_host_trigger(call.device(),request,cx),
                    };
                    app.runtime_service.complete_workspace_call(call,result);
                }).is_err(){break}
            }
        }).detach();
    }

    pub(super) fn load_machine_stats(&mut self, cx: &mut Context<Self>) {
        let service = self.runtime_service.clone();
        let origin = service.clone();
        let range = self.stats_time_range;
        self.machine.stats_sequence = self.machine.stats_sequence.wrapping_add(1);
        let seq = self.machine.stats_sequence;
        self.machine.stats = None;
        self.machine.stats_error = None;
        self.invalidate_ui_region(cx, UiRegion::WorkspaceBody);
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                let mut value = service.machine_stats(range)?;
                if value["range"] != json!(range) {
                    return Err("Unexpected statistics range.".into());
                }
                let settings =
                    serde_json::from_value(value["settings"].take()).map_err(|e| e.to_string())?;
                serde_json::from_value(value["snapshot"].take())
                    .map(|s| (s, settings))
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r);
            let _ = this.update(cx, |app, cx| {
                if app.machine.detached
                    || !app.runtime_service.same_workspace(&origin)
                    || seq != app.machine.stats_sequence
                    || range != app.stats_time_range
                {
                    return;
                }
                match result {
                    Ok((snapshot, settings)) => {
                        app.machine.stats = Some(snapshot);
                        if let Some(settings) = settings {
                            app.apply_machine_settings(settings, cx);
                        }
                    }
                    Err(message) => app.machine.stats_error = Some(message),
                }
                app.invalidate_ui_region(cx, UiRegion::WorkspaceBody);
            });
        })
        .detach();
    }
}

impl CoduxApp {
    pub(super) fn apply_machine_settings(
        &mut self,
        settings: codux_runtime::remote::WorkspaceSettings,
        cx: &mut Context<Self>,
    ) {
        if self
            .machine
            .stats_settings
            .as_ref()
            .is_some_and(|s| s.revision > settings.revision)
        {
            return;
        }
        let mode =
            if settings.statistics_mode == codux_runtime::remote::StatisticsMode::IncludingCache {
                "includingCache"
            } else {
                "normalized"
            };
        self.machine.stats_settings = Some(settings);
        if self.state.settings.statistics_mode != mode {
            self.state.settings.statistics_mode = mode.to_owned();
            self.state.refresh_ai_history_stats();
            self.load_machine_sessions(cx);
            self.invalidate_task_column(cx);
        }
    }
    pub(super) fn set_machine_statistics_mode(&mut self, mode: &str, cx: &mut Context<Self>) {
        use codux_runtime::remote::{OperationState, StatisticsMode, WorkspacePatch};
        let Some(settings) = self.machine.stats_settings.as_ref() else {
            self.show_toast(self.operation_feedback(OperationState::Unsupported), cx);
            return;
        };
        let statistics_mode = if mode == "includingCache" {
            StatisticsMode::IncludingCache
        } else {
            StatisticsMode::Normalized
        };
        if statistics_mode == settings.statistics_mode {
            return;
        }
        let patch = WorkspacePatch {
            operation_id: uuid::Uuid::new_v4().to_string(),
            expected_revision: settings.revision,
            statistics_mode,
        };
        let service = self.runtime_service.clone();
        let origin = service.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.patch_workspace_settings(patch)
            })
            .await
            .ok()
            .and_then(Result::ok);
            let _ = this.update(cx, |app, cx| {
                if app.machine.detached || !app.runtime_service.same_workspace(&origin) {
                    return;
                }
                let state = result.map(|r| r.state).unwrap_or(OperationState::Unknown);
                if state != OperationState::Applied {
                    app.show_toast(app.operation_feedback(state), cx);
                }
                if app.workspace_view == WorkspaceView::Stats {
                    app.load_machine_stats(cx)
                }
            });
        })
        .detach();
    }

    pub(super) fn operation_feedback(
        &self,
        state: codux_runtime::remote::OperationState,
    ) -> String {
        use codux_runtime::remote::OperationState::*;
        match state {
            Applied => self.text("remote.operation.saved", "Saved on the host."),
            Conflict => self.text(
                "remote.operation.conflict",
                "The host has newer changes. Your draft has been kept.",
            ),
            Forbidden => self.text("remote.operation.forbidden", "Access denied by the host."),
            Unsupported => self.text(
                "remote.operation.unsupported",
                "Update Codux on the host to use this feature.",
            ),
            Failed => self.text(
                "remote.operation.failed",
                "The host could not apply this change.",
            ),
            Pending | Unknown => self.text(
                "remote.operation.unknown",
                "Result unconfirmed. Check the original host before retrying.",
            ),
        }
    }
}

impl CoduxApp {
    pub(super) fn load_machine_profiles(&mut self, cx: &mut Context<Self>) {
        let Some(identity) = self.runtime_service.machine_identity() else {
            return;
        };
        if !identity.supports("workspaceProfiles") {
            return;
        }
        let service = self.runtime_service.clone();
        let origin = service.clone();
        let project = self.selected_project_id();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let id = project.clone();
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.refresh_machine_profiles(id.as_deref())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r);
            let _ = this.update(cx, |app, cx| {
                if app.machine.detached
                    || !app.runtime_service.same_workspace(&origin)
                    || app.selected_project_id() != project
                {
                    return;
                }
                if let Err(message) = result {
                    app.state.ssh.error = Some(message.clone());
                    app.state.db.error = Some(message);
                    app.invalidate_remote_panel(cx);
                    app.invalidate_db_panel(cx);
                } else {
                    app.install_machine_profiles(cx)
                }
            });
        })
        .detach();
    }

    pub(super) fn install_machine_profiles(&mut self, cx: &mut Context<Self>) {
        self.state.ssh = self.runtime_service.reload_ssh(self.runtime.root.clone());
        self.reload_selected_project_db();
        self.normalize_selected_ssh_profile();
        self.normalize_selected_db_profile();
        self.invalidate_remote_panel(cx);
        self.invalidate_db_panel(cx);
    }

    pub(super) fn change_machine_profile(
        &mut self,
        close: bool,
        run: impl FnOnce(RuntimeService) -> Result<(), String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let service = self.runtime_service.clone();
        let origin = service.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || run(service))
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
            let _ = this.update_in(cx, |app, window, cx| {
                if app.machine.detached || !app.runtime_service.same_workspace(&origin) {
                    return;
                }
                match result {
                    Ok(()) => {
                        app.install_machine_profiles(cx);
                        if close
                            && matches!(
                                app.window_mode,
                                AppWindowMode::SshProfileEditor | AppWindowMode::DbProfileEditor
                            )
                        {
                            window.remove_window();
                        }
                    }
                    Err(message) => {
                        app.status_message = message.clone();
                        app.show_toast(message, cx);
                    }
                }
            });
        })
        .detach();
    }
}

impl CoduxApp {
    pub(super) fn load_machine_activity(&mut self, cx: &mut Context<Self>) {
        if !self
            .runtime_service
            .machine_identity()
            .is_some_and(|i| i.supports("activity"))
        {
            return;
        }
        self.machine.activity_sequence = self.machine.activity_sequence.wrapping_add(1);
        let seq = self.machine.activity_sequence;
        let service = self.runtime_service.clone();
        let origin = service.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            if let Ok(Ok(snapshot)) =
                codux_runtime::async_runtime::spawn_blocking(move || service.machine_activity())
                    .await
            {
                let _ = this.update(cx, |app, cx| {
                    if !app.machine.detached
                        && app.runtime_service.same_workspace(&origin)
                        && seq == app.machine.activity_sequence
                    {
                        app.apply_machine_activity(snapshot, cx);
                    }
                });
            }
        })
        .detach();
    }
    pub(super) fn load_machine_commands(&mut self, cx: &mut Context<Self>) {
        let service = self.runtime_service.clone();
        let origin = service.clone();
        if !service
            .machine_identity()
            .is_some_and(|i| i.supports("favorites"))
        {
            return;
        }
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let _ = codux_runtime::async_runtime::spawn_blocking(move || {
                service.refresh_machine_commands()
            })
            .await;
            let _ = this.update(cx, |app, cx| {
                if app.runtime_service.same_workspace(&origin) {
                    app.invalidate_task_column(cx)
                }
            });
        })
        .detach();
    }
}
