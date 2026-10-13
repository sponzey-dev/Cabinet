use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog,
    asset_search_projection_work::AssetSearchProjectionWorkRepository,
};
use cabinet_usecases::asset_search_projection_worker::{
    AssetSearchProjectionWorkerError, AssetSearchProjectionWorkerOutput,
    AssetSearchProjectionWorkerPolicy, RunAssetSearchProjectionWorkerUsecase,
};

use crate::fts5_search_index::Fts5SearchIndex;

/// Composes durable asset-search work with the selected local FTS5 adapter.
/// Low-level composition only: this helper does not acquire mutation authority.
/// The caller must retain complete scoped authority across the whole batch, or use
/// the guarded usecase for per-target admission as the selected desktop runtime does.
pub fn run_fts5_asset_projection_worker<R, M>(
    policy: AssetSearchProjectionWorkerPolicy,
    repository: &mut R,
    metadata: &M,
    index: &mut Fts5SearchIndex,
) -> Result<AssetSearchProjectionWorkerOutput, AssetSearchProjectionWorkerError>
where
    R: AssetSearchProjectionWorkRepository,
    M: AssetMetadataCatalog,
{
    RunAssetSearchProjectionWorkerUsecase::new(policy).execute(repository, metadata, index)
}
