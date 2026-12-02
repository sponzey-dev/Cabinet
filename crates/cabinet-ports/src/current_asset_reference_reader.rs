use cabinet_domain::asset::{AssetId, CurrentAssetReferenceCounts};
use cabinet_domain::workspace::WorkspaceId;

/// Reads a complete snapshot of current Document and Canvas references for one asset.
///
/// A successful result includes current Document attachments and the latest current Canvas
/// records, including archived canvases. Historical document revisions are excluded. An
/// adapter must return an error instead of a partial result when any authority is unavailable,
/// stale, corrupt, unsupported, or exceeds a bounded enumeration limit. A destructive caller
/// must coordinate this read and the resulting mutation under the shared workspace mutation
/// claim; this reader alone does not provide atomicity.
pub trait CurrentAssetReferenceReader {
    fn read_current_reference_counts(
        &self,
        workspace_id: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError>;
}

/// Typed, fail-closed errors for obtaining the complete current reference snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentAssetReferenceReaderError {
    ProjectionNotReady,
    LimitExceeded,
    Conflict,
    StorageUnavailable,
    CorruptedSource,
    UnsupportedSchema,
}

impl CurrentAssetReferenceReaderError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::ProjectionNotReady => "current_asset_reference_reader.projection_not_ready",
            Self::LimitExceeded => "current_asset_reference_reader.limit_exceeded",
            Self::Conflict => "current_asset_reference_reader.conflict",
            Self::StorageUnavailable => "current_asset_reference_reader.storage_unavailable",
            Self::CorruptedSource => "current_asset_reference_reader.corrupted_source",
            Self::UnsupportedSchema => "current_asset_reference_reader.unsupported_schema",
        }
    }
}
