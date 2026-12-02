use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_adapters::durable_local_link_index::DurableLocalLinkIndex;
use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_adapters::durable_search_projection_generation_repository::DurableSearchProjectionGenerationRepository;
use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopGlobalKnowledgeGraphRequestDto, DesktopGlobalKnowledgeGraphRuntime,
    DesktopKnowledgeGraphRuntime, DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto,
    DesktopProjectionRuntime, DesktopSearchProjectionRecoveryRunner,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::graph::GraphEdgeKind;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::graph_projection::GraphProjectionStore;
use cabinet_ports::link_index::LinkIndex;
use cabinet_ports::projection_work::ProjectionWorkRepository;
use cabinet_ports::projection_work_clock::{ProjectionWorkClock, ProjectionWorkClockError};
use cabinet_ports::search_index::{SearchIndex, SearchQuery};
use cabinet_ports::search_projection_generation::SearchProjectionGeneration;
use cabinet_ports::search_projection_generation_repository::SearchProjectionGenerationRepository;
use cabinet_ports::search_projection_recovery::SearchProjectionRecoveryRunner;
use cabinet_usecases::document::DocumentChangeEvent;
use cabinet_usecases::projection_work::EnqueueProjectionWorkUsecase;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct FixedProjectionWorkClock;

#[test]
fn selected_sqlite_cold_constructors_and_corrupt_replacement_preserve_active_reservations() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::{asset::AssetId, asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState}};
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    use cabinet_desktop_shell::{DesktopAssetSearchRuntime, DesktopDocumentSearchRuntime};
    use cabinet_domain::document::DocumentBodyPolicy;
    for kind in 0..4 {
        let temp = Temp::new(&format!("selected-sqlite-cold-reserved-{kind}"));
        let path = temp.path.join("search-projection.sqlite");
        let original = b"synthetic corrupt reserved index";
        if kind == 3 { fs::write(&path, original).unwrap(); }
        let mut journal = DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone());
        journal.reserve(AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("sqlite-cold-reservation").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), AssetId::from_sha256_hex(&"b".repeat(64)).unwrap(),
            1, AssetOriginalDeletionState::Reserving, None).unwrap()).unwrap();
        let rejected = match kind {
            0 => DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).is_err(),
            1 => DesktopDocumentSearchRuntime::new(temp.path.clone(), DocumentBodyPolicy::new(4096).unwrap()).is_err(),
            2 => DesktopAssetSearchRuntime::new(temp.path.clone()).is_err(),
            _ => DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3).is_err(),
        };
        assert!(rejected);
        if kind == 3 { assert!(fs::read(&path).unwrap() == original); }
        else { assert!(!path.exists()); }
        assert!(!fs::read_dir(&temp.path).unwrap().any(|entry|
            entry.unwrap().file_name().to_string_lossy().starts_with("search-projection.sqlite.corrupt-")));
    }
}

#[test]
fn selected_sqlite_corrupt_replacement_preserves_recovery_sidecars() {
    let temp = Temp::new("selected-sqlite-corrupt-sidecar");
    let path = temp.path.join("search-projection.sqlite");
    let original = b"synthetic corrupt index requiring explicit recovery";
    fs::write(&path, original).unwrap();
    let wal = temp.path.join("search-projection.sqlite-wal");
    fs::write(&wal, b"synthetic committed recovery evidence").unwrap();
    assert!(DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3).is_err());
    assert!(fs::read(&path).unwrap() == original, "a database and its recovery evidence must not be separated");
    assert!(fs::read(&wal).unwrap() == b"synthetic committed recovery evidence");
    assert!(!fs::read_dir(&temp.path).unwrap().any(|entry|
        entry.unwrap().file_name().to_string_lossy().starts_with("search-projection.sqlite.corrupt-")));
}

#[test]
fn selected_sqlite_projection_key_backfill_requires_store_authority_and_verified_retry() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentPath, DocumentTitle};
    use cabinet_ports::search_index::SearchDocumentRecord;
    let temp = Temp::new("selected-sqlite-backfill-busy-retry");
    let path = temp.path.join("search-projection.sqlite");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut index = Fts5SearchIndex::open(&path).unwrap();
    index.upsert_document(&workspace, SearchDocumentRecord::new(
        DocumentId::new("doc-1").unwrap(), DocumentTitle::new("Fixture").unwrap(),
        DocumentPath::new("fixture.md").unwrap(),
        DocumentBody::new("synthetic indexed needle", DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
    )).unwrap();
    drop(index);
    let sql = rusqlite::Connection::open(&path).unwrap();
    sql.execute("DELETE FROM document_projection_keys", []).unwrap();
    drop(sql);
    let before = fs::read(&path).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claims.acquire_store_exclusive().unwrap();
    assert!(DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).is_err());
    assert!(fs::read(&path).unwrap() == before);
    drop(lease);
    drop(DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap());
    assert!(!Fts5SearchIndex::open_read_only(&path).unwrap().needs_key_backfill().unwrap());
    let after = fs::read(&path).unwrap();
    assert!(after != before);
    let lease = claims.acquire_store_exclusive().unwrap();
    drop(DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap());
    assert!(fs::read(&path).unwrap() == after, "ready warm constructor must remain nonmutating");
    drop(lease);
}

#[test]
fn selected_sqlite_projection_warm_open_preserves_recovery_evidence_when_store_busy() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    let temp = Temp::new("selected-sqlite-warm-journal-busy");
    let path = temp.path.join("search-projection.sqlite");
    drop(Fts5SearchIndex::open(&path).unwrap());
    let journal = temp.path.join("search-projection.sqlite-journal");
    fs::write(&journal, b"synthetic interrupted initializer evidence").unwrap();
    let before = fs::read(&path).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let _lease = claims.acquire_store_exclusive().unwrap();
    let result = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3);
    assert!(fs::read(&path).unwrap() == before);
    assert!(fs::read(&journal).unwrap() == b"synthetic interrupted initializer evidence");
    assert!(result.is_err(), "warm mutation/recovery must defer under store contention");
}

#[test]
fn selected_sqlite_query_readers_remain_available_without_writes_when_store_busy() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_desktop_shell::{DesktopAssetSearchRuntime, DesktopDocumentSearchRuntime};
    use cabinet_domain::document::DocumentBodyPolicy;
    let temp = Temp::new("selected-sqlite-warm-read-busy");
    drop(Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap());
    let before = fs::read(temp.path.join("search-projection.sqlite")).unwrap();
    let claim = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let _lease = claim.acquire_store_exclusive().unwrap();
    let _documents = DesktopDocumentSearchRuntime::new(temp.path.clone(), DocumentBodyPolicy::new(4096).unwrap()).unwrap();
    let _assets = DesktopAssetSearchRuntime::new(temp.path.clone()).unwrap();
    assert!(fs::read(temp.path.join("search-projection.sqlite")).unwrap() == before);
    for suffix in ["-journal", "-wal", "-shm"] {
        assert!(!temp.path.join(format!("search-projection.sqlite{suffix}")).exists());
    }
}

#[cfg(unix)]
#[test]
fn selected_sqlite_redirected_root_cannot_open_query_readers() {
    use cabinet_desktop_shell::{DesktopAssetSearchRuntime, DesktopDocumentSearchRuntime};
    use cabinet_domain::document::DocumentBodyPolicy;
    let temp = Temp::new("selected-sqlite-root-redirect");
    let real = temp.path.join("real");
    fs::create_dir(&real).unwrap();
    drop(Fts5SearchIndex::open(&real.join("search-projection.sqlite")).unwrap());
    let alias = temp.path.join("alias");
    std::os::unix::fs::symlink(&real, &alias).unwrap();
    let before = fs::read(real.join("search-projection.sqlite")).unwrap();
    assert!(DesktopDocumentSearchRuntime::new(alias.clone(), DocumentBodyPolicy::new(4096).unwrap()).is_err());
    assert!(DesktopAssetSearchRuntime::new(alias).is_err());
    assert!(fs::read(real.join("search-projection.sqlite")).unwrap() == before);
}

#[test]
fn selected_sqlite_projection_cold_open_preserves_absence_when_store_busy() {
    assert_selected_sqlite_cold_open_preserves_absence(0);
}

#[test]
fn selected_sqlite_document_search_cold_open_preserves_absence_when_store_busy() {
    assert_selected_sqlite_cold_open_preserves_absence(1);
}

#[test]
fn selected_sqlite_asset_search_cold_open_preserves_absence_when_store_busy() {
    assert_selected_sqlite_cold_open_preserves_absence(2);
}

fn assert_selected_sqlite_cold_open_preserves_absence(kind: u8) {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_desktop_shell::{DesktopAssetSearchRuntime, DesktopDocumentSearchRuntime};
    use cabinet_domain::document::DocumentBodyPolicy;
    let temp = Temp::new(&format!("selected-sqlite-cold-busy-{kind}"));
    let claim = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claim.acquire_store_exclusive().unwrap();
    let rejected = match kind {
        0 => DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).is_err(),
        1 => DesktopDocumentSearchRuntime::new(temp.path.clone(), DocumentBodyPolicy::new(4096).unwrap()).is_err(),
        2 => DesktopAssetSearchRuntime::new(temp.path.clone()).is_err(),
        _ => unreachable!(),
    };
    assert!(!temp.path.join("search-projection.sqlite").exists(),
        "cold selected SQLite initialization must not write under another store lease; kind={kind}");
    assert!(rejected, "uninitialized storage must not be reported available while busy");
    drop(lease);
    assert!(DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).is_ok());
    assert!(temp.path.join("search-projection.sqlite").is_file());
}

#[test]
fn selected_sqlite_corrupt_replacement_preserves_original_when_store_busy() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    let temp = Temp::new("selected-sqlite-corrupt-busy");
    let path = temp.path.join("search-projection.sqlite");
    let original = b"synthetic corrupt selected index";
    fs::write(&path, original).unwrap();
    let claim = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claim.acquire_store_exclusive().unwrap();
    let result = DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3);
    assert_eq!(fs::read(&path).unwrap(), original,
        "busy maintenance must not rename or replace the corrupt selected index");
    assert!(!fs::read_dir(&temp.path).unwrap().any(|entry|
        entry.unwrap().file_name().to_string_lossy().starts_with("search-projection.sqlite.corrupt-")));
    assert!(result.is_err());
    drop(lease);
}

#[test]
fn selected_enqueue_reservations_keep_scope_and_verified_queue_across_restart() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::{asset::AssetId, asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState},
        projection_work::ProjectionWorkState};
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let temp = Temp::new("projection-enqueue-reservation-restart");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    let asset = AssetId::from_sha256_hex(&"b".repeat(64)).unwrap();
    let body = format!("# Related\n![[asset:{}|Fixture]]", asset.as_str());
    assert!(authoring.execute(create("related", "related.md", &body, "rv1")).ok);
    assert!(authoring.execute(create("independent", "independent.md", "# Independent", "iv1")).ok);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let queue = DurableProjectionWorkRepository::new(temp.path.clone());
    let initial = queue.list_resumable(20).unwrap();
    assert!(runtime.run_once().ok);
    DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone()).reserve(
        AssetOriginalDeletionOperation::restore(AssetOriginalDeletionOperationId::new("enqueue-reservation").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), asset, 1, AssetOriginalDeletionState::Reserving, None).unwrap()).unwrap();
    let before = initial.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>();
    let related = runtime.request_reindex("workspace-1", "related");
    assert!(!related.ok);
    assert_eq!(related.error_code.as_deref(), Some("projection_reindex.scope_unavailable"));
    assert_eq!(initial.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>(), before);
    let independent = runtime.request_reindex("workspace-1", "independent");
    assert!(independent.ok, "unrelated reservations must permit the exact target: {independent:?}");
    assert_eq!(independent.reset_count, 3);
    let after_target = initial.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>();
    let whole = runtime.reconcile_current("workspace-1", 20);
    assert!(!whole.ok);
    assert_eq!(whole.error_code.as_deref(), Some("workspace_asset_mutation.asset_reserved"));
    assert_eq!(runtime.request_reindex("", "independent").error_code.as_deref(), Some("projection_reindex.invalid_input"));
    assert_eq!(runtime.reconcile_current("workspace-1", 0).error_code.as_deref(), Some("projection_reconcile.invalid_input"));
    assert_eq!(initial.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>(), after_target);
    drop(runtime);
    let reopened = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert_eq!(reopened.get_freshness("workspace-1", "independent").state.as_deref(), Some("stale"));
    for work in initial.iter().filter(|work| work.identity().document_id().as_str() == "independent") {
        let durable = queue.get(work.identity()).unwrap().unwrap();
        assert_eq!(durable.state(), ProjectionWorkState::Pending);
        assert_eq!(durable.attempt(), 0);
    }
}

#[test]
fn reconcile_late_busy_document_preserves_entire_queue() {
    assert_reconcile_scope_rejection_preserves_queue(true);
}

#[test]
fn reconcile_late_current_body_drift_preserves_entire_queue() {
    assert_reconcile_scope_rejection_preserves_queue(false);
}

fn assert_reconcile_scope_rejection_preserves_queue(busy: bool) {
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_domain::projection_work::{ProjectionWorkEvent, ProjectionWorkState};
    let temp = Temp::new("projection-reconcile-late-scope");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    let first = authoring.execute(create("a-first", "first.md", "# First", "av1"));
    assert!(first.ok, "synthetic fixture creation failed: {first:?}");
    assert!(authoring.execute(create("z-last", "last.md", "# Last", "zv1")).ok);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let mut queue = DurableProjectionWorkRepository::new(temp.path.clone());
    let initial = queue.list_resumable(20).unwrap();
    let first = initial.iter().find(|work| work.identity().document_id().as_str() == "a-first").unwrap();
    assert!(runtime.run_once().ok);
    let ready = queue.get(first.identity()).unwrap().unwrap();
    queue.replace(ready.transition(ProjectionWorkEvent::ReindexRequested).unwrap(),
        ProjectionWorkState::Ready).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let last = DocumentId::new("z-last").unwrap();
    let lease = if busy {
        Some(LocalDocumentMutationLock::new(temp.path.clone()).acquire(&workspace, &last).unwrap())
    } else {
        fs::write(temp.path.join("authoring-current/workspace-1/documents/by-id/z-last/body.md"),
            "# Changed outside committed current").unwrap();
        None
    };
    let before = initial.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>();
    let response = runtime.reconcile_current("workspace-1", 20);
    let after = initial.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>();
    assert!(after == before, "late busy/unverifiable current must preserve the whole queue: {response:?}");
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some(if busy {
        "projection_reconcile.document_busy"
    } else { "projection_reconcile.scope_unavailable" }));
    drop(lease);
    if busy {
        assert!(runtime.reconcile_current("workspace-1", 20).ok);
    }
}

#[test]
fn reconcile_late_document_corruption_preserves_earlier_document_queue() {
    use cabinet_domain::projection_work::{ProjectionWorkEvent, ProjectionWorkState};
    let temp = Temp::new("projection-reconcile-late-corrupt");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(authoring.execute(create("a-first", "first.md", "# First", "av1")).ok);
    assert!(authoring.execute(create("z-last", "last.md", "# Last", "zv1")).ok);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let mut queue = DurableProjectionWorkRepository::new(temp.path.clone());
    let first = queue.list_resumable(20).unwrap().into_iter()
        .find(|work| work.identity().document_id().as_str() == "a-first").unwrap();
    assert!(runtime.run_once().ok);
    let ready = queue.get(first.identity()).unwrap().unwrap();
    queue.replace(ready.transition(ProjectionWorkEvent::ReindexRequested).unwrap(),
        ProjectionWorkState::Ready).unwrap();
    let records = temp.path.join("operations/projection");
    let corrupt = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path()).find(|path| {
        let text = fs::read_to_string(path).unwrap();
        text.contains("document\t7a2d6c617374\n") && text.contains("kind\tgraph\n")
    }).unwrap();
    fs::write(corrupt, "corrupt last document queue fixture").unwrap();
    let snapshot = || {
        let mut rows = fs::read_dir(&records).unwrap().map(|entry| {
            let path = entry.unwrap().path();
            (path.clone(), fs::read(path).unwrap())
        }).collect::<Vec<_>>();
        rows.sort();
        rows
    };
    let before = snapshot();
    let response = runtime.reconcile_current("workspace-1", 20);
    assert!(snapshot() == before, "late document corruption must not mutate earlier documents: {response:?}");
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("projection_reconcile.corrupted_state"));
}

#[test]
fn reindex_corrupt_late_projection_preserves_earlier_queue_records() {
    let temp = Temp::new("projection-reindex-late-corrupt");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(authoring.execute(create("source", "source.md", "# Source", "sv1")).ok);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert!(runtime.run_once().ok);
    let records = temp.path.join("operations/projection");
    let graph = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path())
        .find(|path| fs::read_to_string(path).unwrap().contains("kind\tgraph\n")).unwrap();
    fs::write(graph, "corrupt graph queue fixture").unwrap();
    let snapshot = || {
        let mut rows = fs::read_dir(&records).unwrap().map(|entry| {
            let path = entry.unwrap().path();
            (path.clone(), fs::read(path).unwrap())
        }).collect::<Vec<_>>();
        rows.sort();
        rows
    };
    let before = snapshot();
    let response = runtime.request_reindex("workspace-1", "source");
    assert_eq!(snapshot(), before, "late queue corruption must be detected before any reset: {response:?}");
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("projection_reindex.corrupted_state"));
}

#[test]
fn reindex_and_reconcile_root_busy_preserve_exact_projection_queue() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::projection_work::{ProjectionWorkEvent, ProjectionWorkState};
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    for reconcile in [false, true] {
        let temp = Temp::new("projection-enqueue-root-busy");
        let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
        assert!(authoring.execute(create("source", "source.md", "# Source", "sv1")).ok);
        let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
        let mut queue = DurableProjectionWorkRepository::new(temp.path.clone());
        let identities = queue.list_resumable(20).unwrap();
        assert!(runtime.run_once().ok);
        if reconcile {
            let ready = queue.get(identities[0].identity()).unwrap().unwrap();
            queue.replace(ready.transition(ProjectionWorkEvent::ReindexRequested).unwrap(),
                ProjectionWorkState::Ready).unwrap();
        }
        let before = identities.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>();
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
        let lease = claims.acquire(&workspace).unwrap();
        let (ok, code) = if reconcile {
            let response = runtime.reconcile_current("workspace-1", 20);
            (response.ok, response.error_code)
        } else {
            let response = runtime.request_reindex("workspace-1", "source");
            (response.ok, response.error_code)
        };
        let after = identities.iter().map(|work| queue.get(work.identity()).unwrap()).collect::<Vec<_>>();
        assert_eq!(after, before, "busy admission must precede queue reset/enqueue; reconcile={reconcile}");
        assert!(!ok);
        assert_eq!(code.as_deref(), Some("workspace_mutation_claim.conflict"));
        drop(lease);
        assert!(if reconcile { runtime.reconcile_current("workspace-1", 20).ok }
            else { runtime.request_reindex("workspace-1", "source").ok });
    }
}

#[test]
fn projection_worker_root_busy_preserves_queue_and_does_not_materialize_search() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = Temp::new("projection-root-busy");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(authoring.execute(create("source", "source.md", "# Source\nreserved search fixture", "sv1")).ok);
    drop(authoring);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let _lease = claims.acquire(&workspace).unwrap();
    let before = runtime.get_freshness("workspace-1", "source");
    assert_eq!(before.state.as_deref(), Some("stale"));
    let queue = DurableProjectionWorkRepository::new(temp.path.clone());
    let queued_before = queue.list_resumable(20).unwrap();
    let index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let search_before = index.search(&workspace, SearchQuery::new("reserved", 20).unwrap()).unwrap();
    let graphs = DurableLocalGraphProjectionStore::new(temp.path.clone());
    let document = DocumentId::new("source").unwrap();
    let graph_before = graphs.get_projection(&workspace, &document).unwrap();
    let response = runtime.run_once();
    let after = runtime.get_freshness("workspace-1", "source");
    assert_eq!(after.state, before.state,
        "busy common authority must defer before queue/Search/Graph writes: {response:?}");
    assert_eq!(response.ready_count, 0);
    assert_eq!(queue.list_resumable(20).unwrap(), queued_before);
    assert_eq!(index.search(&workspace, SearchQuery::new("reserved", 20).unwrap()).unwrap(), search_before);
    assert_eq!(graphs.get_projection(&workspace, &document).unwrap(), graph_before);
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("PROJECTION_WORK_DEFERRED"));
    drop(_lease);
    assert!(runtime.run_once().ok);
    assert_eq!(runtime.get_freshness("workspace-1", "source").state.as_deref(), Some("ready"));
}

#[test]
fn projection_worker_document_busy_defers_without_consuming_queue_attempts() {
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    let temp = Temp::new("projection-document-busy");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(authoring.execute(create("source", "source.md", "# Source", "sv1")).ok);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("source").unwrap();
    let lock = LocalDocumentMutationLock::new(temp.path.clone());
    let lease = lock.acquire(&workspace, &document).unwrap();
    let queue = DurableProjectionWorkRepository::new(temp.path.clone());
    let before = queue.list_resumable(20).unwrap();
    let response = runtime.run_once();
    assert_eq!(response.error_code.as_deref(), Some("PROJECTION_WORK_DEFERRED"));
    assert_eq!(queue.list_resumable(20).unwrap(), before);
    drop(lease);
    assert!(runtime.run_once().ok);
}

#[test]
fn document_worker_authorizes_markdown_only_assets_without_blocking_independent_document() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::{asset::AssetId, asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState}};
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let temp = Temp::new("projection-markdown-only-reserved");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let body = format!("# Source\n![[asset:{}|Fixture]]", asset.as_str());
    assert!(authoring.execute(create("source", "source.md", &body, "sv1")).ok);
    assert!(authoring.execute(create("independent", "independent.md", "# Independent", "iv1")).ok);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone()).reserve(
        AssetOriginalDeletionOperation::restore(AssetOriginalDeletionOperationId::new("reserved-markdown").unwrap(),
            workspace.clone(), asset, 1, AssetOriginalDeletionState::Reserving, None).unwrap()).unwrap();
    let queue = DurableProjectionWorkRepository::new(temp.path.clone());
    let before = queue.list_resumable(20).unwrap().into_iter()
        .filter(|work| work.identity().document_id().as_str() == "source").collect::<Vec<_>>();
    let graphs = DurableLocalGraphProjectionStore::new(temp.path.clone());
    let source = DocumentId::new("source").unwrap();
    let before_graph = graphs.get_projection(&workspace, &source).unwrap();
    let response = runtime.run_once();
    for work in &before {
        assert_eq!(queue.get(work.identity()).unwrap(), Some(work.clone()),
            "Markdown-only reserved asset must defer before all projection writes: {response:?}");
    }
    assert_eq!(graphs.get_projection(&workspace, &source).unwrap(), before_graph);
    assert_eq!(response.ready_count, 3);
    assert_eq!(response.error_code.as_deref(), Some("PROJECTION_WORK_DEFERRED"));
    assert_eq!(runtime.get_freshness("workspace-1", "independent").state.as_deref(), Some("ready"));
}

impl ProjectionWorkClock for FixedProjectionWorkClock {
    fn now_epoch_ms(&self) -> Result<u64, ProjectionWorkClockError> {
        Ok(1_723_960_000_123)
    }
}

#[test]
fn asset_worker_defers_reserved_target_but_projects_independent_asset() {
    use cabinet_adapters::{durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
        durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository,
        durable_asset_search_projection_work_repository::DurableAssetSearchProjectionWorkRepository};
    use cabinet_domain::{asset::{AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId,
        AssetMediaType, AssetMetadata, AssetPreviewCapability},
        asset_original_deletion_operation::{AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState},
        asset_search_projection_work::{AssetMetadataDigest, AssetSearchProjectionWork}};
    use cabinet_ports::{asset_metadata_catalog::AssetMetadataCatalog,
        asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository,
        asset_search_projection_work::AssetSearchProjectionWorkRepository,
        asset_search_index::{AssetSearchIndex, AssetSearchQuery}};
    let temp = Temp::new("projection-independent-assets");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let mut metadata = DurableAssetMetadataCatalog::new(temp.path.clone());
    let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    let reserved = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let independent = AssetId::from_sha256_hex(&"b".repeat(64)).unwrap();
    let mut queued = Vec::new();
    for (asset, name) in [(&reserved, "reserved.txt"), (&independent, "independent.txt")] {
        let record = AssetCatalogRecord::new(AssetMetadata::new(asset.clone(),
            AssetFileName::new(name).unwrap(), AssetMediaType::new("text/plain").unwrap(), 1).unwrap(),
            1, AssetPreviewCapability::Text, AssetExtractionStatus::NotRequested).unwrap();
        metadata.put(&workspace, record).unwrap();
        let work = AssetSearchProjectionWork::upsert(workspace.clone(), asset.clone(),
            AssetMetadataDigest::from_sha256_hex(&"c".repeat(64)).unwrap());
        queue.enqueue(work.clone()).unwrap();
        queued.push(work);
    }
    DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone()).reserve(
        AssetOriginalDeletionOperation::restore(AssetOriginalDeletionOperationId::new("pending-delete").unwrap(),
            workspace.clone(), reserved.clone(), 1, AssetOriginalDeletionState::Reserving, None).unwrap()).unwrap();
    let response = runtime.run_once();
    assert_eq!(response.error_code.as_deref(), Some("PROJECTION_WORK_DEFERRED"));
    assert_eq!(response.ready_count, 1);
    assert_eq!(queue.get(&queued[0]).unwrap(), Some(queued[0].clone()));
    assert_eq!(queue.list_resumable(20).unwrap(), vec![queued[0].clone()]);
    let index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    assert!(index.search_assets(&workspace, AssetSearchQuery::new("reserved", 20).unwrap()).unwrap().results().is_empty());
    let results = index.search_assets(&workspace, AssetSearchQuery::new("independent", 20).unwrap()).unwrap();
    assert_eq!(results.results().len(), 1);
    assert_eq!(results.results()[0].asset_id(), &independent);
    // An old deletion event is not current deletion authority after same-hash reimport.
    queue.enqueue(AssetSearchProjectionWork::delete(workspace.clone(), independent.clone(),
        cabinet_domain::asset_search_projection_work::AssetSearchTombstone::from_sha256_hex(&"d".repeat(64)).unwrap())).unwrap();
    assert_eq!(runtime.run_once().ready_count, 1);
    assert_eq!(queue.get(&queued[0]).unwrap(), Some(queued[0].clone()));
    let restarted = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let surviving = restarted.search_assets(&workspace, AssetSearchQuery::new("independent", 20).unwrap()).unwrap();
    assert_eq!(surviving.results().len(), 1);
    assert_eq!(surviving.results()[0].asset_id(), &independent);
    let corrupt_work = AssetSearchProjectionWork::upsert(workspace.clone(), independent.clone(),
        AssetMetadataDigest::from_sha256_hex(&"e".repeat(64)).unwrap());
    queue.enqueue(corrupt_work.clone()).unwrap();
    let workspace_segment: String = workspace.as_str().as_bytes().iter()
        .map(|byte| format!("{byte:02x}")).collect();
    let record_path = temp.path.join("assets/metadata").join(workspace_segment)
        .join(format!("{}.asset", independent.as_str()));
    fs::write(&record_path, b"corrupted metadata fixture").unwrap();
    let blocked = runtime.run_once();
    assert_eq!(queue.get(&corrupt_work).unwrap(), Some(corrupt_work),
        "unknown current metadata must defer before queue attempts: {blocked:?}");
    assert_eq!(fs::read(&record_path).unwrap(), b"corrupted metadata fixture");
}

#[test]
fn projection_runtime_materializes_search_links_and_graph_across_restart() {
    let temp = Temp::new("projection-e2e");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(create(
                "target",
                "target.md",
                "# Target\ntarget body",
                "tv1"
            ))
            .ok
    );
    assert!(
        authoring
            .execute(create(
                "source",
                "source.md",
                "# Source\nsearch needle [[Target]]",
                "sv1",
            ))
            .ok
    );
    drop(authoring);

    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let stale = runtime.get_freshness("workspace-1", "source");
    assert!(stale.ok);
    assert_eq!(stale.state.as_deref(), Some("stale"));
    let response = runtime.run_once();
    assert!(response.ok);
    assert_eq!(response.ready_count, 6);
    assert_eq!(response.retry_scheduled_count, 0);
    assert_eq!(response.failed_count, 0);
    let ready = runtime.get_freshness("workspace-1", "source");
    assert_eq!(ready.state.as_deref(), Some("ready"));
    assert_eq!(ready.current_version_id.as_deref(), Some("sv1"));
    assert_eq!(ready.projections.len(), 3);

    let reindex = runtime.request_reindex("workspace-1", "source");
    assert!(reindex.ok);
    assert_eq!(reindex.reset_count, 3);
    assert_eq!(
        runtime
            .get_freshness("workspace-1", "source")
            .state
            .as_deref(),
        Some("stale")
    );
    let repaired = runtime.run_once();
    assert_eq!(repaired.ready_count, 3);
    assert_eq!(
        runtime
            .get_freshness("workspace-1", "source")
            .state
            .as_deref(),
        Some("ready")
    );
    drop(runtime);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let source = DocumentId::new("source").unwrap();
    let search = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let page = search
        .search(&workspace, SearchQuery::new("needle", 10).unwrap())
        .unwrap();
    assert_eq!(page.results().len(), 1);
    assert_eq!(page.results()[0].document_id().as_str(), "source");

    let links = DurableLocalLinkIndex::new(temp.path.clone());
    let projected = links
        .get_document_links(&workspace, &source)
        .unwrap()
        .expect("link projection");
    assert_eq!(projected.backlinks().len(), 1);
    assert_eq!(
        projected.backlinks()[0].target_document_id().as_str(),
        "target"
    );

    let graph = DurableLocalGraphProjectionStore::new(temp.path.clone())
        .get_projection(&workspace, &source)
        .unwrap()
        .expect("graph projection");
    assert_eq!(graph.freshness_revision(), "sv1");
    assert_eq!(graph.graph().edges().len(), 1);

    assert!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .list_resumable(20)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn startup_recovery_rebuilds_assets_in_workspaces_without_current_documents() {
    assert_asset_only_recovery(false);
}

#[test]
fn corrupt_index_recovery_rebuilds_asset_only_workspace_and_restarts() {
    assert_asset_only_recovery(true);
}

fn assert_asset_only_recovery(corrupt: bool) {
    use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
    use cabinet_domain::asset::{AssetCatalogRecord, AssetMetadata, AssetId, AssetFileName,
        AssetMediaType, AssetPreviewCapability, AssetExtractionStatus};
    use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
    use cabinet_desktop_shell::{DesktopAssetSearchRuntime, DesktopAssetSearchRequestDto};
    let temp = Temp::new("asset-only-startup-recovery");
    let workspace = WorkspaceId::new("asset-only-workspace").unwrap();
    let metadata = AssetMetadata::new(
        AssetId::from_sha256_hex(&"e".repeat(64)).unwrap(),
        AssetFileName::new("assetonlyneedle.pdf").unwrap(),
        AssetMediaType::new("application/pdf").unwrap(), 42,
    ).unwrap();
    let record = AssetCatalogRecord::new(metadata, 1,
        AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap();
    DurableAssetMetadataCatalog::new(temp.path.clone()).put(&workspace, record).unwrap();
    Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    if corrupt {
        fs::write(temp.path.join("search-projection.sqlite"), b"synthetic corrupt index").unwrap();
    }
    DurableSearchProjectionGenerationRepository::new(temp.path.clone())
        .create(SearchProjectionGeneration::RecoveryRequired {
            active: None, failed_shadow: "asset-only-failed-shadow".into(),
        }).unwrap();
    assert!(!temp.path.join("authoring-current").exists());
    DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3)
        .expect("complete asset-only recovery");
    let response = DesktopAssetSearchRuntime::new(temp.path.clone()).unwrap().execute(
        DesktopAssetSearchRequestDto {
            workspace_id: workspace.as_str().into(), text: "assetonlyneedle".into(), limit: 10,
        });
    assert!(response.ok);
    let data = response.data.unwrap();
    assert_eq!(data.results.len(), 1, "canonical asset-only metadata must be indexed before successful recovery");
    assert_eq!(data.results[0].file_name, "assetonlyneedle.pdf");
    // A previous Ready work is not proof of a subsequently emptied index.
    use cabinet_ports::asset_search_index::AssetSearchProjectionWriter;
    let mut index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    index.delete_asset_projection(&workspace, &AssetId::from_sha256_hex(&"e".repeat(64)).unwrap()).unwrap();
    drop(index);
    let mut generations = DurableSearchProjectionGenerationRepository::new(temp.path.clone());
    let previous = generations.get().unwrap().unwrap();
    generations.replace(SearchProjectionGeneration::RecoveryRequired {
        active: None, failed_shadow: "second-empty-index".into(),
    }, previous).unwrap();
    DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3)
        .expect("new rebuild attempt must not reuse old Ready work");
    let restarted = DesktopAssetSearchRuntime::new(temp.path.clone()).unwrap().execute(
        DesktopAssetSearchRequestDto { workspace_id: workspace.as_str().into(),
            text: "assetonlyneedle".into(), limit: 10 });
    assert!(restarted.ok);
    assert_eq!(restarted.data.unwrap().results.len(), 1);
}

#[test]
fn recovery_drains_multiple_asset_batches_and_removes_archived_and_missing_rows() {
    use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
    use cabinet_domain::asset::{AssetCatalogRecord, AssetMetadata, AssetId, AssetFileName,
        AssetMediaType, AssetPreviewCapability, AssetExtractionStatus, AssetLifecycleState};
    use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
    use cabinet_ports::asset_search_index::{AssetSearchProjectionWriter, AssetSearchProjectionRecordReader};
    let temp = Temp::new("multi-batch-asset-recovery");
    let mut catalog = DurableAssetMetadataCatalog::new(temp.path.clone());
    let mut index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let mut expected = Vec::new();
    for (workspace_name, ids) in [("first", ['a', 'b']), ("second", ['c', 'd'])] {
        let workspace = WorkspaceId::new(workspace_name).unwrap();
        for id in ids {
            let record = AssetCatalogRecord::new(AssetMetadata::new(
                AssetId::from_sha256_hex(&id.to_string().repeat(64)).unwrap(),
                AssetFileName::new("batchneedle.pdf").unwrap(),
                AssetMediaType::new("application/pdf").unwrap(), 42).unwrap(),
                1, AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap();
            // Seed stale active rows that recovery must remove for inactive metadata.
            index.upsert_asset_projection(&workspace, record.clone()).unwrap();
            let record = match id {
                'b' => record.with_lifecycle(AssetLifecycleState::Archived).unwrap(),
                'c' => record.with_lifecycle(AssetLifecycleState::Missing).unwrap(),
                _ => record,
            };
            catalog.put(&workspace, record.clone()).unwrap();
            expected.push((workspace.clone(), record));
        }
    }
    drop(index);
    DurableSearchProjectionGenerationRepository::new(temp.path.clone())
        .create(SearchProjectionGeneration::RecoveryRequired { active: None, failed_shadow: "batch-shadow".into() }).unwrap();
    // Discovery bounds each source/workspace at two; four assets require >1 worker batch.
    DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 2, 3).unwrap();
    let index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    for (workspace, record) in expected {
        let actual = index.read_asset_projection(&workspace, record.metadata().id()).unwrap();
        if matches!(record.lifecycle(), AssetLifecycleState::Archived | AssetLifecycleState::Missing) {
            assert_eq!(actual, None);
        } else { assert_eq!(actual.as_ref(), Some(record.metadata())); }
    }
}

#[test]
fn recovery_rejects_canonical_asset_version_drift_before_activation() {
    use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
    use cabinet_domain::asset::{AssetCatalogRecord, AssetMetadata, AssetId, AssetFileName,
        AssetMediaType, AssetPreviewCapability, AssetExtractionStatus};
    use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
    let temp = Temp::new("asset-version-drift-recovery");
    let workspace = WorkspaceId::new("asset-workspace").unwrap();
    let metadata = AssetMetadata::new(AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
        AssetFileName::new("fixture.pdf").unwrap(), AssetMediaType::new("application/pdf").unwrap(), 42).unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(temp.path.clone());
    catalog.put(&workspace, AssetCatalogRecord::new(metadata.clone(), 1,
        AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap()).unwrap();
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let mut runner = DesktopSearchProjectionRecoveryRunner::new(&runtime, temp.path.clone(), 20).unwrap();
    runner.reconcile_workspace(&workspace).unwrap();
    // Deliberate test-only corruption bypasses the retained production writer lease.
    catalog.remove(&workspace, metadata.id()).unwrap();
    catalog.put(&workspace, AssetCatalogRecord::new(metadata, 2,
        AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap()).unwrap();
    assert!(runner.verify_rebuilt_projection().is_err(), "indexed fields alone cannot certify a different canonical version");
}

#[test]
#[cfg(unix)]
fn asset_only_recovery_rejects_redirected_queue_without_external_writes_or_activation() {
    use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
    use cabinet_domain::asset::{AssetCatalogRecord, AssetMetadata, AssetId, AssetFileName,
        AssetMediaType, AssetPreviewCapability, AssetExtractionStatus};
    use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
    let temp = Temp::new("asset-queue-redirect-recovery");
    let root = temp.path.join("store");
    let outside = temp.path.join("outside-queue");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let workspace = WorkspaceId::new("asset-workspace").unwrap();
    let record = AssetCatalogRecord::new(AssetMetadata::new(
        AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
        AssetFileName::new("fixture.pdf").unwrap(), AssetMediaType::new("application/pdf").unwrap(), 42).unwrap(),
        1, AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap();
    DurableAssetMetadataCatalog::new(root.clone()).put(&workspace, record).unwrap();
    Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
    let mut generations = DurableSearchProjectionGenerationRepository::new(root.clone());
    generations.create(SearchProjectionGeneration::RecoveryRequired {
        active: None, failed_shadow: "queue-failure".into() }).unwrap();
    fs::create_dir_all(root.join("operations")).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("operations/asset-search")).unwrap();
    assert!(DesktopProjectionRuntime::open_or_recover(root, 4096, 20, 3).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0, "redirected queue must receive no writes");
    assert!(matches!(generations.get().unwrap(), Some(SearchProjectionGeneration::RecoveryRequired { .. })));
}

#[test]
fn startup_recovery_drains_document_batches_before_asset_complete_activation() {
    let temp = Temp::new("document-multi-batch-recovery");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    for (id, path, version) in [("first", "first.md", "av1"), ("second", "second.md", "bv1")] {
        let response = authoring.execute(create(id, path, "# Batch needle", version));
        assert!(response.ok, "synthetic fixture failed: {response:?}");
    }
    // Two documents have Search/Links/Graph work, exceeding one two-work batch.
    DesktopProjectionRuntime::new(temp.path.clone(), 4096, 2, 3).unwrap();
    DurableSearchProjectionGenerationRepository::new(temp.path.clone())
        .create(SearchProjectionGeneration::RecoveryRequired { active: None, failed_shadow: "document-batch".into() }).unwrap();
    let runtime = DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 2, 3)
        .expect("all reconciled document kinds must drain before generation activation");
    for id in ["first", "second"] {
        let freshness = runtime.get_freshness("workspace-1", id);
        assert!(freshness.ok && freshness.state.as_deref() == Some("ready"));
    }
}

#[test]
fn warm_generation_recovery_preserves_state_with_any_active_deletion_reservation() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
    use cabinet_domain::{asset::AssetId, asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState}};
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let temp = Temp::new("warm-generation-reserved");
    let index = temp.path.join("search-projection.sqlite");
    Fts5SearchIndex::open(&index).unwrap();
    let mut generations = DurableSearchProjectionGenerationRepository::new(temp.path.clone());
    let initial = SearchProjectionGeneration::RecoveryRequired {
        active: None, failed_shadow: "synthetic-failed-shadow".into(),
    };
    generations.create(initial.clone()).unwrap();
    Journal::new(temp.path.clone()).reserve(AssetOriginalDeletionOperation::restore(
        AssetOriginalDeletionOperationId::new("undiscovered-reservation").unwrap(),
        WorkspaceId::new("undiscovered-workspace").unwrap(),
        AssetId::from_sha256_hex(&"d".repeat(64)).unwrap(),
        1, AssetOriginalDeletionState::Reserving, None,
    ).unwrap()).unwrap();
    let before = fs::read(&index).unwrap();
    assert!(DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3).is_err());
    assert!(generations.get().unwrap() == Some(initial));
    assert!(fs::read(&index).unwrap() == before);
}

#[test]
fn recovery_runner_requires_same_runtime_root_and_retains_both_store_gates() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::{WorkspaceMutationClaimPort, WorkspaceMutationClaimError};
    let temp = Temp::new("recovery-runner-gates");
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let foreign = temp.path.join("foreign-root");
    assert!(DesktopSearchProjectionRecoveryRunner::new(&runtime, foreign.clone(), 20).is_err());
    assert!(!foreign.exists());
    let runner = DesktopSearchProjectionRecoveryRunner::new(&runtime, temp.path.clone(), 20).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    assert!(matches!(claims.acquire(&workspace), Err(WorkspaceMutationClaimError::Conflict)));
    drop(runner);
    assert!(claims.acquire(&workspace).is_ok());
}

#[test]
fn warm_generation_recovery_does_not_publish_when_store_is_busy() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    let temp = Temp::new("warm-generation-busy");
    let index = temp.path.join("search-projection.sqlite");
    Fts5SearchIndex::open(&index).unwrap();
    let mut generations = DurableSearchProjectionGenerationRepository::new(temp.path.clone());
    let initial = SearchProjectionGeneration::RecoveryRequired {
        active: None,
        failed_shadow: "synthetic-failed-shadow".into(),
    };
    generations.create(initial.clone()).unwrap();
    let index_before = fs::read(&index).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let store = claims.acquire_store_exclusive().unwrap();
    let rejected = DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3).is_err();
    assert!(generations.get().unwrap() == Some(initial), "busy recovery must preserve generation before reporting success or failure");
    assert!(fs::read(&index).unwrap() == index_before);
    assert!(rejected, "busy whole-store recovery must not activate an empty index");
    drop(store);
    assert!(DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3).is_ok());
}

#[test]
fn desktop_recovery_runner_reconciles_and_verifies_every_current_document() {
    let temp = Temp::new("recovery-runner");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(create("first", "first.md", "# First\nbody", "v1"))
            .ok
    );
    assert!(
        authoring
            .execute(create("second", "second.md", "# Second\nbody", "v2"))
            .ok
    );
    drop(authoring);

    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let mut runner =
        DesktopSearchProjectionRecoveryRunner::new(&runtime, temp.path.clone(), 20).unwrap();
    runner
        .reconcile_workspace(&WorkspaceId::new("workspace-1").unwrap())
        .unwrap();
    runner.verify_rebuilt_projection().unwrap();
    for document in ["first", "second"] {
        assert_eq!(
            runtime
                .get_freshness("workspace-1", document)
                .state
                .as_deref(),
            Some("ready")
        );
    }
}

#[test]
fn desktop_projection_runtime_fails_closed_when_selected_fts5_file_is_corrupt() {
    let temp = Temp::new("selected-search-corruption");
    fs::write(
        temp.path.join("search-projection.sqlite"),
        b"private corrupt selected search bytes",
    )
    .unwrap();

    let error = match DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3) {
        Ok(_) => panic!("corrupt selected FTS5 file must not start a projection runtime"),
        Err(error) => error,
    };
    assert_eq!(error, "PROJECTION_SEARCH_INDEX_UNAVAILABLE");
}

#[test]
fn desktop_startup_recovery_rebuilds_corrupt_selected_index_before_runtime_is_available() {
    let temp = Temp::new("selected-search-startup-recovery");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(create("source", "source.md", "# Source\nneedle", "v1"))
            .ok
    );
    drop(authoring);
    fs::write(
        temp.path.join("search-projection.sqlite"),
        b"corrupt selected search bytes",
    )
    .unwrap();

    let runtime = DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3)
        .expect("verified recovery");
    assert_eq!(
        runtime
            .get_freshness("workspace-1", "source")
            .state
            .as_deref(),
        Some("ready")
    );
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let page = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite"))
        .unwrap()
        .search(&workspace, SearchQuery::new("needle", 10).unwrap())
        .unwrap();
    assert_eq!(page.results().len(), 1);
}

#[test]
fn recovery_required_state_cannot_be_bypassed_by_a_later_openable_empty_index() {
    let temp = Temp::new("selected-search-recovery-required-restart");
    Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let mut generations = DurableSearchProjectionGenerationRepository::new(temp.path.clone());
    generations
        .create(SearchProjectionGeneration::RecoveryRequired {
            active: None,
            failed_shadow: "failed-shadow".into(),
        })
        .unwrap();
    fs::create_dir_all(temp.path.join("authoring-current/~")).unwrap();

    let error = match DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 4096, 20, 3) {
        Ok(_) => panic!("recovery-required state must not expose empty index"),
        Err(error) => error,
    };
    assert_eq!(error, "PROJECTION_SEARCH_RECOVERY_REQUIRED");
}

#[test]
fn saved_standard_markdown_link_projects_to_safe_local_and_global_graph_views() {
    let temp = Temp::new("external-link-e2e");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(create(
                "source",
                "source.md",
                "# Source\n[Private](https://user:secret@example.com/docs?q=private)",
                "sv1",
            ))
            .ok
    );
    drop(authoring);

    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let projected = projection.run_once();
    assert!(projected.ok);
    assert_eq!(projected.ready_count, 3);
    drop(projection);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let source = DocumentId::new("source").unwrap();
    let graph = DurableLocalGraphProjectionStore::new(temp.path.clone())
        .get_projection(&workspace, &source)
        .unwrap()
        .expect("graph projection");
    assert_eq!(
        graph
            .graph()
            .edges()
            .iter()
            .filter(|edge| edge.kind() == GraphEdgeKind::ExternalReference)
            .count(),
        1
    );

    let local = DesktopKnowledgeGraphRuntime::new(temp.path.clone()).execute(
        DesktopLocalCommandRequestDto {
            command_name: "get_graph_projection".into(),
            payload: DesktopLocalCommandPayloadDto::GraphProjection {
                workspace_id: "workspace-1".into(),
                document_id: "source".into(),
                depth: 1,
                direction: "outgoing".into(),
                include_unresolved: true,
                include_assets: true,
                node_limit: 10,
                edge_limit: 10,
            },
        },
    );
    assert!(local.ok, "local={local:?}");
    let local_external = local
        .data
        .unwrap()
        .nodes
        .into_iter()
        .find(|node| node.kind == "external_link")
        .expect("local external node");
    assert_eq!(local_external.label, "example.com");
    assert!(!local_external.can_navigate);

    let global = DesktopGlobalKnowledgeGraphRuntime::new(temp.path.clone()).execute(
        DesktopGlobalKnowledgeGraphRequestDto {
            workspace_id: "workspace-1".into(),
            cursor: None,
            include_unresolved: true,
            include_assets: true,
            show_orphans: true,
            existing_documents_only: true,
            projection_limit: 10,
            node_limit: 10,
            edge_limit: 10,
        },
    );
    assert!(global.ok, "global={global:?}");
    let global_external = global
        .data
        .unwrap()
        .nodes
        .into_iter()
        .find(|node| node.kind == "external_link")
        .expect("global external node");
    assert_eq!(global_external.label, "example.com");
    assert!(!global_external.can_navigate);
}

#[test]
fn saved_relative_markdown_links_resolve_from_source_path_across_restart() {
    let temp = Temp::new("relative-link-e2e");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(create(
                "target",
                "area/shared/note.md",
                "# Shared Note\nbody",
                "tv1",
            ))
            .ok
    );
    assert!(
        authoring
            .execute(create(
                "source",
                "area/current/source.md",
                "# Source\n[Shared](../shared/note.md#details) [Missing](missing.md)",
                "sv1",
            ))
            .ok
    );
    drop(authoring);

    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let projected = projection.run_once();
    assert!(projected.ok);
    assert_eq!(projected.ready_count, 6);
    drop(projection);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let source = DocumentId::new("source").unwrap();
    let graph = DurableLocalGraphProjectionStore::new(temp.path.clone())
        .get_projection(&workspace, &source)
        .unwrap()
        .expect("graph projection");
    assert_eq!(graph.graph().edges().len(), 2);
    assert!(
        graph
            .graph()
            .nodes()
            .iter()
            .any(|node| node.id() == "target")
    );
    assert!(graph.graph().nodes().iter().any(|node| {
        node.kind() == cabinet_domain::graph::GraphNodeKind::UnresolvedLink
            && node.id() != "missing.md"
    }));

    let links = DurableLocalLinkIndex::new(temp.path.clone())
        .get_document_links(&workspace, &source)
        .unwrap()
        .expect("link projection");
    assert_eq!(links.backlinks().len(), 1);
    assert_eq!(links.backlinks()[0].target_document_id().as_str(), "target");
    assert_eq!(links.unresolved_links().len(), 1);

    let local = DesktopKnowledgeGraphRuntime::new(temp.path.clone()).execute(
        DesktopLocalCommandRequestDto {
            command_name: "get_graph_projection".into(),
            payload: DesktopLocalCommandPayloadDto::GraphProjection {
                workspace_id: "workspace-1".into(),
                document_id: "source".into(),
                depth: 1,
                direction: "outgoing".into(),
                include_unresolved: true,
                include_assets: false,
                node_limit: 10,
                edge_limit: 10,
            },
        },
    );
    assert!(local.ok, "local={local:?}");
    let data = local.data.unwrap();
    assert!(data.nodes.iter().any(|node| node.label == "Shared Note"));
    assert!(data.nodes.iter().any(|node| {
        node.kind == "unresolved_link" && node.label == "missing" && !node.can_navigate
    }));
}

#[test]
fn projection_runtime_rejects_invalid_startup_policy_without_environment_lookup() {
    let temp = Temp::new("invalid-policy");
    assert_eq!(
        DesktopProjectionRuntime::new(temp.path.clone(), 0, 20, 3)
            .err()
            .expect("body policy"),
        "PROJECTION_INVALID_BODY_POLICY"
    );
    assert_eq!(
        DesktopProjectionRuntime::new(temp.path.clone(), 4096, 0, 3)
            .err()
            .expect("worker policy"),
        "PROJECTION_INVALID_WORKER_POLICY"
    );
}

#[test]
fn deleted_work_removes_all_document_projections_across_restart() {
    let temp = Temp::new("projection-delete");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(create(
                "source",
                "source.md",
                "# Source\nsearch needle [[Missing]]",
                "sv1",
            ))
            .ok
    );
    drop(authoring);
    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert_eq!(runtime.run_once().ready_count, 3);
    drop(runtime);

    let mut work = DurableProjectionWorkRepository::new(temp.path.clone());
    let queued = EnqueueProjectionWorkUsecase::new()
        .execute(
            DocumentChangeEvent::DocumentDeleted {
                workspace_id: "workspace-1".to_string(),
                document_id: "source".to_string(),
                version_id: "sv1".to_string(),
            },
            &FixedProjectionWorkClock,
            &mut work,
        )
        .unwrap();
    assert_eq!(queued.enqueued_count(), 3);
    drop(work);

    let runtime = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let removed = runtime.run_once();
    assert_eq!(removed.ready_count, 3);
    assert_eq!(removed.failed_count, 0);
    drop(runtime);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let source = DocumentId::new("source").unwrap();
    let search = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    assert!(
        search
            .search(&workspace, SearchQuery::new("needle", 10).unwrap())
            .unwrap()
            .results()
            .is_empty()
    );
    assert!(
        DurableLocalLinkIndex::new(temp.path.clone())
            .get_document_links(&workspace, &source)
            .unwrap()
            .is_none()
    );
    assert!(
        DurableLocalGraphProjectionStore::new(temp.path.clone())
            .get_projection(&workspace, &source)
            .unwrap()
            .is_none()
    );
}

fn create(
    document_id: &str,
    path: &str,
    body: &str,
    version_id: &str,
) -> DesktopDocumentAuthoringRequestDto {
    DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".to_string(),
        document_id: document_id.to_string(),
        path: path.to_string(),
        body: body.to_string(),
        version_id: version_id.to_string(),
        snapshot_ref: format!("snapshot-{version_id}"),
        author: "local-user".to_string(),
        summary: "Created".to_string(),
    }
}

struct Temp {
    path: PathBuf,
}

impl Temp {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-desktop-projection-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
