//! Explicit process-mode configuration for desktop-hosted personal-local MCP.

use std::path::PathBuf;

use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};

const MCP_STDIO_FLAG: &str = "--mcp-stdio";
const APP_DATA_ROOT_FLAG: &str = "--app-data-root";
const LOCAL_WORKSPACE_ID: &str = "workspace-1";
const LOCAL_ACTOR_ID: &str = "desktop-local-user";

/// Validated host-supplied app-data location and immutable authority for one MCP child process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpPersonalLocalProcessConfiguration {
    app_data_root: PathBuf,
    context: TrustedAccessContext,
}

impl McpPersonalLocalProcessConfiguration {
    /// Parses the exact optional personal-local MCP process-mode arguments once at startup.
    pub fn from_process_arguments(
        arguments: &[String],
    ) -> Result<Option<Self>, McpPersonalLocalProcessConfigurationError> {
        if !arguments.iter().any(|argument| argument == MCP_STDIO_FLAG) {
            return Ok(None);
        }
        let Some(root_position) = arguments
            .iter()
            .position(|argument| argument == APP_DATA_ROOT_FLAG)
        else {
            return Ok(None);
        };
        let root = arguments
            .get(root_position + 1)
            .filter(|value| !value.trim().is_empty())
            .ok_or(McpPersonalLocalProcessConfigurationError::InvalidArguments)?;
        if arguments.len() != 4
            || arguments.get(1).map(String::as_str) != Some(MCP_STDIO_FLAG)
            || root_position != 2
        {
            return Err(McpPersonalLocalProcessConfigurationError::InvalidArguments);
        }
        let app_data_root = PathBuf::from(root);
        if !app_data_root.is_absolute() || !app_data_root.is_dir() {
            return Err(McpPersonalLocalProcessConfigurationError::InvalidAppDataRoot);
        }
        let context = TrustedAccessContext::new(
            UserId::new(LOCAL_ACTOR_ID)
                .map_err(|_| McpPersonalLocalProcessConfigurationError::InvalidAuthority)?,
            WorkspaceId::new(LOCAL_WORKSPACE_ID)
                .map_err(|_| McpPersonalLocalProcessConfigurationError::InvalidAuthority)?,
            AccessAudience::new("mcp")
                .map_err(|_| McpPersonalLocalProcessConfigurationError::InvalidAuthority)?,
            vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
        )
        .map_err(|_| McpPersonalLocalProcessConfigurationError::InvalidAuthority)?;
        Ok(Some(Self {
            app_data_root,
            context,
        }))
    }

    /// Returns the validated absolute desktop app-data root to the composition boundary only.
    pub fn app_data_root(&self) -> &std::path::Path {
        &self.app_data_root
    }

    /// Returns immutable trusted authority derived from process configuration, never protocol data.
    pub fn context(&self) -> &TrustedAccessContext {
        &self.context
    }
}

/// Fixed startup failures that never embed user-supplied process arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpPersonalLocalProcessConfigurationError {
    InvalidArguments,
    InvalidAppDataRoot,
    InvalidAuthority,
}
