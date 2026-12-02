const WORKSPACE_NAME_MAX_LEN: usize = 80;

/// Product workspace mode independent of a UI, platform, transport, or storage implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMode {
    PersonalLocal,
    Shared,
}

/// Release evidence status for a workspace mode; it never asserts runtime availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceReleaseStatus {
    CurrentCertified,
    ApprovedDeferred,
}

/// A coarse capability boundary used by composition and client adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceCapability {
    EmbeddedLocalStorage,
    SharedServer,
    RemoteIdentity,
    VersionedRestApi,
    McpReadSearch,
}

/// Whether a capability is available now, intentionally absent, or approved for later delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityAvailability {
    Available,
    Unavailable,
    Deferred,
}

/// Immutable mode policy that prevents planned shared capabilities from becoming current release claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceModePolicy {
    mode: WorkspaceMode,
}

impl WorkspaceModePolicy {
    pub const fn for_mode(mode: WorkspaceMode) -> Self {
        Self { mode }
    }

    pub const fn mode(self) -> WorkspaceMode {
        self.mode
    }

    pub const fn release_status(self) -> WorkspaceReleaseStatus {
        match self.mode {
            WorkspaceMode::PersonalLocal => WorkspaceReleaseStatus::CurrentCertified,
            WorkspaceMode::Shared => WorkspaceReleaseStatus::ApprovedDeferred,
        }
    }

    pub const fn capability(self, capability: WorkspaceCapability) -> CapabilityAvailability {
        match (self.mode, capability) {
            (WorkspaceMode::PersonalLocal, WorkspaceCapability::EmbeddedLocalStorage) => {
                CapabilityAvailability::Available
            }
            (WorkspaceMode::PersonalLocal, _) => CapabilityAvailability::Unavailable,
            (WorkspaceMode::Shared, WorkspaceCapability::EmbeddedLocalStorage) => {
                CapabilityAvailability::Unavailable
            }
            (WorkspaceMode::Shared, _) => CapabilityAvailability::Deferred,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    id: WorkspaceId,
    name: WorkspaceName,
    path: WorkspacePath,
}

impl Workspace {
    pub fn new(id: WorkspaceId, name: WorkspaceName, path: WorkspacePath) -> Self {
        Self { id, name, path }
    }

    pub fn id(&self) -> &WorkspaceId {
        &self.id
    }

    pub fn name(&self) -> &WorkspaceName {
        &self.name
    }

    pub fn path(&self) -> &WorkspacePath {
        &self.path
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceId {
    value: String,
}

impl WorkspaceId {
    pub fn new(value: &str) -> Result<Self, WorkspaceError> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(WorkspaceError::EmptyId);
        }
        Ok(Self {
            value: trimmed.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceName {
    value: String,
}

impl WorkspaceName {
    pub fn new(value: &str) -> Result<Self, WorkspaceError> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(WorkspaceError::EmptyName);
        }
        if trimmed.chars().count() > WORKSPACE_NAME_MAX_LEN {
            return Err(WorkspaceError::NameTooLong {
                max: WORKSPACE_NAME_MAX_LEN,
            });
        }
        if trimmed.chars().any(char::is_control) {
            return Err(WorkspaceError::InvalidNameCharacter);
        }

        Ok(Self {
            value: trimmed.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspacePath {
    value: String,
}

impl WorkspacePath {
    pub fn new(value: &str) -> Result<Self, WorkspaceError> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(WorkspaceError::EmptyPathSegment);
        }
        if trimmed.starts_with('/') || trimmed.contains('\\') || trimmed.contains(':') {
            return Err(WorkspaceError::AbsoluteWorkspacePath);
        }

        for segment in trimmed.split('/') {
            if segment.is_empty() {
                return Err(WorkspaceError::EmptyPathSegment);
            }
            if segment == "." || segment == ".." {
                return Err(WorkspaceError::TraversalPathSegment);
            }
            if segment.chars().any(char::is_control) {
                return Err(WorkspaceError::InvalidPathCharacter);
            }
        }

        Ok(Self {
            value: trimmed.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceError {
    EmptyId,
    EmptyName,
    NameTooLong { max: usize },
    InvalidNameCharacter,
    AbsoluteWorkspacePath,
    EmptyPathSegment,
    TraversalPathSegment,
    InvalidPathCharacter,
}
