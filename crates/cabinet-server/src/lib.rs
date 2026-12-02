//! Self-host server boundary.

pub mod adapter;
pub mod auth;
pub mod bootstrap;
pub mod collaboration_realtime;
pub mod composition;
pub mod e2e_http;
pub mod errors;
pub mod health;
pub mod mcp_bootstrap_session;
pub mod mcp_capability_profile;
pub mod mcp_initialize_dispatcher;
pub mod mcp_initialize_result;
pub mod mcp_json_rpc_envelope;
pub mod mcp_json_rpc_request;
pub mod mcp_json_rpc_response;
pub mod mcp_knowledge_access_guard;
pub mod mcp_knowledge_operation_dispatcher;
pub mod mcp_knowledge_search;
pub mod mcp_knowledge_session;
pub mod mcp_knowledge_tool_arguments;
pub mod mcp_knowledge_tool_executor;
pub mod mcp_knowledge_tool_result_mapper;
pub mod mcp_process_configuration;
pub mod mcp_remote_conformance;
pub mod mcp_resources_discovery;
pub mod mcp_session_lifecycle;
pub mod mcp_stdio_line;
pub mod mcp_stdio_runtime;
pub mod mcp_tool_call_request;
pub mod mcp_tool_registry;
pub mod mcp_tools_list_dispatcher;
pub mod mcp_tools_list_result;
pub mod package_smoke;
pub mod personal_local_rest_access_guard;
pub mod personal_local_rest_arguments;
pub mod personal_local_rest_contract;
pub mod personal_local_rest_executor;
pub mod personal_local_rest_handler;
pub mod personal_local_rest_http_runtime;
pub mod personal_local_rest_lifecycle_composition;
pub mod personal_local_rest_loopback_listener;
pub mod personal_local_rest_request_gate;
pub mod personal_local_rest_response;
pub mod runtime;
pub mod v1_current_knowledge;
pub mod v1_knowledge_golden;
pub mod v1_knowledge_search;
pub mod v1_related_knowledge;

/// Returns the architectural layer name for smoke tests and diagnostics.
pub const fn layer_name() -> &'static str {
    "server"
}

/// Returns the inward application boundary used by this server shell.
pub fn inward_layer_name() -> &'static str {
    cabinet_core::layer_name()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_boundary_depends_on_core_boundary() {
        assert_eq!(layer_name(), "server");
        assert_eq!(inward_layer_name(), "core");
    }
}
