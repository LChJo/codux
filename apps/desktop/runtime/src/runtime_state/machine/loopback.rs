//! Run with --features smoke-loopback. Uses real authenticated iroh transport,
//! fixture-only settings and separate host/client stores. No public discovery.
use super::*;
use crate::remote::{DesktopChange, DesktopState, RemoteControllerTarget, RemoteHostRuntime};
use std::{
    fs,
    time::{Duration, Instant},
};

struct Pair {
    base: PathBuf,
    local: RuntimeService,
    host: Arc<RemoteHostRuntime>,
    target: RemoteControllerTarget,
}

impl Pair {
    fn new() -> Self {
        let base = std::env::temp_dir().join(format!("codux-machines-{}", uuid::Uuid::new_v4()));
        let a = base.join("client");
        let b = base.join("server");
        for dir in [&a, &b] {
            let path = dir.join("workspace");
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("marker.txt"), "original").unwrap();
            fs::write(
                dir.join("state.json"),
                json!({
                    "projects":[{"id":"same-id","name":"Same","path":path,"badgeText":"Old",
                        "environmentVariables":{"HOST_ONLY":"fixture"}}],
                    "selectedProjectId":"same-id"
                })
                .to_string(),
            )
            .unwrap();
        }
        fs::write(a.join("settings.json"), "{}").unwrap();
        let token = uuid::Uuid::new_v4().to_string();
        fs::write(
            b.join("settings.json"),
            json!({"remote":{
                "isEnabled":true,"hostID":"server","hostToken":"fixture","cachedDevices":[
                    {"id":"client","hostId":"server","deviceToken":token,"name":"fixture"}
                ]
            }})
            .to_string(),
        )
        .unwrap();
        let host = Arc::new(RemoteHostRuntime::new_smoke_loopback(b));
        host.start();
        let deadline = Instant::now() + Duration::from_secs(15);
        let ticket = loop {
            if let Some(ticket) = host.smoke_loopback_ticket() {
                break ticket;
            }
            assert!(Instant::now() < deadline, "Loopback host did not start");
            std::thread::sleep(Duration::from_millis(20));
        };
        let target = RemoteControllerTarget {
            device_id: "client".into(),
            host_id: "server".into(),
            device_token: token,
            relay_url: String::new(),
            node_id: String::new(),
            ticket,
            relay_authentication: String::new(),
        };
        let local = RuntimeService::new(a);
        local.connect_machine_fixture(&target).unwrap();
        Self {
            base,
            local,
            host,
            target,
        }
    }
    fn enter(&self) -> RuntimeService {
        self.local
            .connect_machine(self.local.machine_hosts().remove(0))
            .unwrap()
    }
    fn store(&self) -> ProjectStore {
        ProjectStore::new(self.base.join("server"))
    }
}
impl Drop for Pair {
    fn drop(&mut self) {
        let _ = self.local.remote_controllers.forget("client");
        self.host.shutdown();
        crate::config::flush_all_config_writes();
        let _ = fs::remove_dir_all(&self.base);
    }
}

#[test]
fn desktop_pairing_rejects_revoked_link_and_accepts_fresh_link_once() {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use crate::remote::{PAIRING_REJECTED_MESSAGE, RemoteController, parse_pairing_ticket};

    let pair = Pair::new();
    let connect = |link: &str| {
        // A slim QR normally carries a relay URL. The isolated host has no relay,
        // so supply its local endpoint ticket while preserving the QR credentials.
        let encoded = link.strip_prefix("codux://pair?payload=").unwrap();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(encoded).unwrap()).unwrap();
        payload["transports"][0]["ticket"] = json!(pair.target.ticket);
        let link = format!("codux://pair?payload={}", URL_SAFE_NO_PAD.encode(payload.to_string()));
        let ticket = parse_pairing_ticket(&link).unwrap();
        let target = RemoteControllerTarget {
            host_id: String::new(),
            device_id: uuid::Uuid::new_v4().to_string(),
            device_token: String::new(),
            ticket: ticket.transports[0].ticket.clone(),
            ..pair.target.clone()
        };
        crate::async_runtime::block_on(async {
            RemoteController::connect_smoke_loopback(&target, Arc::new(|_, _| {}))
                .await?
                .complete_pairing(&ticket, "Test Mac", "macos")
                .await
        })
    };
    let revoked = pair.host.create_pairing().unwrap().pairing.unwrap();
    pair.host.cancel_pairing(&revoked.pairing_id).unwrap();
    assert_eq!(
        connect(&revoked.qr_payload).err().as_deref(),
        Some(PAIRING_REJECTED_MESSAGE)
    );

    let active = pair.host.create_pairing().unwrap().pairing.unwrap();
    assert!(!pair.host.poll_pairing_status(&active).unwrap().finished);
    let (controller, saved) = connect(&active.qr_payload).unwrap();
    assert_eq!(saved.host_id, "server");
    assert!(!saved.device_token.is_empty());
    let result = pair.host.poll_pairing_status(&active).unwrap();
    assert!(result.finished);
    assert!(result.summary.device_list.iter().any(|device| {
        device.id == saved.device_id && device.platform == "macos" && !device.allow_desktop
    }));
    crate::async_runtime::block_on(controller.shutdown());
    assert_eq!(
        connect(&active.qr_payload).err().as_deref(),
        Some(PAIRING_REJECTED_MESSAGE)
    );
}

#[test]
fn large_blackboard_reply_keeps_the_same_machine_connection_usable() {
    use crate::blackboard::{Actor, Component, Store};

    let pair = Pair::new();
    let remote = pair.enter();
    let project = remote.machine_projects().remove(0);
    let store = Store::open(&pair.base.join("server")).unwrap();
    let body = "测试".repeat(750_000);
    for title in ["first", "second"] {
        store.write(&project.id, Component::Notes, None, title, &body, json!({}), Actor::user()).unwrap();
    }
    let snapshot = remote.blackboard_snapshot(&project).unwrap();
    let notes = snapshot.list(Component::Notes);
    assert_eq!(notes.len(), 2);
    assert!(notes.iter().all(|entry| entry.body == body));
    assert_eq!(
        remote.read_project_file_edit_buffer(&project.path, "marker.txt").unwrap().0,
        "original"
    );
}

#[test]
fn authenticated_workspace_routes_files_metadata_and_rejects_stale_handles() {
    let pair = Pair::new();
    let remote = pair.enter();
    let host = remote.machine_identity().unwrap();
    assert_eq!(host.host.host_id, "server");
    assert!(host.supports("projects"));
    let local = pair.local.project_list().projects[0].clone();
    let b = remote.project_list().projects[0].clone();
    assert_eq!(local.id, b.id);
    assert_ne!(local.path, b.path);
    assert!(b.environment_variables.is_empty());
    assert!(
        remote
            .write_project_file(&local.path, "marker.txt", "wrong")
            .is_err()
    );
    remote
        .write_project_file(&b.path, "marker.txt", "server only")
        .unwrap();
    assert_eq!(
        remote
            .read_project_file_edit_buffer(&b.path, "marker.txt")
            .unwrap(),
        ("server only".into(), true)
    );
    assert_eq!(
        fs::read_to_string(Path::new(&local.path).join("marker.txt")).unwrap(),
        "original"
    );
    remote.update_project(&b.id, "Changed", &b.path).unwrap();
    let stored = pair.store().projects_snapshot().remove(0);
    assert_eq!(stored.name, "Changed");
    assert_eq!(stored.badge_text.as_deref(), Some("Old"));
    assert_eq!(stored.environment_variables["HOST_ONLY"], "fixture");
    // Editing a local project canonicalizes its path on the host (on macOS
    // /var may become /private/var). Both views must use that same valid
    // path, so a stale view cannot pass the rejection test by path mismatch.
    let updated = remote.project_list().projects.remove(0);
    assert_eq!(updated.id, b.id);
    assert_eq!(updated.path, stored.path);
    let extra = pair.base.join("server/extra");
    fs::create_dir_all(&extra).unwrap();
    let id = remote
        .create_or_select_project("Extra", extra.to_str().unwrap())
        .unwrap();
    assert_eq!(remote.project_list().selected_project_id, Some(id.clone()));
    assert_eq!(
        pair.store().list_snapshot().selected_project_id.as_deref(),
        Some("same-id")
    );
    remote.move_project_up(&id).unwrap();
    assert_eq!(pair.store().projects_snapshot()[0].id, id);
    remote.close_project(&id).unwrap();
    assert_eq!(pair.local.project_list().projects[0].name, "Same");
    let fresh = pair.enter();
    remote.detach_machine();
    assert!(
        remote
            .write_project_file(&updated.path, "marker.txt", "late")
            .is_err()
    );
    fresh
        .write_project_file(&updated.path, "marker.txt", "new window")
        .unwrap();
    assert_eq!(
        fs::read_to_string(Path::new(&b.path).join("marker.txt")).unwrap(),
        "new window"
    );
    pair.local.connect_machine_fixture(&pair.target).unwrap();
    assert!(!fresh.machine_connected());
    assert!(fresh.update_project(&b.id, "Stale", &b.path).is_err());
    assert_eq!(pair.enter().project_list().projects[0].name, "Changed");
}

#[test]
fn worktree_and_session_updates_survive_another_view_leaving() {
    let pair = Pair::new();
    let a = pair.enter();
    let b = pair.enter();
    let project = b.project_list().projects.remove(0);
    for view in [&a, &b] {
        view.select_project(&project.id).unwrap();
        let _ = view.reload_worktrees(Some(&project.id), Some(&project.path));
        assert!(
            view.machine_identity()
                .unwrap()
                .supports("sessionSnapshots")
        );
        let _ = view
            .remote_ai_current_sessions(&project.path, &project.id, true)
            .unwrap()
            .unwrap();
    }
    assert!(pair.host.ai_stats_watchers.lock().unwrap().is_empty());
    let controller = b.remote_controller_for_device("client").unwrap();
    controller.ai_stats(&project.id, &project.id).unwrap();
    let _ = b
        .remote_ai_current_sessions(&project.path, &project.id, true)
        .unwrap()
        .unwrap();
    assert_eq!(
        pair.host.ai_stats_watchers.lock().unwrap()[&project.id]["client"],
        project.id
    );
    a.detach_machine();
    assert!(!a.same_workspace(&b));
    // A correlated request is a barrier after the release on the same link.
    controller.host_info().unwrap();
    b.poll_machine_updates();
    pair.host
        .broadcast_worktree_list_change(&project.id, &project.path);
    pair.host.push_ai_stats_to_watchers();
    let mut worktrees = false;
    let mut stats = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !worktrees || !stats {
        let update = b.poll_machine_updates();
        worktrees |= update.worktrees;
        stats |= update
            .events
            .iter()
            .any(|(event, _)| event == codux_protocol::workspace::SESSIONS_CHANGED);
        assert!(
            Instant::now() < deadline,
            "missing worktrees={worktrees}, stats={stats}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(a.poll_machine_updates().events.is_empty());
}

#[test]
fn desktop_access_works_without_any_project_and_revocation_preserves_workspace() {
    let pair = Pair::new();
    pair.store().close_project("same-id").unwrap();
    let remote = pair.enter();
    assert!(remote.project_list().projects.is_empty());
    assert_eq!(
        pair.host.snapshot().desktop_access("client"),
        DesktopState::Disabled
    );
    pair.host
        .change_desktop(DesktopChange::Enabled(true))
        .unwrap();
    assert_eq!(
        pair.host.snapshot().desktop_access("client"),
        DesktopState::Unauthorized
    );
    let permission = |allowed| DesktopChange::Device {
        device_id: "client".into(),
        allowed,
    };
    pair.host.change_desktop(permission(true)).unwrap();
    // LAN desktop control no longer asks for a Tailscale/HTTPS address.
    assert_eq!(
        pair.host.snapshot().desktop_access("client"),
        DesktopState::Ready
    );
    assert!(pair.host.snapshot().desktop.origin.is_empty());
    assert_eq!(
        pair.host.snapshot().desktop.mode,
        codux_protocol::desktop::DesktopMode::Managed
    );
    assert!(matches!(
        remote.open_machine_desktop(),
        Err(DesktopState::NotInstalled | DesktopState::Unsupported)
    ));
    pair.host.change_desktop(permission(false)).unwrap();
    assert_eq!(
        pair.host.snapshot().desktop_access("client"),
        DesktopState::Unauthorized
    );
    pair.host
        .change_desktop(DesktopChange::Enabled(false))
        .unwrap();
    assert_eq!(
        pair.host.snapshot().desktop_access("client"),
        DesktopState::Disabled
    );
    assert!(remote.machine_connected());
    assert!(pair.enter().project_list().projects.is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn desktop_bundled_tailremote_is_owned_by_each_authenticated_launch() {
    use std::os::unix::fs::PermissionsExt;

    let pair = Pair::new();
    let helper = pair.base.join("mock-mac-host");
    let trace = pair.base.join("mock-mac-host.trace");
    // An isolated pipe peer, never the real desktop helper or a network server.
    fs::write(
        &helper,
        r#"#!/bin/sh
[ "$#" = 1 ] && [ "$1" = --codux ] || exit 12
IFS= read -r request || exit 13
case "$request" in *desktopPassword*|*secret*|*viewerKey*) exit 14;; esac
case "$request" in *192.168.1.75*) ;; *) exit 15;; esac
case "$request" in *launchId*) ;; *) exit 16;; esac
case "$request" in *ticket*) ;; *) exit 17;; esac
echo start >> "$0.trace"
if [ -f "$0.denied" ]; then echo permission; exit 0; fi
if [ -f "$0.crash" ]; then echo ready 49328; exit 18; fi
echo ready 49328
IFS= read -r until_eof
echo stop >> "$0.trace"
"#,
    )
    .unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    pair.host.use_tailremote_fixture(helper);
    let remote = pair.enter();
    let change = |setting| pair.host.change_desktop(setting).unwrap();
    let allow = |allowed| DesktopChange::Device {
        device_id: "client".into(),
        allowed,
    };
    let open = |password| remote.open_machine_desktop_with_password(uuid::Uuid::new_v4(), password);
    assert!(matches!(open(None), Err(DesktopState::Disabled)));
    change(DesktopChange::Enabled(true));
    assert!(matches!(open(None), Err(DesktopState::Unauthorized)));
    change(allow(true));
    change(DesktopChange::Password(Some("test secret".into())));
    assert!(matches!(open(None), Err(DesktopState::PasswordRequired)));
    assert!(matches!(
        open(Some("wrong")),
        Err(DesktopState::InvalidPassword)
    ));
    assert!(!trace.exists());
    let session = || open(Some("test secret")).unwrap();
    let mut first = session();
    assert!(first.mac_tailremote() && first.mac().is_none() && first.password_verified);
    assert_eq!(first.launch().mode, crate::remote::DesktopMode::Managed);
    assert_eq!(first.address(), "http://192.168.1.75:49328");
    let ticket = first.take_ticket().unwrap();
    assert_eq!(ticket.len(), 64);
    assert!(first.take_ticket().is_none());
    let mut second = session();
    assert_ne!(second.take_ticket().unwrap(), ticket);
    first.close().unwrap();
    assert_eq!(fs::read_to_string(&trace).unwrap(), "start\nstart\nstop\n");
    change(allow(false));
    assert_eq!(
        fs::read_to_string(&trace).unwrap(),
        "start\nstart\nstop\nstop\n"
    );
    second.close().unwrap();
    change(allow(true));
    let third = session();
    change(DesktopChange::Password(None));
    assert!(
        fs::read_to_string(&trace)
            .unwrap()
            .ends_with("start\nstop\n")
    );
    third.close().unwrap();
    let fourth = open(None).unwrap();
    pair.host.disconnect_desktops("client");
    assert_eq!(
        fs::read_to_string(&trace).unwrap().matches("stop").count(),
        4
    );
    fourth.close().unwrap();
    // A failed preflight does not open a session or tear down the workspace.
    let denied = pair.base.join("mock-mac-host.denied");
    fs::write(&denied, []).unwrap();
    assert!(matches!(open(None), Err(DesktopState::ScreenPermission)));
    fs::remove_file(denied).unwrap();
    assert!(remote.machine_connected());
    let survivor = open(None).unwrap();
    let crash = pair.base.join("mock-mac-host.crash");
    fs::write(&crash, []).unwrap();
    let lost = open(None).unwrap();
    fs::remove_file(crash).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        pair.host.drain_events();
        if remote
            .poll_machine_updates()
            .events
            .iter()
            .any(|(kind, event)| {
                kind == "desktop.revoked"
                    && event["launchId"] == lost.launch().launch_id
                    && event["reason"] == "providerExited"
            })
        {
            break;
        }
        assert!(Instant::now() < deadline, "helper exit was not reported");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(pair.host.snapshot().device_list[0].active_desktops, 1);
    assert!(remote.machine_connected());
    drop(lost);
    pair.local.connect_machine_fixture(&pair.target).unwrap();
    assert!(!remote.machine_connected());
    let next = pair.enter();
    let last = next.open_machine_desktop().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while fs::read_to_string(&trace).unwrap().matches("stop").count() != 5 {
        assert!(Instant::now() < deadline, "old route retained its helper");
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(survivor);
    assert_eq!(pair.host.snapshot().device_list[0].active_desktops, 1);
    pair.host.stop_with_message("test");
    assert_eq!(
        fs::read_to_string(&trace).unwrap().matches("stop").count(),
        6
    );
    drop(last);
}

#[test]
fn workspace_memo_and_settings_are_versioned_and_scoped_to_the_original_host() {
    use OperationState::*;
    use codux_protocol::workspace::*;
    let pair = Pair::new();
    let a = pair.enter();
    let b = pair.enter();
    let task = MemoQuery {
        project_id: "same-id".into(),
        task_id: "same-id".into(),
    };
    let empty = b.task_memo(task.clone()).unwrap();
    assert_eq!(empty.revision, 0);
    let op = MemoUpdate {
        project_id: task.project_id.clone(),
        task_id: task.task_id.clone(),
        operation_id: "intent".into(),
        expected_revision: 0,
        text: "draft".into(),
    };
    let saved = a.update_task_memo(op.clone()).unwrap();
    assert_eq!((saved.state, saved.revision), (Applied, Some(1)));
    assert_eq!(b.update_task_memo(op.clone()).unwrap(), saved);
    let changed = MemoUpdate {
        text: "other".into(),
        ..op.clone()
    };
    assert_eq!(b.update_task_memo(changed.clone()).unwrap().state, Conflict);
    let stale = b
        .update_task_memo(MemoUpdate {
            operation_id: "other".into(),
            ..changed
        })
        .unwrap();
    assert_eq!((stale.state, stale.revision), (Conflict, Some(1)));
    assert_eq!(
        a.update_task_memo(MemoUpdate {
            task_id: "missing".into(),
            ..op
        })
        .unwrap()
        .state,
        Forbidden
    );
    assert_eq!(b.task_memo(task.clone()).unwrap().text, "draft");
    assert_eq!(pair.local.task_memo(task).unwrap(), empty);
    let before = b.workspace_settings().unwrap();
    let patch = WorkspacePatch {
        expected_revision: before.revision,
        operation_id: "intent".into(),
        statistics_mode: StatisticsMode::IncludingCache,
    };
    let ack = a.patch_workspace_settings(patch.clone()).unwrap();
    assert_eq!(ack.state, Applied);
    assert_eq!(b.patch_workspace_settings(patch.clone()).unwrap(), ack);
    assert_eq!(
        b.patch_workspace_settings(WorkspacePatch {
            operation_id: "stale".into(),
            ..patch
        })
        .unwrap()
        .state,
        Conflict
    );
    assert_eq!(
        b.workspace_settings().unwrap().statistics_mode,
        StatisticsMode::IncludingCache
    );
    assert_eq!(pair.local.workspace_settings().unwrap(), before);
    assert_eq!(pair.host.snapshot().host_id, "server");
    assert!(b.machine.as_ref().unwrap().request::<_,Value>("workspaceSettings",SETTINGS_PATCH,SETTINGS_RESULT,
        json!({"expectedRevision":1,"operationId":"injected","statisticsMode":"normalized","remote":{"isEnabled":false}})).is_err());
}

#[test]
fn database_read_cannot_write_and_uncertain_writes_are_queried_without_replaying() {
    use OperationState::*;
    use codux_protocol::workspace::*;
    let pair = Pair::new();
    let dir = pair.base.join("server");
    let file = dir.join("fixture.sqlite");
    let conn = rusqlite::Connection::open(&file).unwrap();
    conn.execute_batch("CREATE TABLE markers (value TEXT)")
        .unwrap();
    let profiles = crate::db::DBStore::from_support_dir(dir.clone());
    for (id, read_only) in [("read", true), ("write", false)] {
        profiles
            .upsert(crate::db::DBProfileUpsertRequest {
                id: Some(id.into()),
                project_id: "same-id".into(),
                name: id.into(),
                engine: "sqlite".into(),
                host: None,
                port: None,
                database: file.display().to_string(),
                username: None,
                password: None,
                ssl_mode: None,
                read_only,
            })
            .unwrap();
    }
    let service = pair.enter();
    let op = DbExecute {
        operation_id: "write-once".into(),
        query: DbQuery {
            project_id: "same-id".into(),
            profile_id: "write".into(),
            statement: "INSERT INTO markers VALUES (?1)".into(),
            params: vec![json!("B only")],
        },
    };
    let mut forbidden = op.clone();
    forbidden.query.profile_id = "read".into();
    assert_eq!(
        service.workspace_db_execute(forbidden).unwrap().state,
        Forbidden
    );
    assert_ne!(
        service.workspace_db_query(op.query.clone()).unwrap().state,
        Applied
    );
    let mut sql = op.query.clone();
    sql.params.clear();
    for statement in [
        "PRAGMA query_only=0",
        "COMMIT",
        "ATTACH ':memory:' AS other",
        "WITH x AS (SELECT 1) DELETE FROM markers RETURNING *",
    ] {
        sql.statement = statement.into();
        assert_ne!(
            service.workspace_db_query(sql.clone()).unwrap().state,
            Applied
        );
    }
    let status = OperationQuery {
        kind: DB_EXECUTE.into(),
        project_id: "same-id".into(),
        resource_id: "write".into(),
        operation_id: op.operation_id.clone(),
    };
    assert_eq!(
        service.operation_status(status.clone()).unwrap().state,
        Unknown
    );
    // Drop the original acknowledgement, reconnect, and only ask B for the result.
    drop(service.workspace_db_execute(op.clone()).unwrap());
    let fresh = pair.enter();
    let result = fresh.operation_status(status.clone()).unwrap();
    assert_eq!((result.state, result.affected_rows), (Applied, Some(1)));
    assert_eq!(fresh.workspace_db_execute(op.clone()).unwrap(), result);
    let mut replacement = op;
    replacement.query.params = vec![json!("different")];
    assert_eq!(
        fresh.workspace_db_execute(replacement).unwrap().state,
        Conflict
    );
    sql.statement = "SELECT value FROM markers".into();
    sql.profile_id = "read".into();
    let rows = fresh.workspace_db_query(sql).unwrap();
    assert_eq!(rows.rows, vec![vec![json!("B only")]]);
    assert_eq!(
        conn.query_row("SELECT count(*) FROM markers", [], |r| r.get::<_, u64>(0))
            .unwrap(),
        1
    );
    profiles.delete("same-id", "write".into()).unwrap();
    assert_eq!(fresh.operation_status(status).unwrap().state, Forbidden);
}

#[test]
fn profiles_use_the_remote_store_without_exporting_credentials_or_touching_the_client() {
    use crate::{db::DBProfileUpsertRequest, ssh::SSHProfileUpsertRequest};
    let pair = Pair::new();
    let remote = pair.enter();
    let project = Some("same-id");
    let s = SSHProfileUpsertRequest {
        id: Some("b-ssh".into()),
        name: "fixture".into(),
        host: "fixture.invalid".into(),
        port: 22,
        username: "fixture".into(),
        credential_kind: "password".into(),
        private_key_path: None,
        password: Some("fixture-only".into()),
        key_passphrase: None,
    };
    remote.upsert_ssh_profile(s.clone()).unwrap();
    let mut rename = s.clone();
    rename.name = "B".into();
    rename.password = None;
    remote.upsert_ssh_profile(rename).unwrap();
    let db = DBProfileUpsertRequest {
        id: Some("b-db".into()),
        project_id: "same-id".into(),
        name: "fixture".into(),
        engine: "postgres".into(),
        host: Some("fixture.invalid".into()),
        port: None,
        database: "fixture".into(),
        username: Some("fixture".into()),
        password: Some("fixture-only".into()),
        ssl_mode: None,
        read_only: true,
    };
    remote.upsert_db_profile(db.clone()).unwrap();
    let mut unknown = db;
    unknown.project_id = "unknown".into();
    assert!(remote.upsert_db_profile(unknown).is_err());
    remote.refresh_machine_profiles(project).unwrap();
    let ssh = remote.ssh_profiles().profiles.remove(0);
    assert_eq!(ssh.name, "B");
    assert!(
        ssh.password.is_none() && ssh.key_passphrase.is_none() && ssh.private_key_path.is_empty()
    );
    assert!(
        remote
            .db_profiles(project)
            .profiles
            .remove(0)
            .password
            .is_none()
    );
    assert!(
        remote
            .ssh_launch_command("b-ssh".into())
            .unwrap()
            .command
            .contains("b-ssh")
    );
    assert!(remote.ssh_launch_command("missing".into()).is_err());
    assert!(pair.local.ssh_profiles().profiles.is_empty());
    assert!(pair.local.db_profiles(project).profiles.is_empty());
    let host = RuntimeService::for_machine_host_fixture(pair.host.clone());
    assert!(host.ssh_profiles().profiles.remove(0).password.is_some());
    remote.delete_ssh_profile("b-ssh".into()).unwrap();
    remote.delete_db_profile("same-id", "b-db".into()).unwrap();
    assert!(host.ssh_profiles().profiles.is_empty());
    assert!(host.db_profiles(project).profiles.is_empty());
}

#[test]
fn favorite_commands_follow_the_host_and_survive_a_view_change() {
    use crate::favorite_commands::FavoriteCommand;
    let pair = Pair::new();
    let service = pair.enter();
    let other = pair.enter();
    let a = pair.local.favorite_command_store().unwrap();
    let b = service.favorite_command_store().unwrap();
    let c = other.favorite_command_store().unwrap();
    let global = b
        .upsert(FavoriteCommand {
            id: String::new(),
            title: "global".into(),
            content: "text".into(),
            project_id: None,
        })
        .unwrap();
    let cmd = b
        .upsert(FavoriteCommand {
            id: String::new(),
            title: "project".into(),
            content: "test".into(),
            project_id: Some("same-id".into()),
        })
        .unwrap();
    assert!(a.list(Some("same-id")).is_empty());
    other.refresh_machine_commands().unwrap();
    assert_eq!(c.list(Some("same-id")), vec![cmd.clone(), global.clone()]);
    assert_eq!(c.list(None), vec![global]);
    service.detach_machine();
    assert!(b.remove(&cmd.id).is_err());
    assert!(c.remove(&cmd.id).unwrap());
    assert_eq!(c.list(Some("same-id")).len(), 1);
}

#[cfg(windows)]
#[test]
#[ignore = "requires the pinned offline C++ host fixture from tools/tailremote"]
fn desktop_password_requires_permission_and_revokes_on_rotation() {
    let pair = Pair::new();
    pair.host.use_fixture_desktop(PathBuf::from(
        std::env::var_os("CODUX_TEST_DESKTOP_HOST").unwrap(),
    ));
    let change = |change| pair.host.change_desktop(change).unwrap();
    change(DesktopChange::Origin("https://example.invalid:8443".into()));
    change(DesktopChange::Enabled(true));
    let remote = pair.enter();
    let set = |p: &str| change(DesktopChange::Password(Some(p.to_owned())));
    let open = |p| remote.open_machine_desktop_with_password(uuid::Uuid::new_v4(), p);
    let summary = set("fixture secret");
    assert!(summary.desktop_password_set);
    assert!(!serde_json::to_string(&summary).unwrap().contains("pbkdf2"));
    assert!(matches!(
        open(Some("fixture secret")),
        Err(DesktopState::Unauthorized)
    ));
    change(DesktopChange::Device {
        device_id: "client".into(),
        allowed: true,
    });
    assert!(matches!(open(None), Err(DesktopState::PasswordRequired)));
    assert!(matches!(
        open(Some("incorrect")),
        Err(DesktopState::InvalidPassword)
    ));
    assert_eq!(pair.host.desktop_count("client"), 0);
    let viewer = open(Some("fixture secret")).unwrap();
    assert!(viewer.password_verified);
    set("changed");
    assert_eq!(pair.host.desktop_count("client"), 0);
    viewer.close().unwrap();
    assert!(matches!(
        open(Some("fixture secret")),
        Err(DesktopState::InvalidPassword)
    ));
    open(Some("changed")).unwrap().close().unwrap();
    assert!(!change(DesktopChange::Password(None)).desktop_password_set);
    let viewer = open(None).unwrap();
    assert!(!viewer.password_verified);
    viewer.close().unwrap();
}

#[cfg(windows)]
#[test]
#[ignore = "requires the pinned offline C++ host fixture from tools/tailremote"]
fn managed_desktop_pipe_auth_and_same_device_reconnect() {
    use crate::remote::DesktopMode;
    let fixture = PathBuf::from(std::env::var_os("CODUX_TEST_DESKTOP_HOST").unwrap());
    assert_eq!(fixture.file_name().unwrap(), "codux-managed-host-test.exe");
    let pair = Pair::new();
    pair.host.use_fixture_desktop(fixture);
    let grant = |allowed| DesktopChange::Device {
        device_id: "client".into(),
        allowed,
    };
    pair.host
        .change_desktop(DesktopChange::Mode(DesktopMode::Managed))
        .unwrap();
    pair.host
        .change_desktop(DesktopChange::Origin("https://example.invalid:8443".into()))
        .unwrap();
    pair.host
        .change_desktop(DesktopChange::Enabled(true))
        .unwrap();
    pair.host.change_desktop(grant(true)).unwrap();
    let old = pair.enter();
    pair.host
        .change_desktop(DesktopChange::Origin(
            "https://unreachable.invalid:8443".into(),
        ))
        .unwrap();
    assert!(matches!(
        old.open_machine_desktop(),
        Err(DesktopState::RouteUnavailable)
    ));
    assert!(old.machine_connected());
    pair.host
        .change_desktop(DesktopChange::Origin("https://example.invalid:8443".into()))
        .unwrap();
    let first = old.open_machine_desktop().unwrap();
    let mut second = old.open_machine_desktop().unwrap();
    assert_eq!(pair.host.desktop_count("client"), 2);
    assert_eq!(pair.host.snapshot().device_list[0].active_desktops, 2);
    assert_ne!(first.launch().launch_id, second.launch().launch_id);
    assert!(first.launch().ticket != second.launch().ticket);
    assert!(second.take_ticket().is_some());
    assert!(second.take_ticket().is_none());
    first.close().unwrap();
    assert_eq!(pair.host.desktop_count("client"), 1);
    pair.local.connect_machine_fixture(&pair.target).unwrap();
    assert!(!old.machine_connected());
    let next = pair.enter();
    let third = next.open_machine_desktop().unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    while pair.host.desktop_count("client") != 1 {
        assert!(
            Instant::now() < deadline,
            "previous connection still owns a launch"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(second);
    assert_eq!(pair.host.desktop_count("client"), 1);
    pair.host.change_desktop(grant(false)).unwrap();
    assert_eq!(pair.host.desktop_count("client"), 0);
    assert!(next.machine_connected());
    third.close().unwrap();
    assert!(matches!(
        next.open_machine_desktop(),
        Err(DesktopState::Unauthorized)
    ));
    pair.host.change_desktop(grant(true)).unwrap();
    let kicked = next.open_machine_desktop().unwrap();
    assert_eq!(
        pair.host.disconnect_desktops("client").device_list[0].active_desktops,
        0
    );
    kicked.close().unwrap();
    let lost = next.open_machine_desktop().unwrap();
    pair.host.crash_desktop_fixture();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        pair.host.drain_events();
        if next.poll_machine_updates().events.iter().any(|(key, p)| {
            key == "desktop.revoked"
                && p["launchId"] == lost.launch().launch_id
                && p["reason"] == "providerExited"
        }) {
            break;
        }
        assert!(Instant::now() < deadline, "No desktop provider exit event");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(pair.host.snapshot().device_list[0].active_desktops, 0);
    assert!(next.machine_connected());
    let last = next.open_machine_desktop().unwrap();
    drop(lost);
    assert_eq!(pair.host.desktop_count("client"), 1);
    pair.host.stop_with_message("test");
    assert_eq!(pair.host.desktop_count("client"), 0);
    drop(last);
}

#[test]
fn paired_memory_manager_and_queue_modify_only_the_host_store() {
    let pair = Pair::new();
    for side in ["client", "server"] {
        let root = pair.base.join(side);
        MemoryService::new(root.clone())
            .extraction_status_snapshot()
            .unwrap();
        let db = rusqlite::Connection::open(root.join("memory.sqlite3")).unwrap();
        db.execute("INSERT INTO memory_entries(id,scope,project_id,tier,kind,content,normalized_hash,
            status,access_count,created_at,updated_at,module_key)
            VALUES('same-entry','project','same-id','working','fact',?1,'fixture','active',0,1,1,'general')",[side]).unwrap();
        db.execute("INSERT INTO memory_extraction_queue(id,project_id,tool,session_id,transcript_path,
            source_fingerprint,status,attempts,error,enqueued_at,workspace_path)
            VALUES('same-task','same-id','fixture','session','/fixture','fixture','failed',1,?1,1,'/fixture')",[side]).unwrap();
    }
    let host = RuntimeService::for_machine_host_fixture(pair.host.clone());
    let requests = host.bind_workspace_dispatch().unwrap();
    let (stop, wait) = flume::unbounded::<()>();
    let thread = std::thread::spawn(move || {
        while wait.is_empty() && !wait.is_disconnected() {
            if let Ok(call) = requests.recv_timeout(Duration::from_millis(25)) {
                host.run_memory_request(call);
            }
        }
    });
    let remote = pair.enter();
    assert!(
        remote
            .machine_identity()
            .unwrap()
            .supports("workspaceMemory")
    );
    let pid = Some("same-id");
    assert_eq!(
        remote.reload_memory(pid).recent_entries[0].content,
        "server"
    );
    let local = pair.local.reload_memory(pid);
    assert_eq!(local.recent_entries[0].content, "client");
    assert_eq!(
        remote
            .archive_memory_entry(pid, "same-entry")
            .unwrap()
            .archived_entries,
        1
    );
    assert_eq!(pair.local.reload_memory(pid).archived_entries, 0);
    assert_eq!(
        remote
            .restore_memory_entry(pid, "same-entry")
            .unwrap()
            .active_entries,
        1
    );
    assert!(
        remote
            .reload_memory_manager(&remote.machine_projects(), "project", pid, "active")
            .error
            .is_none()
    );
    remote.clear_failed_memory_extraction("same-task").unwrap();
    assert_eq!(remote.reload_memory(pid).failed_extractions, 0);
    assert_eq!(pair.local.reload_memory(pid).failed_extractions, 1);
    remote.delete_memory_entry(pid, "same-entry").unwrap();
    assert_eq!(remote.reload_memory(pid).active_entries, 0);
    assert_eq!(pair.local.reload_memory(pid).active_entries, 1);
    let local_project = pair.local.project_list().projects.remove(0);
    let mut stale = remote.machine_projects().remove(0);
    stale.runtime_target = local_project.runtime_target;
    assert!(
        remote
            .blackboard_request(&stale, "poll", json!({}))
            .is_err()
    );
    remote.detach_machine();
    assert!(remote.delete_memory_entry(pid, "same-entry").is_err());
    assert_eq!(pair.local.reload_memory(pid).active_entries, 1);
    drop(stop);
    thread.join().unwrap();
}

fn add_hosted_project(pair: &Pair, name: &str, path: &str, target: ProjectRuntimeTarget) -> String {
    pair.store()
        .create_project(crate::project_store::ProjectCreateRequest {
            name: name.into(),
            path: path.into(),
            badge_text: None,
            badge_symbol: None,
            badge_color_hex: None,
            environment_variables: Default::default(),
            runtime_target: target,
        })
        .unwrap()
        .selected_project_id
        .unwrap()
}

#[test]
fn host_wsl_projects_preserve_ownership_without_forwarding_other_paired_hosts() {
    let pair = Pair::new();
    let wsl_id = add_hosted_project(
        &pair,
        "Distro",
        "/srv/work",
        ProjectRuntimeTarget::Wsl {
            distribution: "Ubuntu".into(),
        },
    );
    let other_id = add_hosted_project(
        &pair,
        "Elsewhere",
        "/srv/other",
        ProjectRuntimeTarget::Remote {
            device_id: "different-computer".into(),
        },
    );
    // No user distribution or WSL installation is needed. A disabled provider
    // must fail at B without dispatching a file request to either Windows host.
    let manager = Arc::new(crate::wsl::WslRuntimeManager::new());
    pair.host.attach_workspace_wsl(manager);
    let settings = crate::settings::SettingsService::new(pair.base.join("server"));
    if settings.summary().wsl_enabled {
        settings.toggle_wsl_enabled().unwrap();
    }
    let remote = pair.enter();
    let projects = remote.machine_projects();
    assert_eq!(
        projects.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        vec!["same-id", wsl_id.as_str()]
    );
    assert!(
        projects
            .iter()
            .all(|p| p.runtime_target.remote_device_id() == Some("client"))
    );
    let (message, writable) = remote
        .read_project_file_edit_buffer("/srv/work", "file.txt")
        .unwrap();
    assert!(!writable && message.contains("WSL"));
    assert!(
        remote
            .write_project_file("/srv/work", "file.txt", "wrong")
            .is_err()
    );
    let (message, writable) = remote
        .read_project_file_edit_buffer("/srv/other", "file.txt")
        .unwrap();
    assert!(!writable && message.contains("Unknown project"));
    assert!(
        remote
            .write_project_file("/srv/other", "file.txt", "wrong")
            .is_err()
    );
    let mut picker = remote.clone();
    picker.bind_machine_project(Some(&wsl_id));
    let target = picker.machine_target().unwrap();
    assert!(
        matches!(picker.browse_runtime_directory(&target,Some("/srv/work"),None,false),Err(e) if e.contains("WSL"))
    );
    // Selection may change while a picker or file mutation is still open.
    remote.select_project("same-id").unwrap();
    assert!(
        matches!(picker.browse_runtime_directory(&target,None,None,false),Err(e) if e.contains("WSL"))
    );
    remote.move_project_up(&wsl_id).unwrap();
    remote
        .update_project(&wsl_id, "Renamed", "/srv/work")
        .unwrap();
    let stored = pair.store().projects_snapshot();
    assert_eq!(stored[0].id, wsl_id);
    assert_eq!(stored[0].name, "Renamed");
    assert!(matches!(
        stored[0].runtime_target,
        ProjectRuntimeTarget::Wsl { .. }
    ));
    assert_eq!(stored[2].id, other_id);
    assert_eq!(
        pair.store().list_snapshot().selected_project_id.as_deref(),
        Some(other_id.as_str())
    );
}

#[cfg(windows)]
#[test]
#[ignore = "Use tools/machine-workspace-smoke.py stdio with a just-built agent"]
fn paired_host_reuses_its_stdio_agent_for_workspace_and_terminal() {
    use crate::runtime_terminal::RuntimeTerminalController;
    use std::os::windows::process::CommandExt;

    let agent = std::env::var_os("CODUX_TEST_STDIO_AGENT").unwrap();
    let root = PathBuf::from(std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").unwrap());
    assert!(std::env::temp_dir().starts_with(&root));
    let pair = Pair::new();
    let home = pair.base.join("stdio");
    let work = home.join("project");
    fs::create_dir_all(&work).unwrap();
    {
        let repo = git2::Repository::init(&work).unwrap();
        let tree = repo
            .find_tree(repo.index().unwrap().write_tree().unwrap())
            .unwrap();
        let sig = git2::Signature::now("Workspace Fixture", "fixture@example.test").unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "initial", &tree, &[])
            .unwrap();
    }
    let mut command = std::process::Command::new(agent);
    command
        .creation_flags(0x08000000)
        .arg("runtime-stdio")
        .current_dir(&home)
        .env("HOME", &home)
        .env("USERPROFILE", &home);
    let client = crate::wsl::WslRuntimeClient::start_test_command(command).unwrap();
    assert!(client.supports_paired_terminal);
    let manager = Arc::new(crate::wsl::WslRuntimeManager::new());
    manager.cache_test_client("Ubuntu", client.clone());
    pair.host.attach_workspace_wsl(manager);
    let id = add_hosted_project(
        &pair,
        "Stdio",
        work.to_str().unwrap(),
        ProjectRuntimeTarget::Wsl {
            distribution: "Ubuntu".into(),
        },
    );
    let remote = pair.enter();
    let project = remote
        .machine_projects()
        .into_iter()
        .find(|p| p.id == id)
        .unwrap();
    let mut scoped = remote.clone();
    scoped.bind_machine_project(Some(&project.id));
    let picked = work.join("new");
    let target = remote.machine_target().unwrap();
    scoped
        .create_runtime_directory(&target, picked.to_str().unwrap())
        .unwrap();
    assert!(picked.is_dir());
    scoped
        .delete_runtime_path(&target, picked.to_str().unwrap())
        .unwrap();
    assert!(!picked.exists());
    remote
        .write_project_file(&project.path, "scope.txt", "stdio-owner")
        .unwrap();
    assert_eq!(
        fs::read_to_string(work.join("scope.txt")).unwrap(),
        "stdio-owner"
    );
    assert_eq!(
        remote
            .read_project_file_edit_buffer(&project.path, "scope.txt")
            .unwrap(),
        ("stdio-owner".to_string(), true)
    );
    remote
        .blackboard_request(
            &project,
            "write",
            json!({
                "component":"notes","title":"Fixture","body":"owned by stdio",
            }),
        )
        .unwrap();
    assert_eq!(
        client
            .request("blackboard.snapshot", json!({"projectId":id}))
            .unwrap()["entries"][0]["body"],
        "owned by stdio"
    );
    assert!(
        scoped
            .remote_ai_current_sessions(&project.path, &project.id, false)
            .unwrap()
            .unwrap()
            .is_empty()
    );
    assert!(
        scoped
            .remote_ai_current_sessions(&project.path, "not-the-worktree", false)
            .unwrap()
            .is_err()
    );
    let created = scoped
        .create_worktree_from_request(crate::worktree::WorktreeCreateRequest {
            project_id: id.clone(),
            project_path: project.path.clone(),
            branch_name: "paired-stdio-task".into(),
            task_title: Some("B owns this task".into()),
            base_branch: None,
        })
        .unwrap();
    let branch = created
        .worktrees
        .iter()
        .find(|w| w.branch == "paired-stdio-task")
        .unwrap();
    assert_eq!(created.selected_worktree_id, branch.id);
    let snapshot = pair.store().snapshot();
    assert_eq!(snapshot.selected_worktree_id_by_project.get(&id), Some(&id));
    assert!(
        snapshot
            .worktree_tasks
            .iter()
            .any(|t| t.worktree_id == branch.id && t.title == "B owns this task")
    );
    scoped
        .write_project_file(&branch.path, "second.txt", "task")
        .unwrap();
    assert_eq!(
        fs::read_to_string(PathBuf::from(&branch.path).join("second.txt")).unwrap(),
        "task"
    );
    assert!(!work.join("second.txt").exists());
    let refreshed = scoped.reload_worktrees(Some(&id), Some(&project.path));
    assert!(
        refreshed
            .tasks
            .iter()
            .any(|t| t.worktree_id == branch.id && t.title == "B owns this task")
    );
    assert_eq!(
        refreshed.selected_worktree_id.as_deref(),
        Some(branch.id.as_str())
    );
    let invalid = codux_protocol::workspace::WslProjectRequest {
        project_id: id.clone(),
        method: "terminal.close".into(),
        params: json!({}),
    };
    let machine = remote.machine.as_ref().unwrap();
    let invalid: Result<Value, _> = machine.request(
        "wslProjects",
        codux_protocol::workspace::WSL_CALL,
        codux_protocol::workspace::WSL_RESULT,
        invalid,
    );
    assert!(invalid.is_err());
    let controller = machine.controller().unwrap();
    let config = crate::terminal_pty::TerminalPtyConfig {
        terminal_id: Some("stdio-terminal".into()),
        root_project_id: Some(id.clone()),
        worktree_id: Some(id.clone()),
        root_project_path: Some(project.path.clone()),
        cwd: Some(project.path.clone()),
        cols: Some(80),
        rows: Some(16),
        ..Default::default()
    };
    let sid = controller.open_terminal(&config).unwrap();
    assert_eq!(sid, "stdio-terminal");
    assert!(pair.host.terminal_manager().list().is_empty());
    assert_eq!(client.list_terminals().unwrap()["terminals"][0]["id"], sid);
    assert_eq!(
        controller.list_terminals().unwrap()["wslTerminals"][0]["id"],
        sid
    );
    let (tx, rx) = flume::unbounded();
    let token = controller
        .bind_initial_stream(
            &sid,
            Box::new(move |frame| {
                let _ = tx.send(frame);
            }),
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let mut frame = rx
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap();
        if let Some(candidate) = frame.baseline.take() {
            let baseline = candidate.unwrap();
            assert!(baseline.history_proof.is_some());
            frame
                .recovery_ack
                .unwrap()
                .apply(|| Ok(()))
                .unwrap()
                .unwrap();
            break;
        }
    }
    let (owner_tx, owner_rx) = flume::unbounded();
    client.register_terminal_output(
        &sid,
        Box::new(move |bytes| {
            let _ = owner_tx.send(bytes);
        }),
    );
    assert!(controller.terminal_resize(&sid, 80, 16));
    assert!(controller.terminal_input(&sid, "echo PAIRED_STDIO_OK\r"));
    let mut seen = Vec::new();
    while !String::from_utf8_lossy(&seen).contains("PAIRED_STDIO_OK") {
        let frame = rx
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap();
        if !frame.replay {
            seen.extend(frame.bytes);
        }
    }
    controller.unbind_terminal_stream(&sid, token);
    assert!(client.terminal_input(&sid, b"echo OWNER_STILL_BOUND\r"));
    let mut owner = Vec::new();
    while !String::from_utf8_lossy(&owner).contains("OWNER_STILL_BOUND") {
        owner.extend(
            owner_rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap(),
        );
    }
    assert_eq!(controller.open_terminal(&config).unwrap(), sid);
    assert_eq!(
        client.list_terminals().unwrap()["terminals"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    controller.close_terminal(&sid).unwrap();
    assert!(pair.host.terminal_manager().list().is_empty());
    eprintln!(
        "MACHINE_SMOKE_OK stdio agent picker files blackboard sessions worktree task-selection terminal baseline input reattach owner close"
    );
}
