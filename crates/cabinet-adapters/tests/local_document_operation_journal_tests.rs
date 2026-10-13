use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::local_document_operation_journal::{
    DOCUMENT_OPERATION_JOURNAL_DIR, LocalDocumentOperationJournal,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::{
    DocumentExpectedCurrentVersion, DocumentMutationFingerprint, DocumentMutationKind,
    DocumentOperationId, DocumentOperationIdentity,
};
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalClaim, DocumentOperationJournalError, DocumentOperationJournalPort,
    DocumentOperationJournalState, DocumentOperationTerminalFailure, DocumentRevisionCommitResult,
};

#[cfg(unix)]
#[test]
fn journal_publication_new_claim_requires_directory_barrier_before_success() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("claim-publication-barrier");
    let directory = temp.path.join(DOCUMENT_OPERATION_JOURNAL_DIR);
    fs::create_dir_all(&directory).unwrap();
    let restore = RestorePermissions(directory.clone(), fs::metadata(&directory).unwrap().permissions());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(&directory).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let original = identity("operation-1", "doc-1");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let result = journal.claim_operation(original.clone());
    drop(restore);
    let published = journal.load_operation(original.operation_id()).unwrap().unwrap();
    assert_eq!(published.identity(), &original);
    assert_eq!(published.state(), DocumentOperationJournalState::Claimed);
    assert_eq!(result, Err(DocumentOperationJournalError::StorageUnavailable));
}

#[cfg(unix)]
#[test]
fn journal_publication_existing_claim_requires_barrier_without_rewriting() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("existing-claim-barrier");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let original = identity("operation-1", "doc-1");
    journal.claim_operation(original.clone()).unwrap();
    let path = journal_record_path(&temp, "operation-1");
    let before = fs::read(&path).unwrap();
    let directory = temp.path.join(DOCUMENT_OPERATION_JOURNAL_DIR);
    let restore = RestorePermissions(directory.clone(), fs::metadata(&directory).unwrap().permissions());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(&directory).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let result = journal.claim_operation(original.clone());
    drop(restore);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(result, Err(DocumentOperationJournalError::StorageUnavailable));
    assert!(matches!(journal.claim_operation(original), Ok(DocumentOperationJournalClaim::Existing(_))));
    assert_eq!(fs::read(path).unwrap(), before);
}

#[test]
fn local_journal_claim_survives_restart_and_distinguishes_identity_conflict() {
    let temp = TempRoot::new("claim-restart");
    let original_identity = identity("operation-1", "doc-1");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());

    assert_eq!(
        journal
            .claim_operation(original_identity.clone())
            .expect("first claim"),
        DocumentOperationJournalClaim::Claimed
    );
    drop(journal);

    let mut restarted = LocalDocumentOperationJournal::new(temp.path.clone());
    assert!(matches!(
        restarted
            .claim_operation(original_identity.clone())
            .expect("same identity"),
        DocumentOperationJournalClaim::Existing(_)
    ));
    assert_eq!(
        restarted
            .claim_operation(identity("operation-1", "doc-2"))
            .expect_err("different identity must conflict"),
        DocumentOperationJournalError::IdentityConflict
    );
    assert_eq!(
        restarted
            .load_operation(original_identity.operation_id())
            .expect("load")
            .expect("record")
            .state(),
        DocumentOperationJournalState::Claimed
    );
}

#[cfg(unix)]
#[test]
fn journal_publication_terminal_failure_preserves_result_and_claim_replay_finishes_barrier() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("terminal-barrier-replay");
    let original = identity("operation-1", "doc-1");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal.claim_operation(original.clone()).unwrap();
    let directory = temp.path.join(DOCUMENT_OPERATION_JOURNAL_DIR);
    let restore = RestorePermissions(directory.clone(), fs::metadata(&directory).unwrap().permissions());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    let committed = commit_result("version-2", 2);
    let failed = journal.complete_operation(original.operation_id(), committed.clone());
    drop(restore);
    assert_eq!(failed, Err(DocumentOperationJournalError::StorageUnavailable));
    let reopened = LocalDocumentOperationJournal::new(temp.path.clone());
    let published = reopened.load_operation(original.operation_id()).unwrap().unwrap();
    assert_eq!(published.state(), DocumentOperationJournalState::Committed);
    assert_eq!(published.result(), Some(&committed));
    let path = journal_record_path(&temp, "operation-1");
    let before = fs::read(&path).unwrap();
    assert_eq!(journal.claim_operation(original), Ok(DocumentOperationJournalClaim::Existing(published)));
    // Retry uses the existing claim result, not a second domain Complete event.
    assert_eq!(journal.complete_operation(&DocumentOperationId::new("operation-1").unwrap(),
        commit_result("version-3", 3)), Err(DocumentOperationJournalError::AlreadyCompleted));
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 2, "one record and its stable lock only");
}

#[cfg(unix)]
#[test]
fn journal_publication_barrier_stops_at_owned_root_not_unreadable_parent() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("journal-root-boundary");
    let app_root = temp.path.join("owned-app-root");
    fs::create_dir(&app_root).unwrap();
    let restore = RestorePermissions(temp.path.clone(), fs::metadata(&temp.path).unwrap().permissions());
    fs::set_permissions(&temp.path, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(&temp.path).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let original = identity("operation-1", "doc-1");
    let mut journal = LocalDocumentOperationJournal::new(app_root.clone());
    let result = journal.claim_operation(original.clone());
    drop(restore);
    assert_eq!(result, Ok(DocumentOperationJournalClaim::Claimed));
    assert_eq!(LocalDocumentOperationJournal::new(app_root).load_operation(original.operation_id())
        .unwrap().unwrap().identity(), &original);
}

#[test]
fn local_journal_requires_claim_and_preserves_terminal_result_after_restart() {
    let temp = TempRoot::new("complete-restart");
    let operation_id = DocumentOperationId::new("operation-1").expect("operation id");
    let result = commit_result("version-2", 2);
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());

    assert_eq!(
        journal
            .complete_operation(&operation_id, result.clone())
            .expect_err("claim required"),
        DocumentOperationJournalError::NotClaimed
    );
    journal
        .claim_operation(identity("operation-1", "doc-1"))
        .expect("claim");
    journal
        .complete_operation(&operation_id, result.clone())
        .expect("complete");
    drop(journal);

    let mut restarted = LocalDocumentOperationJournal::new(temp.path.clone());
    let record = restarted
        .load_operation(&operation_id)
        .expect("load")
        .expect("record");
    assert_eq!(record.state(), DocumentOperationJournalState::Committed);
    assert_eq!(record.result(), Some(&result));
    assert_eq!(
        restarted
            .complete_operation(&operation_id, commit_result("version-3", 3))
            .expect_err("terminal result cannot be replaced"),
        DocumentOperationJournalError::AlreadyCompleted
    );
}

#[cfg(unix)]
#[test]
fn redirected_record_rejects_load_mutation_and_candidate_scans() {
    let temp = TempRoot::new("redirected-record");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let original = identity("operation-1", "doc-1");
    journal.claim_operation(original.clone()).unwrap();
    let path = journal_record_path(&temp, "operation-1");
    let foreign = temp.path.join("foreign-record");
    fs::rename(&path, &foreign).unwrap();
    let before = fs::read(&foreign).unwrap();
    std::os::unix::fs::symlink(&foreign, &path).unwrap();
    assert_eq!(journal.load_operation(original.operation_id()),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(journal.claim_operation(original.clone()),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(journal.complete_operation(original.operation_id(), commit_result("version-2", 2)),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(journal.list_committed_restore_candidates(10),
        Err(cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal));
    assert_eq!(journal.list_committed_attachment_mutation_candidates(10),
        Err(cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal));
    assert_eq!(fs::read(foreign).unwrap(), before);
    assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn redirected_empty_journal_cannot_report_missing_or_empty_candidates() {
    let temp = TempRoot::new("redirected-empty");
    let app_root = temp.path.join("app-root");
    fs::create_dir(&app_root).unwrap();
    let foreign = temp.path.join("foreign-empty");
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"unchanged").unwrap();
    std::os::unix::fs::symlink(&foreign, app_root.join(DOCUMENT_OPERATION_JOURNAL_DIR)).unwrap();
    let journal = LocalDocumentOperationJournal::new(app_root);
    assert_eq!(journal.load_operation(&DocumentOperationId::new("missing").unwrap()),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(journal.list_committed_restore_candidates(10),
        Err(cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal));
    assert_eq!(journal.list_committed_attachment_mutation_candidates(10),
        Err(cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal));
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(foreign).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn redirected_root_rejects_missing_journal_read() {
    let temp = TempRoot::new("redirected-root");
    let foreign = temp.path.join("foreign-empty");
    fs::create_dir(&foreign).unwrap();
    let app_root = temp.path.join("app-root");
    std::os::unix::fs::symlink(&foreign, &app_root).unwrap();
    let journal = LocalDocumentOperationJournal::new(app_root.clone());
    assert_eq!(journal.load_operation(&DocumentOperationId::new("missing").unwrap()),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert!(fs::symlink_metadata(app_root).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_dir(foreign).unwrap().count(), 0);
}

#[test]
fn non_regular_journal_record_rejects_load_without_changes() {
    let temp = TempRoot::new("non-regular-record");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let original = identity("operation-1", "doc-1");
    journal.claim_operation(original.clone()).unwrap();
    let path = journal_record_path(&temp, "operation-1");
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    fs::write(path.join("sentinel"), b"unchanged").unwrap();
    assert_eq!(journal.load_operation(original.operation_id()),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(fs::read(path.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(path).unwrap().count(), 1);
}

#[test]
fn local_journal_persists_restore_recovery_required_until_explicit_completion() {
    let temp = TempRoot::new("restore-recovery-state");
    let identity = identity_with_kind("restore-recovery", "doc-1", DocumentMutationKind::Restore);
    let operation_id = identity.operation_id().clone();
    let result = commit_result("version-2", 2);
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal.claim_operation(identity.clone()).unwrap();
    journal
        .complete_operation(&operation_id, result.clone())
        .unwrap();
    journal
        .mark_restore_recovery_required(&operation_id)
        .unwrap();
    drop(journal);

    let mut restarted = LocalDocumentOperationJournal::new(temp.path.clone());
    let pending = restarted.load_operation(&operation_id).unwrap().unwrap();
    assert_eq!(
        pending.state(),
        DocumentOperationJournalState::RecoveryRequired
    );
    assert_eq!(pending.identity(), &identity);
    assert_eq!(pending.result(), Some(&result));
    restarted.finish_restore_recovery(&operation_id).unwrap();
    assert_eq!(
        restarted
            .load_operation(&operation_id)
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::Committed,
    );
}

#[test]
fn local_journal_records_published_restore_without_intermediate_committed_state() {
    let temp = TempRoot::new("restore-pending-after-primary");
    let identity = identity_with_kind("restore-pending", "doc-1", DocumentMutationKind::Restore);
    let operation_id = identity.operation_id().clone();
    let result = commit_result("version-2", 2);
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal.claim_operation(identity).unwrap();
    journal
        .record_restore_recovery_required(&operation_id, result.clone())
        .unwrap();
    drop(journal);

    let restarted = LocalDocumentOperationJournal::new(temp.path.clone());
    let record = restarted.load_operation(&operation_id).unwrap().unwrap();
    assert_eq!(
        record.state(),
        DocumentOperationJournalState::RecoveryRequired
    );
    assert_eq!(record.result(), Some(&result));
}

#[test]
fn local_journal_rejects_recovery_required_for_non_restore_mutation() {
    let temp = TempRoot::new("non-restore-recovery-state");
    let operation_id = DocumentOperationId::new("update-recovery").unwrap();
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal
        .claim_operation(identity("update-recovery", "doc-1"))
        .unwrap();
    journal
        .complete_operation(&operation_id, commit_result("version-2", 2))
        .unwrap();
    let path = journal_record_path(&temp, "update-recovery");
    let invalid = fs::read_to_string(&path)
        .unwrap()
        .replace("\"state\":\"committed\"", "\"state\":\"recovery_required\"");
    fs::write(path, invalid).unwrap();

    assert_eq!(
        journal.load_operation(&operation_id).unwrap_err(),
        DocumentOperationJournalError::CorruptedJournal,
    );
}

#[test]
fn local_journal_preserves_terminal_failure_after_restart() {
    let temp = TempRoot::new("failed-restart");
    let operation_id = DocumentOperationId::new("operation-1").expect("operation id");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());

    assert_eq!(
        journal
            .fail_operation(&operation_id, DocumentOperationTerminalFailure::Conflict)
            .expect_err("claim required"),
        DocumentOperationJournalError::NotClaimed
    );
    journal
        .claim_operation(identity("operation-1", "doc-1"))
        .expect("claim");
    journal
        .fail_operation(&operation_id, DocumentOperationTerminalFailure::Conflict)
        .expect("terminal failure");
    drop(journal);

    let mut restarted = LocalDocumentOperationJournal::new(temp.path.clone());
    let record = restarted
        .load_operation(&operation_id)
        .expect("load")
        .expect("record");
    assert_eq!(record.state(), DocumentOperationJournalState::Failed);
    assert_eq!(
        record.failure(),
        Some(DocumentOperationTerminalFailure::Conflict)
    );
    assert!(record.result().is_none());
    assert_eq!(
        restarted
            .complete_operation(&operation_id, commit_result("version-2", 2))
            .expect_err("failed is terminal"),
        DocumentOperationJournalError::AlreadyCompleted
    );
}

#[test]
fn local_journal_reads_legacy_record_without_failure_field() {
    let temp = TempRoot::new("legacy-no-failure-field");
    let operation_id = DocumentOperationId::new("operation-1").expect("operation id");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal
        .claim_operation(identity("operation-1", "doc-1"))
        .expect("claim");
    let record_path = journal_record_path(&temp, "operation-1");
    let legacy = fs::read_to_string(&record_path)
        .expect("record")
        .replace(",\"failure_code\":null", "")
        .replace(",\"request_fingerprint\":null", "");
    fs::write(&record_path, legacy).expect("legacy fixture");

    let record = journal
        .load_operation(&operation_id)
        .expect("legacy load")
        .expect("record");

    assert_eq!(record.state(), DocumentOperationJournalState::Claimed);
    assert!(record.failure().is_none());
    assert!(record.identity().request_fingerprint().is_none());
}

#[test]
fn local_journal_persists_fingerprint_and_rejects_changed_request_after_restart() {
    let temp = TempRoot::new("fingerprint-restart");
    let original = identity_with_fingerprint("operation-1", "sha256:first");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal
        .claim_operation(original.clone())
        .expect("first claim");
    drop(journal);

    let mut restarted = LocalDocumentOperationJournal::new(temp.path.clone());
    let loaded = restarted
        .load_operation(original.operation_id())
        .expect("load")
        .expect("record");
    assert_eq!(
        loaded
            .identity()
            .request_fingerprint()
            .expect("fingerprint")
            .as_str(),
        "sha256:first"
    );
    assert!(matches!(
        restarted
            .claim_operation(original)
            .expect("same fingerprint"),
        DocumentOperationJournalClaim::Existing(_)
    ));
    assert_eq!(
        restarted
            .claim_operation(identity_with_fingerprint("operation-1", "sha256:changed"))
            .expect_err("changed request must conflict"),
        DocumentOperationJournalError::IdentityConflict
    );

    let content = fs::read_to_string(journal_record_path(&temp, "operation-1")).expect("record");
    assert!(content.contains("\"request_fingerprint\":\"sha256:first\""));
    for forbidden in ["document body", "document title", "asset payload"] {
        assert!(!content.contains(forbidden));
    }
}

#[test]
fn local_journal_rejects_corrupt_records_instead_of_treating_them_as_missing() {
    let temp = TempRoot::new("corrupt");
    let operation_id = DocumentOperationId::new("operation-1").expect("operation id");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal
        .claim_operation(identity("operation-1", "doc-1"))
        .expect("claim");
    let record_path = journal_record_path(&temp, "operation-1");
    for fixture in [
        "not-json",
        r#"{"schema_version":2,"state":"claimed"}"#,
        r#"{"schema_version":1,"state":"committed","operation_id":"operation-1","workspace_id":"workspace-1","document_id":"doc-1","mutation_kind":"update","expected_current_version":"version-1","result":null}"#,
    ] {
        fs::write(&record_path, fixture).expect("corrupt fixture");
        assert_eq!(
            journal
                .load_operation(&operation_id)
                .expect_err("corruption must fail"),
            DocumentOperationJournalError::CorruptedJournal
        );
    }
}

#[test]
fn local_journal_schema_excludes_document_and_asset_payloads() {
    let temp = TempRoot::new("payload-boundary");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal
        .claim_operation(identity("operation-1", "doc-1"))
        .expect("claim");
    let content = fs::read_to_string(journal_record_path(&temp, "operation-1")).expect("record");

    for forbidden in ["body", "title", "path", "asset_label", "file_name"] {
        assert!(!content.contains(forbidden), "forbidden field: {forbidden}");
    }
}

#[test]
fn concurrent_local_journal_claim_has_one_claimed_and_one_existing_result() {
    let temp = TempRoot::new("concurrent-claim");
    let barrier = Arc::new(Barrier::new(2));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let root = temp.path.clone();
        let barrier = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            let mut journal = LocalDocumentOperationJournal::new(root);
            barrier.wait();
            journal.claim_operation(identity("operation-1", "doc-1"))
        }));
    }

    let claims = handles
        .into_iter()
        .map(|handle| handle.join().expect("thread").expect("claim result"))
        .collect::<Vec<_>>();

    assert_eq!(
        claims
            .iter()
            .filter(|claim| matches!(claim, DocumentOperationJournalClaim::Claimed))
            .count(),
        1
    );
    assert_eq!(
        claims
            .iter()
            .filter(|claim| matches!(claim, DocumentOperationJournalClaim::Existing(_)))
            .count(),
        1
    );
}

#[test]
fn local_journal_scans_only_committed_restore_candidates_in_stable_order() {
    let temp = TempRoot::new("restore-scan");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    for (operation, document, kind, version, revision) in [
        (
            "restore-b",
            "doc-b",
            DocumentMutationKind::Restore,
            "version-b",
            3,
        ),
        (
            "update-a",
            "doc-a",
            DocumentMutationKind::Update,
            "version-a",
            2,
        ),
        (
            "restore-a",
            "doc-a",
            DocumentMutationKind::Restore,
            "version-c",
            4,
        ),
    ] {
        let identity = identity_with_kind(operation, document, kind);
        journal.claim_operation(identity).expect("claim");
        journal
            .complete_operation(
                &DocumentOperationId::new(operation).unwrap(),
                commit_result(version, revision),
            )
            .expect("complete");
    }
    journal
        .claim_operation(identity_with_kind(
            "restore-claimed",
            "doc-c",
            DocumentMutationKind::Restore,
        ))
        .expect("claimed only");

    let candidates = journal.list_committed_restore_candidates(20).expect("scan");

    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].document_id().as_str(), "doc-a");
    assert_eq!(candidates[0].version_id().as_str(), "version-c");
    assert_eq!(candidates[1].document_id().as_str(), "doc-b");
    assert_eq!(candidates[1].version_id().as_str(), "version-b");
    assert!(journal.list_committed_restore_candidates(0).is_err());
}

#[test]
fn local_journal_restore_scan_rejects_corrupt_record() {
    let temp = TempRoot::new("restore-scan-corrupt");
    let journal = LocalDocumentOperationJournal::new(temp.path.clone());
    fs::create_dir_all(temp.path.join(DOCUMENT_OPERATION_JOURNAL_DIR)).unwrap();
    fs::write(
        temp.path
            .join(DOCUMENT_OPERATION_JOURNAL_DIR)
            .join("broken.json"),
        "not-json",
    )
    .unwrap();

    assert!(journal.list_committed_restore_candidates(20).is_err());
}

#[test]
fn mismatched_restore_candidate_filename_is_corruption_not_a_duplicate() {
    let temp = TempRoot::new("restore-filename-identity");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    for operation in ["restore-first", "restore-second"] {
        let identity = identity_with_kind(operation, "doc-1", DocumentMutationKind::Restore);
        journal.claim_operation(identity.clone()).unwrap();
        journal.complete_operation(identity.operation_id(), commit_result("version-2", 2)).unwrap();
    }
    let first = journal_record_path(&temp, "restore-first");
    let second = journal_record_path(&temp, "restore-second");
    let before = fs::read(&first).unwrap();
    fs::write(&second, &before).unwrap();
    let corrupted = cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal;
    assert_eq!(journal.list_committed_restore_candidates(10), Err(corrupted));
    assert_eq!(journal.list_claimed_restore_candidates(10), Err(corrupted));
    assert_eq!(journal.list_recoverable_restore_candidates(10), Err(corrupted));
    assert_eq!(fs::read(first).unwrap(), before);
    assert_eq!(fs::read(second).unwrap(), before);
}

#[test]
fn mismatched_attachment_candidate_filename_is_corruption_not_a_duplicate() {
    let temp = TempRoot::new("attachment-filename-identity");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    for operation in ["link-first", "link-second"] {
        let identity = identity_with_kind(operation, "doc-1", DocumentMutationKind::LinkAsset);
        journal.claim_operation(identity.clone()).unwrap();
        journal.complete_operation(identity.operation_id(), commit_result("version-2", 2)).unwrap();
    }
    let first = journal_record_path(&temp, "link-first");
    let second = journal_record_path(&temp, "link-second");
    let before = fs::read(&first).unwrap();
    fs::write(&second, &before).unwrap();
    assert_eq!(journal.list_committed_attachment_mutation_candidates(10),
        Err(cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal));
    assert_eq!(fs::read(first).unwrap(), before);
    assert_eq!(fs::read(second).unwrap(), before);
}

#[test]
fn local_journal_scans_only_recoverable_restore_with_previous_and_candidate_identity() {
    let temp = TempRoot::new("recoverable-restore-scan");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let pending = identity_with_kind("restore-pending", "doc-1", DocumentMutationKind::Restore);
    let committed = identity_with_kind("restore-committed", "doc-2", DocumentMutationKind::Restore);
    journal.claim_operation(pending.clone()).unwrap();
    journal
        .record_restore_recovery_required(pending.operation_id(), commit_result("version-3", 3))
        .unwrap();
    journal.claim_operation(committed.clone()).unwrap();
    journal
        .complete_operation(committed.operation_id(), commit_result("version-4", 4))
        .unwrap();

    let candidates = LocalDocumentOperationJournal::new(temp.path.clone())
        .list_recoverable_restore_candidates(20)
        .unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].operation_id().as_str(), "restore-pending");
    assert_eq!(candidates[0].document_id().as_str(), "doc-1");
    assert_eq!(candidates[0].previous_version_id().as_str(), "version-1");
    assert_eq!(candidates[0].version_id().as_str(), "version-3");
    assert_eq!(candidates[0].revision_number().value(), 3);
    assert!(journal.list_recoverable_restore_candidates(0).is_err());
}

#[test]
fn local_journal_scans_claimed_restore_without_inventing_a_result() {
    let temp = TempRoot::new("claimed-restore-scan");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    journal
        .claim_operation(identity_with_kind(
            "restore-claimed",
            "doc-1",
            DocumentMutationKind::Restore,
        ))
        .unwrap();
    journal
        .claim_operation(identity_with_kind(
            "update-claimed",
            "doc-2",
            DocumentMutationKind::Update,
        ))
        .unwrap();

    let candidates = journal.list_claimed_restore_candidates(20).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].operation_id().as_str(), "restore-claimed");
    assert_eq!(candidates[0].previous_version_id().as_str(), "version-1");
    assert_eq!(candidates[0].document_id().as_str(), "doc-1");
    assert!(journal.list_claimed_restore_candidates(0).is_err());
}

fn identity(operation_id: &str, document_id: &str) -> DocumentOperationIdentity {
    identity_with_kind(operation_id, document_id, DocumentMutationKind::Update)
}

#[test]
fn oversized_valid_json_is_rejected_by_load_mutation_and_discovery_without_rewrite() {
    let temp = TempRoot::new("oversized-json");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let original = identity_with_kind("restore-large", "doc-1", DocumentMutationKind::Restore);
    journal.claim_operation(original.clone()).unwrap();
    let path = journal_record_path(&temp, "restore-large");
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    file["document_id"] = serde_json::Value::String("d".repeat(20 * 1024));
    let before = serde_json::to_vec(&file).unwrap();
    fs::write(&path, &before).unwrap();
    assert!(matches!(journal.load_operation(original.operation_id()),
        Err(DocumentOperationJournalError::CorruptedJournal)), "oversized valid JSON must not be decoded");
    assert_eq!(journal.claim_operation(original.clone()), Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(journal.complete_operation(original.operation_id(), commit_result("version-2", 2)),
        Err(DocumentOperationJournalError::CorruptedJournal));
    let corrupted = cabinet_adapters::local_document_operation_journal::LocalRestoreCandidateScanError::CorruptedJournal;
    assert_eq!(journal.list_claimed_restore_candidates(10), Err(corrupted));
    assert_eq!(journal.list_recoverable_restore_candidates(10), Err(corrupted));
    assert_eq!(journal.list_committed_restore_candidates(10), Err(corrupted));
    assert_eq!(journal.list_committed_attachment_mutation_candidates(10), Err(corrupted));
    assert_eq!(fs::read(path).unwrap(), before);
}

#[test]
fn oversized_claim_and_terminal_result_are_not_published() {
    let temp = TempRoot::new("oversized-publication");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let oversized = identity("operation-large", &"d".repeat(20 * 1024));
    assert_eq!(journal.claim_operation(oversized), Err(DocumentOperationJournalError::CorruptedJournal));
    assert!(!journal_record_path(&temp, "operation-large").exists());

    let original = identity("operation-existing", "doc-1");
    journal.claim_operation(original.clone()).unwrap();
    let path = journal_record_path(&temp, "operation-existing");
    let before = fs::read(&path).unwrap();
    let huge_result = commit_result(&"v".repeat(20 * 1024), 2);
    assert_eq!(journal.complete_operation(original.operation_id(), huge_result),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(journal.load_operation(original.operation_id()).unwrap().unwrap().state(),
        DocumentOperationJournalState::Claimed);
}

#[test]
fn journal_accepts_exact_byte_budget_and_rejects_one_more_valid_json_byte() {
    let probe = TempRoot::new("budget-probe");
    let operation = "operation-boundary";
    let mut first = LocalDocumentOperationJournal::new(probe.path.clone());
    first.claim_operation(identity(operation, "d")).unwrap();
    let path = journal_record_path(&probe, operation);
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let overhead = serde_json::to_vec(&file).unwrap().len() - 1;
    let document = "d".repeat(16 * 1024 - overhead);
    file["document_id"] = serde_json::Value::String(document.clone());
    let content = serde_json::to_vec(&file).unwrap();
    assert_eq!(content.len(), 16 * 1024);
    fs::write(&path, &content).unwrap();
    let expected = identity(operation, &document);
    assert_eq!(first.load_operation(expected.operation_id()).unwrap().unwrap().identity(), &expected);

    let publication = TempRoot::new("budget-publication");
    let mut journal = LocalDocumentOperationJournal::new(publication.path.clone());
    assert_eq!(journal.claim_operation(expected.clone()).unwrap(), DocumentOperationJournalClaim::Claimed);
    assert_eq!(fs::metadata(journal_record_path(&publication, operation)).unwrap().len(), 16 * 1024);
    assert_eq!(LocalDocumentOperationJournal::new(publication.path.clone())
        .load_operation(expected.operation_id()).unwrap().unwrap().identity(), &expected);

    let mut larger = content;
    larger.push(b' '); // Valid JSON trailing whitespace, not a schema/checksum defect.
    fs::write(&path, &larger).unwrap();
    assert_eq!(first.load_operation(expected.operation_id()), Err(DocumentOperationJournalError::CorruptedJournal));
    assert_eq!(fs::read(path).unwrap(), larger);
}

#[test]
fn json_escaping_growth_is_bounded_before_journal_publication() {
    let temp = TempRoot::new("escaping-budget");
    let mut journal = LocalDocumentOperationJournal::new(temp.path.clone());
    let document = format!("doc{}", "\u{1}".repeat(3000));
    assert!(document.len() < 16 * 1024);
    assert_eq!(journal.claim_operation(identity("escaped-operation", &document)),
        Err(DocumentOperationJournalError::CorruptedJournal));
    assert!(!journal_record_path(&temp, "escaped-operation").exists());
}

fn identity_with_kind(
    operation_id: &str,
    document_id: &str,
    kind: DocumentMutationKind,
) -> DocumentOperationIdentity {
    DocumentOperationIdentity::new(
        DocumentOperationId::new(operation_id).expect("operation id"),
        WorkspaceId::new("workspace-1").expect("workspace id"),
        DocumentId::new(document_id).expect("document id"),
        kind,
        DocumentExpectedCurrentVersion::MustMatch(VersionId::new("version-1").expect("version")),
    )
    .expect("identity")
}

fn identity_with_fingerprint(operation_id: &str, fingerprint: &str) -> DocumentOperationIdentity {
    identity(operation_id, "doc-1").with_request_fingerprint(
        DocumentMutationFingerprint::new(fingerprint).expect("fingerprint"),
    )
}

fn commit_result(version_id: &str, revision_number: u64) -> DocumentRevisionCommitResult {
    DocumentRevisionCommitResult::new(
        VersionId::new(version_id).expect("version id"),
        DocumentRevisionNumber::new(revision_number).expect("revision"),
    )
}

fn journal_record_path(temp: &TempRoot, operation_id: &str) -> PathBuf {
    temp.path
        .join(DOCUMENT_OPERATION_JOURNAL_DIR)
        .join(format!("{operation_id}.json"))
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-document-operation-journal-{label}-{}-{nonce}",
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
