use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
};
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionReservationOutcome {
    Reserved,
    AlreadyReserved,
}

/// Durable journal and per-workspace/asset reservation boundary for original deletion.
pub trait AssetOriginalDeletionOperationRepository {
    /// Atomically persists a `Reserving` operation and claims its asset.
    ///
    /// Repeating an identical operation ID and target returns `AlreadyReserved`; reusing an ID
    /// for different immutable facts returns `Conflict`. A different active operation for the
    /// same workspace/asset returns `AssetReserved`.
    fn reserve(
        &mut self,
        operation: AssetOriginalDeletionOperation,
    ) -> Result<
        AssetOriginalDeletionReservationOutcome,
        AssetOriginalDeletionOperationRepositoryError,
    >;

    fn get(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &AssetOriginalDeletionOperationId,
    ) -> Result<Option<AssetOriginalDeletionOperation>, AssetOriginalDeletionOperationRepositoryError>;

    /// Returns any nonterminal reservation for this asset; incomplete/corrupt reads are errors.
    fn active_for_asset(
        &self,
        workspace_id: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<Option<AssetOriginalDeletionOperation>, AssetOriginalDeletionOperationRepositoryError>;

    /// Compare-and-replace guards the expected state and all immutable operation facts.
    /// Writing `Completed` atomically resolves the reservation; active queries must then omit it.
    /// An I/O error can be ambiguous: callers must reload the durable record before retrying,
    /// never infer the advanced checkpoint from their in-memory attempted replacement.
    fn replace(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &AssetOriginalDeletionOperationId,
        operation: AssetOriginalDeletionOperation,
        expected_state: cabinet_domain::asset_original_deletion_operation::AssetOriginalDeletionState,
    ) -> Result<(), AssetOriginalDeletionOperationRepositoryError>;

    /// Lists every active operation or returns `LimitExceeded`; partial recovery lists are unsafe.
    fn list_active(
        &self,
        workspace_id: &WorkspaceId,
        limit: usize,
    ) -> Result<Vec<AssetOriginalDeletionOperation>, AssetOriginalDeletionOperationRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionOperationRepositoryError {
    InvalidLimit,
    LimitExceeded,
    NotFound,
    Conflict,
    AssetReserved,
    StorageUnavailable,
    CorruptedRecord,
    UnsupportedSchema,
}

impl AssetOriginalDeletionOperationRepositoryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "asset_original_deletion_repository.invalid_limit",
            Self::LimitExceeded => "asset_original_deletion_repository.limit_exceeded",
            Self::NotFound => "asset_original_deletion_repository.not_found",
            Self::Conflict => "asset_original_deletion_repository.conflict",
            Self::AssetReserved => "asset_original_deletion_repository.asset_reserved",
            Self::StorageUnavailable => "asset_original_deletion_repository.storage_unavailable",
            Self::CorruptedRecord => "asset_original_deletion_repository.corrupted",
            Self::UnsupportedSchema => "asset_original_deletion_repository.unsupported_schema",
        }
    }
}
