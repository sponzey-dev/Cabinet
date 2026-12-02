use cabinet_domain::asset_search_projection_work::{
    AssetSearchProjectionWork, AssetSearchProjectionWorkState,
};

/// Durable queue boundary for asset search work; document/version work uses a different contract.
pub trait AssetSearchProjectionWorkRepository {
    fn enqueue(
        &mut self,
        work: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError>;

    fn get(
        &self,
        identity: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError>;

    fn replace(
        &mut self,
        work: AssetSearchProjectionWork,
        expected_state: AssetSearchProjectionWorkState,
    ) -> Result<(), AssetSearchProjectionWorkRepositoryError>;

    fn list_resumable(
        &self,
        limit: usize,
    ) -> Result<Vec<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionEnqueueOutcome {
    Enqueued,
    AlreadyExists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionWorkRepositoryError {
    InvalidLimit,
    NotFound,
    Conflict,
    StorageUnavailable,
    CorruptedRecord,
    UnsupportedSchema,
}

impl AssetSearchProjectionWorkRepositoryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "asset_search_projection_work.invalid_limit",
            Self::NotFound => "asset_search_projection_work.not_found",
            Self::Conflict => "asset_search_projection_work.conflict",
            Self::StorageUnavailable => "asset_search_projection_work.storage_unavailable",
            Self::CorruptedRecord => "asset_search_projection_work.corrupted",
            Self::UnsupportedSchema => "asset_search_projection_work.unsupported_schema",
        }
    }
}
