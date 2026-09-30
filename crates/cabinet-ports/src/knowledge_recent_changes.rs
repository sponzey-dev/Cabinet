use cabinet_domain::access_context::TrustedAccessContext;

use crate::knowledge_search::{KnowledgeResourceHandle, KnowledgeSnippet, KnowledgeSourceRevision};

pub const MAX_KNOWLEDGE_RECENT_CHANGES_LIMIT: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeChangeKind {
    Created,
    Updated,
    Restored,
    Renamed,
    AssetAttached,
    AssetDetached,
}

/// Public-safe origin category for a recent resource; URI presentation must never infer it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRecentChangeSourceKind {
    Document,
    AssetMetadata,
}

impl KnowledgeChangeKind {
    pub fn from_key(value: &str) -> Result<Self, KnowledgeRecentChangesError> {
        match value {
            "created" => Ok(Self::Created),
            "updated" => Ok(Self::Updated),
            "restored" => Ok(Self::Restored),
            "renamed" => Ok(Self::Renamed),
            "asset_attached" => Ok(Self::AssetAttached),
            "asset_detached" => Ok(Self::AssetDetached),
            _ => Err(KnowledgeRecentChangesError::InvalidChangeKind),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeChangeTimestamp(String);

impl KnowledgeChangeTimestamp {
    pub fn new(value: &str) -> Result<Self, KnowledgeRecentChangesError> {
        let value = value.trim();
        if !(20..=40).contains(&value.len())
            || !value.contains('T')
            || !(value.ends_with('Z') || value.contains('+'))
            || !value
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '-' | ':' | 'T' | 'Z' | '+' | '.'))
        {
            return Err(KnowledgeRecentChangesError::InvalidTimestamp);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRecentChangesCursor(String);

impl KnowledgeRecentChangesCursor {
    pub fn new(value: &str) -> Result<Self, KnowledgeRecentChangesError> {
        let value = value.trim();
        let Some(payload) = value.strip_prefix("changes:v1:") else {
            return Err(KnowledgeRecentChangesError::InvalidCursor);
        };
        if payload.is_empty()
            || payload.len() > 256
            || !payload
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err(KnowledgeRecentChangesError::InvalidCursor);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Cursor state is adapter-private; only a validated opaque handle crosses the port.
    pub fn revision_bound_handle(&self) -> &str {
        self.as_str()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRecentChangesRequest {
    limit: usize,
    cursor: Option<KnowledgeRecentChangesCursor>,
}

impl KnowledgeRecentChangesRequest {
    pub fn new(
        limit: usize,
        cursor: Option<KnowledgeRecentChangesCursor>,
    ) -> Result<Self, KnowledgeRecentChangesError> {
        if !(1..=MAX_KNOWLEDGE_RECENT_CHANGES_LIMIT).contains(&limit) {
            return Err(KnowledgeRecentChangesError::InvalidLimit);
        }
        Ok(Self { limit, cursor })
    }

    pub const fn limit(&self) -> usize {
        self.limit
    }

    pub fn cursor(&self) -> Option<&KnowledgeRecentChangesCursor> {
        self.cursor.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRecentChange {
    resource: KnowledgeResourceHandle,
    source_kind: KnowledgeRecentChangeSourceKind,
    summary: KnowledgeSnippet,
    kind: KnowledgeChangeKind,
    changed_at: KnowledgeChangeTimestamp,
    source_revision: KnowledgeSourceRevision,
}

impl KnowledgeRecentChange {
    pub fn new(
        resource: KnowledgeResourceHandle,
        source_kind: KnowledgeRecentChangeSourceKind,
        summary: KnowledgeSnippet,
        kind: KnowledgeChangeKind,
        changed_at: KnowledgeChangeTimestamp,
        source_revision: KnowledgeSourceRevision,
    ) -> Self {
        Self {
            resource,
            source_kind,
            summary,
            kind,
            changed_at,
            source_revision,
        }
    }
    pub fn resource(&self) -> &KnowledgeResourceHandle {
        &self.resource
    }
    pub const fn source_kind(&self) -> KnowledgeRecentChangeSourceKind {
        self.source_kind
    }
    pub fn summary(&self) -> &KnowledgeSnippet {
        &self.summary
    }
    pub const fn kind(&self) -> KnowledgeChangeKind {
        self.kind
    }
    pub fn changed_at(&self) -> &KnowledgeChangeTimestamp {
        &self.changed_at
    }
    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRecentChangesPage {
    items: Vec<KnowledgeRecentChange>,
    source_revision: KnowledgeSourceRevision,
    next_cursor: Option<KnowledgeRecentChangesCursor>,
}

impl KnowledgeRecentChangesPage {
    pub fn new(
        items: Vec<KnowledgeRecentChange>,
        source_revision: KnowledgeSourceRevision,
        next_cursor: Option<KnowledgeRecentChangesCursor>,
    ) -> Result<Self, KnowledgeRecentChangesError> {
        if items
            .iter()
            .any(|item| item.source_revision() != &source_revision)
        {
            return Err(KnowledgeRecentChangesError::RevisionMismatch);
        }
        Ok(Self {
            items,
            source_revision,
            next_cursor,
        })
    }
    pub fn items(&self) -> &[KnowledgeRecentChange] {
        &self.items
    }
    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }
    pub fn next_cursor(&self) -> Option<&KnowledgeRecentChangesCursor> {
        self.next_cursor.as_ref()
    }
}

pub trait KnowledgeRecentChangesPort {
    fn list_recent_current_changes(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRecentChangesPortError {
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRecentChangesError {
    InvalidLimit,
    InvalidCursor,
    InvalidChangeKind,
    InvalidTimestamp,
    RevisionMismatch,
}
