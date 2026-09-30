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
