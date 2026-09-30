use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
    LocalCreateDocumentRevisionRuntime,
};
use cabinet_adapters::local_current_document_attachment_projection::LocalCurrentDocumentAttachmentProjection;
use cabinet_adapters::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_mutation_fingerprint::LocalDocumentMutationFingerprint;
use cabinet_adapters::local_document_operation_journal::LocalDocumentOperationJournal;
use cabinet_adapters::local_document_repository::{
    DOCUMENTS_BY_PATH_DIR, LOCAL_DOCUMENTS_DIR, LocalDocumentRepository,
};
use cabinet_adapters::local_document_revision_metadata::{
    LocalDocumentRevisionMetadataSource, LocalDocumentRevisionNumberAllocator,
};
use cabinet_adapters::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_adapters::local_restore_document_revision_runtime::LocalRestoreDocumentRevisionRuntime;
use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryRuntime;
use cabinet_adapters::local_update_document_revision_runtime::LocalUpdateDocumentRevisionRuntime;
use cabinet_adapters::local_version_store::{
    LocalVersionStore, VERSION_ATTACHMENTS_FILE, VERSION_DOCUMENTS_DIR, VERSION_SNAPSHOTS_DIR,
};
use cabinet_domain::asset::AssetId;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_attachment_projection::{
    CurrentDocumentAttachmentProjectionRequest, CurrentDocumentAttachmentProjectionWriter,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalState,
};
use cabinet_ports::version_preparation::{
    PreparedVersion, VersionPreparationError, VersionPreparationOutcome, VersionPreparationPort,
};
use cabinet_ports::version_publication::{
    PublishedVersion, VersionPublicationError, VersionPublicationPort,
};
use cabinet_ports::version_store::VersionRecord;
use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
use cabinet_usecases::mutate_document_attachments::MutateDocumentAttachmentsInput;
use cabinet_usecases::restore_document_revision::{
    RestoreDocumentRevisionError, RestoreDocumentRevisionInput, RestoreDocumentRevisionUsecase,
};
use cabinet_usecases::update_document_revision::UpdateDocumentRevisionInput;

#[test]
fn restart_recovery_does_not_promote_failed_restore_attempt() {
    let temp = TempRoot::new("restart");
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let target = create
        .execute(CreateDocumentRevisionInput::new(
            "create",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut update = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let current = update
        .execute(UpdateDocumentRevisionInput::new(
            "update",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let blocker = projection_identity_path(&temp);
    fs::remove_file(&blocker).unwrap();
    fs::create_dir(&blocker).unwrap();
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("projection failure");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("new body"));
    fs::remove_dir(blocker).unwrap();

    let recovered = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup recovery");

    assert!(recovered.recovered().is_empty());
    assert_eq!(recovered.skipped_stale_count(), 0);
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("new body"));

    let repeated = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("idempotent restart");
    assert!(repeated.recovered().is_empty());
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
}

#[test]
fn restart_recovery_skips_restore_that_is_no_longer_authoritative_current() {
    let temp = TempRoot::new("stale");
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let target = create
        .execute(CreateDocumentRevisionInput::new(
            "create",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut update = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let current = update
        .execute(UpdateDocumentRevisionInput::new(
            "update",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let restored = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .unwrap();
    let newest = update
        .execute(UpdateDocumentRevisionInput::new(
            "update-after-restore",
            "workspace-1",
            "doc-1",
            restored.version_id().as_str(),
            "newest body",
            "local-user",
            "Update",
        ))
        .unwrap();

    let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("skip stale");

    assert!(output.recovered().is_empty());
    assert_eq!(output.skipped_stale_count(), 1);
    assert_eq!(current_body(&temp).as_deref(), Some("newest body"));
    assert_eq!(history_count(&temp), 4);
    assert_ne!(newest.version_id(), restored.version_id());
}

#[test]
fn restart_repairs_recoverable_restore_left_after_partial_document_write() {
    let temp = TempRoot::new("partial-document-write");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-partial",
            "workspace-1",
            "doc-1",
            "# Old title\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-partial",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current title\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let record =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!("{}.ref", record.path().as_str()));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-partial",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("path index blocks document projection and compensation");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_ne!(current_version(&temp), *current.version_id());
    fs::remove_dir(&path_ref).unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup must repair pending restore before public reads");
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current title\ncurrent body")
    );
    assert_eq!(history_count(&temp), 3);
    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("repeated startup must preserve previous current");
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current title\ncurrent body")
    );
}

#[test]
fn restart_does_not_revert_newer_current_after_failed_restore() {
    let temp = TempRoot::new("newer-after-failed-restore");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-newer",
            "workspace-1",
            "doc-1",
            "# Old title\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-newer",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current title\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!(
            "{}.ref",
            LocalDocumentRepository::with_body_policy(
                temp.path.join("authoring-current"),
                policy(),
            )
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap()
            .path()
            .as_str()
        ));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-newer",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("restore projection is blocked");
    let candidate = current_version(&temp);
    assert_ne!(candidate, *current.version_id());
    fs::remove_dir(path_ref).unwrap();
    let newest = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-after-failed-restore",
            "workspace-1",
            "doc-1",
            candidate.as_str(),
            "# Newest title\nnewest body",
            "local-user",
            "Update",
        ))
        .unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("newer current must remain authoritative");
    assert_eq!(current_version(&temp), *newest.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Newest title\nnewest body")
    );
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn restart_repairs_partial_attachment_projection_from_previous_version() {
    let temp = TempRoot::new("partial-attachment-write");
    seed_asset_object(&temp);
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-attachment-crash",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let updated = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-attachment-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let prior = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
        .execute(MutateDocumentAttachmentsInput::link(
            "link-attachment-crash",
            "workspace-1",
            "doc-1",
            updated.version_id().as_str(),
            asset_id().as_str(),
            "자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let current_document =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!("{}.ref", current_document.path().as_str()));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-attachment-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            prior.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("document projection and compensation are blocked");
    let failed_version = current_version(&temp);
    assert_ne!(failed_version, *prior.version_id());
    let failed_record =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy())
            .get_committed_version_record(&workspace(), &document(), &failed_version)
            .unwrap()
            .unwrap();
    LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(
            CurrentDocumentAttachmentProjectionRequest::new(
                workspace(),
                document(),
                failed_record.entry().revision_number().unwrap(),
                Vec::new(),
            )
            .unwrap(),
        )
        .unwrap();
    assert!(associations(&temp).is_empty());
    fs::remove_dir(path_ref).unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup repairs prior association and document together");
    assert_eq!(current_version(&temp), *prior.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current\ncurrent body")
    );
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "자료".to_string())]
    );
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn restart_repairs_legacy_unknown_previous_associations_after_partial_restore() {
    let temp = TempRoot::new("legacy-attachment-write");
    seed_asset_object(&temp);
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-legacy-crash",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let updated = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-legacy-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let prior = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
        .execute(MutateDocumentAttachmentsInput::link(
            "link-legacy-crash",
            "workspace-1",
            "doc-1",
            updated.version_id().as_str(),
            asset_id().as_str(),
            "자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let sidecar = temp
        .path
        .join(LOCAL_DOCUMENT_VERSION_ROOT)
        .join("workspace-1")
        .join(VERSION_DOCUMENTS_DIR)
        .join("doc-1")
        .join(VERSION_SNAPSHOTS_DIR)
        .join(encoded_path_segment(prior.version_id().as_str()))
        .join(VERSION_ATTACHMENTS_FILE);
    fs::remove_file(sidecar).unwrap();
    assert_eq!(associations(&temp).len(), 1);
    let current_document =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!("{}.ref", current_document.path().as_str()));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-legacy-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            prior.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("document projection and compensation are blocked");
    let failed_version = current_version(&temp);
    assert_ne!(failed_version, *prior.version_id());
    let failed_record =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy())
            .get_committed_version_record(&workspace(), &document(), &failed_version)
            .unwrap()
            .unwrap();
    LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(
            CurrentDocumentAttachmentProjectionRequest::new(
                workspace(),
                document(),
                failed_record.entry().revision_number().unwrap(),
                Vec::new(),
            )
            .unwrap(),
        )
        .unwrap();
    assert!(associations(&temp).is_empty());
    fs::remove_dir(path_ref).unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup must repair the legacy previous association");
    assert_eq!(current_version(&temp), *prior.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current\ncurrent body")
    );
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "자료".to_string())]
    );
    assert_eq!(history_count(&temp), 4);
    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("repeated startup must preserve the repaired legacy association");
    assert_eq!(current_version(&temp), *prior.version_id());
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "자료".to_string())]
    );
    let retried = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-legacy-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            prior.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect("same operation can finish without another version append");
    assert_eq!(current_version(&temp), *retried.version_id());
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn restart_repairs_restore_after_primary_commit_before_pending_journal_record() {
    let temp = TempRoot::new("claimed-after-primary");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-claimed",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let previous = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-claimed",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Previous\nprevious body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let operation_id = "restore-claimed-crash";
    let mut versions =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy());
    let reader = versions.clone();
    let allocator_reader = versions.clone();
    let mut pointer =
        LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
    let pointer_reader = pointer.clone();
    let allocator = LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
    let mut journal =
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let metadata = LocalDocumentRevisionMetadataSource::new();
    let mut commit = GuardedDocumentRevisionCommit::new(&mut versions, &mut pointer);
    let restored = RestoreDocumentRevisionUsecase::new(policy())
        .execute(
            RestoreDocumentRevisionInput::new(
                operation_id,
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                previous.version_id().as_str(),
                "local-user",
                "Restore",
            ),
            &reader,
            &LocalDocumentMutationFingerprint::new(),
            &metadata,
            &metadata,
            &metadata,
            &allocator,
            &mut commit,
            &mut journal,
        )
        .unwrap();
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );
    assert_eq!(
        journal
            .load_operation(&DocumentOperationId::new(operation_id).unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::Claimed,
    );

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("claimed restore with published prepared version must be repaired");
    assert_eq!(current_version(&temp), *previous.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );
    assert_eq!(history_count(&temp), 3);
    assert_eq!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new(operation_id).unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::RecoveryRequired,
    );
}

#[test]
fn restart_publishes_prepared_restore_after_pointer_switch_crash() {
    let temp = TempRoot::new("claimed-before-publication");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-before-publish",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let previous = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-before-publish",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Previous\nprevious body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let mut versions =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy());
    let reader = versions.clone();
    let allocator_reader = versions.clone();
    let mut pointer =
        LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
    let pointer_reader = pointer.clone();
    let allocator = LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
    let mut journal =
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let metadata = LocalDocumentRevisionMetadataSource::new();
    let mut fail_publication = FailBeforePublication {
        inner: &mut versions,
    };
    let mut commit = GuardedDocumentRevisionCommit::new(&mut fail_publication, &mut pointer);
    let error = RestoreDocumentRevisionUsecase::new(policy())
        .execute(
            RestoreDocumentRevisionInput::new(
                "restore-before-publish",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                previous.version_id().as_str(),
                "local-user",
                "Restore",
            ),
            &reader,
            &LocalDocumentMutationFingerprint::new(),
            &metadata,
            &metadata,
            &metadata,
            &allocator,
            &mut commit,
            &mut journal,
        )
        .expect_err("publication failure after pointer CAS");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_ne!(current_version(&temp), *previous.version_id());
    assert_eq!(history_count(&temp), 2);
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup publishes and compensates the claimed restore");
    assert_eq!(current_version(&temp), *previous.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );
    assert_eq!(history_count(&temp), 3);
}

struct FailBeforePublication<'a> {
    inner: &'a mut LocalVersionStore,
}

impl VersionPreparationPort for FailBeforePublication<'_> {
    fn prepare_version(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
        record: VersionRecord,
    ) -> Result<VersionPreparationOutcome, VersionPreparationError> {
        self.inner
            .prepare_version(workspace_id, operation_id, record)
    }

    fn load_prepared(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<PreparedVersion>, VersionPreparationError> {
        self.inner.load_prepared(workspace_id, operation_id)
    }

    fn discard_prepared(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
    ) -> Result<(), VersionPreparationError> {
        self.inner.discard_prepared(workspace_id, operation_id)
    }
}

impl VersionPublicationPort for FailBeforePublication<'_> {
    fn publish_prepared(
        &mut self,
        _workspace_id: &WorkspaceId,
        _operation_id: &DocumentOperationId,
    ) -> Result<PublishedVersion, VersionPublicationError> {
        Err(VersionPublicationError::StorageUnavailable)
    }
}

fn current_body(temp: &TempRoot) -> Option<String> {
    LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
        .get_current_by_id(&workspace(), &document())
        .unwrap()
        .map(|record| record.body().as_str().to_string())
}

fn current_version(temp: &TempRoot) -> cabinet_domain::version::VersionId {
    LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&workspace(), &document())
        .unwrap()
        .unwrap()
}

fn associations(temp: &TempRoot) -> Vec<(String, String)> {
    DurableAssetAssociationCatalog::new(temp.path.clone())
        .list_assets(&workspace(), &document(), 20)
        .unwrap()
        .into_iter()
        .map(|association| {
            (
                association.asset_id().as_str().to_string(),
                association.label().to_string(),
            )
        })
        .collect()
}

fn asset_id() -> AssetId {
    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
}

fn encoded_path_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("~{byte:02x}"));
        }
    }
    encoded
}

fn seed_asset_object(temp: &TempRoot) {
    let id = asset_id();
    let path = temp
        .path
        .join("assets/objects")
        .join(hex("workspace-1"))
        .join(&id.as_str()[..2])
        .join(format!("{}.bin", id.as_str()));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"asset").unwrap();
}

fn history_count(temp: &TempRoot) -> usize {
    LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy())
        .list_history(
            &workspace(),
            &document(),
            HistoryPageRequest::first(20).unwrap(),
        )
        .unwrap()
        .entries()
        .len()
}

fn projection_identity_path(temp: &TempRoot) -> PathBuf {
    temp.path
        .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT)
        .join(hex("workspace-1"))
        .join(hex("doc-1"))
        .join("current.projection")
}

fn hex(value: &str) -> String {
    value.bytes().map(|byte| format!("{byte:02x}")).collect()
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn document() -> DocumentId {
    DocumentId::new("doc-1").unwrap()
}
fn policy() -> DocumentBodyPolicy {
    DocumentBodyPolicy::new(4096).unwrap()
}

struct TempRoot {
    path: PathBuf,
}
impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-restore-projection-recovery-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
