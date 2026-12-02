use std::cell::{Cell, RefCell};
use std::rc::Rc;

use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability, CurrentAssetReferenceCounts,
};
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionCheckpoint, AssetOriginalDeletionOperation,
    AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataCatalog, AssetMetadataCatalogError, AssetMetadataPage, AssetMetadataPutOutcome,
    AssetMetadataRemoveOutcome,
};
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository, AssetOriginalDeletionOperationRepositoryError,
    AssetOriginalDeletionReservationOutcome,
};
use cabinet_ports::asset_search_index::{
    AssetSearchError, AssetSearchProjectionPresenceReader, AssetSearchProjectionWriter,
};
use cabinet_ports::asset_store::{
    AssetObject, AssetRecord, AssetStore, AssetStoreError, AssetStorePutOutcome,
};
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use cabinet_usecases::delete_original_asset::{
    AssetOriginalDeletionProductLogger, DeleteOriginalAssetError, DeleteOriginalAssetInput,
    DeleteOriginalAssetUsecase,
};

struct ClaimLease<'a> {
    held: &'a Cell<bool>,
}
impl WorkspaceMutationClaimLease for ClaimLease<'_> {}
impl Drop for ClaimLease<'_> {
    fn drop(&mut self) {
        self.held.set(false);
    }
}

struct Claim {
    held: Cell<bool>,
}
impl WorkspaceMutationClaimPort for Claim {
    fn acquire<'a>(
        &'a self,
        _: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        if self.held.replace(true) {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        Ok(Box::new(ClaimLease { held: &self.held }))
    }
}

struct Catalog {
    record: Option<AssetCatalogRecord>,
    reads: Cell<u32>,
    removals: u32,
    read_error: Option<AssetMetadataCatalogError>,
    fail_remove_once: bool,
    retain_record: bool,
    trace: Rc<RefCell<Vec<&'static str>>>,
}
impl AssetMetadataCatalog for Catalog {
    fn put(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        panic!("deletion does not put metadata")
    }
    fn get(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        self.reads.set(self.reads.get() + 1);
        if let Some(error) = self.read_error {
            return Err(error);
        }
        Ok(self.record.clone())
    }
    fn remove(
        &mut self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        self.removals += 1;
        self.trace.borrow_mut().push("metadata");
        if std::mem::take(&mut self.fail_remove_once) {
            return Err(AssetMetadataCatalogError::StorageUnavailable);
        }
        Ok(if self.retain_record || self.record.take().is_some() {
            AssetMetadataRemoveOutcome::Removed
        } else {
            AssetMetadataRemoveOutcome::NotPresent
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

struct References {
    result: Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError>,
    reads: Cell<u32>,
}
impl CurrentAssetReferenceReader for References {
    fn read_current_reference_counts(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError> {
        self.reads.set(self.reads.get() + 1);
        self.result
    }
}

struct Store {
    internal_metadata: Option<AssetMetadata>,
    object: Option<AssetObject>,
    removals: u32,
    fail_remove_once: bool,
    read_error: Option<AssetStoreError>,
    retain_object: bool,
    retain_metadata: bool,
    trace: Rc<RefCell<Vec<&'static str>>>,
}
impl AssetStore for Store {
    fn put_asset(
        &mut self,
        _: &WorkspaceId,
        _: AssetRecord,
    ) -> Result<AssetStorePutOutcome, AssetStoreError> {
        panic!("deletion does not publish assets")
    }
    fn get_metadata(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetMetadata>, AssetStoreError> {
        Ok(self.internal_metadata.clone())
    }
    fn get_object(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetObject>, AssetStoreError> {
        if let Some(error) = self.read_error {
            return Err(error);
        }
        Ok(self.object.clone())
    }
    fn remove_asset(&mut self, _: &WorkspaceId, _: &AssetId) -> Result<(), AssetStoreError> {
        self.removals += 1;
        self.trace.borrow_mut().push("object");
        if std::mem::take(&mut self.fail_remove_once) {
            return Err(AssetStoreError::StorageUnavailable);
        }
        if !self.retain_object {
            self.object = None;
        }
        if !self.retain_metadata {
            self.internal_metadata = None;
        }
        Ok(())
    }
}

struct SearchProjection {
    present: Cell<bool>,
    deletes: Cell<u32>,
    fail_delete_once: bool,
    read_error: bool,
    retain_projection: bool,
    trace: Rc<RefCell<Vec<&'static str>>>,
}
impl AssetSearchProjectionWriter for SearchProjection {
    fn upsert_asset_projection(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<(), AssetSearchError> {
        panic!("deletion does not upsert Search")
    }
    fn delete_asset_projection(
        &mut self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<(), AssetSearchError> {
        self.deletes.set(self.deletes.get() + 1);
        self.trace.borrow_mut().push("search");
        if std::mem::take(&mut self.fail_delete_once) {
            return Err(AssetSearchError::StorageUnavailable);
        }
        if !self.retain_projection {
            self.present.set(false);
        }
        Ok(())
    }
}
impl AssetSearchProjectionPresenceReader for SearchProjection {
    fn contains_asset_projection(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<bool, AssetSearchError> {
        if self.read_error {
            return Err(AssetSearchError::StorageUnavailable);
        }
        Ok(self.present.get())
    }
}

#[derive(Default)]
struct Operations {
    values: Vec<AssetOriginalDeletionOperation>,
    list_error: Option<AssetOriginalDeletionOperationRepositoryError>,
    missing_reload: Option<&'static str>,
    reload_override: Option<AssetOriginalDeletionOperation>,
    reservations: u32,
    reserve_error: bool,
    fail_replace_at: Option<AssetOriginalDeletionState>,
    commit_then_fail: bool,
    replacements: u32,
    trace: Rc<RefCell<Vec<&'static str>>>,
}
impl AssetOriginalDeletionOperationRepository for Operations {
    fn reserve(
        &mut self,
        operation: AssetOriginalDeletionOperation,
    ) -> Result<
        AssetOriginalDeletionReservationOutcome,
        AssetOriginalDeletionOperationRepositoryError,
    > {
        self.reservations += 1;
        self.trace.borrow_mut().push("reserve");
        if self.reserve_error {
            return Err(AssetOriginalDeletionOperationRepositoryError::StorageUnavailable);
        }
        if self.values.iter().any(|value| {
            value.operation_id() == operation.operation_id()
                || (value.workspace_id() == operation.workspace_id()
                    && value.asset_id() == operation.asset_id()
                    && !value.state().is_terminal())
        }) {
            return Err(AssetOriginalDeletionOperationRepositoryError::AssetReserved);
        }
        self.values.push(operation);
        Ok(AssetOriginalDeletionReservationOutcome::Reserved)
    }
    fn get(
        &self,
        workspace: &WorkspaceId,
        operation_id: &AssetOriginalDeletionOperationId,
    ) -> Result<Option<AssetOriginalDeletionOperation>, AssetOriginalDeletionOperationRepositoryError>
    {
        if self.missing_reload == Some(operation_id.as_str()) {
            return Ok(None);
        }
        if let Some(value) = &self.reload_override {
            if value.operation_id() == operation_id {
                return Ok(Some(value.clone()));
            }
        }
        Ok(self
            .values
            .iter()
            .find(|value| value.workspace_id() == workspace && value.operation_id() == operation_id)
            .cloned())
    }
    fn active_for_asset(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<Option<AssetOriginalDeletionOperation>, AssetOriginalDeletionOperationRepositoryError>
    {
        Ok(self
            .values
            .iter()
            .find(|value| {
                value.workspace_id() == workspace
                    && value.asset_id() == asset
                    && !value.state().is_terminal()
            })
            .cloned())
    }
    fn replace(
        &mut self,
        workspace: &WorkspaceId,
        operation_id: &AssetOriginalDeletionOperationId,
        operation: AssetOriginalDeletionOperation,
        expected_state: AssetOriginalDeletionState,
    ) -> Result<(), AssetOriginalDeletionOperationRepositoryError> {
        self.replacements += 1;
        let fail = self.fail_replace_at == Some(operation.state());
        if fail {
            self.fail_replace_at = None;
            if !self.commit_then_fail {
                return Err(AssetOriginalDeletionOperationRepositoryError::StorageUnavailable);
            }
        }
        let current = self
            .values
            .iter_mut()
            .find(|value| value.workspace_id() == workspace && value.operation_id() == operation_id)
            .ok_or(AssetOriginalDeletionOperationRepositoryError::NotFound)?;
        if current.state() != expected_state
            || current.asset_id() != operation.asset_id()
            || current.expected_asset_version() != operation.expected_asset_version()
        {
            return Err(AssetOriginalDeletionOperationRepositoryError::Conflict);
        }
        *current = operation;
        if fail {
            return Err(AssetOriginalDeletionOperationRepositoryError::StorageUnavailable);
        }
        Ok(())
    }
    fn list_active(
        &self,
        _: &WorkspaceId,
        limit: usize,
    ) -> Result<Vec<AssetOriginalDeletionOperation>, AssetOriginalDeletionOperationRepositoryError>
    {
        if let Some(error) = self.list_error {
            return Err(error);
        }
        if limit == 0 {
            return Err(AssetOriginalDeletionOperationRepositoryError::InvalidLimit);
        }
        let values = self
            .values
            .iter()
            .filter(|value| !value.state().is_terminal())
            .cloned()
            .collect::<Vec<_>>();
        if values.len() > limit {
            return Err(AssetOriginalDeletionOperationRepositoryError::LimitExceeded);
        }
        Ok(values)
    }
}

#[derive(Default)]
struct Logger(Vec<&'static str>);
impl AssetOriginalDeletionProductLogger for Logger {
    fn write_product(&mut self, event: &'static str) {
        self.0.push(event);
    }
}

struct Fixture {
    claim: Claim,
    catalog: Catalog,
    references: References,
    store: Store,
    search: SearchProjection,
    operations: Operations,
    logger: Logger,
    trace: Rc<RefCell<Vec<&'static str>>>,
}

impl Fixture {
    fn new(
        reference_counts: Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError>,
    ) -> Self {
        let metadata = metadata();
        let trace = Rc::new(RefCell::new(Vec::new()));
        Self {
            claim: Claim {
                held: Cell::new(false),
            },
            catalog: Catalog {
                record: Some(record(metadata.clone())),
                reads: Cell::new(0),
                removals: 0,
                read_error: None,
                fail_remove_once: false,
                retain_record: false,
                trace: trace.clone(),
            },
            references: References {
                result: reference_counts,
                reads: Cell::new(0),
            },
            store: Store {
                internal_metadata: Some(metadata),
                object: Some(AssetObject::new(asset_id(), vec![1, 2, 3]).unwrap()),
                removals: 0,
                fail_remove_once: false,
                read_error: None,
                retain_object: false,
                retain_metadata: false,
                trace: trace.clone(),
            },
            search: SearchProjection {
                present: Cell::new(true),
                deletes: Cell::new(0),
                fail_delete_once: false,
                read_error: false,
                retain_projection: false,
                trace: trace.clone(),
            },
            operations: Operations {
                trace: trace.clone(),
                ..Operations::default()
            },
            logger: Logger::default(),
            trace,
        }
    }

    fn execute(
        &mut self,
        expected_version: u32,
    ) -> Result<
        cabinet_usecases::delete_original_asset::DeleteOriginalAssetOutput,
        DeleteOriginalAssetError,
    > {
        self.execute_input(input(expected_version))
    }

    fn execute_input(
        &mut self,
        input: DeleteOriginalAssetInput,
    ) -> Result<
        cabinet_usecases::delete_original_asset::DeleteOriginalAssetOutput,
        DeleteOriginalAssetError,
    > {
        DeleteOriginalAssetUsecase::new().execute(
            input,
            &self.claim,
            &mut self.catalog,
            &self.references,
            &mut self.store,
            &mut self.search,
            &mut self.operations,
            &mut self.logger,
        )
    }

    fn assert_no_destructive_writes(&self) {
        assert_eq!(self.store.removals, 0);
        assert_eq!(self.catalog.removals, 0);
        assert_eq!(self.search.deletes.get(), 0);
        assert_eq!(self.operations.reservations, 0);
    }
}

#[test]
fn active_current_references_block_before_reservation_or_any_destructive_write() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(1, 0)));

    let error = fixture.execute(1).expect_err("current Document reference");

    assert_eq!(error, DeleteOriginalAssetError::AssetStillReferenced);
    fixture.assert_no_destructive_writes();
    assert!(!fixture.claim.held.get());
}

#[test]
fn stale_asset_version_blocks_before_reference_query_or_reservation() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));

    let error = fixture.execute(2).expect_err("stale expected version");

    assert_eq!(error, DeleteOriginalAssetError::VersionConflict);
    assert_eq!(fixture.references.reads.get(), 0);
    fixture.assert_no_destructive_writes();
}

#[test]
fn incomplete_reference_read_is_not_converted_to_zero_and_performs_no_writes() {
    let mut fixture = Fixture::new(Err(CurrentAssetReferenceReaderError::LimitExceeded));

    let error = fixture
        .execute(1)
        .expect_err("incomplete reference snapshot");

    assert_eq!(
        error,
        DeleteOriginalAssetError::ReferenceRead(CurrentAssetReferenceReaderError::LimitExceeded)
    );
    fixture.assert_no_destructive_writes();
}

#[test]
fn workspace_claim_conflict_blocks_before_reads_and_writes() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.claim.held.set(true);

    let error = fixture
        .execute(1)
        .expect_err("workspace mutation is active");

    assert_eq!(
        error,
        DeleteOriginalAssetError::Claim(WorkspaceMutationClaimError::Conflict)
    );
    assert_eq!(fixture.catalog.reads.get(), 0);
    fixture.assert_no_destructive_writes();
}

#[test]
fn success_reserves_before_effects_reads_back_absence_and_releases_the_claim() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    assert!(!fixture.execute(1).unwrap().replayed());
    assert_eq!(
        &*fixture.trace.borrow(),
        &["reserve", "object", "metadata", "search"]
    );
    assert_eq!(
        fixture.operations.values[0].state(),
        AssetOriginalDeletionState::Completed
    );
    assert!(fixture.store.object.is_none());
    assert!(fixture.store.internal_metadata.is_none());
    assert!(fixture.catalog.record.is_none());
    assert!(!fixture.search.present.get());
    assert!(!fixture.claim.held.get());
    assert!(fixture
        .operations
        .active_for_asset(&WorkspaceId::new("workspace-1").unwrap(), &asset_id())
        .unwrap()
        .is_none());
}

#[test]
fn completed_replay_has_no_additional_validation_or_writes_and_changed_facts_conflict() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.execute(1).unwrap();
    let effects = fixture.trace.borrow().clone();
    let reference_reads = fixture.references.reads.get();
    assert!(fixture.execute(1).unwrap().replayed());
    assert_eq!(fixture.references.reads.get(), reference_reads);
    assert_eq!(*fixture.trace.borrow(), effects);
    for changed in [
        input(2),
        DeleteOriginalAssetInput::new("workspace-1", &"b".repeat(64), 1, "delete-op-001").unwrap(),
    ] {
        assert_eq!(
            fixture.execute_input(changed),
            Err(DeleteOriginalAssetError::OperationRepository(
                AssetOriginalDeletionOperationRepositoryError::Conflict
            ))
        );
        assert_eq!(*fixture.trace.borrow(), effects);
    }
}

#[test]
fn canvas_reference_and_each_incomplete_query_error_are_no_write_guards() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 1)));
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::AssetStillReferenced)
    );
    fixture.assert_no_destructive_writes();
    for error in [
        CurrentAssetReferenceReaderError::ProjectionNotReady,
        CurrentAssetReferenceReaderError::Conflict,
        CurrentAssetReferenceReaderError::StorageUnavailable,
        CurrentAssetReferenceReaderError::CorruptedSource,
        CurrentAssetReferenceReaderError::UnsupportedSchema,
    ] {
        let mut fixture = Fixture::new(Err(error));
        assert_eq!(
            fixture.execute(1),
            Err(DeleteOriginalAssetError::ReferenceRead(error))
        );
        fixture.assert_no_destructive_writes();
    }
}

#[test]
fn missing_or_unreadable_metadata_and_failed_reservation_do_not_delete() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.catalog.record = None;
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::AssetNotFound)
    );
    fixture.assert_no_destructive_writes();
    fixture.catalog.read_error = Some(AssetMetadataCatalogError::StorageUnavailable);
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::Metadata(
            AssetMetadataCatalogError::StorageUnavailable
        ))
    );
    fixture.assert_no_destructive_writes();
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.operations.reserve_error = true;
    assert!(matches!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::OperationRepository(_))
    ));
    assert_eq!(&*fixture.trace.borrow(), &["reserve"]);
    assert!(fixture.store.object.is_some());
}

#[test]
fn effect_failures_keep_the_exact_checkpoint_and_retry_only_remaining_work() {
    for (checkpoint, expected_counts) in [
        (AssetOriginalDeletionCheckpoint::DeletingObject, (2, 1, 1)),
        (AssetOriginalDeletionCheckpoint::RemovingMetadata, (1, 2, 1)),
        (
            AssetOriginalDeletionCheckpoint::ReconcilingSearch,
            (1, 1, 2),
        ),
    ] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        match checkpoint {
            AssetOriginalDeletionCheckpoint::DeletingObject => {
                fixture.store.fail_remove_once = true
            }
            AssetOriginalDeletionCheckpoint::RemovingMetadata => {
                fixture.catalog.fail_remove_once = true
            }
            _ => fixture.search.fail_delete_once = true,
        }
        assert_eq!(
            fixture.execute(1),
            Err(DeleteOriginalAssetError::RecoveryRequired)
        );
        assert_eq!(
            fixture.operations.values[0].resume_checkpoint(),
            Some(checkpoint)
        );
        assert!(!fixture.claim.held.get());
        fixture.execute(1).unwrap();
        assert_eq!(
            (
                fixture.store.removals,
                fixture.catalog.removals,
                fixture.search.deletes.get()
            ),
            expected_counts
        );
        assert_eq!(
            fixture.operations.values[0].state(),
            AssetOriginalDeletionState::Completed
        );
    }
}

#[test]
fn search_and_object_readback_errors_never_complete_and_resume_verification_only() {
    for search_error in [true, false] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        if search_error {
            fixture.search.read_error = true;
        } else {
            fixture.store.read_error = Some(AssetStoreError::StorageUnavailable);
        }
        assert_eq!(
            fixture.execute(1),
            Err(DeleteOriginalAssetError::RecoveryRequired)
        );
        assert_eq!(
            fixture.operations.values[0].resume_checkpoint(),
            Some(AssetOriginalDeletionCheckpoint::Verifying)
        );
        let effects = fixture.trace.borrow().clone();
        fixture.search.read_error = false;
        fixture.store.read_error = None;
        fixture.execute(1).unwrap();
        assert_eq!(*fixture.trace.borrow(), effects);
    }
}

#[test]
fn newly_detected_reference_on_retry_keeps_the_reservation_and_performs_no_effects() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.catalog.fail_remove_once = true;
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::RecoveryRequired)
    );
    let effects = fixture.trace.borrow().clone();
    fixture.references.result = Ok(CurrentAssetReferenceCounts::new(0, 1));
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::RecoveryRequired)
    );
    assert_eq!(*fixture.trace.borrow(), effects);
    assert_eq!(
        fixture.operations.values[0].resume_checkpoint(),
        Some(AssetOriginalDeletionCheckpoint::RemovingMetadata)
    );
    fixture.references.result = Ok(CurrentAssetReferenceCounts::new(0, 0));
    fixture.execute(1).unwrap();
    assert_eq!(fixture.store.removals, 1);
}

#[test]
fn journal_failure_after_object_effect_is_recovery_required_even_if_write_committed() {
    for commit_then_fail in [false, true] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        fixture.operations.fail_replace_at = Some(AssetOriginalDeletionState::RemovingMetadata);
        fixture.operations.commit_then_fail = commit_then_fail;
        assert_eq!(
            fixture.execute(1),
            Err(DeleteOriginalAssetError::RecoveryRequired)
        );
        assert!(fixture.store.object.is_none());
        assert_eq!(fixture.catalog.removals, 0);
        fixture.execute(1).unwrap();
        assert_eq!(fixture.catalog.removals, 1);
        assert_eq!(fixture.store.removals, if commit_then_fail { 1 } else { 2 });
    }
}

#[test]
fn retry_before_object_delete_revalidates_the_catalog_version() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.operations.values.push(restored_operation(
        AssetOriginalDeletionState::DeletingObject,
    ));
    fixture.catalog.record = Some(
        AssetCatalogRecord::new(
            metadata(),
            2,
            AssetPreviewCapability::Image,
            AssetExtractionStatus::NotRequested,
        )
        .unwrap(),
    );
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::RecoveryRequired)
    );
    fixture.assert_no_destructive_writes();
    assert_eq!(
        fixture.operations.values[0].resume_checkpoint(),
        Some(AssetOriginalDeletionCheckpoint::DeletingObject)
    );
}

#[test]
fn interrupted_finalization_cannot_complete_without_current_absence_readback() {
    for object_present in [true, false] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        fixture.catalog.record = None;
        fixture.store.internal_metadata = None;
        if !object_present {
            fixture.store.object = None;
        }
        fixture.search.present.set(!object_present);
        fixture
            .operations
            .values
            .push(restored_operation(AssetOriginalDeletionState::Finalizing));
        assert_eq!(
            fixture.execute(1),
            Err(DeleteOriginalAssetError::RecoveryRequired)
        );
        assert_eq!(
            fixture.operations.values[0].resume_checkpoint(),
            Some(AssetOriginalDeletionCheckpoint::Finalizing)
        );
        fixture.assert_no_destructive_writes();
    }
}

#[test]
fn successful_effect_responses_do_not_override_positive_absence_readback() {
    for retained in 0..4 {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        match retained {
            0 => fixture.store.retain_object = true,
            1 => fixture.store.retain_metadata = true,
            2 => fixture.catalog.retain_record = true,
            _ => fixture.search.retain_projection = true,
        }
        assert_eq!(
            fixture.execute(1),
            Err(DeleteOriginalAssetError::RecoveryRequired)
        );
        assert_eq!(
            fixture.operations.values[0].resume_checkpoint(),
            Some(AssetOriginalDeletionCheckpoint::Verifying)
        );
        assert!(!fixture.operations.values[0].state().is_terminal());
    }
}

#[test]
fn every_ambiguous_journal_boundary_reloads_durable_state_and_retries_without_new_reservation() {
    for next_state in [
        AssetOriginalDeletionState::DeletingObject,
        AssetOriginalDeletionState::RemovingMetadata,
        AssetOriginalDeletionState::ReconcilingSearch,
        AssetOriginalDeletionState::Verifying,
        AssetOriginalDeletionState::Finalizing,
        AssetOriginalDeletionState::Completed,
    ] {
        for commit_then_fail in [false, true] {
            let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
            fixture.operations.fail_replace_at = Some(next_state);
            fixture.operations.commit_then_fail = commit_then_fail;
            assert_eq!(
                fixture.execute(1),
                Err(DeleteOriginalAssetError::RecoveryRequired)
            );
            fixture.execute(1).unwrap();
            assert_eq!(
                fixture.operations.values[0].state(),
                AssetOriginalDeletionState::Completed
            );
            assert_eq!(fixture.operations.reservations, 1);
            assert_eq!(
                fixture.store.removals,
                if !commit_then_fail && next_state == AssetOriginalDeletionState::RemovingMetadata {
                    2
                } else {
                    1
                }
            );
            assert_eq!(
                fixture.catalog.removals,
                if !commit_then_fail && next_state == AssetOriginalDeletionState::ReconcilingSearch
                {
                    2
                } else {
                    1
                }
            );
            assert_eq!(
                fixture.search.deletes.get(),
                if !commit_then_fail && next_state == AssetOriginalDeletionState::Verifying {
                    2
                } else {
                    1
                }
            );
        }
    }
}

#[test]
fn other_active_operation_blocks_the_asset_before_catalog_reads_or_effects() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.operations.values.push(
        AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("another-operation").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(),
            asset_id(),
            1,
            AssetOriginalDeletionState::Reserving,
            None,
        )
        .unwrap(),
    );
    assert_eq!(
        fixture.execute(1),
        Err(DeleteOriginalAssetError::OperationRepository(
            AssetOriginalDeletionOperationRepositoryError::AssetReserved
        ))
    );
    assert_eq!(fixture.catalog.reads.get(), 0);
    fixture.assert_no_destructive_writes();
}

fn restored_operation(state: AssetOriginalDeletionState) -> AssetOriginalDeletionOperation {
    AssetOriginalDeletionOperation::restore(
        AssetOriginalDeletionOperationId::new("delete-op-001").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        asset_id(),
        1,
        state,
        None,
    )
    .unwrap()
}

fn input(expected_version: u32) -> DeleteOriginalAssetInput {
    DeleteOriginalAssetInput::new(
        "workspace-1",
        &"a".repeat(64),
        expected_version,
        "delete-op-001",
    )
    .expect("input")
}

fn asset_id() -> AssetId {
    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
}

fn metadata() -> AssetMetadata {
    AssetMetadata::new(
        asset_id(),
        AssetFileName::new("diagram.png").unwrap(),
        AssetMediaType::new("image/png").unwrap(),
        3,
    )
    .unwrap()
}

fn record(metadata: AssetMetadata) -> AssetCatalogRecord {
    AssetCatalogRecord::new(
        metadata,
        1,
        AssetPreviewCapability::Image,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap()
}

use cabinet_usecases::recover_original_asset_deletions::{
    RecoverOriginalAssetDeletionsError as RecoveryError,
    RecoverOriginalAssetDeletionsInput as RecoveryInput,
    RecoverOriginalAssetDeletionsOutput as RecoveryOutput,
    RecoverOriginalAssetDeletionsUsecase,
};

fn recover(fixture: &mut Fixture, limit: usize) -> Result<RecoveryOutput, RecoveryError> {
    RecoverOriginalAssetDeletionsUsecase::new().execute(
        RecoveryInput::new("workspace-1", limit).unwrap(), &fixture.claim,
        &mut fixture.catalog, &fixture.references, &mut fixture.store,
        &mut fixture.search, &mut fixture.operations, &mut fixture.logger,
    )
}

#[test]
fn workspace_recovery_resumes_under_one_claim_and_repeat_is_empty() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.operations.values.push(restored_operation(AssetOriginalDeletionState::Reserving));
    let result = recover(&mut fixture, 100).unwrap();
    assert_eq!(result.completed(), 1);
    assert_eq!(result.deferred(), 0);
    assert!(result.all_operations_completed());
    assert!(!fixture.claim.held.get());
    assert_eq!(fixture.operations.reservations, 0);
    let effects = fixture.trace.borrow().clone();
    let repeated = recover(&mut fixture, 100).unwrap();
    assert_eq!(repeated.completed(), 0);
    assert!(repeated.all_operations_completed());
    assert_eq!(*fixture.trace.borrow(), effects);
}

#[test]
fn workspace_recovery_busy_is_not_zero_work_success() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.claim.held.set(true);
    assert_eq!(recover(&mut fixture, 100), Err(RecoveryError::Claim(WorkspaceMutationClaimError::Conflict)));
    fixture.assert_no_destructive_writes();
    assert_eq!(fixture.catalog.reads.get(), 0);
}

#[test]
fn workspace_recovery_incomplete_list_errors_preserve_originals() {
    for error in [
        AssetOriginalDeletionOperationRepositoryError::CorruptedRecord,
        AssetOriginalDeletionOperationRepositoryError::StorageUnavailable,
        AssetOriginalDeletionOperationRepositoryError::LimitExceeded,
        AssetOriginalDeletionOperationRepositoryError::UnsupportedSchema,
    ] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        fixture.operations.list_error = Some(error);
        assert_eq!(recover(&mut fixture, 100), Err(RecoveryError::Repository(error)));
        fixture.assert_no_destructive_writes();
        assert!(!fixture.claim.held.get());
    }
}

#[test]
fn workspace_recovery_reloads_entire_list_before_first_destructive_effect() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    fixture.operations.values.push(restored_operation(AssetOriginalDeletionState::Reserving));
    fixture.operations.values.push(AssetOriginalDeletionOperation::restore(
        AssetOriginalDeletionOperationId::new("second-recovery").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(&"b".repeat(64)).unwrap(), 1,
        AssetOriginalDeletionState::Reserving, None,
    ).unwrap());
    fixture.operations.missing_reload = Some("second-recovery");
    assert_eq!(recover(&mut fixture, 100), Err(RecoveryError::Repository(
        AssetOriginalDeletionOperationRepositoryError::CorruptedRecord)));
    fixture.assert_no_destructive_writes();
    assert_eq!(fixture.operations.replacements, 0);
}

#[test]
fn workspace_recovery_duplicate_reservations_and_limit_are_not_partial_success() {
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    let operation = restored_operation(AssetOriginalDeletionState::Reserving);
    fixture.operations.values.extend([operation.clone(), operation]);
    assert_eq!(recover(&mut fixture, 1), Err(RecoveryError::Repository(
        AssetOriginalDeletionOperationRepositoryError::LimitExceeded)));
    assert_eq!(recover(&mut fixture, 100), Err(RecoveryError::Repository(
        AssetOriginalDeletionOperationRepositoryError::CorruptedRecord)));
    fixture.assert_no_destructive_writes();
}

#[test]
fn workspace_recovery_new_references_unknown_counts_and_version_drift_defer() {
    for references in [
        Ok(CurrentAssetReferenceCounts::new(1, 0)),
        Ok(CurrentAssetReferenceCounts::new(0, 1)),
        Err(CurrentAssetReferenceReaderError::StorageUnavailable),
    ] {
        let mut fixture = Fixture::new(references);
        fixture.operations.values.push(restored_operation(AssetOriginalDeletionState::Reserving));
        let result = recover(&mut fixture, 100).unwrap();
        assert_eq!(result.completed(), 0);
        assert_eq!(result.deferred(), 1);
        assert!(!result.all_operations_completed());
        fixture.assert_no_destructive_writes();
    }
    let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
    let metadata = fixture.catalog.record.take().unwrap().metadata().clone();
    fixture.catalog.record = Some(AssetCatalogRecord::new(metadata, 2,
        AssetPreviewCapability::Image, AssetExtractionStatus::NotRequested).unwrap());
    fixture.operations.values.push(restored_operation(AssetOriginalDeletionState::Reserving));
    let result = recover(&mut fixture, 100).unwrap();
    assert_eq!(result.deferred(), 1);
    assert!(!result.all_operations_completed());
    fixture.assert_no_destructive_writes();
}

#[test]
fn workspace_recovery_rejects_zero_limit_before_ports() {
    assert_eq!(RecoveryInput::new("workspace-1", 0).unwrap_err(), RecoveryError::InvalidInput);
}

#[test]
fn workspace_recovery_reloaded_version_or_checkpoint_drift_is_no_write() {
    for (version, state) in [(2, AssetOriginalDeletionState::Reserving),
        (1, AssetOriginalDeletionState::DeletingObject)] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        fixture.operations.values.push(restored_operation(AssetOriginalDeletionState::Reserving));
        fixture.operations.reload_override = Some(AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("delete-op-001").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), asset_id(), version, state, None,
        ).unwrap());
        assert_eq!(recover(&mut fixture, 100), Err(RecoveryError::Repository(
            AssetOriginalDeletionOperationRepositoryError::Conflict)));
        fixture.assert_no_destructive_writes();
        assert_eq!(fixture.operations.replacements, 0);
    }
}

#[test]
fn workspace_recovery_foreign_workspace_or_duplicate_asset_is_no_write() {
    for workspace in ["workspace-1", "foreign-workspace"] {
        let mut fixture = Fixture::new(Ok(CurrentAssetReferenceCounts::new(0, 0)));
        fixture.operations.values.push(restored_operation(AssetOriginalDeletionState::Reserving));
        fixture.operations.values.push(AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("different-operation").unwrap(),
            WorkspaceId::new(workspace).unwrap(), asset_id(), 1,
            AssetOriginalDeletionState::Reserving, None,
        ).unwrap());
        assert_eq!(recover(&mut fixture, 100), Err(RecoveryError::Repository(
            AssetOriginalDeletionOperationRepositoryError::CorruptedRecord)));
        fixture.assert_no_destructive_writes();
    }
}
