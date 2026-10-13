use std::fs;
use std::time::Instant;

use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
use cabinet_core::performance::{
    MeasurementEnvironment, PerformanceFixtureProfile, PerformanceReport, PerformanceSample,
    PerformanceTarget,
};
use cabinet_domain::capture_note::{
    CaptureCommitReceipt, CaptureFacts, CaptureInboxMetadata, CaptureInboxStatus,
    CaptureMetadataRevision, CaptureNoteOperationState, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryPort,
};
use cabinet_ports::capture_inbox_metadata_deletion::{
    CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionPort,
};
use cabinet_ports::capture_inbox_query::CaptureInboxMetadataPageReader;
use cabinet_ports::capture_note_draft::{CaptureNoteDraft, CaptureNoteDraftPort};
use cabinet_ports::capture_note_journal::{
    CaptureNoteJournalClaim, CaptureNoteJournalPort, CaptureNoteJournalRecord,
};
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStatePort, CaptureNoteOperationStateRecord, CaptureNoteOperationStateUpsert,
};

fn root(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cabinet-capture-{label}-{}", uuid::Uuid::new_v4()))
}
fn facts() -> CaptureFacts {
    CaptureFacts::new(
        DocumentOperationId::new("capture-op-1").unwrap(),
        DocumentId::new("document-1").unwrap(),
        CaptureTimestamp::new(42).unwrap(),
        CaptureOrigin::StatusBar,
    )
}
fn facts_for(document: &str, captured_at: i64) -> CaptureFacts {
    CaptureFacts::new(
        DocumentOperationId::new(&format!("capture-{document}")).unwrap(),
        DocumentId::new(document).unwrap(),
        CaptureTimestamp::new(captured_at).unwrap(),
        CaptureOrigin::StatusBar,
    )
}
fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}

#[test]
fn metadata_mutation_repairs_valid_but_incomplete_index() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let first = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), first.clone()).unwrap();
    // A valid old cache can survive an interrupted, not-yet-durable index
    // replacement. Its absence of entries is not authoritative metadata absence.
    store.seed_inbox_index_for_test(&workspace(), &[]).unwrap();
    let second = CaptureInboxMetadata::pending(facts_for("second", 43));
    assert_eq!(store.create_pending(&workspace(), second.clone()), Ok(CaptureInboxMetadataCreate::Created));
    let records = store.list_inbox_metadata(&workspace(), None, None, 10).unwrap();
    assert_eq!(records.records().len(), 2, "metadata mutation must not preserve an incomplete old cache");
    assert!(records.records().contains(&first));
    assert!(records.records().contains(&second));
}

#[test]
fn metadata_parallel_rebuild_rejects_unrelated_corruption_without_index_publication() {
    for mode in ["corrupt", "oversized", "unexpected-leaf"] {
        let fixture = NamespaceFixture::new();
        let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
        let first = CaptureInboxMetadata::pending(facts());
        store.create_pending(&workspace(), first.clone()).unwrap();
        let original = store.inbox_metadata_path_for_test(&workspace(), first.facts().document_id());
        let path = if mode == "unexpected-leaf" { original.with_extension("json.foreign-tmp") } else { original };
        let bytes = if mode == "oversized" { vec![b' '; 16 * 1024 + 1] }
            else if mode == "unexpected-leaf" { fs::read(store.inbox_metadata_path_for_test(&workspace(), first.facts().document_id())).unwrap() }
            else { b"{broken".to_vec() };
        fs::write(&path, &bytes).unwrap();
        let second = CaptureInboxMetadata::pending(facts_for("second", 43));
        assert_eq!(store.create_pending(&workspace(), second.clone()),
            Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::CorruptedRecord));
        assert_eq!(store.load_current(&workspace(), second.facts().document_id()), Ok(Some(second)));
        assert!(!store.inbox_index_path_for_test(&workspace()).exists());
        assert_eq!(fs::read(path).unwrap(), bytes, "unrelated invalid bytes must not be modified or ignored");
    }
}

#[cfg(unix)]
#[test]
fn capture_record_budget_rejects_oversized_valid_legacy_claim_without_rewriting() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    assert_eq!(store.claim(record.clone()).unwrap(), CaptureNoteJournalClaim::Claimed);
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    let mut bytes = fs::read(&path).unwrap();
    bytes.resize(16 * 1024 + 1, b' ');
    fs::write(&path, &bytes).unwrap();
    assert_eq!(store.claim(record),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn capture_record_budget_rejects_new_oversized_claim_without_publication() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(
        WorkspaceId::new(&"w".repeat(16 * 1024)).unwrap(), facts());
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    assert_eq!(store.claim(record),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord));
    assert!(!path.exists());
}

#[cfg(unix)]
struct NamespaceFixture(std::path::PathBuf);

#[cfg(unix)]
struct CaptureRestorePermissions(std::path::PathBuf, fs::Permissions);
#[cfg(unix)]
impl Drop for CaptureRestorePermissions {
    fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
}
#[cfg(unix)]
fn deny_capture_directory_read(directory: &std::path::Path) -> CaptureRestorePermissions {
    use std::os::unix::fs::PermissionsExt;
    let restore = CaptureRestorePermissions(directory.to_path_buf(), fs::metadata(directory).unwrap().permissions());
    fs::set_permissions(directory, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(directory).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    restore
}

#[cfg(unix)]
#[test]
fn capture_index_invalidation_new_failure_preserves_metadata_absence() {
    for already_absent in [true, false] {
        let fixture = NamespaceFixture::new();
        let app_root = fixture.0.join("app-root");
        let mut store = LocalCaptureNoteStore::new(app_root.clone());
        let first = CaptureInboxMetadata::pending(facts());
        store.create_pending(&workspace(), first.clone()).unwrap();
        let index = store.inbox_index_path_for_test(&workspace());
        if already_absent { fs::remove_file(&index).unwrap(); }
        let second = CaptureInboxMetadata::pending(facts_for("second", 43));
        let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
        let result = store.create_pending(&workspace(), second.clone());
        drop(restore);
        assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
        assert_eq!(store.load_current(&workspace(), second.facts().document_id()), Ok(None),
            "an unacknowledged invalidation must precede metadata publication; absent={already_absent}");
        assert_eq!(store.load_current(&workspace(), first.facts().document_id()), Ok(Some(first)));
        assert!(!index.exists(), "do not recreate or rollback an unacknowledged invalidation");
        assert_eq!(store.create_pending(&workspace(), second), Ok(CaptureInboxMetadataCreate::Created));
    }
}

#[cfg(unix)]
#[test]
fn capture_metadata_removal_absent_retry_requires_directory_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root);
    let metadata = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), metadata.clone()).unwrap();
    let path = store.inbox_metadata_path_for_test(&workspace(), metadata.facts().document_id());
    fs::remove_file(&path).unwrap(); // interruption after unlink, before durable acknowledgment
    let restore = deny_capture_directory_read(path.parent().unwrap());
    let result = store.delete_capture_inbox_metadata(&workspace(), metadata.facts().document_id());
    drop(restore);
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata_deletion::CaptureInboxMetadataDeletionError::StorageUnavailable));
    assert!(!path.exists(), "no rollback of unacknowledged removal");
    assert_eq!(store.delete_capture_inbox_metadata(&workspace(), metadata.facts().document_id()), Ok(CaptureInboxMetadataDelete::Missing));
    assert!(store.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records().is_empty());
}

#[test]
fn capture_metadata_removal_absent_retry_repairs_stale_index_and_preserves_neighbor() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let metadata = CaptureInboxMetadata::pending(facts());
    let neighbor = CaptureInboxMetadata::pending(facts_for("neighbor", 43));
    store.create_pending(&workspace(), metadata.clone()).unwrap();
    store.create_pending(&workspace(), neighbor.clone()).unwrap();
    fs::remove_file(store.inbox_metadata_path_for_test(&workspace(), metadata.facts().document_id())).unwrap();
    assert_eq!(store.delete_capture_inbox_metadata(&workspace(), metadata.facts().document_id()), Ok(CaptureInboxMetadataDelete::Missing));
    let page = store.list_inbox_metadata(&workspace(), None, None, 10);
    assert!(page.is_ok(), "cleanup acknowledgment must repair stale index after interrupted removal");
    assert_eq!(page.unwrap().records(), &[neighbor]);
}

#[cfg(unix)]
#[test]
fn capture_metadata_removal_live_barrier_failure_recovers_after_restart() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let metadata = CaptureInboxMetadata::pending(facts());
    let neighbor = CaptureInboxMetadata::pending(facts_for("neighbor", 43));
    store.create_pending(&workspace(), metadata.clone()).unwrap();
    store.create_pending(&workspace(), neighbor.clone()).unwrap();
    let path = store.inbox_metadata_path_for_test(&workspace(), metadata.facts().document_id());
    let restore = deny_capture_directory_read(path.parent().unwrap());
    assert_eq!(store.delete_capture_inbox_metadata(&workspace(), metadata.facts().document_id()),
        Err(cabinet_ports::capture_inbox_metadata_deletion::CaptureInboxMetadataDeletionError::StorageUnavailable));
    drop(restore);
    assert!(!path.exists());
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
    drop(store);
    let mut reopened = LocalCaptureNoteStore::new(app_root);
    assert_eq!(reopened.delete_capture_inbox_metadata(&workspace(), metadata.facts().document_id()), Ok(CaptureInboxMetadataDelete::Missing));
    assert_eq!(reopened.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records(), &[neighbor]);
}

#[test]
fn capture_metadata_removal_fresh_absence_is_durable_and_idempotent() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("new-app-root"));
    for _ in 0..2 {
        assert_eq!(store.delete_capture_inbox_metadata(&workspace(), facts().document_id()), Ok(CaptureInboxMetadataDelete::Missing));
        assert_eq!(store.load_current(&workspace(), facts().document_id()), Ok(None));
        assert!(store.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records().is_empty());
    }
}

#[test]
fn capture_metadata_removal_absent_retry_does_not_ignore_corrupt_neighbor() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let metadata = CaptureInboxMetadata::pending(facts());
    let neighbor = CaptureInboxMetadata::pending(facts_for("neighbor", 43));
    store.create_pending(&workspace(), metadata.clone()).unwrap();
    store.create_pending(&workspace(), neighbor.clone()).unwrap();
    let target = store.inbox_metadata_path_for_test(&workspace(), metadata.facts().document_id());
    fs::remove_file(&target).unwrap();
    let other = store.inbox_metadata_path_for_test(&workspace(), neighbor.facts().document_id());
    fs::write(&other, b"{broken").unwrap();
    assert_eq!(store.delete_capture_inbox_metadata(&workspace(), metadata.facts().document_id()),
        Err(cabinet_ports::capture_inbox_metadata_deletion::CaptureInboxMetadataDeletionError::CorruptedRecord));
    assert_eq!(fs::read(other).unwrap(), b"{broken");
    assert!(!target.exists());
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
}

#[cfg(unix)]
#[test]
fn capture_index_invalidation_cas_failure_preserves_expected_revision() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), pending.clone()).unwrap();
    let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
    let before = fs::read(store.inbox_metadata_path_for_test(&workspace(), pending.facts().document_id())).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
    let result = CaptureInboxMetadataRepositoryPort::compare_and_replace(
        &mut store, &workspace(), pending.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone());
    drop(restore);
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert_eq!(fs::read(store.inbox_metadata_path_for_test(&workspace(), pending.facts().document_id())).unwrap(), before,
        "unacknowledged invalidation must not advance metadata revision");
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
    assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(
        &mut store, &workspace(), pending.facts().document_id(), CaptureMetadataRevision::initial(), processed),
        Ok(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataCompareAndReplace::Applied));
}

#[cfg(unix)]
#[test]
fn capture_draft_publication_requires_directory_barrier_before_acknowledgment() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let draft = CaptureNoteDraft::new(facts(), DocumentBody::new("retained draft", DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    store.save_draft(&workspace(), draft.clone()).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/draft"));
    let result = store.save_draft(&workspace(), draft.clone());
    drop(restore);
    assert_eq!(LocalCaptureNoteStore::new(app_root).load_draft(&workspace()), Ok(Some(draft)));
    assert_eq!(result, Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::StorageUnavailable));
}

#[cfg(unix)]
#[test]
fn capture_draft_publication_discard_requires_directory_barrier_before_acknowledgment() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    store.save_draft(&workspace(), CaptureNoteDraft::new(facts(), DocumentBody::new("discarded draft", DocumentBodyPolicy::new(65_536).unwrap()).unwrap())).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/draft"));
    let result = store.discard_draft(&workspace());
    drop(restore);
    assert_eq!(LocalCaptureNoteStore::new(app_root).load_draft(&workspace()), Ok(None));
    assert_eq!(result, Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::StorageUnavailable));
    store.discard_draft(&workspace()).unwrap();
}

#[cfg(unix)]
#[test]
fn capture_draft_publication_absent_retry_still_requires_directory_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    store.save_draft(&workspace(), CaptureNoteDraft::new(facts(), DocumentBody::new("discarded draft", DocumentBodyPolicy::new(65_536).unwrap()).unwrap())).unwrap();
    store.discard_draft(&workspace()).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/draft"));
    let result = store.discard_draft(&workspace());
    drop(restore);
    assert_eq!(LocalCaptureNoteStore::new(app_root).load_draft(&workspace()), Ok(None));
    assert_eq!(result, Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::StorageUnavailable));
    store.discard_draft(&workspace()).unwrap();
}

#[cfg(unix)]
#[test]
fn capture_draft_publication_fresh_absence_remains_idempotent() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("new-app-root"));
    assert_eq!(store.discard_draft(&workspace()), Ok(()));
    assert_eq!(store.discard_draft(&workspace()), Ok(()));
    assert_eq!(store.load_draft(&workspace()), Ok(None));
}

#[cfg(unix)]
#[test]
fn capture_metadata_publication_new_requires_owned_ancestor_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let first = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), first).unwrap();
    let pending = CaptureInboxMetadata::pending(facts_for("second", 43));
    let restore = deny_capture_directory_read(&app_root.join("capture-note"));
    let result = store.create_pending(&workspace(), pending.clone());
    drop(restore);
    // Invalidation now encounters the same ancestor before publication.
    assert_eq!(store.load_current(&workspace(), pending.facts().document_id()), Ok(None));
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
    let pending = CaptureInboxMetadata::pending(facts_for("second", 43));
    assert_eq!(store.create_pending(&workspace(), pending.clone()), Ok(CaptureInboxMetadataCreate::Created));
    assert_eq!(store.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records().len(), 2);
}

#[cfg(unix)]
#[test]
fn capture_index_publication_new_requires_index_directory_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts())).unwrap();
    let second = CaptureInboxMetadata::pending(facts_for("second", 43));
    let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
    let result = store.create_pending(&workspace(), second.clone());
    drop(restore);
    // Failure is now caught at the earlier invalidation barrier.
    assert_eq!(store.load_current(&workspace(), second.facts().document_id()), Ok(None));
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert_eq!(store.create_pending(&workspace(), second.clone()), Ok(CaptureInboxMetadataCreate::Created));
    assert_eq!(store.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records().len(), 2);
}

#[cfg(unix)]
#[test]
fn capture_index_publication_replay_requires_index_directory_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), pending.clone()).unwrap();
    let path = store.inbox_metadata_path_for_test(&workspace(), pending.facts().document_id());
    let before = fs::read(&path).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
    let result = store.create_pending(&workspace(), pending.clone());
    drop(restore);
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert_eq!(store.create_pending(&workspace(), pending.clone()), Ok(CaptureInboxMetadataCreate::Existing(pending)));
}

#[cfg(unix)]
#[test]
fn capture_index_publication_rebuild_requires_index_directory_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts())).unwrap();
    fs::remove_file(store.inbox_index_path_for_test(&workspace())).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
    let result = store.list_inbox_metadata(&workspace(), None, None, 10);
    drop(restore);
    assert!(store.inbox_index_path_for_test(&workspace()).is_file());
    assert_eq!(result, Err(cabinet_ports::capture_inbox_query::CaptureInboxQueryError::StorageUnavailable));
    assert_eq!(store.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records().len(), 1);
}

#[cfg(unix)]
#[test]
fn capture_index_invalidation_cas_retry_and_then_stale_remain_no_write() {
    use cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataCompareAndReplace;
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), pending.clone()).unwrap();
    let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
    let result = CaptureInboxMetadataRepositoryPort::compare_and_replace(
        &mut store, &workspace(), processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone(),
    );
    drop(restore);
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert_eq!(store.load_current(&workspace(), processed.facts().document_id()), Ok(Some(pending.clone())));
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
    assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(
        &mut store, &workspace(), processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone(),
    ), Ok(CaptureInboxMetadataCompareAndReplace::Applied));
    let index_before = fs::read(store.inbox_index_path_for_test(&workspace())).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note/inbox-index"));
    assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(
        &mut store, &workspace(), processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone(),
    ), Ok(CaptureInboxMetadataCompareAndReplace::StaleRevision));
    drop(restore);
    assert_eq!(fs::read(store.inbox_index_path_for_test(&workspace())).unwrap(), index_before);
    assert_eq!(store.create_pending(&workspace(), pending), Ok(CaptureInboxMetadataCreate::Existing(processed)));
}

#[cfg(unix)]
#[test]
fn capture_metadata_publication_replay_requires_owned_ancestor_barrier_without_reset() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), pending.clone()).unwrap();
    let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
    CaptureInboxMetadataRepositoryPort::compare_and_replace(&mut store, &workspace(), processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone()).unwrap();
    let restore = deny_capture_directory_read(&app_root.join("capture-note"));
    let result = store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts()));
    drop(restore);
    assert_eq!(store.load_current(&workspace(), processed.facts().document_id()), Ok(Some(processed.clone())));
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert_eq!(store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts())), Ok(CaptureInboxMetadataCreate::Existing(processed)));
}

#[cfg(unix)]
#[test]
fn capture_metadata_publication_cas_requires_owned_ancestor_barrier() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), pending.clone()).unwrap();
    let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
    let restore = deny_capture_directory_read(&app_root.join("capture-note"));
    let result = CaptureInboxMetadataRepositoryPort::compare_and_replace(&mut store, &workspace(), processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone());
    drop(restore);
    assert_eq!(store.load_current(&workspace(), processed.facts().document_id()), Ok(Some(pending)));
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::StorageUnavailable));
    assert!(!store.inbox_index_path_for_test(&workspace()).exists());
    assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(&mut store, &workspace(), processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone()),
        Ok(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataCompareAndReplace::Applied));
    assert_eq!(store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts())), Ok(CaptureInboxMetadataCreate::Existing(processed)));
    assert_eq!(store.list_inbox_metadata(&workspace(), None, Some(CaptureInboxStatus::Processed), 10).unwrap().records().len(), 1);
}

#[cfg(unix)]
fn assert_metadata_cas_identity_no_write(replacement_facts: CaptureFacts) {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let current = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), current.clone()).unwrap();
    let metadata_path = store.inbox_metadata_path_for_test(&workspace(), current.facts().document_id());
    let index_path = store.inbox_index_path_for_test(&workspace());
    let metadata_bytes = fs::read(&metadata_path).unwrap();
    let index_bytes = fs::read(&index_path).unwrap();
    let replacement = CaptureInboxMetadata::pending(replacement_facts)
        .complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
    let result = CaptureInboxMetadataRepositoryPort::compare_and_replace(
        &mut store, &workspace(), current.facts().document_id(), CaptureMetadataRevision::initial(), replacement);
    assert_eq!(result, Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(metadata_path).unwrap(), metadata_bytes);
    assert_eq!(fs::read(index_path).unwrap(), index_bytes);
    assert_eq!(store.load_current(&workspace(), current.facts().document_id()), Ok(Some(current)));
}

#[cfg(unix)]
#[test]
fn capture_metadata_cas_identity_rejects_a_different_document_without_publication() {
    assert_metadata_cas_identity_no_write(facts_for("other-document", 43));
}

#[cfg(unix)]
#[test]
fn capture_metadata_cas_identity_rejects_changed_capture_facts_without_publication() {
    assert_metadata_cas_identity_no_write(facts_for("document-1", 43));
}

#[cfg(unix)]
#[test]
fn capture_publication_new_claim_requires_directory_barrier() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let restore = deny_capture_directory_read(path.parent().unwrap());
    let result = store.claim(record.clone());
    drop(restore);
    let mut reopened = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    assert_eq!(reopened.claim(record.clone()).unwrap(), CaptureNoteJournalClaim::Existing(record));
    assert_eq!(result, Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::StorageUnavailable));
}

#[cfg(unix)]
#[test]
fn capture_publication_existing_claim_finishes_barrier_without_rewrite() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    store.claim(record.clone()).unwrap();
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    let before = fs::read(&path).unwrap();
    let restore = deny_capture_directory_read(path.parent().unwrap());
    let result = store.claim(record.clone());
    drop(restore);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(result, Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::StorageUnavailable));
    assert_eq!(store.claim(record.clone()).unwrap(), CaptureNoteJournalClaim::Existing(record));
    assert_eq!(fs::read(path).unwrap(), before);
}

#[cfg(unix)]
fn assert_capture_state_publication_barrier(existing: bool) {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let workspace = workspace();
    let facts = facts();
    let encoded_workspace: String = workspace.as_str().as_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
    let directory = app_root.join("capture-note").join("state").join(encoded_workspace);
    let record = CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::CommittingDocument)
        .with_commit_receipt(CaptureCommitReceipt::new(VersionId::new("committed-version").unwrap(), DocumentRevisionNumber::new(1).unwrap()));
    if existing { store.create(record.clone()).unwrap(); }
    fs::create_dir_all(&directory).unwrap();
    let restore = deny_capture_directory_read(&directory);
    let result = store.create(if existing {
        CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::Draft)
    } else { record.clone() });
    drop(restore);
    let mut reopened = LocalCaptureNoteStore::new(app_root);
    assert_eq!(reopened.load(&workspace, facts.operation_id()).unwrap(), Some(record.clone()));
    assert_eq!(result, Err(cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateRepositoryError::StorageUnavailable));
    assert_eq!(reopened.create(record.clone()).unwrap(), CaptureNoteOperationStateUpsert::Existing(record));
}
#[cfg(unix)]
#[test]
fn capture_publication_new_state_requires_directory_barrier() { assert_capture_state_publication_barrier(false); }
#[cfg(unix)]
#[test]
fn capture_publication_existing_state_preserves_receipt_during_barrier_retry() { assert_capture_state_publication_barrier(true); }

#[cfg(unix)]
#[test]
fn capture_publication_existing_legacy_spacing_is_preserved() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    store.claim(record.clone()).unwrap();
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    let mut before = fs::read(&path).unwrap();
    before.extend_from_slice(b" \n");
    fs::write(&path, &before).unwrap();
    assert_eq!(store.claim(record.clone()).unwrap(), CaptureNoteJournalClaim::Existing(record));
    assert_eq!(fs::read(path).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn capture_publication_stops_at_owned_root_not_unreadable_parent() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    fs::create_dir(&app_root).unwrap();
    let restore = deny_capture_directory_read(&fixture.0);
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    let result = LocalCaptureNoteStore::new(app_root.clone()).claim(record.clone());
    drop(restore);
    assert_eq!(result, Ok(CaptureNoteJournalClaim::Claimed));
    assert_eq!(LocalCaptureNoteStore::new(app_root).claim(record.clone()).unwrap(), CaptureNoteJournalClaim::Existing(record));
}

#[cfg(unix)]
#[test]
fn capture_publication_state_cas_rejects_changed_immutable_identity_before_write() {
    use cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateRepositoryError;
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let workspace = workspace();
    let facts = facts();
    let original = CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::Draft);
    store.create(original.clone()).unwrap();
    let different_facts = CaptureFacts::new(facts.operation_id().clone(), DocumentId::new("different-document").unwrap(),
        facts.captured_at(), facts.origin());
    let replacement = CaptureNoteOperationStateRecord::new(workspace.clone(), different_facts, CaptureNoteOperationState::Validating);
    let result = CaptureNoteOperationStatePort::compare_and_replace(&mut store, &workspace, facts.operation_id(), CaptureNoteOperationState::Draft, replacement);
    assert_eq!(result, Err(CaptureNoteOperationStateRepositoryError::CorruptedRecord));
    assert_eq!(store.load(&workspace, facts.operation_id()).unwrap(), Some(original));
}

#[cfg(unix)]
#[test]
fn capture_publication_state_cas_cannot_discard_committed_receipt() {
    use cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateRepositoryError;
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let workspace = workspace();
    let facts = facts();
    let original = CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::CommittingDocument)
        .with_commit_receipt(CaptureCommitReceipt::new(VersionId::new("committed-version").unwrap(), DocumentRevisionNumber::new(1).unwrap()));
    store.create(original.clone()).unwrap();
    let replacement = CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::RecordingMetadata);
    let result = CaptureNoteOperationStatePort::compare_and_replace(&mut store, &workspace, facts.operation_id(), CaptureNoteOperationState::CommittingDocument, replacement);
    assert_eq!(result, Err(CaptureNoteOperationStateRepositoryError::CorruptedRecord));
    assert_eq!(store.load(&workspace, facts.operation_id()).unwrap(), Some(original));
}

#[cfg(unix)]
#[test]
fn capture_publication_state_cas_barrier_failure_preserves_published_state_for_replay() {
    use cabinet_ports::capture_note_operation_state::{CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStateRepositoryError};
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let workspace = workspace();
    let facts = facts();
    let record = CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::Draft);
    store.create(record.clone()).unwrap();
    let encoded_workspace: String = workspace.as_str().as_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
    let directory = app_root.join("capture-note").join("state").join(encoded_workspace);
    let replacement = CaptureNoteOperationStateRecord::new(workspace.clone(), facts.clone(), CaptureNoteOperationState::Validating);
    let restore = deny_capture_directory_read(&directory);
    let failed = CaptureNoteOperationStatePort::compare_and_replace(&mut store, &workspace, facts.operation_id(), CaptureNoteOperationState::Draft, replacement.clone());
    assert_eq!(CaptureNoteOperationStatePort::compare_and_replace(&mut store, &workspace, facts.operation_id(), CaptureNoteOperationState::Draft, record),
        Ok(CaptureNoteOperationStateCompareAndReplace::StaleState), "stale guard must not publish or enter the barrier");
    drop(restore);
    assert_eq!(failed, Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable));
    let mut reopened = LocalCaptureNoteStore::new(app_root);
    assert_eq!(reopened.load(&workspace, facts.operation_id()).unwrap(), Some(replacement.clone()));
    assert_eq!(reopened.create(replacement.clone()).unwrap(), CaptureNoteOperationStateUpsert::Existing(replacement));
}

#[cfg(unix)]
#[test]
fn capture_draft_budget_legacy_line_endings_keep_existing_body_policy() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    store.save_draft(&workspace(), CaptureNoteDraft::new(facts(),
        DocumentBody::new("initial", DocumentBodyPolicy::new(65_536).unwrap()).unwrap())).unwrap();
    let path = fs::read_dir(app_root.join("capture-note/draft")).unwrap()
        .next().unwrap().unwrap().path();
    let mut legacy: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let legacy_source = "line\r\n".repeat(12_000);
    assert!(legacy_source.len() > 65_536);
    legacy["body"] = legacy_source.clone().into();
    let bytes = serde_json::to_vec(&legacy).unwrap();
    fs::write(&path, &bytes).unwrap();
    let expected = CaptureNoteDraft::new(facts(),
        DocumentBody::new(&legacy_source, DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    assert!(store.load_draft(&workspace()) == Ok(Some(expected)),
        "legacy line endings must retain the existing domain body policy");
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn capture_draft_budget_preserves_maximum_ascii_unicode_and_json_escaped_source() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    for source in ["a".repeat(65_536), format!("{}x", "가".repeat(21_845)),
        format!("s{}e", "\u{1}".repeat(65_534))] {
        assert_eq!(source.len(), 65_536);
        let draft = CaptureNoteDraft::new(facts(),
            DocumentBody::new(&source, DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
        store.save_draft(&workspace(), draft.clone()).unwrap();
        let reopened = LocalCaptureNoteStore::new(app_root.clone());
        assert_eq!(reopened.load_draft(&workspace()), Ok(Some(draft)));
        assert_eq!(reopened.load_draft(&workspace()).unwrap().unwrap().body().as_str(), source);
    }
}

#[cfg(unix)]
#[test]
fn capture_draft_budget_exact_encoded_limit_and_envelope_growth_preserve_original() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    store.save_draft(&workspace(), CaptureNoteDraft::new(facts(),
        DocumentBody::new("", DocumentBodyPolicy::new(65_536).unwrap()).unwrap())).unwrap();
    let path = fs::read_dir(app_root.join("capture-note/draft")).unwrap()
        .next().unwrap().unwrap().path();
    let envelope_bytes = fs::read(&path).unwrap().len();
    let document_length = 16 * 1024 - envelope_bytes + facts().document_id().as_str().len();
    let make = |length| CaptureNoteDraft::new(CaptureFacts::new(
        facts().operation_id().clone(), DocumentId::new(&"d".repeat(length)).unwrap(),
        facts().captured_at(), facts().origin()),
        DocumentBody::new(&"\u{1}".repeat(65_536), DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    let exact = make(document_length);
    store.save_draft(&workspace(), exact.clone()).unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(before.len(), 65_536 * 6 + 16 * 1024);
    assert_eq!(LocalCaptureNoteStore::new(app_root).load_draft(&workspace()), Ok(Some(exact.clone())));
    assert_eq!(store.save_draft(&workspace(), make(document_length + 1)),
        Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(store.load_draft(&workspace()), Ok(Some(exact)));
    let mut oversized = before;
    oversized.push(b' ');
    fs::write(&path, &oversized).unwrap();
    assert_eq!(store.load_draft(&workspace()),
        Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), oversized);
}

#[cfg(unix)]
#[test]
fn capture_draft_budget_rejects_raw_or_escaped_facts_and_invalid_utf8_without_rewrite() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let original = CaptureNoteDraft::new(facts(),
        DocumentBody::new("retained", DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    store.save_draft(&workspace(), original.clone()).unwrap();
    let path = fs::read_dir(app_root.join("capture-note/draft")).unwrap()
        .next().unwrap().unwrap().path();
    let before = fs::read(&path).unwrap();
    for document in ["d".repeat(16 * 1024 + 1), format!("d{}e", "\u{1}".repeat(4096))] {
        let oversized = CaptureNoteDraft::new(CaptureFacts::new(
            facts().operation_id().clone(), DocumentId::new(&document).unwrap(),
            facts().captured_at(), facts().origin()), original.body().clone());
        assert_eq!(store.save_draft(&workspace(), oversized),
            Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
        assert_eq!(fs::read(&path).unwrap(), before);
    }
    let mut envelope: serde_json::Value = serde_json::from_slice(&before).unwrap();
    envelope["facts"]["document_id"] = format!("d{}e", "\u{1}".repeat(4096)).into();
    let invalid_envelope = serde_json::to_vec(&envelope).unwrap();
    for bytes in [vec![0xff], invalid_envelope] {
        fs::write(&path, &bytes).unwrap();
        assert_eq!(store.load_draft(&workspace()),
            Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[cfg(unix)]
#[test]
fn capture_draft_budget_rejects_oversized_valid_json_without_rewriting() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let draft = CaptureNoteDraft::new(facts(),
        DocumentBody::new("retained draft", DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    store.save_draft(&workspace(), draft).unwrap();
    let path = fs::read_dir(app_root.join("capture-note/draft")).unwrap()
        .next().unwrap().unwrap().path();
    let mut bytes = fs::read(&path).unwrap();
    bytes.resize(65_536 * 6 + 16 * 1024 + 1, b' ');
    fs::write(&path, &bytes).unwrap();
    assert_eq!(store.load_draft(&workspace()),
        Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn capture_draft_budget_rejects_body_larger_than_contract_and_preserves_existing_draft() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let original = CaptureNoteDraft::new(facts(),
        DocumentBody::new("retained draft", DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    store.save_draft(&workspace(), original.clone()).unwrap();
    let path = fs::read_dir(app_root.join("capture-note/draft")).unwrap()
        .next().unwrap().unwrap().path();
    let before = fs::read(&path).unwrap();
    // A port can receive a body validated under a different policy. The draft
    // adapter must not publish data that its own reopening policy rejects.
    let oversized = CaptureNoteDraft::new(facts(),
        DocumentBody::new(&"b".repeat(65_537), DocumentBodyPolicy::new(65_537).unwrap()).unwrap());
    assert_eq!(store.save_draft(&workspace(), oversized),
        Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(store.load_draft(&workspace()), Ok(Some(original)));
}

#[cfg(unix)]
#[test]
fn capture_record_budget_rebuild_cannot_accept_oversized_metadata_or_publish_index() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts())).unwrap();
    let path = store.inbox_metadata_path_for_test(&workspace(), facts().document_id());
    let index = store.inbox_index_path_for_test(&workspace());
    let mut bytes = fs::read(&path).unwrap();
    bytes.resize(16 * 1024 + 1, b' ');
    fs::write(&path, &bytes).unwrap();
    fs::remove_file(&index).unwrap();
    assert_eq!(store.list_inbox_metadata(&workspace(), None, None, 10),
        Err(cabinet_ports::capture_inbox_query::CaptureInboxQueryError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert!(!index.exists());
}

#[cfg(unix)]
#[test]
fn capture_record_budget_exact_encoded_publication_and_one_byte_growth() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let base = CaptureNoteJournalRecord::new(workspace(), facts());
    store.claim(base).unwrap();
    let path = store.journal_record_path_for_test(facts().operation_id());
    let base_bytes = fs::read(&path).unwrap();
    let length = 16 * 1024 - base_bytes.len() + workspace().as_str().len();
    fs::remove_file(&path).unwrap();
    let exact = CaptureNoteJournalRecord::new(WorkspaceId::new(&"w".repeat(length)).unwrap(), facts());
    assert_eq!(store.claim(exact.clone()), Ok(CaptureNoteJournalClaim::Claimed));
    assert_eq!(fs::metadata(&path).unwrap().len(), 16 * 1024);
    assert_eq!(store.claim(exact.clone()), Ok(CaptureNoteJournalClaim::Existing(exact)));
    fs::remove_file(&path).unwrap();
    let oversized = CaptureNoteJournalRecord::new(WorkspaceId::new(&"w".repeat(length + 1)).unwrap(), facts());
    assert_eq!(store.claim(oversized),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord));
    assert!(!path.exists());
}

#[cfg(unix)]
#[test]
fn capture_record_budget_invalid_utf8_and_cached_query_preserve_records_and_index() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let journal = CaptureNoteJournalRecord::new(workspace(), facts());
    store.claim(journal.clone()).unwrap();
    store.create_pending(&workspace(), CaptureInboxMetadata::pending(facts())).unwrap();
    let journal_path = store.journal_record_path_for_test(facts().operation_id());
    let metadata_path = store.inbox_metadata_path_for_test(&workspace(), facts().document_id());
    let index_path = store.inbox_index_path_for_test(&workspace());
    let index_before = fs::read(&index_path).unwrap();
    fs::write(&journal_path, [0xff]).unwrap();
    fs::write(&metadata_path, [0xff]).unwrap();
    assert_eq!(store.claim(journal),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord));
    assert_eq!(store.load_current(&workspace(), facts().document_id()),
        Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::CorruptedRecord));
    assert_eq!(store.list_inbox_metadata(&workspace(), None, None, 10),
        Err(cabinet_ports::capture_inbox_query::CaptureInboxQueryError::CorruptedRecord));
    assert_eq!(fs::read(journal_path).unwrap(), [0xff]);
    assert_eq!(fs::read(metadata_path).unwrap(), [0xff]);
    assert_eq!(fs::read(index_path).unwrap(), index_before);
}

#[cfg(unix)]
#[test]
fn capture_record_budget_exact_boundary_reopens_all_small_families() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let journal = CaptureNoteJournalRecord::new(workspace(), facts());
    let state = CaptureNoteOperationStateRecord::new(workspace(), facts(), CaptureNoteOperationState::Draft);
    let metadata = CaptureInboxMetadata::pending(facts());
    store.claim(journal.clone()).unwrap();
    store.create(state.clone()).unwrap();
    store.create_pending(&workspace(), metadata.clone()).unwrap();
    let state_dir = fs::read_dir(app_root.join("capture-note/state")).unwrap()
        .next().unwrap().unwrap().path();
    let state_path = fs::read_dir(state_dir).unwrap().next().unwrap().unwrap().path();
    for path in [store.journal_record_path_for_test(facts().operation_id()), state_path,
        store.inbox_metadata_path_for_test(&workspace(), facts().document_id())] {
        let mut bytes = fs::read(&path).unwrap();
        bytes.resize(16 * 1024, b' ');
        fs::write(path, bytes).unwrap();
    }
    let mut reopened = LocalCaptureNoteStore::new(app_root);
    assert_eq!(reopened.claim(journal.clone()), Ok(CaptureNoteJournalClaim::Existing(journal)));
    assert_eq!(reopened.load(&workspace(), facts().operation_id()), Ok(Some(state)));
    assert_eq!(reopened.load_current(&workspace(), facts().document_id()), Ok(Some(metadata)));
    assert_eq!(reopened.list_inbox_metadata(&workspace(), None, None, 10).unwrap().records().len(), 1);
}

#[cfg(unix)]
#[test]
fn capture_record_budget_rejects_oversized_receipt_without_changing_checkpoint() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let state = CaptureNoteOperationStateRecord::new(workspace(), facts(), CaptureNoteOperationState::CommittingDocument);
    store.create(state.clone()).unwrap();
    let directory = fs::read_dir(app_root.join("capture-note/state")).unwrap()
        .next().unwrap().unwrap().path();
    let path = fs::read_dir(directory).unwrap().next().unwrap().unwrap().path();
    let before = fs::read(&path).unwrap();
    for version in ["v".repeat(16 * 1024), format!("v{}end", "\u{1}".repeat(4096))] {
        let replacement = state.clone().with_commit_receipt(CaptureCommitReceipt::new(
            VersionId::new(&version).unwrap(), DocumentRevisionNumber::new(1).unwrap()));
        assert_eq!(CaptureNoteOperationStatePort::compare_and_replace(&mut store, &workspace(),
            facts().operation_id(), CaptureNoteOperationState::CommittingDocument, replacement),
            Err(cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateRepositoryError::CorruptedRecord));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(store.load(&workspace(), facts().operation_id()), Ok(Some(state.clone())));
    }
}

#[cfg(unix)]
#[test]
fn capture_record_budget_rejects_oversized_state_before_compare_and_replace() {
    let fixture = NamespaceFixture::new();
    let app_root = fixture.0.join("app-root");
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    let record = CaptureNoteOperationStateRecord::new(workspace(), facts(), CaptureNoteOperationState::Draft);
    store.create(record.clone()).unwrap();
    let directory = fs::read_dir(app_root.join("capture-note/state")).unwrap()
        .next().unwrap().unwrap().path();
    let path = fs::read_dir(directory).unwrap().next().unwrap().unwrap().path();
    let mut bytes = fs::read(&path).unwrap();
    bytes.resize(16 * 1024 + 1, b' ');
    fs::write(&path, &bytes).unwrap();
    assert_eq!(store.load(&workspace(), facts().operation_id()),
        Err(cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateRepositoryError::CorruptedRecord));
    assert_eq!(CaptureNoteOperationStatePort::compare_and_replace(&mut store, &workspace(),
        facts().operation_id(), CaptureNoteOperationState::Draft, record),
        Err(cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn capture_record_budget_rejects_oversized_metadata_without_index_or_record_mutation() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace(), pending.clone()).unwrap();
    let path = store.inbox_metadata_path_for_test(&workspace(), facts().document_id());
    let index = store.inbox_index_path_for_test(&workspace());
    let index_before = fs::read(&index).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    bytes.resize(16 * 1024 + 1, b' ');
    fs::write(&path, &bytes).unwrap();
    assert_eq!(store.create_pending(&workspace(), pending),
        Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::CorruptedRecord));
    assert_eq!(store.delete_capture_inbox_metadata(&workspace(), facts().document_id()),
        Err(cabinet_ports::capture_inbox_metadata_deletion::CaptureInboxMetadataDeletionError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(fs::read(index).unwrap(), index_before);
}

#[cfg(unix)]
#[test]
fn capture_record_budget_escaping_failure_preserves_existing_index_before_publication() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    store.seed_inbox_index_for_test(&workspace(), &[]).unwrap();
    let index = store.inbox_index_path_for_test(&workspace());
    let before = fs::read(&index).unwrap();
    let large_facts = CaptureFacts::new(
        facts().operation_id().clone(),
        DocumentId::new(&format!("doc{}end", "\u{1}".repeat(4096))).unwrap(),
        facts().captured_at(), facts().origin());
    assert_eq!(store.create_pending(&workspace(), CaptureInboxMetadata::pending(large_facts)),
        Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::CorruptedRecord));
    assert!(!fixture.0.join("app-root/capture-note/inbox").exists());
    assert_eq!(fs::read(index).unwrap(), before);
}
#[cfg(unix)]
impl NamespaceFixture {
    fn new() -> Self {
        let path = root("plain-namespace");
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
#[cfg(unix)]
impl Drop for NamespaceFixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[cfg(unix)]
#[test]
fn redirected_capture_root_rejects_claim_without_foreign_writes() {
    let fixture = NamespaceFixture::new();
    let foreign = fixture.0.join("foreign");
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"unchanged").unwrap();
    let app_root = fixture.0.join("app-root");
    std::os::unix::fs::symlink(&foreign, &app_root).unwrap();
    let mut store = LocalCaptureNoteStore::new(app_root.clone());
    assert_eq!(store.claim(CaptureNoteJournalRecord::new(workspace(), facts())),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord));
    let draft = CaptureNoteDraft::new(facts(),
        DocumentBody::new("draft", DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
    assert_eq!(store.save_draft(&workspace(), draft),
        Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
    assert_eq!(store.discard_draft(&workspace()),
        Err(cabinet_ports::capture_note_draft::CaptureNoteDraftError::CorruptedRecord));
    assert!(fs::symlink_metadata(app_root).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(foreign).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn redirected_capture_journal_rejects_existing_record_without_reading_foreign_bytes() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    store.claim(record.clone()).unwrap();
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    let foreign = fixture.0.join("foreign-record");
    fs::rename(&path, &foreign).unwrap();
    let before = fs::read(&foreign).unwrap();
    std::os::unix::fs::symlink(&foreign, &path).unwrap();
    assert_eq!(store.claim(record),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord));
    assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(foreign).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn redirected_inbox_directory_rejects_deletion_and_preserves_metadata_and_index() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let workspace = workspace();
    let facts = facts();
    store.create_pending(&workspace, CaptureInboxMetadata::pending(facts.clone())).unwrap();
    let metadata = store.inbox_metadata_path_for_test(&workspace, facts.document_id());
    let directory = metadata.parent().unwrap();
    let foreign = fixture.0.join("foreign-inbox");
    fs::rename(directory, &foreign).unwrap();
    std::os::unix::fs::symlink(&foreign, directory).unwrap();
    let foreign_metadata = foreign.join(metadata.file_name().unwrap());
    let before = fs::read(&foreign_metadata).unwrap();
    let index = store.inbox_index_path_for_test(&workspace);
    let index_before = fs::read(&index).unwrap();
    assert_eq!(store.delete_capture_inbox_metadata(&workspace, facts.document_id()),
        Err(cabinet_ports::capture_inbox_metadata_deletion::CaptureInboxMetadataDeletionError::CorruptedRecord));
    assert_eq!(fs::read(foreign_metadata).unwrap(), before);
    assert_eq!(fs::read(index).unwrap(), index_before);
    assert!(fs::symlink_metadata(directory).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn redirected_inbox_directory_cannot_hide_behind_a_cached_empty_index() {
    let fixture = NamespaceFixture::new();
    let store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let workspace = workspace();
    store.seed_inbox_index_for_test(&workspace, &[]).unwrap();
    let metadata = store.inbox_metadata_path_for_test(&workspace, facts().document_id());
    let directory = metadata.parent().unwrap();
    fs::create_dir_all(directory.parent().unwrap()).unwrap();
    let foreign = fixture.0.join("foreign-empty-inbox");
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"unchanged").unwrap();
    std::os::unix::fs::symlink(&foreign, directory).unwrap();
    let index = store.inbox_index_path_for_test(&workspace);
    let before = fs::read(&index).unwrap();
    assert_eq!(store.list_inbox_metadata(&workspace, None, None, 10),
        Err(cabinet_ports::capture_inbox_query::CaptureInboxQueryError::CorruptedRecord));
    assert_eq!(fs::read(index).unwrap(), before);
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(foreign).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn redirected_inbox_index_blocks_metadata_update_and_deletion_before_any_effect() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let workspace = workspace();
    let pending = CaptureInboxMetadata::pending(facts());
    store.create_pending(&workspace, pending.clone()).unwrap();
    let metadata = store.inbox_metadata_path_for_test(&workspace, pending.facts().document_id());
    let metadata_before = fs::read(&metadata).unwrap();
    let index = store.inbox_index_path_for_test(&workspace);
    let foreign = fixture.0.join("foreign-index");
    fs::rename(&index, &foreign).unwrap();
    let index_before = fs::read(&foreign).unwrap();
    std::os::unix::fs::symlink(&foreign, &index).unwrap();
    let completed = pending.complete(pending.revision()).unwrap().metadata().clone();
    assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(&mut store, &workspace,
        pending.facts().document_id(), pending.revision(), completed),
        Err(cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError::CorruptedRecord));
    assert_eq!(store.delete_capture_inbox_metadata(&workspace, pending.facts().document_id()),
        Err(cabinet_ports::capture_inbox_metadata_deletion::CaptureInboxMetadataDeletionError::CorruptedRecord));
    assert_eq!(fs::read(metadata).unwrap(), metadata_before);
    assert_eq!(fs::read(foreign).unwrap(), index_before);
    assert!(fs::symlink_metadata(index).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn non_regular_capture_record_is_rejected_without_changing_the_namespace() {
    let fixture = NamespaceFixture::new();
    let mut store = LocalCaptureNoteStore::new(fixture.0.join("app-root"));
    let record = CaptureNoteJournalRecord::new(workspace(), facts());
    let path = store.journal_record_path_for_test(record.facts().operation_id());
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("sentinel"), b"unchanged").unwrap();

    assert_eq!(
        store.claim(record),
        Err(cabinet_ports::capture_note_journal::CaptureNoteJournalError::CorruptedRecord)
    );
    assert!(path.is_dir());
    assert_eq!(fs::read(path.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(path).unwrap().count(), 1);
}

#[test]
fn restart_preserves_claim_state_receipt_and_pending_metadata() {
    let root = root("restart");
    let facts = facts();
    let workspace = workspace();
    let receipt = CaptureCommitReceipt::new(
        VersionId::new("version-1").unwrap(),
        DocumentRevisionNumber::new(1).unwrap(),
    );
    let mut first = LocalCaptureNoteStore::new(root.clone());
    assert_eq!(
        first
            .claim(CaptureNoteJournalRecord::new(
                workspace.clone(),
                facts.clone()
            ))
            .unwrap(),
        CaptureNoteJournalClaim::Claimed
    );
    assert_eq!(
        first
            .create(
                CaptureNoteOperationStateRecord::new(
                    workspace.clone(),
                    facts.clone(),
                    CaptureNoteOperationState::RecoveryRequired
                )
                .with_commit_receipt(receipt)
            )
            .unwrap(),
        CaptureNoteOperationStateUpsert::Created
    );
    assert_eq!(
        first
            .create_pending(&workspace, CaptureInboxMetadata::pending(facts.clone()))
            .unwrap(),
        CaptureInboxMetadataCreate::Created
    );
    drop(first);

    let mut second = LocalCaptureNoteStore::new(root.clone());
    assert!(matches!(
        second
            .claim(CaptureNoteJournalRecord::new(workspace.clone(), facts.clone()))
            .unwrap(),
        CaptureNoteJournalClaim::Existing(existing) if existing.facts() == &facts
    ));
    assert!(
        matches!(second.load(&workspace, facts.operation_id()).unwrap(), Some(record) if record.commit_receipt().is_some())
    );
    assert!(
        matches!(second.load_current(&workspace, facts.document_id()).unwrap(), Some(metadata) if metadata.facts() == &facts)
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn capture_draft_survives_restart_and_explicit_discard() {
    let root = root("draft-restart");
    let workspace = workspace();
    let draft = CaptureNoteDraft::new(
        facts(),
        DocumentBody::new("draft body", DocumentBodyPolicy::new(65_536).unwrap()).unwrap(),
    );
    let mut first = LocalCaptureNoteStore::new(root.clone());
    first.save_draft(&workspace, draft.clone()).unwrap();
    drop(first);

    let mut second = LocalCaptureNoteStore::new(root.clone());
    assert_eq!(second.load_draft(&workspace).unwrap(), Some(draft));
    second.discard_draft(&workspace).unwrap();
    second.discard_draft(&workspace).unwrap();
    assert_eq!(second.load_draft(&workspace).unwrap(), None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn corrupt_durable_record_fails_closed() {
    let root = root("corrupt");
    let facts = facts();
    let workspace = workspace();
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store
        .claim(CaptureNoteJournalRecord::new(
            workspace.clone(),
            facts.clone(),
        ))
        .unwrap();
    fs::write(
        store.journal_record_path_for_test(facts.operation_id()),
        "not-json",
    )
    .unwrap();
    assert!(store
        .claim(CaptureNoteJournalRecord::new(workspace, facts))
        .is_err());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn state_and_metadata_compare_and_replace_reject_stale_values() {
    let root = root("compare-and-replace");
    let facts = facts();
    let workspace = workspace();
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store
        .create(CaptureNoteOperationStateRecord::new(
            workspace.clone(),
            facts.clone(),
            CaptureNoteOperationState::RecoveryRequired,
        ))
        .unwrap();
    assert!(matches!(
        CaptureNoteOperationStatePort::compare_and_replace(
            &mut store,
            &workspace,
            facts.operation_id(),
            CaptureNoteOperationState::Completed,
            CaptureNoteOperationStateRecord::new(
                workspace.clone(),
                facts.clone(),
                CaptureNoteOperationState::Completed,
            ),
        )
        .unwrap(),
        cabinet_ports::capture_note_operation_state::CaptureNoteOperationStateCompareAndReplace::StaleState
    ));

    let pending = CaptureInboxMetadata::pending(facts.clone());
    store.create_pending(&workspace, pending.clone()).unwrap();
    assert!(matches!(
        CaptureInboxMetadataRepositoryPort::compare_and_replace(
            &mut store,
            &workspace,
            facts.document_id(),
            cabinet_domain::capture_note::CaptureMetadataRevision::new(2).unwrap(),
            pending,
        )
        .unwrap(),
        cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataCompareAndReplace::StaleRevision
    ));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_page_is_restart_safe_newest_first_filtered_and_cursor_bounded() {
    let root = root("inbox-page");
    let workspace = workspace();
    let oldest = CaptureInboxMetadata::pending(facts_for("oldest", 1));
    let processed = CaptureInboxMetadata::pending(facts_for("processed", 2))
        .complete(CaptureMetadataRevision::initial())
        .unwrap()
        .metadata()
        .clone();
    let newest = CaptureInboxMetadata::pending(facts_for("newest", 3));
    let mut first = LocalCaptureNoteStore::new(root.clone());
    first.create_pending(&workspace, oldest).unwrap();
    first.create_pending(&workspace, processed).unwrap();
    first.create_pending(&workspace, newest).unwrap();
    drop(first);

    let second = LocalCaptureNoteStore::new(root.clone());
    let pending = second
        .list_inbox_metadata(&workspace, None, Some(CaptureInboxStatus::Pending), 1)
        .unwrap();
    assert_eq!(pending.records().len(), 1);
    assert_eq!(
        pending.records()[0].facts().captured_at().as_unix_millis(),
        3
    );
    let second_page = second
        .list_inbox_metadata(
            &workspace,
            pending.next_cursor(),
            Some(CaptureInboxStatus::Pending),
            1,
        )
        .unwrap();
    assert_eq!(second_page.records().len(), 1);
    assert_eq!(
        second_page.records()[0]
            .facts()
            .captured_at()
            .as_unix_millis(),
        1
    );
    assert_eq!(
        second
            .list_inbox_metadata(&workspace, Some("not-a-cursor"), None, 1)
            .unwrap_err(),
        cabinet_ports::capture_inbox_query::CaptureInboxQueryError::InvalidCursor
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn missing_inbox_index_is_rebuilt_from_existing_metadata_before_later_capture() {
    let root = root("rebuild-inbox-index");
    let workspace = workspace();
    let oldest = CaptureInboxMetadata::pending(facts_for("legacy-oldest", 1));
    let newer = CaptureInboxMetadata::pending(facts_for("newer", 2));
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store.create_pending(&workspace, oldest).unwrap();
    fs::remove_file(store.inbox_index_path_for_test(&workspace)).unwrap();

    let legacy_page = store
        .list_inbox_metadata(&workspace, None, None, 10)
        .unwrap();
    assert_eq!(legacy_page.records().len(), 1);
    assert!(store.inbox_index_path_for_test(&workspace).is_file());

    store.create_pending(&workspace, newer).unwrap();
    let page = store
        .list_inbox_metadata(&workspace, None, None, 10)
        .unwrap();
    assert_eq!(page.records().len(), 2);
    assert_eq!(page.records()[0].facts().captured_at().as_unix_millis(), 2);
    assert_eq!(page.records()[1].facts().captured_at().as_unix_millis(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn existing_capture_retry_repairs_a_missing_inbox_index() {
    let root = root("repair-inbox-index-retry");
    let workspace = workspace();
    let metadata = CaptureInboxMetadata::pending(facts_for("repairable", 1));
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store.create_pending(&workspace, metadata.clone()).unwrap();
    fs::remove_file(store.inbox_index_path_for_test(&workspace)).unwrap();

    assert!(matches!(
        store.create_pending(&workspace, metadata).unwrap(),
        CaptureInboxMetadataCreate::Existing(_)
    ));
    assert!(store.inbox_index_path_for_test(&workspace).is_file());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn corrupt_inbox_index_fails_closed() {
    let root = root("corrupt-inbox-index");
    let workspace = workspace();
    let metadata = CaptureInboxMetadata::pending(facts_for("index-corrupt", 1));
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store.create_pending(&workspace, metadata).unwrap();
    fs::write(store.inbox_index_path_for_test(&workspace), "not-json").unwrap();

    assert_eq!(
        store
            .list_inbox_metadata(&workspace, None, None, 10)
            .unwrap_err(),
        cabinet_ports::capture_inbox_query::CaptureInboxQueryError::CorruptedRecord
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn ten_thousand_item_inbox_page_uses_the_durable_index() {
    let root = root("ten-thousand-inbox-index");
    let workspace = workspace();
    let metadata = (0..10_000)
        .map(|index| CaptureInboxMetadata::pending(facts_for(&format!("item-{index}"), index)))
        .collect::<Vec<_>>();
    let store = LocalCaptureNoteStore::new(root.clone());
    store
        .seed_inbox_metadata_and_index_for_test(&workspace, &metadata[9_800..])
        .unwrap();
    store
        .seed_inbox_index_for_test(&workspace, &metadata)
        .unwrap();
    fs::write(
        store.inbox_metadata_path_for_test(&workspace, &DocumentId::new("unindexed").unwrap()),
        "not-json",
    )
    .unwrap();

    let first_page = store
        .list_inbox_metadata(&workspace, None, Some(CaptureInboxStatus::Pending), 100)
        .unwrap();
    assert_eq!(first_page.records().len(), 100);
    assert_eq!(
        first_page.records()[0]
            .facts()
            .captured_at()
            .as_unix_millis(),
        9_999
    );
    let second_page = store
        .list_inbox_metadata(
            &workspace,
            first_page.next_cursor(),
            Some(CaptureInboxStatus::Pending),
            100,
        )
        .unwrap();
    assert_eq!(
        second_page.records()[0]
            .facts()
            .captured_at()
            .as_unix_millis(),
        9_899
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn ten_thousand_item_inbox_page_p95_is_within_three_hundred_milliseconds() {
    const WARM_UP_SAMPLES: usize = 20;
    const MEASURED_SAMPLES: usize = 200;
    let root = root("ten-thousand-inbox-p95");
    let workspace = workspace();
    let metadata = (0..10_000)
        .map(|index| CaptureInboxMetadata::pending(facts_for(&format!("item-{index}"), index)))
        .collect::<Vec<_>>();
    let store = LocalCaptureNoteStore::new(root.clone());
    store
        .seed_inbox_metadata_and_index_for_test(&workspace, &metadata[9_900..])
        .unwrap();
    store
        .seed_inbox_index_for_test(&workspace, &metadata)
        .unwrap();

    for _ in 0..WARM_UP_SAMPLES {
        assert_eq!(
            store
                .list_inbox_metadata(&workspace, None, Some(CaptureInboxStatus::Pending), 100)
                .unwrap()
                .records()
                .len(),
            100
        );
    }
    let mut samples = Vec::with_capacity(MEASURED_SAMPLES);
    for _ in 0..MEASURED_SAMPLES {
        let started = Instant::now();
        assert_eq!(
            store
                .list_inbox_metadata(&workspace, None, Some(CaptureInboxStatus::Pending), 100)
                .unwrap()
                .records()
                .len(),
            100
        );
        samples.push(PerformanceSample::new(
            PerformanceTarget::InboxPageLookup,
            started.elapsed().as_millis().try_into().unwrap(),
        ));
    }
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::large(),
        MeasurementEnvironment::new(
            "local-inbox-10k",
            "warm durable index-backed pending Inbox page, 100 records",
        ),
        samples,
    );
    assert!(report.passes_ms_goal(PerformanceTarget::InboxPageLookup, 300));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn inbox_page_fails_closed_for_a_corrupt_metadata_candidate() {
    let root = root("inbox-corrupt");
    let workspace = workspace();
    let metadata = CaptureInboxMetadata::pending(facts_for("corrupt", 1));
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store.create_pending(&workspace, metadata.clone()).unwrap();
    fs::write(
        store.inbox_metadata_path_for_test(&workspace, metadata.facts().document_id()),
        "not-json",
    )
    .unwrap();
    assert_eq!(
        store
            .list_inbox_metadata(&workspace, None, None, 10)
            .unwrap_err(),
        cabinet_ports::capture_inbox_query::CaptureInboxQueryError::CorruptedRecord
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn capture_metadata_cleanup_is_idempotent_and_rejects_corrupt_records() {
    let root = root("cleanup");
    let workspace = workspace();
    let metadata = CaptureInboxMetadata::pending(facts_for("cleanup", 1));
    let mut store = LocalCaptureNoteStore::new(root.clone());
    store.create_pending(&workspace, metadata.clone()).unwrap();
    assert_eq!(
        store
            .delete_capture_inbox_metadata(&workspace, metadata.facts().document_id())
            .unwrap(),
        CaptureInboxMetadataDelete::Deleted
    );
    drop(store);
    let mut store = LocalCaptureNoteStore::new(root.clone());
    assert_eq!(
        store
            .delete_capture_inbox_metadata(&workspace, metadata.facts().document_id())
            .unwrap(),
        CaptureInboxMetadataDelete::Missing
    );
    store.create_pending(&workspace, metadata.clone()).unwrap();
    fs::write(
        store.inbox_metadata_path_for_test(&workspace, metadata.facts().document_id()),
        "not-json",
    )
    .unwrap();
    assert!(store
        .delete_capture_inbox_metadata(&workspace, metadata.facts().document_id())
        .is_err());
    let _ = fs::remove_dir_all(root);
}
