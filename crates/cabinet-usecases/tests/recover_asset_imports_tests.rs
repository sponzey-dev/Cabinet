use cabinet_domain::asset::CurrentAssetReferenceCounts;
use cabinet_domain::asset::{AssetCatalogRecord, AssetId};
use cabinet_domain::asset_import_operation::{
    AssetImportEvent, AssetImportOperation, AssetImportOperationId, AssetImportState,
};
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation as Deletion, AssetOriginalDeletionOperationId as DeletionId,
    AssetOriginalDeletionState as DeletionState,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_import_operation_repository::{
    AssetImportOperationCreateOutcome, AssetImportOperationRepository,
    AssetImportOperationRepositoryError,
};
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataCatalog, AssetMetadataCatalogError, AssetMetadataPage, AssetMetadataPutOutcome,
    AssetMetadataRemoveOutcome,
};
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository,
    AssetOriginalDeletionOperationRepositoryError as DeletionError,
    AssetOriginalDeletionReservationOutcome,
};
use cabinet_ports::asset_staging::{AssetStagingError, AssetStagingWriter, StagedAsset};
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use cabinet_usecases::asset_import::{
    CancelAssetImportInput, CancelAssetImportUsecase, ImportAssetProductEvent,
    ImportAssetProductLogger, RecoverAssetImportsInput, RecoverAssetImportsUsecase,
};
use std::cell::Cell;

#[test]
fn recovery_reloads_live_operation_and_keeps_claim_through_reference_read_and_commit() {
    let claims = FakeClaims::default();
    let live = metadata_cleanup_operation("op-live-reload");
    let mut metadata = FakeMetadata {
        records: vec![live.asset_id().unwrap().clone()],
        fail_remove: false,
    };
    let mut repository = ReloadingOperations {
        live: FakeOperations(vec![live]),
        discovered: operation("op-live-reload", AssetImportState::Staging),
        claims: &claims,
    };
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let references = CheckedReferences {
        claims: &claims,
        result: Ok(CurrentAssetReferenceCounts::new(0, 0)),
    };
    let output = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).unwrap(),
            &mut repository,
            &mut staging,
            &mut metadata,
            &references,
            &claims,
            &FakeDeletions::default(),
            &mut Logger::default(),
        )
        .unwrap();
    assert_eq!(output.cancelled(), 0);
    assert_eq!(output.cleanup_required(), 0);
    assert!(metadata.records.is_empty());
    assert_eq!(repository.live.0[0].state(), AssetImportState::LinkFailed);
    assert!(!claims.held.get());
}

#[test]
fn every_incomplete_reference_error_preserves_cleanup_identity_without_any_effect() {
    for error in [
        CurrentAssetReferenceReaderError::ProjectionNotReady,
        CurrentAssetReferenceReaderError::LimitExceeded,
        CurrentAssetReferenceReaderError::Conflict,
        CurrentAssetReferenceReaderError::StorageUnavailable,
        CurrentAssetReferenceReaderError::CorruptedSource,
        CurrentAssetReferenceReaderError::UnsupportedSchema,
    ] {
        let claims = FakeClaims::default();
        let original = metadata_cleanup_operation("op-incomplete-snapshot");
        let mut metadata = FakeMetadata {
            records: vec![original.asset_id().unwrap().clone()],
            fail_remove: false,
        };
        let mut repository = FakeOperations(vec![original.clone()]);
        let mut staging = FakeStaging {
            fail_cleanup: false,
            cleaned: Vec::new(),
        };
        let references = CheckedReferences {
            claims: &claims,
            result: Err(error),
        };
        let mut logger = Logger::default();
        let output = RecoverAssetImportsUsecase::new()
            .execute(
                RecoverAssetImportsInput::new("workspace-1", 10).unwrap(),
                &mut repository,
                &mut staging,
                &mut metadata,
                &references,
                &claims,
                &FakeDeletions::default(),
                &mut logger,
            )
            .unwrap();
        assert_eq!(output.cleanup_required(), 1);
        assert_eq!(metadata.records.len(), 1);
        assert_eq!(repository.0[0], original);
        assert!(staging.cleaned.is_empty());
        assert!(!claims.held.get());
        assert!(
            matches!(&logger.events[0], ImportAssetProductEvent::Failed { error_code, .. } if *error_code == error.code())
        );
    }
}

struct CheckedReferences<'a> {
    claims: &'a FakeClaims,
    result: Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError>,
}
impl CurrentAssetReferenceReader for CheckedReferences<'_> {
    fn read_current_reference_counts(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError> {
        assert!(
            self.claims.held.get(),
            "current references must be read under the actual lease"
        );
        self.result
    }
}
struct ReloadingOperations<'a> {
    live: FakeOperations,
    discovered: AssetImportOperation,
    claims: &'a FakeClaims,
}
impl AssetImportOperationRepository for ReloadingOperations<'_> {
    fn create(
        &mut self,
        _: AssetImportOperation,
    ) -> Result<AssetImportOperationCreateOutcome, AssetImportOperationRepositoryError> {
        unreachable!()
    }
    fn get(
        &self,
        id: &AssetImportOperationId,
    ) -> Result<Option<AssetImportOperation>, AssetImportOperationRepositoryError> {
        assert!(
            self.claims.held.get(),
            "authoritative reload must follow claim acquisition"
        );
        self.live.get(id)
    }
    fn replace(
        &mut self,
        operation: AssetImportOperation,
        expected: AssetImportState,
    ) -> Result<(), AssetImportOperationRepositoryError> {
        assert!(
            self.claims.held.get(),
            "journal commit must retain the same lease"
        );
        self.live.replace(operation, expected)
    }
    fn list_active(
        &self,
        _: &WorkspaceId,
        _: usize,
    ) -> Result<Vec<AssetImportOperation>, AssetImportOperationRepositoryError> {
        Ok(vec![self.discovered.clone()])
    }
}

#[test]
fn recovery_preserves_reserved_metadata_and_retries_same_intent_after_release() {
    let operation = metadata_cleanup_operation("op-reserved");
    let asset = operation.asset_id().unwrap().clone();
    let mut operations = FakeOperations(vec![operation]);
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let mut metadata = FakeMetadata {
        records: vec![asset.clone()],
        fail_remove: false,
    };
    let claims = FakeClaims::default();
    let mut deletions = FakeDeletions(vec![Deletion::restore(
        DeletionId::new("delete-reserved").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        asset.clone(),
        1,
        DeletionState::Reserving,
        None,
    )
    .unwrap()]);
    let mut logger = Logger::default();
    let input = || RecoverAssetImportsInput::new("workspace-1", 10).unwrap();
    let first = RecoverAssetImportsUsecase::new()
        .execute(
            input(),
            &mut operations,
            &mut staging,
            &mut metadata,
            &FakeReferences::default(),
            &claims,
            &deletions,
            &mut logger,
        )
        .unwrap();
    assert_eq!(first.cleanup_required(), 1);
    assert_eq!(metadata.records, vec![asset]);
    assert!(staging.cleaned.is_empty());
    assert_eq!(
        operations.0[0].state(),
        AssetImportState::MetadataCleanupRequired
    );
    assert!(!claims.held.get());
    deletions.0.clear();
    let second = RecoverAssetImportsUsecase::new()
        .execute(
            input(),
            &mut operations,
            &mut staging,
            &mut metadata,
            &FakeReferences::default(),
            &claims,
            &deletions,
            &mut logger,
        )
        .unwrap();
    assert_eq!(second.cleanup_required(), 0);
    assert!(metadata.records.is_empty());
    assert_eq!(operations.0[0].state(), AssetImportState::LinkFailed);
}

#[test]
fn recovery_canvas_references_preserve_metadata_and_unknown_snapshot_defers_all_effects() {
    for (canvas, unknown) in [(1, false), (0, true)] {
        let operation = metadata_cleanup_operation("op-reference-state");
        let mut metadata = FakeMetadata {
            records: vec![operation.asset_id().unwrap().clone()],
            fail_remove: false,
        };
        let mut operations = FakeOperations(vec![operation]);
        let mut staging = FakeStaging {
            fail_cleanup: false,
            cleaned: Vec::new(),
        };
        let references = FakeReferences {
            references: 0,
            canvas,
            fail: unknown,
        };
        let output = RecoverAssetImportsUsecase::new()
            .execute(
                RecoverAssetImportsInput::new("workspace-1", 10).unwrap(),
                &mut operations,
                &mut staging,
                &mut metadata,
                &references,
                &FakeClaims::default(),
                &FakeDeletions::default(),
                &mut Logger::default(),
            )
            .unwrap();
        assert_eq!(metadata.records.len(), 1);
        assert_eq!(output.cleanup_required(), usize::from(unknown));
        assert_eq!(
            operations.0[0].state(),
            if unknown {
                AssetImportState::MetadataCleanupRequired
            } else {
                AssetImportState::LinkFailed
            }
        );
        assert_eq!(staging.cleaned.is_empty(), unknown);
    }
}

#[test]
fn recovery_claim_conflict_defers_without_operation_or_staging_mutation() {
    let original = operation("op-live-worker", AssetImportState::Staging);
    let mut operations = FakeOperations(vec![original.clone()]);
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let claims = FakeClaims {
        held: Cell::new(true),
    };
    let output = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).unwrap(),
            &mut operations,
            &mut staging,
            &mut FakeMetadata::default(),
            &FakeReferences::default(),
            &claims,
            &FakeDeletions::default(),
            &mut Logger::default(),
        )
        .unwrap();
    assert_eq!(output.cleanup_required(), 1);
    assert_eq!(operations.0[0], original);
    assert!(staging.cleaned.is_empty());
    assert!(claims.held.get());
}

#[test]
fn startup_recovery_cancels_active_operations_and_cleans_staging() {
    let mut repository = FakeOperations(vec![operation("op-1", AssetImportState::Staging)]);
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let mut metadata = FakeMetadata::default();
    let associations = FakeReferences::default();
    let mut logger = Logger::default();

    let output = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).expect("input"),
            &mut repository,
            &mut staging,
            &mut metadata,
            &associations,
            &FakeClaims::default(),
            &FakeDeletions::default(),
            &mut logger,
        )
        .expect("recover");

    assert_eq!(output.cancelled(), 1);
    assert_eq!(repository.0[0].state(), AssetImportState::Cancelled);
    assert_eq!(staging.cleaned, vec!["op-1"]);
    assert_eq!(logger.events.len(), 1);
}

#[test]
fn startup_recovery_preserves_cleanup_required_when_cleanup_fails() {
    let mut repository =
        FakeOperations(vec![operation("op-2", AssetImportState::PublishingObject)]);
    let mut staging = FakeStaging {
        fail_cleanup: true,
        cleaned: Vec::new(),
    };
    let mut metadata = FakeMetadata::default();
    let associations = FakeReferences::default();
    let mut logger = Logger::default();

    let output = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).expect("input"),
            &mut repository,
            &mut staging,
            &mut metadata,
            &associations,
            &FakeClaims::default(),
            &FakeDeletions::default(),
            &mut logger,
        )
        .expect("recover");

    assert_eq!(output.cleanup_required(), 1);
    assert_eq!(repository.0[0].state(), AssetImportState::CleanupRequired);
    assert_eq!(logger.events.len(), 1);
}

#[test]
fn startup_recovery_retries_metadata_compensation_without_relinking() {
    let operation = metadata_cleanup_operation("op-metadata-cleanup");
    let asset_id = operation.asset_id().expect("published identity").clone();
    let mut repository = FakeOperations(vec![operation]);
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let mut metadata = FakeMetadata {
        records: vec![asset_id.clone()],
        fail_remove: true,
    };
    let associations = FakeReferences::default();
    let mut logger = Logger::default();

    let first = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).expect("input"),
            &mut repository,
            &mut staging,
            &mut metadata,
            &associations,
            &FakeClaims::default(),
            &FakeDeletions::default(),
            &mut logger,
        )
        .expect("failed recovery is reported as retryable state");
    assert_eq!(first.cleanup_required(), 1);
    assert_eq!(
        repository.0[0].state(),
        AssetImportState::MetadataCleanupRequired
    );
    assert_eq!(metadata.records, vec![asset_id.clone()]);
    assert!(
        staging.cleaned.is_empty(),
        "unresolved metadata ownership/storage must preserve staging"
    );

    metadata.fail_remove = false;
    let second = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).expect("input"),
            &mut repository,
            &mut staging,
            &mut metadata,
            &associations,
            &FakeClaims::default(),
            &FakeDeletions::default(),
            &mut logger,
        )
        .expect("recovery retry");
    assert_eq!(second.cleanup_required(), 0);
    assert_eq!(repository.0[0].state(), AssetImportState::LinkFailed);
    assert!(metadata.records.is_empty());
    assert_eq!(staging.cleaned, vec!["op-metadata-cleanup"]);
}

#[test]
fn startup_recovery_preserves_metadata_that_gained_a_shared_reference() {
    let operation = metadata_cleanup_operation("op-shared-metadata");
    let asset_id = operation.asset_id().expect("published identity").clone();
    let mut repository = FakeOperations(vec![operation]);
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let mut metadata = FakeMetadata {
        records: vec![asset_id],
        fail_remove: false,
    };
    let associations = FakeReferences {
        references: 1,
        canvas: 0,
        fail: false,
    };
    let mut logger = Logger::default();

    let output = RecoverAssetImportsUsecase::new()
        .execute(
            RecoverAssetImportsInput::new("workspace-1", 10).expect("input"),
            &mut repository,
            &mut staging,
            &mut metadata,
            &associations,
            &FakeClaims::default(),
            &FakeDeletions::default(),
            &mut logger,
        )
        .expect("resolve without deleting a shared asset record");

    assert_eq!(output.cleanup_required(), 0);
    assert_eq!(repository.0[0].state(), AssetImportState::LinkFailed);
    assert_eq!(metadata.records.len(), 1);
    assert_eq!(staging.cleaned, vec!["op-shared-metadata"]);
}

#[test]
fn explicit_cancel_is_idempotent_after_terminal_transition() {
    let mut repository = FakeOperations(vec![operation("op-3", AssetImportState::Staging)]);
    let mut staging = FakeStaging {
        fail_cleanup: false,
        cleaned: Vec::new(),
    };
    let mut logger = Logger::default();
    let input = || CancelAssetImportInput::new("workspace-1", "op-3").expect("input");

    let first = CancelAssetImportUsecase::new()
        .execute(input(), &mut repository, &mut staging, &mut logger)
        .expect("cancel");
    let second = CancelAssetImportUsecase::new()
        .execute(input(), &mut repository, &mut staging, &mut logger)
        .expect("duplicate cancel");

    assert_eq!(first.state(), AssetImportState::Cancelled);
    assert_eq!(second.state(), AssetImportState::Cancelled);
    assert_eq!(staging.cleaned.len(), 1);
    assert_eq!(logger.events.len(), 1);
}

fn operation(id: &str, target: AssetImportState) -> AssetImportOperation {
    let mut value = AssetImportOperation::new(
        AssetImportOperationId::new(id).expect("id"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        DocumentId::new("doc-1").expect("document"),
        10,
    )
    .expect("operation");
    let events = match target {
        AssetImportState::Staging => vec![
            AssetImportEvent::Begin,
            AssetImportEvent::ValidationSucceeded,
        ],
        AssetImportState::PublishingObject => vec![
            AssetImportEvent::Begin,
            AssetImportEvent::ValidationSucceeded,
            AssetImportEvent::StagingSucceeded,
            AssetImportEvent::HashingSucceeded,
        ],
        _ => unreachable!(),
    };
    for event in events {
        value.apply(event, 0).expect("transition");
    }
    value
}

fn metadata_cleanup_operation(id: &str) -> AssetImportOperation {
    let mut value = AssetImportOperation::new(
        AssetImportOperationId::new(id).expect("id"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        DocumentId::new("doc-1").expect("document"),
        10,
    )
    .expect("operation");
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
    ] {
        value.apply(event, 0).expect("transition");
    }
    let asset_id = AssetId::from_sha256_hex(
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    )
    .expect("asset id");
    value
        .record_published_asset(asset_id)
        .expect("published asset");
    for event in [
        AssetImportEvent::MetadataPersisted,
        AssetImportEvent::LinkCleanupFailed,
    ] {
        value.apply(event, 0).expect("transition");
    }
    value
}

#[derive(Default)]
struct FakeMetadata {
    records: Vec<AssetId>,
    fail_remove: bool,
}

#[derive(Default)]
struct FakeReferences {
    references: u64,
    canvas: u64,
    fail: bool,
}
impl CurrentAssetReferenceReader for FakeReferences {
    fn read_current_reference_counts(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError> {
        if self.fail {
            Err(CurrentAssetReferenceReaderError::ProjectionNotReady)
        } else {
            Ok(CurrentAssetReferenceCounts::new(
                self.references,
                self.canvas,
            ))
        }
    }
}

#[derive(Default)]
struct FakeClaims {
    held: Cell<bool>,
}
struct FakeLease<'a>(&'a Cell<bool>);
impl WorkspaceMutationClaimLease for FakeLease<'_> {}
impl Drop for FakeLease<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}
impl WorkspaceMutationClaimPort for FakeClaims {
    fn acquire<'a>(
        &'a self,
        _: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        if self.held.get() {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        self.held.set(true);
        Ok(Box::new(FakeLease(&self.held)))
    }
}
#[derive(Default)]
struct FakeDeletions(Vec<Deletion>);
impl AssetOriginalDeletionOperationRepository for FakeDeletions {
    fn list_active(&self, _: &WorkspaceId, _: usize) -> Result<Vec<Deletion>, DeletionError> {
        Ok(self.0.clone())
    }
    fn get(&self, _: &WorkspaceId, _: &DeletionId) -> Result<Option<Deletion>, DeletionError> {
        unreachable!()
    }
    fn active_for_asset(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<Deletion>, DeletionError> {
        unreachable!()
    }
    fn reserve(
        &mut self,
        _: Deletion,
    ) -> Result<AssetOriginalDeletionReservationOutcome, DeletionError> {
        unreachable!()
    }
    fn replace(
        &mut self,
        _: &WorkspaceId,
        _: &DeletionId,
        _: Deletion,
        _: DeletionState,
    ) -> Result<(), DeletionError> {
        unreachable!()
    }
}
impl AssetMetadataCatalog for FakeMetadata {
    // These fixtures model records whose compensation ownership has been verified
    // by the catalog boundary. Durable ownership/ABA is tested in the real adapter.
    fn remove_import_owned(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        _: &AssetImportOperationId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        self.remove(workspace, asset)
    }
    fn put(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        unreachable!()
    }
    fn get(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        Ok(None)
    }
    fn remove(
        &mut self,
        _: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        if self.fail_remove {
            return Err(AssetMetadataCatalogError::StorageUnavailable);
        }
        let before = self.records.len();
        self.records.retain(|value| value != asset_id);
        Ok(if self.records.len() == before {
            AssetMetadataRemoveOutcome::NotPresent
        } else {
            AssetMetadataRemoveOutcome::Removed
        })
    }
    fn list(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError> {
        Ok(AssetMetadataPage::new(Vec::new(), None))
    }
}

struct FakeOperations(Vec<AssetImportOperation>);
impl AssetImportOperationRepository for FakeOperations {
    fn create(
        &mut self,
        _: AssetImportOperation,
    ) -> Result<AssetImportOperationCreateOutcome, AssetImportOperationRepositoryError> {
        unreachable!()
    }
    fn get(
        &self,
        id: &AssetImportOperationId,
    ) -> Result<Option<AssetImportOperation>, AssetImportOperationRepositoryError> {
        Ok(self
            .0
            .iter()
            .find(|value| value.operation_id() == id)
            .cloned())
    }
    fn replace(
        &mut self,
        operation: AssetImportOperation,
        expected: AssetImportState,
    ) -> Result<(), AssetImportOperationRepositoryError> {
        let current = self
            .0
            .iter_mut()
            .find(|value| value.operation_id() == operation.operation_id())
            .ok_or(AssetImportOperationRepositoryError::NotFound)?;
        if current.state() != expected {
            return Err(AssetImportOperationRepositoryError::Conflict);
        }
        *current = operation;
        Ok(())
    }
    fn list_active(
        &self,
        workspace: &WorkspaceId,
        limit: usize,
    ) -> Result<Vec<AssetImportOperation>, AssetImportOperationRepositoryError> {
        Ok(self
            .0
            .iter()
            .filter(|value| value.workspace_id() == workspace && !value.state().is_terminal())
            .take(limit)
            .cloned()
            .collect())
    }
}

struct FakeStaging {
    fail_cleanup: bool,
    cleaned: Vec<String>,
}
impl AssetStagingWriter for FakeStaging {
    fn begin(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
    ) -> Result<(), AssetStagingError> {
        unreachable!()
    }
    fn append(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
        _: u64,
        _: &[u8],
    ) -> Result<(), AssetStagingError> {
        unreachable!()
    }
    fn finalize(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
        _: u64,
    ) -> Result<StagedAsset, AssetStagingError> {
        unreachable!()
    }
    fn cleanup(
        &mut self,
        _: &WorkspaceId,
        operation: &AssetImportOperationId,
    ) -> Result<(), AssetStagingError> {
        if self.fail_cleanup {
            return Err(AssetStagingError::StorageUnavailable);
        }
        self.cleaned.push(operation.as_str().to_string());
        Ok(())
    }
}

#[derive(Default)]
struct Logger {
    events: Vec<ImportAssetProductEvent>,
}
impl ImportAssetProductLogger for Logger {
    fn write_product(&mut self, event: ImportAssetProductEvent) {
        self.events.push(event);
    }
}
