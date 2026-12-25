//! Isolated native GPUI entry point. Use tools/machine-workspace-smoke.py.
use super::*;
use codux_runtime::{
    project_store::ProjectStore,
    remote::{RemoteControllerTarget, RemoteHostRuntime},
};
use gpui::QuitMode;
use std::fs;

fn open_selector_by_key(key: &str, window: &mut Window, cx: &mut App) {
    window.draw(cx).clear();
    for _ in 0..64 {
        window.focus_next(cx);
        window.draw(cx).clear();
        if window
            .context_stack()
            .iter()
            .any(|v| v.contains("MachineSelector"))
        {
            break;
        }
    }
    assert!(
        window
            .context_stack()
            .iter()
            .any(|v| v.contains("MachineSelector")),
        "selector missing in focus chain"
    );
    window.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx);
}

#[test]
#[ignore = "run via the isolated machine-workspace-smoke driver"]
fn paired_window_switch() {
    let root =
        PathBuf::from(std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").expect("isolated smoke root"));
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("codux-machine-smoke-")
    );
    let client = codux_runtime::runtime_paths::app_support_dir();
    assert!(client.starts_with(&root));
    assert!(codux_runtime::runtime_paths::runtime_temp_dir().starts_with(&root));
    let server = root.join("host");
    for dir in [&client, &server] {
        fs::create_dir_all(dir).unwrap();
    }
    let project = root.join("local-workspace");
    let other = root.join("remote-workspace");
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(&other).unwrap();
    let token = uuid::Uuid::new_v4().to_string();
    // A random device ID isolates the optional OS credential round trip.
    let device_id = uuid::Uuid::new_v4().to_string();
    let mut chart_password = std::env::var_os("CODUX_TEST_DESKTOP_PASSWORD")
        .map(|_| uuid::Uuid::new_v4().to_string());
    fs::write(
        client.join("settings.json"),
        r#"{"wslEnabled":false,"terminalVtBackend":"alacritty","remote":{"isEnabled":false}}"#,
    )
    .unwrap();
    fs::write(server.join("settings.json"),serde_json::json!({
        "wslEnabled":false,"statisticsMode":"includingCache","terminalVtBackend":"alacritty","terminalShell":std::env::var("COMSPEC").unwrap(),
        "remote":{"isEnabled":true,"hostID":"smoke-server","hostToken":"fixture",
            "cachedDevices":[{"id":device_id,"name":"fixture","hostId":"smoke-server","deviceToken":token}]}
    }).to_string()).unwrap();
    let local_id = ProjectStore::new(client.clone())
        .create_or_select_project("Local", project.to_str().unwrap())
        .unwrap();
    codux_runtime::config::flush_all_config_writes();
    let host = Arc::new(RemoteHostRuntime::new_smoke_loopback(server));
    let with_chart = root.join("media/frame.h264").is_file();
    let mac_chart = root.join("media/mac").is_file();
    if with_chart {
        use codux_runtime::remote::{DesktopChange as Change, DesktopMode};
        if mac_chart { host.use_mac_media_fixture(); } else { host.use_media_fixture(); }
        host.change_desktop(Change::Mode(DesktopMode::Managed))
            .unwrap();
        host.change_desktop(Change::Origin("https://coduxchart.localhost:8443".into()))
            .unwrap();
        host.change_desktop(Change::Enabled(true)).unwrap();
        if chart_password.is_some() {
            host.change_desktop(Change::Password(chart_password.clone())).unwrap();
        }
        host.change_desktop(Change::Device {
            device_id: device_id.clone(),
            allowed: true,
        })
        .unwrap();
    }
    host.start();
    let deadline = Instant::now() + Duration::from_secs(15);
    let ticket = loop {
        if let Some(ticket) = host.smoke_loopback_ticket() {
            break ticket;
        }
        assert!(Instant::now() < deadline, "host did not start");
        thread::sleep(Duration::from_millis(20));
    };
    let target = RemoteControllerTarget {
        host_id: "smoke-server".into(),
        device_id: device_id.clone(),
        device_token: token,
        ticket,
        relay_url: String::new(),
        node_id: String::new(),
        relay_authentication: String::new(),
    };
    gpui_platform::application().with_assets(crate::assets::CoduxAssets)
        .with_quit_mode(QuitMode::Explicit).run(move|cx|{
            gpui_component::init(cx);
            let mut owner=None;
            let bounds=Bounds::centered(None,size(px(1070.),px(670.)),cx);
            let window=cx.open_window(WindowOptions{
                focus:false,show:false,window_bounds:Some(WindowBounds::Windowed(bounds)),..Default::default()
            },|window,cx|{
                window.set_window_title("Codux paired workspace smoke");
                let app=CoduxApp::new(window,cx).unwrap();
                let view=cx.new(|_|app);
                view.update(cx,|app,cx|{
                    app.initialize_main_window_focus(window,cx);
                    app.start_runtime_event_loop(cx);
                    app.attach_running_hosted_terminals(cx);
                });
                owner=Some(view.clone());
                cx.new(|cx|Root::new(view,window,cx))
            }).unwrap();
            let window:gpui::AnyWindowHandle=window.into();
            let owner=owner.unwrap();
            let service=owner.read(cx).runtime_service.clone();
            let host_service=RuntimeService::for_machine_host_fixture(host.clone());
            let mut server_app=CoduxApp::new_auxiliary_window_from_state(host_service.reload_state(),
                owner.read(cx).runtime.clone(),host_service);
            server_app.state.settings.statistics_mode="includingCache".into();
            server_app.state.ai_global_history.unattributed_tokens=41;
            server_app.state.daily_level.tokens=91234;
            server_app.state.pet.level=17;
            server_app.state.notifications.channel_count=5;
            let backend=cx.new(|_|server_app);
            backend.update(cx,|app,cx|app.listen_for_workspace_requests(cx));
            cx.spawn(async move|cx|{
                let timer=cx.background_executor().clone();
                // Exercise the same dismissal used after copying, without touching
                // the user's clipboard. The next poll must not reopen the sheet.
                window.update(cx, |_, window, cx| backend.update(cx, |app, cx| {
                    app.create_remote_pairing(window, cx);
                })).unwrap();
                let deadline = Instant::now() + Duration::from_secs(15);
                while cx.update(|cx| backend.read(cx).remote_pairing_creating) {
                    assert!(Instant::now() < deadline, "pairing link was not created");
                    timer.timer(Duration::from_millis(20)).await;
                }
                window.update(cx, |_, window, cx| backend.update(cx, |app, cx| {
                    assert!(app.remote_pairing_sheet_open);
                    let pairing = app.state.remote.pairing.clone().unwrap();
                    app.close_remote_pairing_sheet(cx);
                    let result = app.runtime_service.poll_remote_pairing_status(&pairing);
                    assert!(!app.apply_remote_pairing_poll_result(
                        app.remote_pairing_poll_generation, &pairing, result, cx,
                    ));
                    assert!(!app.remote_pairing_sheet_open);
                    app.create_remote_pairing(window, cx);
                    assert!(app.remote_pairing_sheet_open && !app.remote_pairing_creating);
                    assert_eq!(app.state.remote.pairing.as_ref().unwrap().pairing_id, pairing.pairing_id);
                    app.cancel_remote_pairing(pairing.pairing_id, window, cx);
                    assert!(!app.remote_pairing_sheet_open);
                })).unwrap();
                let mut retry_target=target.clone();
                let connection=service.clone();
                codux_runtime::async_runtime::spawn_blocking(move||connection.connect_machine_fixture(&target)).await.unwrap().unwrap();
                let host_entry=service.machine_hosts().remove(0);
                // Walk the native focus chain and exercise the same key bindings as the selector.
                for (collapsed,key) in [(false,"enter"),(true,"space")] {
                    window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                        if app.project_column_collapsed!=collapsed {app.toggle_project_column(window,cx);}
                        app.root_focus_handle(cx).focus(window,cx);
                        app.machine_directory_changed(service.machine_hosts());
                        app.refresh_machine_selector(cx);
                    })).unwrap();
                    timer.timer(Duration::from_millis(60)).await;
                    window.update(cx,|_,window,cx|{
                        open_selector_by_key(key,window,cx);
                    }).unwrap();
                    timer.timer(Duration::from_millis(80)).await;
                    window.update(cx,|_,window,cx|{
                        window.draw(cx).clear();
                        window.draw(cx).clear();
                        assert!(window.context_stack().iter().any(|v|v.contains("PopupMenu")),"selector key did not open popup");
                        window.dispatch_keystroke(gpui::Keystroke::parse("escape").unwrap(),cx);
                    }).unwrap();
                    timer.timer(Duration::from_millis(60)).await;
                    window.update(cx,|_,window,cx|{
                        window.draw(cx).clear();
                        assert!(!window.context_stack().iter().any(|v|v.contains("PopupMenu")));
                        assert!(window.context_stack().iter().any(|v|v.contains("MachineSelector")),"selector focus lost after dismiss");
                    }).unwrap();
                }
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    assert_eq!(app.selected_project_id().as_ref(),Some(&local_id));
                    app.machine_directory_changed(service.machine_hosts());
                    app.switch_machine(Some(host_entry.clone()),window,cx);
                    assert!(app.cancel_machine_switch(cx));
                })).unwrap();
                timer.timer(Duration::from_millis(250)).await;
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    assert!(app.machine.active_view().is_none());
                    app.switch_machine(Some(host_entry.clone()),window,cx);
                })).unwrap();
                let deadline=Instant::now()+Duration::from_secs(15);
                let view=loop{
                    if let Some(view)=cx.update(|cx|owner.read(cx).machine.active_view()){break view}
                    assert!(Instant::now()<deadline,"switch did not commit");
                    timer.timer(Duration::from_millis(30)).await;
                };
                timer.timer(Duration::from_millis(200)).await;
                window.update(cx,|_,window,cx|view.update(cx,|app,cx|{
                    assert!(app.state.projects.is_empty());
                    assert_eq!(app.state.daily_level.tokens,91234);
                    assert_eq!(app.state.settings.statistics_mode,"includingCache");
                    assert_eq!(app.state.pet.level,17);
                    assert_eq!(app.state.notifications.channel_count,5);
                    assert!(app.selected_project_id().is_none());
                    assert_eq!(app.runtime_service.machine_identity().unwrap().host.host_id,"smoke-server");
                    app.set_workspace_view(WorkspaceView::Desktop,window,cx);
                })).unwrap();
                if with_chart{
                    let deadline=Instant::now()+Duration::from_secs(36);
                    let mut begin=Instant::now();
                    if !mac_chart { std::fs::write(root.join("media/fail-once"), b"test").unwrap(); }
                    let mut retried=mac_chart;
                    let mut mounted=false;
                    let mut previous="";
                    let received=||std::fs::read_to_string(root.join("media/received.txt")).unwrap_or_default();
                    for step in ["controlling","watching","controlling","closed"]{
                        loop{
                            if !mounted{
                                mounted=window.update(cx,|_,window,cx|view.update(cx,|app,cx|app.chart_start(&mut chart_password,window,cx))).unwrap();
                            }
                            if mounted && !retried && root.join("media/failed").exists() {
                                window.update(cx,|_,window,cx|view.update(cx,|app,cx|app.chart_retry(window,cx))).unwrap();
                                retried=true;
                                begin=Instant::now();
                            }
                            let phase=cx.update(|cx|view.read(cx).chart_phase());
                            if phase!=previous{eprintln!("chart phase {phase}");previous=phase}
                            if phase==step{break}
                            assert_ne!(phase,"unconfirmed");
                            assert!(Instant::now()<deadline,"chart waiting for {step} at {phase}");
                            timer.timer(Duration::from_millis(50)).await;
                        }
                        let events=received();
                        match step{
                            "controlling" if events.is_empty()=>{
                                assert!(retried);
                                assert_eq!(host.snapshot().device_list[0].active_desktops,1);
                                eprintln!("synthetic H264 first frame and reliable input ready in {} ms",begin.elapsed().as_millis());
                                cx.update(|cx|view.read(cx).chart_drag(cx));
                                loop{
                                    let log=received();
                                    if log.lines().any(|s|s=="keydown")&&log.lines().any(|s|s=="down"){break}
                                    assert!(Instant::now()<deadline,"synthetic input missing");
                                    timer.timer(Duration::from_millis(50)).await;
                                }
                                cx.update(|cx|view.update(cx,|app,cx|app.chart_change(cx)));
                            },
                            "watching"=>{
                                assert!(events.lines().any(|s|s=="keyup")&&events.lines().any(|s|s=="up"),"input release missing");
                                cx.update(|cx|view.read(cx).chart_drag(cx));
                                timer.timer(Duration::from_millis(300)).await;
                                assert_eq!(events,received());
                                cx.update(|cx|view.update(cx,|app,cx|app.chart_change(cx)));
                            },
                            "controlling"=>{
                                cx.update(|cx|view.read(cx).chart_drag(cx));
                                while received().lines().filter(|s|*s=="down").count()<2{
                                    assert!(Instant::now()<deadline,"new input missing after acquire");
                                    timer.timer(Duration::from_millis(50)).await;
                                }
                                window.update(cx,|_,window,cx|{
                                    assert!(view.read(cx).chart_visible(cx));
                                    open_selector_by_key("enter",window,cx);
                                }).unwrap();
                                timer.timer(Duration::from_millis(90)).await;
                                window.update(cx,|_,window,cx|{
                                    window.draw(cx).clear();
                                    window.draw(cx).clear();
                                    assert!(window.context_stack().iter().any(|v|v.contains("PopupMenu")));
                                }).unwrap();
                                while cx.update(|cx|view.read(cx).chart_visible(cx)) {
                                    assert!(Instant::now()<deadline,"webview still visible during native popup");
                                    timer.timer(Duration::from_millis(40)).await;
                                }
                                while received().lines().filter(|s| *s=="keyup").count()<2
                                    || received().lines().filter(|s| *s=="up").count()<2 {
                                    assert!(Instant::now()<deadline,"input held during native popup");
                                    timer.timer(Duration::from_millis(40)).await;
                                }
                                window.update(cx,|_,window,cx|{
                                    window.dispatch_keystroke(gpui::Keystroke::parse("escape").unwrap(),cx);
                                }).unwrap();
                                while !cx.update(|cx| view.read(cx).chart_visible(cx)) {
                                    assert!(Instant::now()<deadline,"viewer did not return after native popup");
                                    timer.timer(Duration::from_millis(40)).await;
                                }
                                cx.update(|cx|view.read(cx).chart_drag(cx));
                                while received().lines().filter(|s|*s=="down").count()<3{
                                    assert!(Instant::now()<deadline,"new input missing after menu");
                                    timer.timer(Duration::from_millis(50)).await;
                                }
                                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                                    let generation=view.read(cx).machine.desktop.generation;
                                    app.switch_machine(Some(host_entry.clone()),window,cx);
                                    assert_eq!(generation,view.read(cx).machine.desktop.generation);
                                    assert_eq!(host.snapshot().device_list[0].active_desktops,1);
                                    view.update(cx,|app,cx|app.close_remote_desktop(cx));
                                })).unwrap();
                            },
                            "closed"=>{
                                assert_eq!(host.snapshot().device_list[0].active_desktops,0);
                                assert!(received().lines().filter(|s|*s=="up").count()>=3,"mouse held after close");
                                assert!(received().lines().filter(|s|*s=="keyup").count()>=3,"key held after close");
                            },
                            _=>unreachable!(),
                        }
                    }
                    // Reopen the verified origin with a fresh credential, hold
                    // input, and revoke from the host without a viewer close.
                    let deadline=Instant::now()+Duration::from_secs(25);
                    window.update(cx,|_,window,cx|view.update(cx,|app,cx|app.open_remote_desktop(window,cx))).unwrap();
                    while cx.update(|cx|view.read(cx).chart_phase())!="controlling"{
                        assert!(Instant::now()<deadline,"could not reopen after close");
                        timer.timer(Duration::from_millis(50)).await;
                    }
                    assert_eq!(host.snapshot().device_list[0].active_desktops,1);
                    if host.snapshot().desktop_password_set {
                        assert!(chart_password.is_none());
                        let key=super::remote_desktop::desktop_password_key("smoke-server",&device_id);
                        assert!(cx.update(|cx|cx.read_credentials(&key)).await.unwrap().is_some());
                        cx.update(|cx|view.update(cx,|app,cx|app.forget_desktop_password("smoke-server",&device_id,cx)));
                        while cx.update(|cx|cx.read_credentials(&key)).await.unwrap().is_some() {
                            assert!(Instant::now()<deadline,"credential not removed");
                            timer.timer(Duration::from_millis(30)).await;
                        }
                        println!("DESKTOP_PASSWORD_OK prompt save retry reopen forget");
                    }
                    let count=|event:&str| received().lines().filter(|s|*s==event).count();
                    let pressed=(count("down"),count("keydown"));
                    let released=(count("up"),count("keyup"));
                    cx.update(|cx|view.read(cx).chart_drag(cx));
                    while count("down")==pressed.0 || count("keydown")==pressed.1 {
                        assert!(Instant::now()<deadline,"input missing before revocation");
                        timer.timer(Duration::from_millis(50)).await;
                    }
                    let server=host.clone();
                    codux_runtime::async_runtime::spawn_blocking(move||{
                        server.change_desktop(codux_runtime::remote::DesktopChange::Device {
                            device_id,allowed:false
                        }).unwrap();
                    }).await.unwrap();
                    assert_eq!(host.snapshot().device_list[0].active_desktops,0);
                    assert!(count("up")>released.0 && count("keyup")>released.1,"input held after device revocation");
                    for retry in [false,true] {
                        if retry {
                            window.update(cx,|_,window,cx|view.update(cx,|app,cx|app.open_remote_desktop(window,cx))).unwrap();
                        }
                        while cx.update(|cx|view.read(cx).chart_phase())!="unauthorized"{
                            assert!(Instant::now()<deadline,"viewer did not display the host revocation");
                            timer.timer(Duration::from_millis(50)).await;
                        }
                        assert_eq!(host.snapshot().device_list[0].active_desktops,0);
                        assert!(cx.update(|cx|view.read(cx).runtime_service.machine_connected()));
                    }
                    println!("DESKTOP_CHART_OK WebView2 {} H264 input release acquire native-menu close reopen revoke reject-retry", if mac_chart {"Mac QUIC"}else{"502-retry"});
                }
                timer.timer(Duration::from_millis(250)).await;
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    let before=view.read(cx).machine.desktop.generation;
                    assert!(view.read(cx).workspace_view==WorkspaceView::Desktop);
                    app.switch_machine(Some(host_entry.clone()),window,cx);
                    assert_eq!(before,view.read(cx).machine.desktop.generation);
                    view.update(cx,|app,cx|app.close_active_workspace_item(window,cx));
                    assert!(view.read(cx).workspace_view==WorkspaceView::Terminal);
                })).unwrap();
                assert!(host.terminal_manager().list().is_empty());
                let remote=cx.update(|cx|view.read(cx).runtime_service.clone());
                let change=remote.clone();
                let remote_id=codux_runtime::async_runtime::spawn_blocking(move||{
                    let path=other.to_str().unwrap();
                    let id=change.create_or_select_project("Remote",path).unwrap();
                    fs::write(other.join("marker.txt"),"A").unwrap();
                    change.write_project_file(path,"marker.txt","B").unwrap();
                    assert_eq!(fs::read_to_string(other.join("marker.txt")).unwrap(),"B");
                    id
                }).await.unwrap();
                let deadline=Instant::now()+Duration::from_secs(15);
                while cx.update(|cx|view.read(cx).selected_project_id()).as_ref()!=Some(&remote_id){
                    assert!(Instant::now()<deadline,"missing project push");
                    timer.timer(Duration::from_millis(50)).await;
                }
                timer.timer(Duration::from_millis(300)).await;
                assert!(!project.join("marker.txt").exists());
                let expected=cx.update(|cx|backend.update(cx,|server,_|{
                    use codux_runtime::triggers::{TriggerDefinition,TriggerKind};
                    let list=server.runtime_service.reload_state().projects;
                    let path=list.iter().find(|p|p.id==remote_id).unwrap().path.clone();
                    server.state.projects=list;
                    server.trigger_workspace.engine.upsert(TriggerDefinition{
                        id:"manual".into(),project_id:remote_id.clone(),terminal_id:"gpui-trigger-probe".into(),
                        title:"fixture".into(),message:"fixture".into(),enabled:true,kind:TriggerKind::Manual,
                        working_directory:path,runtime_target:ProjectRuntimeTarget::Local,startup_command:String::new(),
                        exited:true,next_at:None,
                    },app_now_seconds() as i64).unwrap();
                    server.host_stats_snapshot(StatsTimeRange::SevenDays,None).fingerprint
                }));
                window.update(cx,|_,window,cx|view.update(cx,|app,cx|{
                    app.show_stats_workspace_view(window,cx);
                    app.set_stats_time_range(StatsTimeRange::SevenDays,cx);
                })).unwrap();
                let deadline=Instant::now()+Duration::from_secs(10);
                loop{
                    let ready=cx.update(|cx|{
                        let machine=&view.read(cx).machine;
                        assert!(machine.stats_error.is_none(),"stats error: {:?}",machine.stats_error);
                        machine.stats.as_ref().is_some_and(|s|s.fingerprint==expected)
                    });
                    if ready{break}
                    assert!(Instant::now()<deadline,"missing host statistics");
                    timer.timer(Duration::from_millis(40)).await;
                }
                window.update(cx,|_,window,cx|view.update(cx,|app,cx|{
                    app.show_stats_workspace_view(window,cx);
                    assert!(app.workspace_view==WorkspaceView::Terminal);
                    app.set_workspace_view(WorkspaceView::Triggers,window,cx);
                })).unwrap();
                let request_service=remote.clone();
                let trigger_project=remote_id.clone();
                codux_runtime::async_runtime::spawn_blocking(move||{
                    use codux_runtime::remote::{OperationState,TriggerAction,TriggerApply};
                    let snapshot=request_service.machine_trigger_list(trigger_project.clone()).unwrap();
                    let mut op=TriggerApply{operation_id:uuid::Uuid::new_v4().to_string(),
                        expected_revision:snapshot["revision"].as_u64().unwrap(),
                        action:TriggerAction::Fire,project_id:trigger_project.clone(),trigger_id:"manual".into()};
                    let applied=request_service.machine_trigger_apply(op.clone()).unwrap();
                    assert_eq!(applied.state,OperationState::Applied);
                    assert_eq!(request_service.machine_trigger_apply(op.clone()).unwrap(),applied);
                    op.operation_id=uuid::Uuid::new_v4().to_string();
                    assert_eq!(request_service.machine_trigger_apply(op).unwrap().state,OperationState::Conflict);
                    let after=request_service.machine_trigger_list(trigger_project).unwrap();
                    assert_eq!(after["data"]["records"].as_array().unwrap().len(),1);
                }).await.unwrap();
                timer.timer(Duration::from_millis(200)).await;
                cx.update(|cx|{
                    assert_eq!(backend.read(cx).trigger_workspace.engine.records(&remote_id).len(),1);
                    assert!(owner.read(cx).trigger_workspace.engine.definition("manual").is_none());
                    assert!(view.read(cx).trigger_workspace.engine.definition("manual").is_some());
                });
                // Exercise cancellation and suspension on actual GPUI entities.
                // The two independent hosts intentionally share a project id.
                window.update(cx,|_,window,cx|view.update(cx,|app,cx|{
                    app.open_file_editor_tab("marker.txt".into(),window,cx);
                })).unwrap();
                let deadline=Instant::now()+Duration::from_secs(15);
                let editor=loop{
                    if let Some(state)=cx.update(|cx|view.read(cx).active_file_editor_state()){break state;}
                    assert!(Instant::now()<deadline,"file editor did not load on B");
                    timer.timer(Duration::from_millis(30)).await;
                };
                window.update(cx,|_,window,cx|{
                    editor.update(cx,|input,cx|{
                        assert_eq!(input.value().to_string(),"B");
                        gpui::EntityInputHandler::replace_text_in_range(input, Some(0..1), "unsaved on B", window, cx);
                    });
                }).unwrap();
                while !cx.update(|cx|view.read(cx).file_dirty){
                    assert!(Instant::now()<deadline,"real edit did not mark B dirty");
                    timer.timer(Duration::from_millis(10)).await;
                }
                window.update(cx,|_,window,cx|{
                    view.update(cx,|app,cx|{
                        app.set_workspace_view(WorkspaceView::Desktop,window,cx);
                    });
                    let mut missing=host_entry.clone();
                    missing.host_id="unpaired-candidate".into();
                    owner.update(cx,|app,cx|app.switch_machine(Some(missing),window,cx));
                }).unwrap();
                while !cx.update(|cx|owner.read(cx).machine.failed_candidate()){
                    assert!(Instant::now()<deadline,"unpaired candidate was not rejected");
                    timer.timer(Duration::from_millis(30)).await;
                }
                cx.update(|cx|{
                    owner.update(cx,|app,cx|assert!(app.cancel_machine_switch(cx)));
                    assert!(owner.read(cx).machine.active_view().as_ref()==Some(&view));
                    assert!(view.read(cx).workspace_view==WorkspaceView::Files);
                    assert!(view.read(cx).file_dirty, "dirty changed on failed candidate: tabs={} active={}", view.read(cx).file_editor_tabs.len(), view.read(cx).active_file_editor_tab.is_some());
                    assert_eq!(editor.read(cx).value().to_string(),"unsaved on B");
                });
                let third_root=root.join("other-host");
                let third_path=third_root.join("workspace");
                fs::create_dir_all(&third_path).unwrap();
                fs::write(third_path.join("marker.txt"),"C").unwrap();
                fs::write(third_root.join("state.json"),serde_json::json!({
                    "projects":[{"id":remote_id,"name":"Remote","path":third_path}],
                    "selectedProjectId":remote_id,
                }).to_string()).unwrap();
                let secret=uuid::Uuid::new_v4().to_string();
                fs::write(third_root.join("settings.json"),serde_json::json!({
                    "remote":{"isEnabled":true,"hostID":"third-host","hostToken":"fixture",
                        "cachedDevices":[{"id":"client-three","name":"fixture","hostId":"third-host","deviceToken":secret}]}
                }).to_string()).unwrap();
                let third=Arc::new(RemoteHostRuntime::new_smoke_loopback(third_root));
                third.start();
                let deadline=Instant::now()+Duration::from_secs(15);
                let ticket=loop{
                    if let Some(ticket)=third.smoke_loopback_ticket(){break ticket;}
                    assert!(Instant::now()<deadline,"third host did not start");
                    timer.timer(Duration::from_millis(30)).await;
                };
                let other_target=RemoteControllerTarget{
                    host_id:"third-host".into(),device_id:"client-three".into(),device_token:secret,ticket,
                    relay_url:String::new(),node_id:String::new(),relay_authentication:String::new(),
                };
                let connection=service.clone();
                codux_runtime::async_runtime::spawn_blocking(move||
                    connection.connect_machine_fixture(&other_target)).await.unwrap().unwrap();
                let target=service.machine_hosts().into_iter().find(|h|h.host_id=="third-host").unwrap();
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    app.machine_directory_changed(service.machine_hosts());
                    app.switch_machine(Some(target),window,cx);
                })).unwrap();
                let third_view=loop{
                    if let Some(active)=cx.update(|cx|owner.read(cx).machine.active_view())
                        && active!=view {break active;}
                    assert!(Instant::now()<deadline,"B to C did not commit");
                    timer.timer(Duration::from_millis(30)).await;
                };
                assert!(!remote.machine_connected());
                let c_service=cx.update(|cx|{
                    let c=third_view.read(cx);
                    assert_eq!(c.selected_project_id().as_ref(),Some(&remote_id));
                    assert!(c.machine.stats.is_none());
                    assert!(c.active_file_editor_state().is_none());
                    assert_eq!(c.runtime_service.machine_identity().unwrap().host.host_id,"third-host");
                    c.runtime_service.clone()
                });
                let path=third_path.to_str().unwrap().to_string();
                let previous=remote.clone();
                let current=c_service.clone();
                codux_runtime::async_runtime::spawn_blocking(move||{
                    assert!(previous.write_project_file(&path,"marker.txt","B late").is_err());
                    assert_eq!(current.read_project_file_edit_buffer(&path,"marker.txt").unwrap().0,"C");
                    current.write_project_file(&path,"marker.txt","only C").unwrap();
                }).await.unwrap();
                assert_eq!(fs::read_to_string(third_path.join("marker.txt")).unwrap(),"only C");
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    app.switch_machine(Some(host_entry.clone()),window,cx);
                })).unwrap();
                let deadline=Instant::now()+Duration::from_secs(15);
                while cx.update(|cx|owner.read(cx).machine.active_view()).as_ref()!=Some(&view){
                    assert!(Instant::now()<deadline,"C to B did not commit");
                    timer.timer(Duration::from_millis(30)).await;
                }
                timer.timer(Duration::from_millis(400)).await;
                cx.update(|cx|{
                    let b=view.read(cx);
                    assert!(b.workspace_view==WorkspaceView::Files);
                    assert!(b.file_dirty,"draft dirty state was lost");
                    let input=b.active_file_editor_state().expect("draft tab was lost");
                    assert_eq!(input.read(cx).value().to_string(),"unsaved on B");
                    assert!(!c_service.machine_connected());
                    assert!(b.runtime_service.machine_connected());
                    assert_eq!(fs::read_to_string(root.join("remote-workspace/marker.txt")).unwrap(),"B");
                });
                third.shutdown();
                let old=cx.update(|cx|view.read(cx).runtime_service.clone());
                let lost_instance=old.machine_identity().unwrap().instance.clone();
                codux_runtime::config::flush_all_config_writes();
                let stopping=host.clone();
                codux_runtime::async_runtime::spawn_blocking(move||stopping.shutdown()).await.unwrap();
                let deadline=Instant::now()+Duration::from_secs(20);
                while !cx.update(|cx|view.read(cx).machine.disconnected){
                    assert!(Instant::now()<deadline,"no disconnected snapshot after host exit");
                    timer.timer(Duration::from_millis(30)).await;
                }
                cx.update(|cx|{
                    assert_eq!(owner.read(cx).machine.active_view().as_ref(),Some(&view));
                    assert!(!old.machine_connected());
                    let b=view.read(cx);
                    assert!(b.file_dirty);
                    assert_eq!(b.machine_name(),old.machine_identity().unwrap().host.name);
                    assert_eq!(b.active_file_editor_state().unwrap().read(cx).value().to_string(),"unsaved on B");
                });
                let restarted=Arc::new(RemoteHostRuntime::new_smoke_loopback(root.join("host")));
                restarted.start();
                retry_target.ticket=loop{
                    if let Some(ticket)=restarted.smoke_loopback_ticket(){break ticket;}
                    assert!(Instant::now()<deadline,"B restart failed");
                    timer.timer(Duration::from_millis(30)).await;
                };
                let connection=service.clone();
                codux_runtime::async_runtime::spawn_blocking(move||
                    connection.connect_machine_fixture(&retry_target)).await.unwrap().unwrap();
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    app.switch_machine(Some(host_entry.clone()),window,cx);
                })).unwrap();
                while cx.update(|cx|view.read(cx).machine.disconnected){
                    assert!(Instant::now()<deadline,"B reconnect failed");
                    timer.timer(Duration::from_millis(30)).await;
                }
                timer.timer(Duration::from_millis(280)).await;
                cx.update(|cx|{
                    let b=view.read(cx);
                    assert!(b.runtime_service.machine_connected() && !old.machine_connected());
                    assert_ne!(b.runtime_service.machine_identity().unwrap().instance,lost_instance);
                    assert!(b.file_dirty);
                    assert_eq!(b.active_file_editor_state().unwrap().read(cx).value().to_string(),"unsaved on B");
                });
                let old_path=root.join("remote-workspace");
                codux_runtime::async_runtime::spawn_blocking(move||{
                    assert!(old.write_project_file(old_path.to_str().unwrap(),"marker.txt","late").is_err());
                    assert_eq!(fs::read_to_string(old_path.join("marker.txt")).unwrap(),"B");
                }).await.unwrap();
                window.update(cx,|_,window,cx|owner.update(cx,|app,cx|{
                    app.switch_machine(None,window,cx);
                    assert!(app.machine.active_view().is_none());
                    assert_eq!(app.selected_project_id().as_ref(),Some(&local_id));
                    assert_eq!(app.state.projects.len(),1);
                    assert!(!remote.machine_connected());
                })).unwrap();
                restarted.shutdown();
                println!("MACHINE_SMOKE_OK restart-stale expanded+collapsed-keyboard cancel empty activity desktop same-host close push file stats trigger-replay conflict failed-candidate B-C-B draft return");
                cx.update(|cx|cx.quit());
            }).detach();
        });
}

struct StreamWindow(gpui::Entity<TerminalView>);
impl Render for StreamWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn terminal_window(pane: &TerminalPane, cx: &mut App) -> gpui::AnyWindowHandle {
    let view = cx.new(|_| StreamWindow(pane.view.clone()));
    let bounds = Bounds::centered(None, size(px(860.), px(470.)), cx);
    cx.open_window(
        WindowOptions {
            focus: false,
            show: false,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |window, cx| cx.new(|cx| Root::new(view, window, cx)),
    )
    .unwrap()
    .into()
}

#[test]
#[ignore = "run via the isolated machine-workspace-smoke driver with streams"]
fn shared_terminal_windows() {
    use super::vt_hosted_loopback::screen;
    use codux_runtime::runtime_terminal::RuntimeTerminalController;
    let root =
        PathBuf::from(std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").expect("isolated smoke root"));
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("codux-machine-smoke-")
    );
    let client = codux_runtime::runtime_paths::app_support_dir();
    assert!(client.starts_with(&root));
    let server = root.join("host");
    let path = root.join("project");
    for dir in [&client, &server, &path] {
        fs::create_dir_all(dir).unwrap();
    }
    let token = uuid::Uuid::new_v4().to_string();
    fs::write(
        client.join("settings.json"),
        r#"{"wslEnabled":false,"terminalVtBackend":"alacritty"}"#,
    )
    .unwrap();
    fs::write(server.join("settings.json"),serde_json::json!({
        "wslEnabled":false,"terminalVtBackend":"alacritty","terminalShell":std::env::var("COMSPEC").unwrap(),
        "remote":{"isEnabled":true,"hostID":"smoke-server","hostToken":"fixture",
            "cachedDevices":[{"id":"client","name":"fixture","hostId":"smoke-server","deviceToken":token}]}
    }).to_string()).unwrap();
    let id = ProjectStore::new(server.clone())
        .create_or_select_project("Fixture", path.to_str().unwrap())
        .unwrap();
    codux_runtime::config::flush_all_config_writes();
    let host = Arc::new(RemoteHostRuntime::new_smoke_loopback(server));
    host.start();
    let deadline = Instant::now() + Duration::from_secs(15);
    let ticket = loop {
        if let Some(ticket) = host.smoke_loopback_ticket() {
            break ticket;
        }
        assert!(Instant::now() < deadline, "host did not start");
        thread::sleep(Duration::from_millis(20));
    };
    let target = RemoteControllerTarget {
        host_id: "smoke-server".into(),
        device_id: "client".into(),
        device_token: token,
        ticket,
        relay_url: String::new(),
        node_id: String::new(),
        relay_authentication: String::new(),
    };
    let local = RuntimeService::new(client);
    local.connect_machine_fixture(&target).unwrap();
    let machine = local
        .connect_machine(local.machine_hosts().remove(0))
        .unwrap();
    let controller = local.remote_controller_for_device("client").unwrap();
    let manager = host.terminal_manager();
    gpui_platform::application().with_assets(crate::assets::CoduxAssets)
        .with_quit_mode(QuitMode::Explicit).run(move|cx|{
            gpui_component::init(cx);
            cx.spawn(async move|cx|{
                let timer=cx.background_executor().clone();
                macro_rules! until {
                    ($condition:expr,$message:literal)=>{
                        {
                            let deadline=Instant::now()+Duration::from_secs(12);
                            while !$condition{
                                assert!(Instant::now()<deadline,$message);
                                timer.timer(Duration::from_millis(30)).await;
                            }
                        }
                    };
                }
                for (index,(first,second)) in [(&local,&machine),(&machine,&local)].into_iter().enumerate(){
                    let session=format!("workspace-paired-{index}");
                    let pty=TerminalPtyConfig{
                        cwd:Some(path.display().to_string()),terminal_id:Some(session.clone()),
                        worktree_id:Some(id.clone()),root_project_id:Some(id.clone()),
                        runtime_target:machine.machine_target().unwrap(),..Default::default()
                    };
                    let prefs=terminal_config_for_settings(&local.reload_settings(),gpui::WindowAppearance::Light);
                    let (left,left_window,pending)=cx.update(|cx|{
                        let (pane,pending)=TerminalPane::pending_for_workspace_pty(cx,first,pty.clone(),prefs.clone());
                        let window=terminal_window(&pane,cx);
                        (pane,window,pending)
                    });
                    let attach=|pending,config:TerminalPtyConfig|{
                        let client:Arc<dyn RuntimeTerminalController>=controller.clone();
                        let prefs=prefs.clone();
                        codux_runtime::async_runtime::spawn_blocking(move||
                            TerminalPane::attach_pending_session_hosted(client,config,prefs,pending).unwrap())
                    };
                    let started=attach(pending,pty.clone());
                    // One order joins a pending stream, the other joins after live output.
                    if index==1{
                        until!(controller.smoke_stream(&session).is_some_and(|s|s.2==1),"first stream did not commit");
                        left.send_text("echo MC-^JOIN-LIVE\r").unwrap();
                        until!(cx.update(|cx|screen(&left,cx).contains("MC-JOIN-LIVE")),"join marker missing");
                    }
                    let (right,right_window,joined)=cx.update(|cx|{
                        let (pane,pending)=TerminalPane::pending_for_workspace_pty(cx,second,pty.clone(),prefs.clone());
                        let window=terminal_window(&pane,cx);
                        assert_eq!(left.view.read(cx).screen_identity_for_test(cx),pane.view.read(cx).screen_identity_for_test(cx));
                        assert_eq!(pane.smoke_view_count(),2);
                        (pane,window,pending)
                    });
                    assert_eq!(attach(joined,pty.clone()).await.unwrap(),session);
                    assert_eq!(started.await.unwrap(),session);
                    until!(manager.snapshot(&session).is_ok_and(|s|s.contains('>')),"fixture shell did not start");
                    let deadline=Instant::now()+Duration::from_secs(12);
                    while !controller.smoke_stream(&session).is_some_and(|s|s.2==1){
                        let problem=cx.update(|cx|left.view.read(cx).recovery_failure_for_test(cx));
                        assert!(Instant::now()<deadline,"missing baseline stream={:?} failure={problem:?}",controller.smoke_stream(&session));
                        timer.timer(Duration::from_millis(30)).await;
                    }
                    let baseline=controller.smoke_stream(&session).unwrap();
                    let created=manager.list().into_iter().find(|s|s.id==session).unwrap().created_at;
                    let (keep,kept_window,leave,leaving_window)=if index==0{(right,right_window,left,left_window)}
                        else{(left,left_window,right,right_window)};
                    cx.update(|cx|{
                        leave.smoke_focus(cx,85,23);
                        keep.smoke_focus(cx,92,27);
                    });
                    until!(manager.viewport_state(&session).is_ok_and(|v|v.cols==92 && v.rows==27),"viewport ownership");
                    let before=manager.viewport_state(&session).unwrap();
                    keep.send_text("for /L %i in (1,1,24) do @echo MC-ROW-%i-END\r").unwrap();
                    until!(cx.update(|cx|screen(&leave,cx).contains("MC-ROW-24-END")),"shared display not receiving output");
                    leaving_window.update(cx,|_,window,_|window.remove_window()).unwrap();
                    drop(leave);
                    until!(keep.smoke_view_count()==1,"releasing one window kept an extra view");
                    let after=manager.viewport_state(&session).unwrap();
                    assert_eq!((before.owner,before.generation),(after.owner,after.generation));
                    keep.send_text("for /L %i in (25,1,48) do @echo MC-ROW-%i-END\r").unwrap();
                    until!(cx.update(|cx|screen(&keep,cx).contains("MC-ROW-48-END")),"remaining display lost output");
                    let text=cx.update(|cx|screen(&keep,cx));
                    for i in 1..=48{assert_eq!(text.matches(&format!("MC-ROW-{i}-END")).count(),1,"numbered row {i}");}
                    let current=controller.smoke_stream(&session).unwrap();
                    assert_eq!((current.0,current.1.as_str(),current.2),(baseline.0,baseline.1.as_str(),1));
                    assert!(current.3>baseline.3);
                    kept_window.update(cx,|_,window,_|window.remove_window()).unwrap();
                    drop(keep);
                    until!(controller.smoke_stream(&session).is_none(),"last view leaked recovery");
                    assert!(manager.list().iter().any(|s|s.id==session && s.created_at==created && s.is_running));
                    manager.write(&session,b"echo MC-^GAP\r").unwrap();
                    until!(manager.snapshot(&session).is_ok_and(|v|v.contains("MC-GAP")),"fixture stopped while detached");
                    let (back,window,pending)=cx.update(|cx|{
                        let (pane,pending)=TerminalPane::pending_for_workspace_pty(cx,second,pty.clone(),prefs.clone());
                        let window=terminal_window(&pane,cx);
                        (pane,window,pending.existing_only())
                    });
                    assert_eq!(attach(pending,pty.clone()).await.unwrap(),session);
                    until!(cx.update(|cx|screen(&back,cx).contains("MC-GAP")),"reattach lost detached output");
                    until!(controller.smoke_stream(&session).is_some_and(|s|s.2==1),"reattach ack missing");
                    let fresh=controller.smoke_stream(&session).unwrap();
                    assert_ne!(fresh.0,baseline.0);
                    assert_ne!(fresh.1,baseline.1);
                    controller.unbind_terminal_stream(&session,baseline.0);
                    back.send_text("echo MC-^AFTER\r").unwrap();
                    until!(cx.update(|cx|screen(&back,cx).contains("MC-AFTER")),"stale unbind removed active stream");
                    assert_eq!(cx.update(|cx|screen(&back,cx).matches("MC-GAP").count()),1);
                    assert!(manager.list().iter().any(|s|s.id==session && s.created_at==created && s.is_running));
                    window.update(cx,|_,window,_|window.remove_window()).unwrap();
                    drop(back);
                    until!(controller.smoke_stream(&session).is_none(),"reopened stream leaked");
                    manager.kill(&session).unwrap();
                }
                until!(!manager.list().iter().any(|s|s.is_running),"fixture PTY cleanup");
                machine.detach_machine();
                host.shutdown();
                println!("MACHINE_SMOKE_OK two-window both-orders baseline-once rows=96 viewport detach reattach stale-token");
                cx.update(|cx|cx.quit());
            }).detach();
        });
}
