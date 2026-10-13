use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_desktop_shell::{
    DesktopDocumentSearchRequestDto, DesktopDocumentSearchRuntime,
    DesktopInboxCompletionRequestDto, DesktopInboxQueryRequestDto, DesktopInboxRuntime,
    DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto, DesktopQuickCaptureRequestDto,
    DesktopProjectionRuntime, DesktopQuickCaptureRuntime, DesktopQuickCaptureSourceDto,
    DesktopV2KnowledgeAccessRuntime, DesktopV2KnowledgeReadRequestDto,
    DesktopV2KnowledgeSearchRequestDto, DesktopV2KnowledgeSearchRuntime,
    DesktopWorkspaceHomeRuntime,
};
use cabinet_domain::document::DocumentBodyPolicy;
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use std::sync::Arc;

#[test]
fn inbox_test_profiles_are_isolated_even_when_clock_nonces_are_identical() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let barrier = Arc::new(std::sync::Barrier::new(8));
    let handles = (0..8).map(|_| {
        let barrier = barrier.clone();
        std::thread::spawn(move || {
            barrier.wait();
            test_root_for_nonce(nonce)
        })
    }).collect::<Vec<_>>();
    let roots = handles.into_iter().map(|handle| handle.join().unwrap())
        .collect::<std::collections::HashSet<_>>();
    for root in &roots { fs::remove_dir_all(root).unwrap(); }
    assert_eq!(roots.len(), 8, "parallel fixtures must atomically claim distinct profiles");
}

#[test]
fn inbox_rejects_unknown_status_without_exposing_metadata() {
    let root = test_root();
    let response = DesktopInboxRuntime::new(root.clone())
        .execute(DesktopInboxQueryRequestDto::new(None, Some("unknown"), 20));
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("INBOX_INVALID_INPUT"));
    assert!(response.items.is_empty());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn empty_inbox_returns_a_safe_empty_page() {
    let root = test_root();
    let response = DesktopInboxRuntime::new(root.clone())
        .execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert!(response.ok);
    assert!(response.items.is_empty());
    assert_eq!(response.next_cursor, None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn oversized_inbox_cache_surfaces_safe_limit_error_and_explicit_rebuild_preserves_metadata() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::capture_inbox_query::CaptureInboxMetadataPageReader;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    struct Profile(std::path::PathBuf);
    impl Drop for Profile { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let profile = Profile(test_root());
    let root = profile.0.clone();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    assert!(capture.execute(DesktopQuickCaptureRequestDto::new("synthetic cache boundary",
        DesktopQuickCaptureSourceDto::GlobalShortcut)).ok);
    drop(capture);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let store = LocalCaptureNoteStore::new(root.clone());
    let metadata = store.list_inbox_metadata(&workspace, None, None, 1).unwrap();
    assert_eq!(metadata.records().len(), 1);
    let metadata_path = store.inbox_metadata_path_for_test(&workspace, metadata.records()[0].facts().document_id());
    let metadata_before = fs::read(&metadata_path).unwrap();
    let index_path = store.inbox_index_path_for_test(&workspace);
    let mut oversized = fs::read(&index_path).unwrap();
    oversized.resize(67_108_865, b' '); // legal trailing JSON whitespace
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let lease = claims.acquire(&workspace).unwrap();
    fs::write(&index_path, &oversized).unwrap();
    drop(lease);
    let response = DesktopInboxRuntime::new(root.clone())
        .execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 1));
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("INBOX_CACHE_LIMIT_EXCEEDED"));
    assert!(!response.retryable);
    assert!(response.items.is_empty());
    assert_eq!(response.next_cursor, None);
    assert_eq!(fs::read(&index_path).unwrap(), oversized, "query must not silently rebuild a rejected cache");
    assert_eq!(fs::read(&metadata_path).unwrap(), metadata_before);
    // Explicitly invalidate only this owned synthetic cache; Native's missing
    // cache path then rebuilds it from unchanged authoritative metadata.
    let lease = claims.acquire(&workspace).unwrap();
    fs::remove_file(&index_path).unwrap();
    drop(lease);
    let recovered = DesktopInboxRuntime::new(root.clone())
        .execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 1));
    assert!(recovered.ok, "{recovered:?}");
    assert_eq!(recovered.items.len(), 1);
    assert_eq!(recovered.items[0].captured_at, metadata.records()[0].facts().captured_at().as_unix_millis());
    let reopened = LocalCaptureNoteStore::new(root.clone());
    assert_eq!(reopened.list_inbox_metadata(&workspace, None, None, 1).unwrap().records(), metadata.records());
    assert_eq!(fs::read(metadata_path).unwrap(), metadata_before);
}

#[test]
fn opaque_completion_token_is_idempotent_without_exposing_document_identity() {
    let root = test_root();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    let saved = capture.execute(DesktopQuickCaptureRequestDto::new(
                "capture",
                DesktopQuickCaptureSourceDto::GlobalShortcut
            ));
    assert!(saved.ok, "capture={saved:?}");
    let inbox = DesktopInboxRuntime::new(root.clone());
    let page = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    let token = page.items[0].completion_token.clone();
    assert!(!token.contains("document-"));
    let completed = inbox.complete(DesktopInboxCompletionRequestDto::new(&token));
    assert!(completed.ok, "{completed:?}");
    assert!(
        inbox
            .complete(DesktopInboxCompletionRequestDto::new(&token))
            .ok
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn captured_document_inbox_completion_home_and_search_agree_after_runtime_restart() {
    let root = test_root();
    let captured_body = "# Capture across restart\ncrossrestartcapturemarker";
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    let saved = capture.execute(DesktopQuickCaptureRequestDto::new(
        captured_body,
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));
    assert!(saved.ok, "capture={saved:?}");
    drop(capture);

    let inbox = DesktopInboxRuntime::new(root.clone());
    let pending = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert!(pending.ok, "pending={pending:?}");
    assert_eq!(pending.items.len(), 1);
    assert_eq!(pending.items[0].status, "pending");
    let captured_at = pending.items[0].captured_at;
    let token = pending.items[0].completion_token.clone();
    assert!(!token.contains("document"));
    assert!(inbox
        .complete(DesktopInboxCompletionRequestDto::new(&token))
        .ok);
    assert!(inbox
        .complete(DesktopInboxCompletionRequestDto::new(&token))
        .ok);
    drop(inbox);

    let restarted_inbox = DesktopInboxRuntime::new(root.clone());
    let pending_after_restart = restarted_inbox
        .execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert!(pending_after_restart.ok);
    assert!(pending_after_restart.items.is_empty());
    let completed_after_restart = restarted_inbox
        .execute(DesktopInboxQueryRequestDto::new(None, Some("processed"), 20));
    assert!(completed_after_restart.ok);
    assert_eq!(completed_after_restart.items.len(), 1);
    assert_eq!(completed_after_restart.items[0].status, "processed");
    assert_eq!(completed_after_restart.items[0].captured_at, captured_at);

    let projection = DesktopProjectionRuntime::new(root.clone(), 65_536, 20, 3).unwrap();
    let published = projection.run_once();
    assert!(published.ok, "projection={published:?}");
    assert!(published.ready_count > 0, "capture did not enqueue projections");
    drop(projection);

    let home = DesktopWorkspaceHomeRuntime::new(root.clone()).execute(home_request());
    assert!(home.ok, "Home={home:?}");
    let recent = home.data.unwrap().recent_documents;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].title, "Capture across restart");

    let search = DesktopDocumentSearchRuntime::new(
        root.clone(),
        DocumentBodyPolicy::new(65_536).unwrap(),
    )
    .unwrap()
    .execute(DesktopDocumentSearchRequestDto {
        workspace_id: "workspace-1".into(),
        text: "crossrestartcapturemarker".into(),
        limit: 20,
    });
    assert!(search.ok, "Search={search:?}");
    let results = search.data.unwrap().results;
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, recent[0].title);
    assert_eq!(results[0].document_id, recent[0].document_id);

    let ports = Arc::new(
        PersonalLocalKnowledgePorts::open(
            &root,
            DocumentBodyPolicy::new(65_536).unwrap(),
        )
        .unwrap(),
    );
    let safe_search = DesktopV2KnowledgeSearchRuntime::with_ports(
        ports.clone(),
        "workspace-1",
        "desktop-local-user",
    )
    .unwrap()
    .execute(DesktopV2KnowledgeSearchRequestDto {
        query: "crossrestartcapturemarker".into(),
        sources: vec!["document".into()],
        limit: 20,
        cursor: None,
    });
    assert!(safe_search.ok, "safe Search={safe_search:?}");
    let resource = safe_search.data.unwrap().items[0].resource.clone();
    let current = DesktopV2KnowledgeAccessRuntime::with_ports(
        ports,
        "workspace-1",
        "desktop-local-user",
    )
    .unwrap()
    .read_current(DesktopV2KnowledgeReadRequestDto { resource });
    assert!(current.ok, "current={current:?}");
    assert_eq!(current.data.unwrap()["markdown"], captured_body);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_query_does_not_rebuild_index_while_workspace_is_busy() {
    use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = test_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let index_path = LocalCaptureNoteStore::new(root.clone()).inbox_index_path_for_test(&workspace);
    assert!(!index_path.exists());
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let inbox = DesktopInboxRuntime::new(root.clone());
    let blocked = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert!(!blocked.ok, "query rebuilt authoritative index during another writer");
    assert!(blocked.retryable);
    assert!(!index_path.exists(), "busy query must not publish an index");
    drop(lease);
    assert!(inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20)).ok);
    assert!(index_path.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_query_and_completion_refuse_store_replacement_without_consuming_token() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    let root = test_root();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    assert!(capture.execute(DesktopQuickCaptureRequestDto::new("capture", DesktopQuickCaptureSourceDto::GlobalShortcut)).ok);
    let inbox = DesktopInboxRuntime::new(root.clone());
    let token = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20)).items[0].completion_token.clone();
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let lease = claims.acquire_store_exclusive().unwrap();
    let query = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    let completion = inbox.complete(DesktopInboxCompletionRequestDto::new(&token));
    assert!(!query.ok && query.retryable);
    assert!(query.items.is_empty());
    assert!(!completion.ok && completion.retryable);
    drop(lease);
    assert_eq!(inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20)).items.len(), 1);
    assert!(inbox.complete(DesktopInboxCompletionRequestDto::new(&token)).ok);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_corrupt_reservation_namespace_fails_closed_and_retry_preserves_token() {
    let root = test_root();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    assert!(capture.execute(DesktopQuickCaptureRequestDto::new("capture", DesktopQuickCaptureSourceDto::GlobalShortcut)).ok);
    let inbox = DesktopInboxRuntime::new(root.clone());
    let token = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20)).items[0].completion_token.clone();
    let namespace = root.join("operations/asset-original-deletion/records");
    fs::create_dir_all(namespace.parent().unwrap()).unwrap();
    fs::write(&namespace, b"not a directory").unwrap();
    let query = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    let completion = inbox.complete(DesktopInboxCompletionRequestDto::new(&token));
    assert!(!query.ok && query.items.is_empty());
    assert!(!completion.ok);
    assert_eq!(query.error_code.as_deref(), Some("INBOX_RECOVERY_REQUIRED"));
    assert_eq!(completion.error_code.as_deref(), Some("INBOX_RECOVERY_REQUIRED"));
    assert_eq!(fs::read(&namespace).unwrap(), b"not a directory");
    fs::remove_file(namespace).unwrap();
    assert_eq!(inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20)).items.len(), 1);
    assert!(inbox.complete(DesktopInboxCompletionRequestDto::new(&token)).ok);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_metadata_only_scope_allows_independent_asset_reservation() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset::AssetId;
    use cabinet_domain::asset_original_deletion_operation::{AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState};
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let root = test_root();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    assert!(capture.execute(DesktopQuickCaptureRequestDto::new("capture", DesktopQuickCaptureSourceDto::GlobalShortcut)).ok);
    DurableAssetOriginalDeletionOperationRepository::new(root.clone()).reserve(
        AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("inbox-independent-deletion").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(),
            AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(), 1,
            AssetOriginalDeletionState::Reserving, None,
        ).unwrap(),
    ).unwrap();
    let inbox = DesktopInboxRuntime::new(root.clone());
    let page = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert!(page.ok, "metadata-only query must not block unrelated deletion: {page:?}");
    assert!(inbox.complete(DesktopInboxCompletionRequestDto::new(&page.items[0].completion_token)).ok);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_completion_refuses_busy_workspace_and_retries_the_same_token_after_release() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = test_root();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    assert!(capture.execute(DesktopQuickCaptureRequestDto::new("capture", DesktopQuickCaptureSourceDto::GlobalShortcut)).ok);
    let inbox = DesktopInboxRuntime::new(root.clone());
    let page = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    let token = page.items[0].completion_token.clone();
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let index_path = cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore::new(root.clone())
        .inbox_index_path_for_test(&WorkspaceId::new("workspace-1").unwrap());
    let index_before = fs::read(&index_path).unwrap();
    let lease = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
    let blocked = inbox.complete(DesktopInboxCompletionRequestDto::new(&token));
    assert!(!blocked.ok, "completion entered during another workspace writer");
    assert!(blocked.retryable);
    assert_eq!(fs::read(index_path).unwrap(), index_before, "busy completion must not publish changed metadata/index");
    drop(lease);
    let pending = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert_eq!(pending.items.len(), 1, "busy completion must not write metadata");
    assert!(inbox.complete(DesktopInboxCompletionRequestDto::new(&token)).ok, "same opaque token must remain retryable");
    let restarted = DesktopInboxRuntime::new(root.clone());
    assert!(restarted.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20)).items.is_empty());
    assert_eq!(restarted.execute(DesktopInboxQueryRequestDto::new(None, Some("processed"), 20)).items.len(), 1);
    let _ = fs::remove_dir_all(root);
}

fn home_request() -> DesktopLocalCommandRequestDto {
    DesktopLocalCommandRequestDto {
        command_name: "local_workspace_home".into(),
        payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
            workspace_id: "workspace-1".into(),
            recent_documents: 12,
            favorites: 8,
            tags: 10,
            recent_changes: 14,
            unfinished_items: 6,
        },
    }
}

fn test_root() -> std::path::PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    test_root_for_nonce(suffix)
}

fn test_root_for_nonce(suffix: u128) -> std::path::PathBuf {
    for attempt in 0..32 {
        let root = std::env::temp_dir().join(format!(
            "cabinet-inbox-runtime-{}-{suffix}-{attempt}", std::process::id()
        ));
        match fs::create_dir(&root) {
            Ok(()) => return root,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("fixture directory creation failed: {error}"),
        }
    }
    panic!("fixture profile namespace exhausted")
}
