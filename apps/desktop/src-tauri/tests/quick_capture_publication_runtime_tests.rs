use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
use cabinet_desktop_shell::{
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime, DesktopDocumentSearchRequestDto,
    DesktopDocumentSearchRuntime, DesktopProjectionRuntime, DesktopQuickCaptureRequestDto,
    DesktopQuickCaptureRuntime, DesktopQuickCaptureSourceDto,
};
use cabinet_domain::document::DocumentBodyPolicy;
use std::{
    cell::Cell,
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn normal_capture_publication_runs_after_admission_release_and_is_searchable_without_restart() {
    let root = Root::new();
    // Production bootstrap migrates before composing a process-owned projection runtime.
    LocalDocumentStoreMigration::new(root.0.clone(), DocumentBodyPolicy::new(65_536).unwrap())
        .execute()
        .unwrap();
    let projection = DesktopProjectionRuntime::new(root.0.clone(), 65_536, 20, 3).unwrap();
    let runtime = DesktopQuickCaptureRuntime::new(root.0.clone(), 65_536).unwrap();
    let calls = Cell::new(0);
    let mut captured_id = None;
    let body = "# Native publication\nnativecapturepublicationneedle\n";
    let response = runtime.execute_with_publication(
        DesktopQuickCaptureRequestDto::new(body, DesktopQuickCaptureSourceDto::GlobalShortcut),
        |workspace, document| {
            calls.set(calls.get() + 1);
            assert_eq!(workspace.as_str(), "workspace-1");
            captured_id = Some(document.as_str().to_string());
            let published = projection.run_once();
            assert!(
                published.ok,
                "publication must run after capture Root→Doc guards release: {published:?}"
            );
            assert_eq!(
                published.ready_count, 3,
                "search/links/graph must all publish"
            );
            assert_eq!(published.failed_count, 0);
            assert_eq!(published.retry_scheduled_count, 0);
        },
    );
    assert!(response.ok, "{response:?}");
    assert_eq!(
        calls.get(),
        1,
        "normal host publication must be requested exactly once"
    );
    let search =
        DesktopDocumentSearchRuntime::new(root.0.clone(), DocumentBodyPolicy::new(65_536).unwrap())
            .unwrap();
    let found = search.execute(DesktopDocumentSearchRequestDto {
        workspace_id: "workspace-1".into(),
        text: "nativecapturepublicationneedle".into(),
        limit: 10,
    });
    assert!(found.ok, "{found:?}");
    assert_eq!(found.data.unwrap().results.len(), 1);
    let query = DesktopDocumentQueryRuntime::new(root.0.clone(), 65_536).unwrap();
    let document = captured_id.unwrap();
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(),
        document_id: document.clone(),
    });
    assert!(current.ok);
    assert_eq!(current.data.unwrap().body.as_deref(), Some(body));
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".into(),
        document_id: document,
        limit: 20,
        cursor: None,
    });
    assert!(history.ok);
    assert_eq!(
        history.data.unwrap().entries.len(),
        1,
        "publication must not append another capture version"
    );
    assert!(
        !serde_json::to_string(&response)
            .unwrap()
            .contains("publicationneedle")
    );
    assert!(
        !serde_json::to_string(&response)
            .unwrap()
            .contains("document-")
    );
}

#[test]
fn rejected_capture_does_not_run_publication() {
    let root = Root::new();
    let runtime = DesktopQuickCaptureRuntime::new(root.0.clone(), 65_536).unwrap();
    let calls = Cell::new(0);
    let rejected = runtime.execute_with_publication(
        DesktopQuickCaptureRequestDto::new(" \n", DesktopQuickCaptureSourceDto::GlobalShortcut),
        |_, _| calls.set(calls.get() + 1),
    );
    assert!(!rejected.ok);
    assert_eq!(calls.get(), 0);
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 0);
}

struct Root(PathBuf);
impl Root {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "cabinet-capture-publication-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
