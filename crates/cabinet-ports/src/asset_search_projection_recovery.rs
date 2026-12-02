use cabinet_domain::asset_search_projection_work::AssetSearchProjectionRecovery;

/// Separate durable intent store used only after the primary asset projection queue rejects work.
pub trait AssetSearchProjectionRecoveryRepository {
    fn record(
        &mut self,
        recovery: AssetSearchProjectionRecovery,
    ) -> Result<AssetSearchProjectionRecoveryRecordOutcome, AssetSearchProjectionRecoveryError>;

    fn list_pending(
        &self,
        limit: usize,
    ) -> Result<Vec<AssetSearchProjectionRecovery>, AssetSearchProjectionRecoveryError>;

    fn complete(
        &mut self,
        recovery: AssetSearchProjectionRecovery,
    ) -> Result<(), AssetSearchProjectionRecoveryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionRecoveryRecordOutcome {
    Recorded,
    AlreadyPresent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionRecoveryError {
    InvalidLimit,
    NotFound,
    Conflict,
    StorageUnavailable,
    CorruptedRecord,
    UnsupportedSchema,
}

impl AssetSearchProjectionRecoveryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "asset_search_projection_recovery.invalid_limit",
            Self::NotFound => "asset_search_projection_recovery.not_found",
            Self::Conflict => "asset_search_projection_recovery.conflict",
            Self::StorageUnavailable => "asset_search_projection_recovery.storage_unavailable",
            Self::CorruptedRecord => "asset_search_projection_recovery.corrupted",
            Self::UnsupportedSchema => "asset_search_projection_recovery.unsupported_schema",
        }
    }
}
