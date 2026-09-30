use crate::asset::AssetId;
use crate::workspace::WorkspaceId;

/// Idempotent asset-metadata change to be indexed by the rebuildable search projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSearchProjectionWork {
    workspace_id: WorkspaceId,
    asset_id: AssetId,
    change: AssetSearchProjectionChange,
    state: AssetSearchProjectionWorkState,
    attempt: u32,
}

/// Durable post-commit intent retained when the primary projection queue is unavailable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSearchProjectionRecovery {
    work: AssetSearchProjectionWork,
    completed: bool,
}

impl AssetSearchProjectionRecovery {
    pub fn pending(work: AssetSearchProjectionWork) -> Self {
        Self {
            work,
            completed: false,
        }
    }

    pub fn work(&self) -> &AssetSearchProjectionWork {
        &self.work
    }

    pub const fn is_completed(&self) -> bool {
        self.completed
    }

    /// Rehydrates a recovery record owned by the persistence boundary.
    pub fn restore(work: AssetSearchProjectionWork, completed: bool) -> Self {
        Self { work, completed }
    }

    pub fn complete(mut self) -> Result<Self, AssetSearchProjectionWorkError> {
        if self.completed {
            return Err(AssetSearchProjectionWorkError::TerminalState);
        }
        self.completed = true;
        Ok(self)
    }

    /// Internal durable recovery key; never expose it outside the local persistence boundary.
    pub fn idempotency_key(&self) -> String {
        format!("recovery:{}", self.work.idempotency_key())
    }
}

impl AssetSearchProjectionWork {
    pub fn restore(
        workspace_id: WorkspaceId,
        asset_id: AssetId,
        change: AssetSearchProjectionChange,
        state: AssetSearchProjectionWorkState,
        attempt: u32,
    ) -> Result<Self, AssetSearchProjectionWorkError> {
        if (state == AssetSearchProjectionWorkState::Pending && attempt != 0)
            || (state != AssetSearchProjectionWorkState::Pending && attempt == 0)
        {
            return Err(AssetSearchProjectionWorkError::InvalidTransition);
        }
        Ok(Self {
            workspace_id,
            asset_id,
            change,
            state,
            attempt,
        })
    }

    pub fn upsert(
        workspace_id: WorkspaceId,
        asset_id: AssetId,
        digest: AssetMetadataDigest,
    ) -> Self {
        Self {
            workspace_id,
            asset_id,
            change: AssetSearchProjectionChange::Upsert(digest),
            state: AssetSearchProjectionWorkState::Pending,
            attempt: 0,
        }
    }

    pub fn delete(
        workspace_id: WorkspaceId,
        asset_id: AssetId,
        tombstone: AssetSearchTombstone,
    ) -> Self {
        Self {
            workspace_id,
            asset_id,
            change: AssetSearchProjectionChange::Delete(tombstone),
            state: AssetSearchProjectionWorkState::Pending,
            attempt: 0,
        }
    }

    pub fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }

    pub fn change(&self) -> &AssetSearchProjectionChange {
        &self.change
    }

    pub const fn state(&self) -> AssetSearchProjectionWorkState {
        self.state
    }

    pub const fn attempt(&self) -> u32 {
        self.attempt
    }

    pub fn transition(
        &self,
        event: AssetSearchProjectionWorkEvent,
    ) -> Result<Self, AssetSearchProjectionWorkError> {
        if self.state.is_terminal() && event != AssetSearchProjectionWorkEvent::ReindexRequested {
            return Err(AssetSearchProjectionWorkError::TerminalState);
        }
        let (state, attempt) = match (self.state, event) {
            (
                AssetSearchProjectionWorkState::Ready | AssetSearchProjectionWorkState::Failed,
                AssetSearchProjectionWorkEvent::ReindexRequested,
            ) => (AssetSearchProjectionWorkState::Pending, 0),
            (
                AssetSearchProjectionWorkState::Pending
                | AssetSearchProjectionWorkState::RetryScheduled,
                AssetSearchProjectionWorkEvent::Start,
            ) => (AssetSearchProjectionWorkState::Indexing, self.attempt + 1),
            (
                AssetSearchProjectionWorkState::Indexing,
                AssetSearchProjectionWorkEvent::Succeeded,
            ) => (AssetSearchProjectionWorkState::Ready, self.attempt),
            (
                AssetSearchProjectionWorkState::Indexing,
                AssetSearchProjectionWorkEvent::RetryScheduled
                | AssetSearchProjectionWorkEvent::Interrupted,
            ) => (AssetSearchProjectionWorkState::RetryScheduled, self.attempt),
            (AssetSearchProjectionWorkState::Indexing, AssetSearchProjectionWorkEvent::Failed) => {
                (AssetSearchProjectionWorkState::Failed, self.attempt)
            }
            _ => return Err(AssetSearchProjectionWorkError::InvalidTransition),
        };
        Ok(Self {
            workspace_id: self.workspace_id.clone(),
            asset_id: self.asset_id.clone(),
            change: self.change.clone(),
            state,
            attempt,
        })
    }

    /// Internal durable-work key. It is never a presentation or transport identifier.
    pub fn idempotency_key(&self) -> String {
        let kind = self.change.kind();
        let value = self.change.as_str();
        format!(
            "asset-search:v1:{}:{}:{}:{}:{}:{}:{}:{}",
            self.workspace_id.as_str().len(),
            self.workspace_id.as_str(),
            self.asset_id.as_str().len(),
            self.asset_id.as_str(),
            kind.len(),
            kind,
            value.len(),
            value,
        )
    }
}

/// Asset metadata revision or deletion marker; neither contains metadata fields or a locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetSearchProjectionChange {
    Upsert(AssetMetadataDigest),
    Delete(AssetSearchTombstone),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionWorkState {
    Pending,
    Indexing,
    Ready,
    RetryScheduled,
    Failed,
}

impl AssetSearchProjectionWorkState {
    pub const fn is_resumable(self) -> bool {
        matches!(self, Self::Pending | Self::Indexing | Self::RetryScheduled)
    }

    const fn is_terminal(self) -> bool {
        matches!(self, Self::Ready | Self::Failed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionWorkEvent {
    Start,
    Succeeded,
    RetryScheduled,
    Failed,
    Interrupted,
    ReindexRequested,
}

impl AssetSearchProjectionChange {
    const fn kind(&self) -> &'static str {
        match self {
            Self::Upsert(_) => "upsert",
            Self::Delete(_) => "delete",
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::Upsert(digest) => digest.as_str(),
            Self::Delete(tombstone) => tombstone.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMetadataDigest(String);

impl AssetMetadataDigest {
    pub fn from_sha256_hex(value: &str) -> Result<Self, AssetSearchProjectionWorkError> {
        sha256_hex(value)
            .map(Self)
            .ok_or(AssetSearchProjectionWorkError::InvalidDigest)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSearchTombstone(String);

impl AssetSearchTombstone {
    pub fn from_sha256_hex(value: &str) -> Result<Self, AssetSearchProjectionWorkError> {
        sha256_hex(value)
            .map(Self)
            .ok_or(AssetSearchProjectionWorkError::InvalidTombstone)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn sha256_hex(value: &str) -> Option<String> {
    let value = value.trim();
    (value.len() == 64 && value.chars().all(|character| character.is_ascii_hexdigit()))
        .then(|| value.to_ascii_lowercase())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionWorkError {
    InvalidDigest,
    InvalidTombstone,
    InvalidTransition,
    TerminalState,
}

impl AssetSearchProjectionWorkError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidDigest => "asset_search_projection.invalid_digest",
            Self::InvalidTombstone => "asset_search_projection.invalid_tombstone",
            Self::InvalidTransition => "asset_search_projection.invalid_transition",
            Self::TerminalState => "asset_search_projection.terminal_state",
        }
    }
}
