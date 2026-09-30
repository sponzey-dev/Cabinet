//! Versioned, transport-neutral public knowledge read/search schema contracts.

/// Public schema versions. New fields require a new version rather than mutation of v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicKnowledgeSchemaVersion {
    V1,
    V2,
}

/// Closed set of v1 read-only operations available to public protocol adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicKnowledgeOperation {
    Search,
    ReadCurrent,
    ReadAssetMetadata,
    ListRelated,
    ListRecentChanges,
}

/// Stable public error meanings shared by REST and MCP adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicKnowledgeError {
    InvalidRequest,
    AuthenticationRequired,
    AccessDenied,
    NotFound,
    RateLimited,
    IndexStale,
    StorageUnavailable,
    AuditUnavailable,
    CorruptedProjection,
}

impl PublicKnowledgeError {
    pub const fn key(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::AuthenticationRequired => "authentication_required",
            Self::AccessDenied => "access_denied",
            Self::NotFound => "not_found",
            Self::RateLimited => "rate_limited",
            Self::IndexStale => "index_stale",
            Self::StorageUnavailable => "storage_unavailable",
            Self::AuditUnavailable => "audit_unavailable",
            Self::CorruptedProjection => "corrupted_projection",
        }
    }
}

/// Immutable catalog of safe public fields and opaque-reference conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicKnowledgeSchema {
    version: PublicKnowledgeSchemaVersion,
}

impl PublicKnowledgeSchema {
    pub const fn v1() -> Self {
        Self {
            version: PublicKnowledgeSchemaVersion::V1,
        }
    }

    /// Additive public contract. V1 remains immutable for existing consumers.
    pub const fn v2() -> Self {
        Self {
            version: PublicKnowledgeSchemaVersion::V2,
        }
    }

    pub const fn version(self) -> PublicKnowledgeSchemaVersion {
        self.version
    }

    pub const fn version_label(self) -> &'static str {
        match self.version {
            PublicKnowledgeSchemaVersion::V1 => "v1",
            PublicKnowledgeSchemaVersion::V2 => "v2",
        }
    }

    pub const fn operations(self) -> &'static [PublicKnowledgeOperation] {
        match self.version {
            PublicKnowledgeSchemaVersion::V1 => &[
                PublicKnowledgeOperation::Search,
                PublicKnowledgeOperation::ReadCurrent,
                PublicKnowledgeOperation::ListRelated,
            ],
            PublicKnowledgeSchemaVersion::V2 => &[
                PublicKnowledgeOperation::Search,
                PublicKnowledgeOperation::ReadCurrent,
                PublicKnowledgeOperation::ReadAssetMetadata,
                PublicKnowledgeOperation::ListRelated,
                PublicKnowledgeOperation::ListRecentChanges,
            ],
        }
    }

    pub fn operation(self, name: &str) -> Option<PublicKnowledgeOperation> {
        match name {
            "search" => Some(PublicKnowledgeOperation::Search),
            "read_current" => Some(PublicKnowledgeOperation::ReadCurrent),
            "read_asset_metadata" if self.version == PublicKnowledgeSchemaVersion::V2 => {
                Some(PublicKnowledgeOperation::ReadAssetMetadata)
            }
            "list_related" => Some(PublicKnowledgeOperation::ListRelated),
            "list_recent_changes" if self.version == PublicKnowledgeSchemaVersion::V2 => {
                Some(PublicKnowledgeOperation::ListRecentChanges)
            }
            _ => None,
        }
    }

    pub const fn search_fields(self) -> [&'static str; 6] {
        [
            "resource",
            "title",
            "snippet",
            "citation",
            "source",
            "source_revision",
        ]
    }

    pub const fn search_page_fields(self) -> [&'static str; 3] {
        ["items", "source_revision", "next_cursor"]
    }

    pub const fn current_fields(self) -> [&'static str; 4] {
        ["resource", "title", "markdown", "source_revision"]
    }

    pub const fn related_fields(self) -> [&'static str; 4] {
        ["resource", "title", "relation_kind", "source_revision"]
    }

    pub const fn asset_metadata_fields(self) -> [&'static str; 5] {
        [
            "resource",
            "label",
            "media_type",
            "citation",
            "source_revision",
        ]
    }

    pub const fn recent_change_fields(self) -> [&'static str; 5] {
        [
            "resource",
            "summary",
            "change_kind",
            "changed_at",
            "source_revision",
        ]
    }

    /// V2 resources are public opaque identities, never storage locators.
    pub const fn resource_uri_prefix(self) -> Option<&'static str> {
        match self.version {
            PublicKnowledgeSchemaVersion::V1 => None,
            PublicKnowledgeSchemaVersion::V2 => Some("cabinet://knowledge/v2/"),
        }
    }

    pub const fn error_keys(self) -> &'static [&'static str] {
        match self.version {
            PublicKnowledgeSchemaVersion::V1 => &[
                "invalid_request",
                "access_denied",
                "not_found",
                "index_stale",
                "storage_unavailable",
                "corrupted_projection",
            ],
            PublicKnowledgeSchemaVersion::V2 => &[
                "invalid_request",
                "authentication_required",
                "access_denied",
                "not_found",
                "rate_limited",
                "index_stale",
                "storage_unavailable",
                "audit_unavailable",
                "corrupted_projection",
            ],
        }
    }

    pub const fn uses_opaque_resource_references(self) -> bool {
        true
    }

    pub fn allows_field(self, field: &str) -> bool {
        match self.version {
            PublicKnowledgeSchemaVersion::V1 => matches!(
                field,
                "resource"
                    | "title"
                    | "snippet"
                    | "citation"
                    | "source"
                    | "source_revision"
                    | "markdown"
                    | "relation_kind"
            ),
            PublicKnowledgeSchemaVersion::V2 => matches!(
                field,
                "resource"
                    | "title"
                    | "snippet"
                    | "citation"
                    | "source"
                    | "source_revision"
                    | "markdown"
                    | "relation_kind"
                    | "label"
                    | "media_type"
                    | "summary"
                    | "change_kind"
                    | "changed_at"
            ),
        }
    }
}
