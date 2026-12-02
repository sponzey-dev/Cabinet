//! Application usecase boundary.

pub mod advance_capture_note_operation;
pub mod recover_original_asset_deletions;
pub mod ai;
pub mod asset_external_open;
pub mod asset_import;
pub mod asset_lifecycle;
pub mod asset_preview;
pub mod asset_search;
pub mod asset_search_projection_recovery;
pub mod asset_search_projection_worker;
pub mod attachment_diff;
pub mod audit;
pub mod auth;
pub mod authoritative_document_diff;
pub mod authoritative_document_query;
pub mod authoritative_global_graph;
pub mod authoritative_restore_preview;
pub mod backup;
pub mod backup_catalog;
pub mod backup_package;
pub mod backup_package_operation;
pub mod backup_recovery;
pub mod backup_restore;
pub mod canvas;
pub mod canvas_catalog;
pub mod canvas_graph_projection;
pub mod canvas_lifecycle;
pub mod canvas_mutation;
pub mod canvas_recovery;
pub mod canvas_target_presentation;
pub mod canvas_viewport;
pub mod capture_note_execution;
pub mod check_knowledge_access_rate_limit;
pub mod claim_capture_note;
pub mod cleanup_deleted_capture_inbox_metadata;
pub mod collaboration;
pub mod comment;
pub mod complete_inbox_item;
pub mod connector;
pub mod create_document_revision;
pub mod document;
pub mod document_diff;
pub mod document_diff_operation;
pub mod document_diff_query;
pub mod document_link_catalog_projection;
pub mod document_lock;
pub mod document_navigator;
pub mod document_revision_commit;
pub mod document_revision_metadata;
pub mod document_revision_recovery;
pub mod export;
pub mod field_debug;
pub mod global_graph;
pub mod global_graph_session;
pub mod graph;
pub mod group;
pub mod guarded_authoring;
pub mod import;
pub mod list_inbox;
pub mod current_inbox;
pub mod list_recent_knowledge_changes;
pub mod list_related_knowledge;
pub mod local_bearer_credential;
pub mod local_listener_lifecycle;
pub mod local_listener_lifecycle_executor;
pub mod local_knowledge_access_guard;
pub mod mutate_document_attachments;
pub mod notification;
pub mod permission;
pub mod permission_query;
pub mod preview_original_asset_deletion;
pub mod delete_original_asset;
pub mod workspace_asset_mutation_guard;
pub mod project_current_document_attachments;
pub mod project_current_document_revision;
pub mod projection_freshness;
pub mod projection_kind_writer_router;
pub mod projection_repair_operation;
pub mod projection_work;
pub mod projection_worker;
pub mod read_current_knowledge;
pub mod read_current_asset_metadata;
pub mod record_knowledge_access;
pub mod recent_changes_projection_writer;
pub mod reconcile_current_projections;
pub mod record_capture_inbox_metadata;
pub mod reference_projection_fanout;
pub mod reindex_asset_graph_projection;
pub mod reindex_projection;
pub mod resolve_attachment_diff_availability;
pub mod resolved_link_graph_writer;
pub mod restore_document_revision;
pub mod restore_product_log;
pub mod restore_projection_rebuild;
pub mod restore_target_asset_preflight;
pub mod resume_capture_note_recovery;
pub mod retrieval;
pub mod review_workflow;
pub mod search;
pub mod search_knowledge;
pub mod search_projection_generation_state;
pub mod search_projection_recovery_bootstrap;
pub mod search_projection_writer;
pub mod semantic;
pub mod server_health;
pub mod start_capture_note_operation;
pub mod tool;
pub mod update_document_revision;
pub mod user;
pub mod versioned_projection_processor;
pub mod webhook;
pub mod workspace;
pub mod workspace_home;
pub mod workspace_home_update;

/// Returns the architectural layer name for smoke tests and diagnostics.
pub const fn layer_name() -> &'static str {
    "usecases"
}

/// Smoke function proving this layer depends only on inward contracts.
pub fn inward_layers() -> (&'static str, &'static str) {
    (cabinet_domain::layer_name(), cabinet_ports::layer_name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usecases_layer_depends_on_domain_and_ports() {
        assert_eq!(layer_name(), "usecases");
        assert_eq!(inward_layers(), ("domain", "ports"));
    }
}
