use crate::tool::ToolScope;
use crate::user::UserId;
use crate::workspace::WorkspaceId;

/// A validated, protocol-neutral audience label; adapters derive it from trusted configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessAudience(String);

impl AccessAudience {
    pub fn new(value: &str) -> Result<Self, TrustedAccessContextError> {
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
            return Err(TrustedAccessContextError::InvalidAudience);
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Immutable authority assembled after authentication, never from a public request payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedAccessContext {
    actor: UserId,
    workspace: WorkspaceId,
    audience: AccessAudience,
    granted_scopes: Vec<ToolScope>,
}

impl TrustedAccessContext {
    pub fn new(
        actor: UserId,
        workspace: WorkspaceId,
        audience: AccessAudience,
        granted_scopes: Vec<ToolScope>,
    ) -> Result<Self, TrustedAccessContextError> {
        if granted_scopes.is_empty() {
            return Err(TrustedAccessContextError::MissingScope);
        }
        Ok(Self {
            actor,
            workspace,
            audience,
            granted_scopes,
        })
    }

    pub fn actor(&self) -> &UserId {
        &self.actor
    }

    pub fn workspace(&self) -> &WorkspaceId {
        &self.workspace
    }

    pub fn audience(&self) -> &AccessAudience {
        &self.audience
    }

    pub fn granted_scopes(&self) -> &[ToolScope] {
        &self.granted_scopes
    }

    pub fn allows(&self, scope: ToolScope) -> bool {
        self.granted_scopes.contains(&scope)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustedAccessContextError {
    InvalidAudience,
    MissingScope,
}

impl TrustedAccessContextError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidAudience => "trusted_access.invalid_audience",
            Self::MissingScope => "trusted_access.missing_scope",
        }
    }
}
