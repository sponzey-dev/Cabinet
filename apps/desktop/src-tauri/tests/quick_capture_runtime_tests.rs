use std::fs;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cabinet_core::performance::{
    MeasurementEnvironment, PerformanceFixtureProfile, PerformanceReport, PerformanceSample,
    PerformanceTarget,
};
use cabinet_desktop_shell::{
    DesktopDocumentSearchRequestDto, DesktopDocumentSearchRuntime, DesktopLocalCommandPayloadDto,
    DesktopLocalCommandRequestDto, DesktopProjectionRuntime, DesktopQuickCaptureRequestDto,
    DesktopQuickCaptureRuntime, DesktopQuickCaptureSourceDto, DesktopWorkspaceHomeRuntime,
};

#[test]
fn invalid_quick_capture_input_does_not_create_a_document() {
    let root = TempRoot::new("invalid");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        " \n",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("QUICK_CAPTURE_INVALID_INPUT")
    );
    assert!(!response.retryable);
    assert!(fs::read_dir(&root.path).expect("root").next().is_none());
}

#[test]
fn unicode_quick_capture_saves_without_returning_document_content_or_identity() {
    let root = TempRoot::new("unicode");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# 오늘의 생각\n한글과 emoji ✨를 빠르게 남긴다.",
        DesktopQuickCaptureSourceDto::StatusBar,
    ));

    assert!(response.ok);
    assert_eq!(response.error_code, None);
    assert!(!response.retryable);
    let debug = format!("{response:?}");
    assert!(!debug.contains("오늘의 생각"));
    assert!(!debug.contains("document"));
}

#[test]
fn successful_quick_capture_is_in_home_recent_documents_after_runtime_restart() {
    let root = TempRoot::new("home-recent");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Home shortcut capture\nThis note should be easy to resume.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(response.ok);
    drop(runtime);

    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok, "Home runtime should load the persisted projection");
    let recent = home.data.expect("home data").recent_documents;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].title, "Home shortcut capture");
}

#[test]
fn failed_home_handoff_recovers_same_capture_without_duplicate_recent_entries() {
    let root = TempRoot::new("home-recent-retry");
    let blocker = root.path.join("home-projections");
    fs::write(&blocker, "block Home projection directory creation").expect("blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Retried Home shortcut\nThe Home projection is repaired once storage returns.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );

    let first = runtime.execute(request.clone());
    assert_eq!(
        first.error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    assert!(first.retryable);

    fs::remove_file(blocker).expect("remove projection blocker");
    drop(runtime);
    let resumed_runtime =
        DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("resumed runtime");
    let retry = resumed_runtime.execute(request);
    assert!(
        retry.ok,
        "the same capture operation should resume its handoff"
    );
    drop(resumed_runtime);

    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok, "Home runtime should load the recovered projection");
    let recent = home.data.expect("home data").recent_documents;
    assert_eq!(recent.len(), 1, "retry must not duplicate the recent entry");
    assert_eq!(recent[0].title, "Retried Home shortcut");
}

#[test]
fn failed_search_projection_handoff_retries_after_restart_without_duplicate_capture() {
    let root = TempRoot::new("projection-handoff-retry");
    // Corrupt only the projection-work boundary: deletion reservations must remain readable
    // so this fixture still fails after canonical commit, not at the new common Root guard.
    fs::create_dir_all(root.path.join("operations")).unwrap();
    let blocker = root.path.join("operations/projection");
    fs::write(&blocker, "blocks durable projection work").expect("blocker");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Recovered search handoff\nrecoveredsearchhandofftoken",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let failed = first.execute(request.clone());
    assert_eq!(
        failed.error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    assert!(failed.retryable);
    drop(first);

    fs::remove_file(blocker).expect("remove blocker");
    let restarted = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("restart");
    let recovered = restarted.execute(request);
    assert!(recovered.ok, "recovered={recovered:?}");
    drop(restarted);

    let projection = DesktopProjectionRuntime::new(root.path.clone(), 65_536, 20, 3).unwrap();
    let published = projection.run_once();
    assert!(published.ok, "projection={published:?}");
    assert_eq!(published.ready_count, 3);
    drop(projection);

    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok);
    let recent = home.data.unwrap().recent_documents;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].title, "Recovered search handoff");

    let search = DesktopDocumentSearchRuntime::new(
        root.path.clone(),
        cabinet_domain::document::DocumentBodyPolicy::new(65_536).unwrap(),
    )
    .unwrap()
    .execute(DesktopDocumentSearchRequestDto {
        workspace_id: "workspace-1".into(),
        text: "recoveredsearchhandofftoken".into(),
        limit: 10,
    });
    assert!(search.ok, "search={search:?}");
    assert_eq!(search.data.unwrap().results.len(), 1);
}

#[cfg(unix)]
#[test]
fn failed_home_publication_barrier_recovers_after_restart_without_duplicate_recent_entries() {
    use std::os::unix::fs::PermissionsExt;
    struct Restore(PathBuf, fs::Permissions);
    impl Drop for Restore { fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); } }
    let root = TempRoot::new("home-publication-retry");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    assert!(runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Existing shortcut\nPreserve the other current document.", DesktopQuickCaptureSourceDto::GlobalShortcut,
    )).ok);
    let directory = root.path.join("home-projections");
    let restore = Restore(directory.clone(), fs::metadata(&directory).unwrap().permissions());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(&directory).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let request = DesktopQuickCaptureRequestDto::new(
        "# Retried publication\nThe published shortcut must not acknowledge a failed directory barrier.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let failed = runtime.execute(request.clone());
    drop(restore);
    assert_eq!(failed.error_code.as_deref(), Some("QUICK_CAPTURE_RECOVERY_REQUIRED"));
    assert!(failed.retryable);
    drop(runtime);
    let partial = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(partial.ok);
    assert_eq!(partial.data.unwrap().recent_documents.len(), 2, "do not roll back the partial Home publication");
    let restarted = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    assert!(restarted.execute(request).ok);
    drop(restarted);
    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok);
    let recent = home.data.unwrap().recent_documents;
    assert_eq!(recent.len(), 2);
    assert_eq!(recent.iter().filter(|document| document.title == "Retried publication").count(), 1);
    assert_eq!(recent.iter().filter(|document| document.title == "Existing shortcut").count(), 1);
}

#[test]
fn failed_catalog_handoff_recovers_after_restart_without_duplicate_recent_entries() {
    let root = TempRoot::new("catalog-handoff-retry");
    let blocker = root.path.join("document-link-catalog");
    fs::write(&blocker, "block catalog directory creation").expect("blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Retried catalog shortcut\nHome and catalog rejoin the same capture after storage recovery.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = runtime.execute(request.clone());
    assert_eq!(first.error_code.as_deref(), Some("QUICK_CAPTURE_RECOVERY_REQUIRED"));
    assert!(first.retryable);
    fs::remove_file(blocker).expect("remove catalog blocker");
    drop(runtime);
    let resumed = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("resumed runtime");
    assert!(resumed.execute(request).ok, "same operation must repair its partial handoff");
    drop(resumed);
    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok);
    let recent = home.data.expect("home data").recent_documents;
    assert_eq!(recent.len(), 1, "partial Home success must not duplicate on catalog retry");
    assert_eq!(recent[0].title, "Retried catalog shortcut");
}

#[test]
fn oversized_quick_capture_is_rejected_before_any_write() {
    let root = TempRoot::new("oversized");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        &"x".repeat(65_537),
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("QUICK_CAPTURE_INVALID_INPUT")
    );
    assert!(fs::read_dir(&root.path).expect("root").next().is_none());
}

#[test]
fn projection_commit_recovery_is_exposed_as_retryable_safe_response() {
    let root = TempRoot::new("recovery");
    fs::write(
        root.path.join("current-document-revision-projections"),
        "blocks projection identity directory",
    )
    .expect("projection blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Recovery\nThis must not be reported as saved.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    assert!(response.retryable);
}

#[test]
fn failed_capture_keeps_the_draft_and_retries_after_the_projection_blocker_is_removed() {
    let root = TempRoot::new("retry-draft");
    let blocker = root.path.join("current-document-revision-projections");
    fs::write(&blocker, "blocks projection identity directory").expect("projection blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Retry\nThe draft must survive the failed save.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );

    assert_eq!(
        runtime.execute(request.clone()).error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    assert!(runtime.load_private_draft().present);
    fs::remove_file(blocker).expect("remove blocker");
    assert!(runtime.execute(request).ok);
    assert!(!runtime.load_private_draft().present);
}

#[test]
fn private_quick_capture_capability_loads_and_discards_only_the_pending_draft() {
    let root = TempRoot::new("private-draft");
    fs::write(
        root.path.join("current-document-revision-projections"),
        "blocks projection identity directory",
    )
    .expect("projection blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    assert!(!runtime.load_private_draft().present);
    runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Recovered\nOnly the capture window may restore this.",
        DesktopQuickCaptureSourceDto::StatusBar,
    ));

    let draft = runtime.load_private_draft();
    assert!(draft.present);
    assert_eq!(
        draft.text.as_deref(),
        Some("# Recovered\nOnly the capture window may restore this.")
    );
    assert!(runtime.discard_draft().ok);
    assert!(!runtime.load_private_draft().present);
}

#[test]
fn private_draft_save_survives_runtime_restart_before_window_close() {
    let root = TempRoot::new("draft-before-close");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Before close\nDraft survives the capture window lifecycle.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    assert!(first.save_private_draft(request).ok);
    drop(first);

    let second = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    assert_eq!(
        second.load_private_draft().text.as_deref(),
        Some("# Before close\nDraft survives the capture window lifecycle.")
    );
}

#[test]
fn root_contention_preserves_private_capture_draft_without_lifecycle_or_canonical_writes() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
    use cabinet_ports::capture_note_operation_state::CaptureNoteOperationStatePort;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = TempRoot::new("root-before-lifecycle");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(root.path.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    let failed = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Root capture\nprivate draft",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));
    assert!(!failed.ok);
    assert!(failed.retryable);
    let store = LocalCaptureNoteStore::new(root.path.clone());
    let draft = store
        .load_draft(&workspace)
        .unwrap()
        .expect("typed text must remain private and durable");
    assert!(
        store
            .load(&workspace, draft.facts().operation_id())
            .unwrap()
            .is_none(),
        "Root collision must occur before capture lifecycle mutation, not create an unresumable receipt-less operation"
    );
    drop(lease);
}

#[test]
fn root_contention_capture_retries_after_restart_without_duplicate_document_or_version() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
    use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = TempRoot::new("root-retry-capture");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(root.path.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let request = DesktopQuickCaptureRequestDto::new(
        "# Root retry\nprivate draft",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    assert!(!first.execute(request.clone()).ok);
    let facts = LocalCaptureNoteStore::new(root.path.clone())
        .load_draft(&workspace)
        .unwrap()
        .unwrap()
        .facts()
        .clone();
    drop(first);
    drop(lease);
    let restarted = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    let retried = restarted.execute(request);
    assert!(
        retried.ok,
        "same draft operation must resume after Root becomes available: {retried:?}"
    );
    let history = LocalVersionStore::new(root.path.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            facts.document_id(),
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 1);
    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok);
    assert_eq!(home.data.unwrap().recent_documents.len(), 1);
    assert!(!restarted.load_private_draft().present);
}

#[test]
fn receiptless_canonical_projection_failure_recovers_after_restart_without_a_second_version() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
    use cabinet_ports::capture_note_operation_state::CaptureNoteOperationStatePort;
    use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
    let root = TempRoot::new("receiptless-canonical-retry");
    let blocker = root.path.join("authoring-current");
    fs::write(&blocker, b"synthetic projection failure").unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let request = DesktopQuickCaptureRequestDto::new(
        "# Receiptless capture\ncanonical commit precedes projection",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    let failed = first.execute(request.clone());
    assert!(!failed.ok);
    assert!(failed.retryable);
    let store = LocalCaptureNoteStore::new(root.path.clone());
    let facts = store
        .load_draft(&workspace)
        .unwrap()
        .unwrap()
        .facts()
        .clone();
    let lifecycle = store
        .load(&workspace, facts.operation_id())
        .unwrap()
        .unwrap();
    assert!(lifecycle.commit_receipt().is_none());
    let versions = LocalVersionStore::new(root.path.join(LOCAL_DOCUMENT_VERSION_ROOT));
    assert_eq!(
        versions
            .list_history(
                &workspace,
                facts.document_id(),
                HistoryPageRequest::first(10).unwrap()
            )
            .unwrap()
            .entries()
            .len(),
        1,
        "failure must occur after canonical append, not just before commit"
    );
    drop(first);
    fs::remove_file(&blocker).unwrap();
    let restarted = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    let response = restarted.execute(request);
    assert!(
        response.ok,
        "exact ambiguous capture retry must finish: {response:?}"
    );
    assert_eq!(
        versions
            .list_history(
                &workspace,
                facts.document_id(),
                HistoryPageRequest::first(10).unwrap()
            )
            .unwrap()
            .entries()
            .len(),
        1
    );
    assert!(!restarted.load_private_draft().present);
    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert_eq!(home.data.unwrap().recent_documents.len(), 1);
}

#[test]
fn receiptless_capture_retry_preserves_a_newer_current_document_and_history() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    use cabinet_adapters::local_create_document_revision_runtime::LocalCreateDocumentRevisionRuntime;
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_adapters::local_update_document_revision_runtime::LocalUpdateDocumentRevisionRuntime;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_domain::document::DocumentBodyPolicy;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    use cabinet_ports::document_repository::DocumentRepository;
    use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
    use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
    use cabinet_usecases::update_document_revision::UpdateDocumentRevisionInput;
    let root = TempRoot::new("receiptless-newer-current");
    let blocker = root.path.join("authoring-current");
    fs::write(&blocker, b"synthetic post-commit failure").unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let request = DesktopQuickCaptureRequestDto::new(
        "# Original capture\nprivate draft",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    assert!(!first.execute(request.clone()).ok);
    let facts = LocalCaptureNoteStore::new(root.path.clone())
        .load_draft(&workspace)
        .unwrap()
        .unwrap()
        .facts()
        .clone();
    let versions = LocalVersionStore::new(root.path.join(LOCAL_DOCUMENT_VERSION_ROOT));
    let original = versions
        .list_history(
            &workspace,
            facts.document_id(),
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap()
        .entries()[0]
        .version_id()
        .clone();
    drop(first);
    fs::remove_file(&blocker).unwrap();
    // Repair the original canonical projection independently, without creating a
    // capture receipt, so a real normal writer can author the newer current.
    LocalCreateDocumentRevisionRuntime::new(
        root.path.clone(),
        DocumentBodyPolicy::new(65_536).unwrap(),
    )
    .execute(CreateDocumentRevisionInput::new(
        facts.operation_id().as_str(),
        workspace.as_str(),
        facts.document_id().as_str(),
        "# Original capture\nprivate draft",
        "quick-capture",
        "Quick capture",
    ))
    .unwrap();
    let newer = LocalUpdateDocumentRevisionRuntime::new(
        root.path.clone(),
        DocumentBodyPolicy::new(65_536).unwrap(),
    )
    .execute(UpdateDocumentRevisionInput::new(
        "newer-operation",
        workspace.as_str(),
        facts.document_id().as_str(),
        original.as_str(),
        "# Newer current\nmust not be rolled back",
        "synthetic",
        "newer edit",
    ))
    .unwrap();
    let before = versions
        .list_history(
            &workspace,
            facts.document_id(),
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(before.entries().len(), 2);
    let restarted = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    let response = restarted.execute(request);
    assert!(!response.ok);
    assert!(response.retryable);
    assert!(restarted.load_private_draft().present);
    let after = versions
        .list_history(
            &workspace,
            facts.document_id(),
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(after.entries(), before.entries());
    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert_eq!(
        LocalCurrentDocumentVersionPointer::new(root.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace, facts.document_id())
            .unwrap()
            .as_ref(),
        Some(newer.version_id())
    );
    // Check both the current pointer and retained canonical snapshot after rejection.
    assert_eq!(
        versions
            .get_version_snapshot(&workspace, facts.document_id(), newer.version_id())
            .unwrap()
            .unwrap()
            .body()
            .as_str(),
        "# Newer current\nmust not be rolled back"
    );
    assert!(home.ok);
    let current = LocalDocumentRepository::with_body_policy(
        root.path.join("authoring-current"),
        DocumentBodyPolicy::new(65_536).unwrap(),
    )
    .get_current_by_id(&workspace, facts.document_id())
    .unwrap()
    .unwrap();
    assert_eq!(
        current.body().as_str(),
        "# Newer current\nmust not be rolled back"
    );
}

#[test]
fn corrupt_reservation_namespace_preserves_capture_draft_without_lifecycle_writes() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
    use cabinet_ports::capture_note_operation_state::CaptureNoteOperationStatePort;
    let root = TempRoot::new("corrupt-reservation-capture");
    let parent = root.path.join("operations/asset-original-deletion");
    fs::create_dir_all(&parent).unwrap();
    fs::write(parent.join("records"), b"invalid reservation namespace").unwrap();
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).unwrap();
    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Corrupt reservation\nretain private draft",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));
    assert!(!response.ok);
    assert!(response.retryable);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let store = LocalCaptureNoteStore::new(root.path.clone());
    let draft = store.load_draft(&workspace).unwrap().unwrap();
    assert!(
        store
            .load(&workspace, draft.facts().operation_id())
            .unwrap()
            .is_none()
    );
    assert!(!root.path.join(LOCAL_DOCUMENT_VERSION_ROOT).exists());
}

#[test]
#[cfg_attr(debug_assertions, ignore = "release-only timing gate: --release, warmup20/samples200/p95<=300ms")]
fn durable_quick_capture_success_p95_is_within_three_hundred_milliseconds() {
    const WARM_UP_SAMPLES: usize = 20;
    const MEASURED_SAMPLES: usize = 200;
    let root = TempRoot::new("p95");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    for _ in 0..WARM_UP_SAMPLES {
        assert!(
            runtime
                .execute(DesktopQuickCaptureRequestDto::new(
                    "# Fast capture\ncontent",
                    DesktopQuickCaptureSourceDto::GlobalShortcut,
                ))
                .ok
        );
    }
    let mut samples = Vec::with_capacity(MEASURED_SAMPLES);
    let mut elapsed_ms = Vec::with_capacity(MEASURED_SAMPLES);
    for _ in 0..MEASURED_SAMPLES {
        let started = Instant::now();
        assert!(
            runtime
                .execute(DesktopQuickCaptureRequestDto::new(
                    "# Fast capture\ncontent",
                    DesktopQuickCaptureSourceDto::GlobalShortcut,
                ))
                .ok
        );
        let duration_ms = started.elapsed().as_millis().try_into().unwrap();
        elapsed_ms.push(duration_ms);
        samples.push(PerformanceSample::new(
            PerformanceTarget::CaptureDurableSuccess,
            duration_ms,
        ));
    }
    // Development-only aggregate timing: no request, document, ID or path data.
    // Keep every measured sample in the original report and the 300ms gate.
    for (window, values) in elapsed_ms.chunks(40).enumerate() {
        let mut ordered = values.to_vec();
        ordered.sort_unstable();
        eprintln!("capture.window={} count={} median_ms={} p95_ms={} max_ms={}",
            window, ordered.len(), ordered[ordered.len() / 2],
            ordered[(ordered.len() * 95).div_ceil(100) - 1], ordered.last().unwrap());
    }
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::small(),
        MeasurementEnvironment::new(
            "local-quick-capture",
            "warm canonical commit, metadata, handoff and readback",
        ),
        samples,
    );
    eprintln!("capture.p95_ms={:?} goal_ms=300 warmup={WARM_UP_SAMPLES} samples={MEASURED_SAMPLES} build={}",
        report.p95_ms(PerformanceTarget::CaptureDurableSuccess),
        if cfg!(debug_assertions) { "debug" } else { "release" });
    assert!(report.passes_ms_goal(PerformanceTarget::CaptureDurableSuccess, 300),
        "durable capture p95={:?}ms; goal=300ms; warmup={WARM_UP_SAMPLES}; samples={MEASURED_SAMPLES}; debug build",
        report.p95_ms(PerformanceTarget::CaptureDurableSuccess));
}

fn home_request() -> DesktopLocalCommandRequestDto {
    DesktopLocalCommandRequestDto {
        command_name: "local_workspace_home".to_string(),
        payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
            workspace_id: "workspace-1".to_string(),
            recent_documents: 12,
            favorites: 8,
            tags: 10,
            recent_changes: 14,
            unfinished_items: 6,
        },
    }
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-desktop-quick-capture-{label}-{}-{suffix}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
