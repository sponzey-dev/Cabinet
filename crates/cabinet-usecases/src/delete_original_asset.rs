//! Coordinates guarded original deletion under a workspace mutation claim and durable reservation.
//! Success requires object, internal/catalog metadata and exact Search identity absence readback.

use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionCheckpoint, AssetOriginalDeletionEvent as Event,
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationError,
    AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{AssetMetadataCatalog, AssetMetadataCatalogError};
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository, AssetOriginalDeletionOperationRepositoryError,
    AssetOriginalDeletionReservationOutcome,
};
use cabinet_ports::asset_search_index::{
    AssetSearchError, AssetSearchProjectionPresenceReader, AssetSearchProjectionWriter,
};
use cabinet_ports::asset_store::{AssetOriginalDeletionStore, AssetStoreError};
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Exact target/version and stable identity; retries must retain all immutable facts.
pub struct DeleteOriginalAssetInput {
    workspace_id: WorkspaceId,
    asset_id: AssetId,
    expected_asset_version: u32,
    operation_id: AssetOriginalDeletionOperationId,
}

impl DeleteOriginalAssetInput {
    /// Boundary composition can retain admission before opening effect/readback adapters.
    pub fn workspace_id(&self) -> &WorkspaceId { &self.workspace_id }

    /// Rejects malformed identities and zero versions before any port is invoked.
    pub fn new(
        workspace: &str,
        asset: &str,
        expected_asset_version: u32,
        operation_id: &str,
    ) -> Result<Self, DeleteOriginalAssetError> {
        if expected_asset_version == 0 {
            return Err(DeleteOriginalAssetError::InvalidInput);
        }
        Ok(Self {
            workspace_id: WorkspaceId::new(workspace)
                .map_err(|_| DeleteOriginalAssetError::InvalidInput)?,
            asset_id: AssetId::from_sha256_hex(asset)
                .map_err(|_| DeleteOriginalAssetError::InvalidInput)?,
            expected_asset_version,
            operation_id: AssetOriginalDeletionOperationId::new(operation_id)
                .map_err(|_| DeleteOriginalAssetError::InvalidInput)?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// An operation receipt, not permission to delete a later re-import of the same content.
pub struct DeleteOriginalAssetOutput {
    replayed: bool,
}

impl DeleteOriginalAssetOutput {
    pub const fn replayed(self) -> bool {
        self.replayed
    }
}

pub trait AssetOriginalDeletionProductLogger {
    /// Product events contain stable names only; IDs, paths, filenames and bytes are excluded.
    fn write_product(&mut self, event: &'static str);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteOriginalAssetError {
    InvalidInput,
    AssetNotFound,
    VersionConflict,
    AssetStillReferenced,
    Claim(WorkspaceMutationClaimError),
    Metadata(AssetMetadataCatalogError),
    ReferenceRead(CurrentAssetReferenceReaderError),
    AssetStore(AssetStoreError),
    Search(AssetSearchError),
    OperationRepository(AssetOriginalDeletionOperationRepositoryError),
    InvalidOperation(AssetOriginalDeletionOperationError),
    RecoveryRequired,
}

impl DeleteOriginalAssetError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "asset_original_delete.invalid_input",
            Self::AssetNotFound => "asset_original_delete.asset_not_found",
            Self::VersionConflict => "asset_original_delete.version_conflict",
            Self::AssetStillReferenced => "asset_original_delete.still_referenced",
            Self::Claim(error) => error.code(),
            Self::Metadata(error) => error.code(),
            Self::ReferenceRead(error) => error.code(),
            Self::AssetStore(error) => error.code(),
            Self::Search(error) => error.code(),
            Self::OperationRepository(error) => error.code(),
            Self::InvalidOperation(error) => error.code(),
            Self::RecoveryRequired => "asset_original_delete.recovery_required",
        }
    }
}

pub struct DeleteOriginalAssetUsecase;

impl DeleteOriginalAssetUsecase {
    pub const fn new() -> Self {
        Self
    }

    #[allow(clippy::too_many_arguments)]
    /// Holds the workspace claim through validation, durable reservation, effects and readback.
    /// Initial guard errors perform no canonical writes; uncertain reserved work stays retryable.
    pub fn execute<C, M, R, S, O, L>(
        &self,
        input: DeleteOriginalAssetInput,
        claims: &C,
        metadata: &mut M,
        references: &R,
        store: &mut S,
        search: &mut (impl AssetSearchProjectionWriter + AssetSearchProjectionPresenceReader),
        operations: &mut O,
        logger: &mut L,
    ) -> Result<DeleteOriginalAssetOutput, DeleteOriginalAssetError>
    where
        C: WorkspaceMutationClaimPort,
        M: AssetMetadataCatalog,
        R: CurrentAssetReferenceReader,
        S: AssetOriginalDeletionStore,
        O: AssetOriginalDeletionOperationRepository,
        L: AssetOriginalDeletionProductLogger,
    {
        let _claim: Box<dyn WorkspaceMutationClaimLease + '_> = claims
            .acquire(&input.workspace_id)
            .map_err(DeleteOriginalAssetError::Claim)?;

        let mut operation = match operations
            .get(&input.workspace_id, &input.operation_id)
            .map_err(DeleteOriginalAssetError::OperationRepository)?
        {
            Some(operation) => {
                validate_replay(&input, &operation)?;
                if operation.state() == AssetOriginalDeletionState::Completed {
                    return Ok(DeleteOriginalAssetOutput { replayed: true });
                }
                if let Some(error) = terminal_error(operation.state()) {
                    return Err(error);
                }
                resume_existing(operation, metadata, references, operations, logger).map_err(
                    |error| match error {
                        DeleteOriginalAssetError::OperationRepository(_) => {
                            DeleteOriginalAssetError::RecoveryRequired
                        }
                        error => error,
                    },
                )?
            }
            None => {
                if operations
                    .active_for_asset(&input.workspace_id, &input.asset_id)
                    .map_err(DeleteOriginalAssetError::OperationRepository)?
                    .is_some()
                {
                    return Err(DeleteOriginalAssetError::OperationRepository(
                        AssetOriginalDeletionOperationRepositoryError::AssetReserved,
                    ));
                }
                begin_new(input.clone(), metadata, references, operations, logger)?
            }
        };

        if let Err(error) =
            execute_reserved_deletion(&mut operation, metadata, store, search, operations, logger)
        {
            return Err(match error {
                DeleteOriginalAssetError::OperationRepository(_) => {
                    mark_recovery_required(&mut operation, operations, logger)
                }
                error => error,
            });
        }
        Ok(DeleteOriginalAssetOutput { replayed: false })
    }
}

fn begin_new<M, R, O, L>(
    input: DeleteOriginalAssetInput,
    metadata: &M,
    references: &R,
    operations: &mut O,
    logger: &mut L,
) -> Result<AssetOriginalDeletionOperation, DeleteOriginalAssetError>
where
    M: AssetMetadataCatalog,
    R: CurrentAssetReferenceReader,
    O: AssetOriginalDeletionOperationRepository,
    L: AssetOriginalDeletionProductLogger,
{
    let mut operation = AssetOriginalDeletionOperation::new(
        input.operation_id,
        input.workspace_id,
        input.asset_id,
        input.expected_asset_version,
    )
    .map_err(DeleteOriginalAssetError::InvalidOperation)?;
    let started = operation
        .apply(Event::Begin)
        .map_err(DeleteOriginalAssetError::InvalidOperation)?;
    log_transition(started.product_log_event, logger);

    let current = metadata
        .get(operation.workspace_id(), operation.asset_id())
        .map_err(DeleteOriginalAssetError::Metadata)?
        .ok_or(DeleteOriginalAssetError::AssetNotFound)?;
    if current.version() != operation.expected_asset_version() {
        let conflict = operation
            .apply(Event::PreconditionConflict)
            .map_err(DeleteOriginalAssetError::InvalidOperation)?;
        log_transition(conflict.product_log_event, logger);
        return Err(DeleteOriginalAssetError::VersionConflict);
    }

    let counts = match references
        .read_current_reference_counts(operation.workspace_id(), operation.asset_id())
    {
        Ok(counts) => counts,
        Err(error) => {
            let failed = operation
                .apply(Event::ValidationFailed)
                .map_err(DeleteOriginalAssetError::InvalidOperation)?;
            log_transition(failed.product_log_event, logger);
            return Err(DeleteOriginalAssetError::ReferenceRead(error));
        }
    };
    if !counts.allows_original_deletion() {
        let blocked = operation
            .apply(Event::ReferencesFound)
            .map_err(DeleteOriginalAssetError::InvalidOperation)?;
        log_transition(blocked.product_log_event, logger);
        return Err(DeleteOriginalAssetError::AssetStillReferenced);
    }

    operation
        .apply(Event::ReferencesClear)
        .map_err(DeleteOriginalAssetError::InvalidOperation)?;
    match operations
        .reserve(operation.clone())
        .map_err(DeleteOriginalAssetError::OperationRepository)?
    {
        AssetOriginalDeletionReservationOutcome::Reserved => Ok(operation),
        AssetOriginalDeletionReservationOutcome::AlreadyReserved => {
            Err(DeleteOriginalAssetError::OperationRepository(
                AssetOriginalDeletionOperationRepositoryError::Conflict,
            ))
        }
    }
}

fn resume_existing<M, R, O, L>(
    mut operation: AssetOriginalDeletionOperation,
    metadata: &M,
    references: &R,
    operations: &mut O,
    logger: &mut L,
) -> Result<AssetOriginalDeletionOperation, DeleteOriginalAssetError>
where
    M: AssetMetadataCatalog,
    R: CurrentAssetReferenceReader,
    O: AssetOriginalDeletionOperationRepository,
    L: AssetOriginalDeletionProductLogger,
{
    let mut state = operation.state();
    if state != AssetOriginalDeletionState::RecoveryRequired
        && state != AssetOriginalDeletionState::Resuming
    {
        let interrupted = apply_and_replace(
            &mut operation,
            Event::SideEffectUncertain,
            operations,
            logger,
        )?;
        state = interrupted.next_state;
    }
    if state == AssetOriginalDeletionState::RecoveryRequired {
        apply_and_replace(&mut operation, Event::RetryRequested, operations, logger)?;
    }

    // A crash can release the process claim. Recheck the surviving catalog under the new
    // claim so a changed or re-published asset cannot be deleted by an old operation.
    let checkpoint = operation.resume_checkpoint();
    let catalog_matches_checkpoint =
        match metadata.get(operation.workspace_id(), operation.asset_id()) {
            Ok(Some(record)) => {
                record.version() == operation.expected_asset_version()
                    && matches!(
                        checkpoint,
                        Some(
                            AssetOriginalDeletionCheckpoint::Reserving
                                | AssetOriginalDeletionCheckpoint::DeletingObject
                                | AssetOriginalDeletionCheckpoint::RemovingMetadata
                        )
                    )
            }
            Ok(None) => matches!(
                checkpoint,
                Some(
                    AssetOriginalDeletionCheckpoint::RemovingMetadata
                        | AssetOriginalDeletionCheckpoint::ReconcilingSearch
                        | AssetOriginalDeletionCheckpoint::Verifying
                        | AssetOriginalDeletionCheckpoint::Finalizing
                )
            ),
            Err(_) => false,
        };
    if !catalog_matches_checkpoint {
        apply_and_replace(
            &mut operation,
            Event::ResumeValidationFailed,
            operations,
            logger,
        )?;
        return Err(DeleteOriginalAssetError::RecoveryRequired);
    }

    let counts = match references
        .read_current_reference_counts(operation.workspace_id(), operation.asset_id())
    {
        Ok(counts) => counts,
        Err(_) => {
            apply_and_replace(
                &mut operation,
                Event::ResumeValidationFailed,
                operations,
                logger,
            )?;
            return Err(DeleteOriginalAssetError::RecoveryRequired);
        }
    };
    if !counts.allows_original_deletion() {
        apply_and_replace(
            &mut operation,
            Event::ResumeReferencesFound,
            operations,
            logger,
        )?;
        return Err(DeleteOriginalAssetError::RecoveryRequired);
    }

    let resume_event = match operation.resume_checkpoint() {
        Some(AssetOriginalDeletionCheckpoint::Reserving) => Event::ResumeAtReservation,
        Some(AssetOriginalDeletionCheckpoint::DeletingObject) => Event::ResumeAtObjectDeletion,
        Some(AssetOriginalDeletionCheckpoint::RemovingMetadata) => Event::ResumeAtMetadataRemoval,
        Some(AssetOriginalDeletionCheckpoint::ReconcilingSearch) => {
            Event::ResumeAtSearchReconciliation
        }
        Some(AssetOriginalDeletionCheckpoint::Verifying) => Event::ResumeAtReadback,
        Some(AssetOriginalDeletionCheckpoint::Finalizing) => Event::ResumeAtFinalization,
        None => return Err(DeleteOriginalAssetError::RecoveryRequired),
    };
    apply_and_replace(&mut operation, resume_event, operations, logger)?;
    Ok(operation)
}

fn execute_reserved_deletion<M, S, O, L, P>(
    operation: &mut AssetOriginalDeletionOperation,
    metadata: &mut M,
    store: &mut S,
    search: &mut P,
    operations: &mut O,
    logger: &mut L,
) -> Result<(), DeleteOriginalAssetError>
where
    M: AssetMetadataCatalog,
    S: AssetOriginalDeletionStore,
    O: AssetOriginalDeletionOperationRepository,
    L: AssetOriginalDeletionProductLogger,
    P: AssetSearchProjectionWriter + AssetSearchProjectionPresenceReader,
{
    loop {
        match operation.state() {
            AssetOriginalDeletionState::Reserving => {
                apply_and_replace(operation, Event::ReservationPersisted, operations, logger)?;
            }
            AssetOriginalDeletionState::DeletingObject => {
                if store
                    .remove_asset(operation.workspace_id(), operation.asset_id())
                    .is_err()
                {
                    return Err(mark_recovery_required(operation, operations, logger));
                }
                apply_and_replace(operation, Event::ObjectDeleted, operations, logger)?;
            }
            AssetOriginalDeletionState::RemovingMetadata => {
                if metadata
                    .remove(operation.workspace_id(), operation.asset_id())
                    .is_err()
                {
                    return Err(mark_recovery_required(operation, operations, logger));
                }
                apply_and_replace(operation, Event::MetadataRemoved, operations, logger)?;
            }
            AssetOriginalDeletionState::ReconcilingSearch => {
                if search
                    .delete_asset_projection(operation.workspace_id(), operation.asset_id())
                    .is_err()
                {
                    return Err(mark_recovery_required(operation, operations, logger));
                }
                apply_and_replace(
                    operation,
                    Event::SearchTombstoneEnqueued,
                    operations,
                    logger,
                )?;
            }
            AssetOriginalDeletionState::Verifying => {
                if verify_deleted_state(operation, metadata, store, search).is_err() {
                    return Err(mark_recovery_required(operation, operations, logger));
                }
                apply_and_replace(operation, Event::ReadbackMatched, operations, logger)?;
            }
            AssetOriginalDeletionState::Finalizing => {
                if verify_deleted_state(operation, metadata, store, search).is_err() {
                    return Err(mark_recovery_required(operation, operations, logger));
                }
                apply_and_replace(operation, Event::ReservationCleared, operations, logger)?;
                return Ok(());
            }
            AssetOriginalDeletionState::Completed => return Ok(()),
            _ => return Err(DeleteOriginalAssetError::RecoveryRequired),
        }
    }
}

fn verify_deleted_state<M, S, P>(
    operation: &AssetOriginalDeletionOperation,
    metadata: &M,
    store: &S,
    search: &P,
) -> Result<(), DeleteOriginalAssetError>
where
    M: AssetMetadataCatalog,
    S: AssetOriginalDeletionStore,
    P: AssetSearchProjectionPresenceReader,
{
    if store
        .contains_object(operation.workspace_id(), operation.asset_id())
        .map_err(DeleteOriginalAssetError::AssetStore)?
    {
        return Err(DeleteOriginalAssetError::RecoveryRequired);
    }
    if store
        .contains_metadata(operation.workspace_id(), operation.asset_id())
        .map_err(DeleteOriginalAssetError::AssetStore)?
    {
        return Err(DeleteOriginalAssetError::RecoveryRequired);
    }
    if metadata
        .get(operation.workspace_id(), operation.asset_id())
        .map_err(DeleteOriginalAssetError::Metadata)?
        .is_some()
    {
        return Err(DeleteOriginalAssetError::RecoveryRequired);
    }
    if search
        .contains_asset_projection(operation.workspace_id(), operation.asset_id())
        .map_err(DeleteOriginalAssetError::Search)?
    {
        return Err(DeleteOriginalAssetError::RecoveryRequired);
    }
    Ok(())
}

fn mark_recovery_required<O, L>(
    operation: &mut AssetOriginalDeletionOperation,
    operations: &mut O,
    logger: &mut L,
) -> DeleteOriginalAssetError
where
    O: AssetOriginalDeletionOperationRepository,
    L: AssetOriginalDeletionProductLogger,
{
    if apply_and_replace(operation, Event::SideEffectUncertain, operations, logger).is_err() {
        // The durable write may have committed despite its error. Do not infer a newer
        // checkpoint from memory; the next attempt must load the authoritative record.
        logger.write_product("asset.original_delete.recovery_required");
    }
    DeleteOriginalAssetError::RecoveryRequired
}

fn apply_and_replace<O, L>(
    operation: &mut AssetOriginalDeletionOperation,
    event: Event,
    operations: &mut O,
    logger: &mut L,
) -> Result<
    cabinet_domain::asset_original_deletion_operation::AssetOriginalDeletionTransition,
    DeleteOriginalAssetError,
>
where
    O: AssetOriginalDeletionOperationRepository,
    L: AssetOriginalDeletionProductLogger,
{
    let expected_state = operation.state();
    let mut replacement = operation.clone();
    let transition = replacement
        .apply(event)
        .map_err(DeleteOriginalAssetError::InvalidOperation)?;
    operations
        .replace(
            operation.workspace_id(),
            operation.operation_id(),
            replacement.clone(),
            expected_state,
        )
        .map_err(DeleteOriginalAssetError::OperationRepository)?;
    *operation = replacement;
    log_transition(transition.product_log_event, logger);
    Ok(transition)
}

fn validate_replay(
    input: &DeleteOriginalAssetInput,
    operation: &AssetOriginalDeletionOperation,
) -> Result<(), DeleteOriginalAssetError> {
    if operation.workspace_id() != &input.workspace_id
        || operation.asset_id() != &input.asset_id
        || operation.expected_asset_version() != input.expected_asset_version
    {
        return Err(DeleteOriginalAssetError::OperationRepository(
            AssetOriginalDeletionOperationRepositoryError::Conflict,
        ));
    }
    Ok(())
}

fn terminal_error(state: AssetOriginalDeletionState) -> Option<DeleteOriginalAssetError> {
    match state {
        AssetOriginalDeletionState::BlockedReferenced => {
            Some(DeleteOriginalAssetError::AssetStillReferenced)
        }
        AssetOriginalDeletionState::Conflict => Some(DeleteOriginalAssetError::VersionConflict),
        AssetOriginalDeletionState::Failed => Some(DeleteOriginalAssetError::RecoveryRequired),
        _ => None,
    }
}

fn log_transition<L: AssetOriginalDeletionProductLogger>(
    event: Option<&'static str>,
    logger: &mut L,
) {
    if let Some(event) = event {
        logger.write_product(event);
    }
}
