use cabinet_desktop_shell::{
    DesktopGraphGroupPreferenceDto, DesktopGraphPreferenceDto,
    DesktopGraphPreferenceLoadRequestDto, DesktopGraphPreferenceRuntime,
    DesktopGraphPreferenceSaveRequestDto,
};
use std::time::{SystemTime, UNIX_EPOCH};

fn temporary_root(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "cabinet-graph-preference-{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn preference() -> DesktopGraphPreferenceDto {
    let mut preference = DesktopGraphPreferenceDto::default();
    preference.global.depth = 2;
    preference.global.direction = "incoming".into();
    preference.global.include_unresolved = false;
    preference.global.show_orphans = false;
    preference.global.camera.center_x = 25.0;
    preference.global.camera.center_y = -50.0;
    preference.global.camera.zoom_percent = 150.0;
    preference.local.depth = 2;
    preference
}

#[test]
fn clean_install_defaults_and_saved_preference_round_trips() {
    let root = temporary_root("roundtrip");
    let runtime = DesktopGraphPreferenceRuntime::new(root.clone());
    let request = DesktopGraphPreferenceLoadRequestDto {
        workspace_id: "workspace-1".into(),
    };
    let initial = runtime.load(request.clone());
    assert!(initial.ok);
    assert_eq!(initial.data.unwrap().global.depth, 1);

    let saved = runtime.save(DesktopGraphPreferenceSaveRequestDto {
        workspace_id: "workspace-1".into(),
        preference: preference(),
    });
    assert!(saved.ok);
    assert_eq!(runtime.load(request).data, Some(preference()));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn legacy_v2_file_migrates_to_independent_global_and_local_modes() {
    let root = temporary_root("legacy");
    let runtime = DesktopGraphPreferenceRuntime::new(root.clone());
    assert!(
        runtime
            .save(DesktopGraphPreferenceSaveRequestDto {
                workspace_id: "workspace-1".into(),
                preference: preference(),
            })
            .ok
    );
    let file = std::fs::read_dir(root.join("ui-settings/graph"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(
        &file,
        br#"{
      "schemaVersion":2,"depth":2,"direction":"outgoing",
      "includeUnresolved":false,"includeAssets":true,"includeExternal":true,
      "camera":{"centerX":10.0,"centerY":20.0,"zoomPercent":125.0}
    }"#,
    )
    .unwrap();

    let migrated = runtime
        .load(DesktopGraphPreferenceLoadRequestDto {
            workspace_id: "workspace-1".into(),
        })
        .data
        .unwrap();
    assert_eq!(migrated.schema_version, 5);
    assert_eq!(migrated.global, migrated.local);
    assert_eq!(migrated.global.depth, 2);
    assert!(migrated.global.include_external);
    assert!(migrated.global.show_orphans);
    assert!(migrated.global.existing_documents_only);
    assert!(!migrated.global.include_tags);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn legacy_v3_modes_gain_authoritative_document_filter_defaults() {
    let root = temporary_root("legacy-v3");
    let runtime = DesktopGraphPreferenceRuntime::new(root.clone());
    assert!(
        runtime
            .save(DesktopGraphPreferenceSaveRequestDto {
                workspace_id: "workspace-1".into(),
                preference: preference(),
            })
            .ok
    );
    let file = std::fs::read_dir(root.join("ui-settings/graph"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut legacy = serde_json::to_value(preference()).unwrap();
    legacy["schemaVersion"] = serde_json::Value::from(3);
    for mode in ["global", "local"] {
        legacy[mode].as_object_mut().unwrap().remove("showOrphans");
        legacy[mode]
            .as_object_mut()
            .unwrap()
            .remove("existingDocumentsOnly");
    }
    std::fs::write(&file, serde_json::to_vec(&legacy).unwrap()).unwrap();

    let migrated = runtime
        .load(DesktopGraphPreferenceLoadRequestDto {
            workspace_id: "workspace-1".into(),
        })
        .data
        .unwrap();
    assert_eq!(migrated.schema_version, 5);
    assert!(migrated.global.show_orphans);
    assert!(migrated.global.existing_documents_only);
    assert!(migrated.local.show_orphans);
    assert!(migrated.local.existing_documents_only);
    assert!(!migrated.local.include_tags);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn legacy_v4_modes_gain_disabled_tag_node_default() {
    let root = temporary_root("legacy-v4");
    let runtime = DesktopGraphPreferenceRuntime::new(root.clone());
    assert!(
        runtime
            .save(DesktopGraphPreferenceSaveRequestDto {
                workspace_id: "workspace-1".into(),
                preference: preference(),
            })
            .ok
    );
    let file = std::fs::read_dir(root.join("ui-settings/graph"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut legacy = serde_json::to_value(preference()).unwrap();
    legacy["schemaVersion"] = serde_json::Value::from(4);
    for mode in ["global", "local"] {
        legacy[mode].as_object_mut().unwrap().remove("includeTags");
    }
    std::fs::write(&file, serde_json::to_vec(&legacy).unwrap()).unwrap();

    let migrated = runtime
        .load(DesktopGraphPreferenceLoadRequestDto {
            workspace_id: "workspace-1".into(),
        })
        .data
        .unwrap();
    assert_eq!(migrated.schema_version, 5);
    assert!(!migrated.global.include_tags);
    assert!(!migrated.local.include_tags);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn corrupt_or_invalid_preference_falls_back_without_exposing_a_path() {
    let root = temporary_root("corrupt");
    let runtime = DesktopGraphPreferenceRuntime::new(root.clone());
    assert!(
        runtime
            .save(DesktopGraphPreferenceSaveRequestDto {
                workspace_id: "workspace-1".into(),
                preference: preference(),
            })
            .ok
    );
    let settings_root = root.join("ui-settings/graph");
    let file = std::fs::read_dir(&settings_root)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(file, b"not-json").unwrap();
    let response = runtime.load(DesktopGraphPreferenceLoadRequestDto {
        workspace_id: "workspace-1".into(),
    });
    assert!(response.ok);
    assert_eq!(response.data.as_ref().unwrap().global.depth, 1);
    assert!(!format!("{response:?}").contains(root.to_string_lossy().as_ref()));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn invalid_workspace_and_out_of_range_preference_fail_closed() {
    let root = temporary_root("invalid");
    let runtime = DesktopGraphPreferenceRuntime::new(root.clone());
    let invalid_workspace = runtime.load(DesktopGraphPreferenceLoadRequestDto {
        workspace_id: " ".into(),
    });
    assert!(!invalid_workspace.ok);
    assert_eq!(
        invalid_workspace.error_code.as_deref(),
        Some("GRAPH_PREFERENCE_WORKSPACE_INVALID")
    );
    let mut invalid = preference();
    invalid.local.camera.zoom_percent = 900.0;
    let response = runtime.save(DesktopGraphPreferenceSaveRequestDto {
        workspace_id: "workspace-1".into(),
        preference: invalid,
    });
    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("GRAPH_PREFERENCE_INVALID")
    );

    let mut unsafe_groups = preference();
    unsafe_groups.global.groups = vec![
        DesktopGraphGroupPreferenceDto {
            id: "work".into(),
            query: "tag:work".into(),
            color: "teal".into(),
            priority: 0,
            enabled: true,
        },
        DesktopGraphGroupPreferenceDto {
            id: "home".into(),
            query: "tag:home".into(),
            color: "#fff".into(),
            priority: 0,
            enabled: true,
        },
    ];
    let response = runtime.save(DesktopGraphPreferenceSaveRequestDto {
        workspace_id: "workspace-1".into(),
        preference: unsafe_groups,
    });
    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("GRAPH_PREFERENCE_INVALID")
    );
    let _ = std::fs::remove_dir_all(root);
}
