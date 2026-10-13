//! Native Assets DTOs; destructive authorization remains in the existing usecase.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopOriginalDeletionPreviewRequest {
    pub workspace_id: String,
    pub asset_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopOriginalDeletionCommandRequest {
    pub workspace_id: String,
    pub asset_id: String,
    pub expected_asset_version: u32,
    pub operation_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopOriginalDeletionPreviewData {
    pub file_name: String,
    pub expected_asset_version: u32,
    pub can_delete: bool,
    pub document_references: u64,
    pub canvas_references: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopOriginalDeletionPreviewResponse {
    pub ok: bool,
    pub status: &'static str,
    pub data: Option<DesktopOriginalDeletionPreviewData>,
    pub error_code: Option<&'static str>,
    pub retryable: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopOriginalDeletionCommandResponse {
    pub ok: bool,
    pub status: &'static str,
    pub replayed: bool,
    pub error_code: Option<&'static str>,
    pub retryable: bool,
}

pub(super) fn failure_state(code: &'static str) -> (&'static str, bool) {
    match code {
        "asset_original_delete.version_conflict" | "asset_original_deletion_repository.conflict" => ("Conflict", false),
        "asset_original_delete.still_referenced" => ("BlockedReferenced", false),
        "asset_original_delete.recovery_required" => ("RecoveryRequired", true),
        "workspace_mutation_claim.conflict" => ("Busy", true),
        "asset_original_delete.asset_not_found" | "asset_deletion_preview.asset_not_found" => ("NotFound", false),
        "SEARCH_INDEX_UNAVAILABLE" => ("Failed", true),
        _ => ("Failed", code.ends_with(".storage_unavailable")),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn preview_missing_asset_is_non_retryable_not_found() {
        assert_eq!(super::failure_state("asset_deletion_preview.asset_not_found"), ("NotFound", false));
        assert_eq!(super::failure_state("asset_original_delete.asset_not_found"), ("NotFound", false));
        assert_eq!(super::failure_state("asset_metadata.corrupted"), ("Failed", false));
    }
}
