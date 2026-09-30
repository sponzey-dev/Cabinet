//! Platform shell boundary for desktop, web server, and future mobile adapters.

pub mod asset_search_command;
pub mod document_authoring_command;
pub mod document_navigator_command;
#[cfg(feature = "p1-fts5")]
pub mod fts5_asset_projection_runtime;
#[cfg(feature = "p1-fts5")]
pub mod fts5_document_projection_runtime;
#[cfg(feature = "p1-fts5")]
pub mod fts5_knowledge_asset_metadata;
#[cfg(feature = "p1-fts5")]
pub mod fts5_knowledge_read;
#[cfg(feature = "p1-fts5")]
pub mod fts5_knowledge_recent_changes;
#[cfg(feature = "p1-fts5")]
pub mod fts5_knowledge_related;
#[cfg(feature = "p1-fts5")]
pub mod fts5_search_index;
pub mod knowledge_result_action;
pub mod local_desktop_runtime;
pub mod p0_benchmark_evidence_adapter;
pub mod p0_fixture_materializer;
pub mod p1_candidate_fixture;
#[cfg(feature = "p1-candidates")]
pub mod p1_candidate_hard_gate_derivation;
#[cfg(feature = "p1-candidates")]
pub mod p1_candidate_latency_evidence;
#[cfg(feature = "p1-candidates")]
pub mod p1_candidate_license_compatibility;
#[cfg(feature = "p1-candidates")]
pub mod p1_candidate_probe_evidence;
#[cfg(feature = "p1-candidates")]
pub mod p1_candidate_runner;
#[cfg(feature = "p1-candidates")]
pub mod p1_candidate_scorecard;
#[cfg(feature = "p1-fts5")]
pub mod personal_local_knowledge_ports;
pub mod recent_changes_timestamp;
pub mod release_smoke;
pub mod workspace_home_command;

/// Returns the architectural layer name for smoke tests and diagnostics.
pub const fn layer_name() -> &'static str {
    "platform"
}

/// Smoke function proving platform code stays outside core application layers.
pub fn outer_layers() -> (&'static str, &'static str, &'static str) {
    (
        cabinet_adapters::layer_name(),
        cabinet_core::layer_name(),
        cabinet_usecases::layer_name(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_layer_references_outer_composition_boundaries() {
        assert_eq!(layer_name(), "platform");
        assert_eq!(outer_layers(), ("adapters", "core", "usecases"));
    }
}
