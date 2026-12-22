use super::*;

fn host() -> MachineHost {
    MachineHost {
        device_id: "a-on-b".into(),
        host_id: "b".into(),
        name: "Studio".into(),
        platform: "windows".into(),
    }
}

fn listing() -> Value {
    json!({
        "version": 2,
        "projects": [{"id": "p", "name": "A", "path": "C:\\Code"}, {"id":"q", "name":"B", "path":"C:\\B"}],
        "selectedProjectId":"q", "selectedWorktreeId":"q0",
        "worktrees":[{"id":"q0","projectId":"q","path":"C:\\B","isDefault":true,
             "status":"ready","name":"B","branch":"main","exists":true}]
    })
}

#[test]
fn only_bound_host_and_instance_can_be_committed() {
    let info =
        json!({"hostId":"b","name":"renamed","platform":"windows","runtimeInstanceId":"second"});
    let identity = MachineIdentity::verify(host(), &info).unwrap();
    assert_eq!(identity.host.name, "renamed");
    assert_eq!(identity.instance, "second");
    for invalid in [
        json!({}),
        json!({"hostId":"c","runtimeInstanceId":"second"}),
        json!({"hostId":"b","runtimeInstanceId":""}),
    ] {
        assert!(MachineIdentity::verify(host(), &invalid).is_err());
    }
}

#[test]
fn project_index_never_uses_a_local_target_and_ignores_delayed_lists() {
    let mut index = MachineIndex::default();
    assert!(index.install(&host(), listing()).unwrap());
    assert_eq!(index.selected.as_deref(), Some("q"));
    assert_eq!(
        index.worktrees["q"].selected_worktree_id.as_deref(),
        Some("q0")
    );
    assert_eq!(index.projects[0].remote_device_id(), Some("a-on-b"));
    assert!(index.projects[0].environment_variables.is_empty());
    index.select("p").unwrap();
    let mut old = listing();
    old["version"] = json!(1);
    old["projects"] = json!([]);
    assert!(!index.install(&host(), old).unwrap());
    assert_eq!(index.projects.len(), 2);
    assert!(index.select("unknown").is_err());
    assert_eq!(index.selected.as_deref(), Some("p"));
    assert!(
        index
            .install(&host(), json!({"version":3,"projects":[]}))
            .unwrap()
    );
    assert!(index.projects.is_empty() && index.selected.is_none());
}

#[test]
fn invalid_payload_does_not_erase_a_valid_snapshot_or_guess_a_project() {
    let mut index = MachineIndex::default();
    index.install(&host(), listing()).unwrap();
    for invalid in [
        json!({}),
        json!({"projects":[{"id":"bad"}]}),
        json!({"projects":[{"id":"p","path":"/x","name":"x"},{"id":"p","path":"/y","name":"y"}]}),
    ] {
        assert!(index.install(&host(), invalid).is_err());
    }
    assert_eq!(index.selected.as_deref(), Some("q"));
    assert_eq!(index.project_for_path("C:\\Code", None).unwrap().id, "p");
    assert!(index.project_for_path("C:\\CodeElsewhere", None).is_none());
}

#[test]
fn equal_paths_on_distinct_distro_projects_require_the_original_project_id() {
    let mut index = MachineIndex::default();
    let listing = json!({"projects":[],"wslProjects":[
        {"id":"one","name":"Distro 1","path":"/home/src"},
        {"id":"two","name":"Distro 2","path":"/home/src"}
    ]});
    index.install(&host(), listing).unwrap();
    index.select("two").unwrap();
    assert!(index.project_for_path("/home/src", None).is_none());
    assert_eq!(
        index.project_for_path("/home/src", Some("one")).unwrap().id,
        "one"
    );
    assert!(
        index
            .project_for_path("/home/src", Some("deleted"))
            .is_none()
    );
}
