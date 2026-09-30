pub const MAX_KNOWLEDGE_SEARCH_LIMIT: usize = 100;
const CURSOR_PREFIX: &str = "search:v1:";
const MAX_CURSOR_PAYLOAD_LEN: usize = 256;
const MAX_VISIBLE_TITLE_LEN: usize = 200;
const MAX_SNIPPET_LEN: usize = 600;

/// Searchable current-knowledge kinds supported by the first public contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSourceKind {
    Document,
    AssetMetadata,
}

impl KnowledgeSourceKind {
    pub fn from_key(value: &str) -> Result<Self, KnowledgeSearchError> {
        match value.trim() {
            "document" => Ok(Self::Document),
            "asset_metadata" => Ok(Self::AssetMetadata),
            _ => Err(KnowledgeSearchError::UnsupportedSourceKind),
        }
    }
}

/// Opaque, versioned continuation token; it intentionally cannot carry a storage path or ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSearchCursor(String);

impl KnowledgeSearchCursor {
    pub fn new(value: &str) -> Result<Self, KnowledgeSearchError> {
        let value = value.trim();
        let Some(payload) = value.strip_prefix(CURSOR_PREFIX) else {
            return Err(KnowledgeSearchError::InvalidCursor);
        };
        if payload.is_empty()
            || payload.len() > MAX_CURSOR_PAYLOAD_LEN
            || !payload.chars().all(|character| {
                character.is_ascii_alphanumeric() || character == '-' || character == '_'
            })
        {
            return Err(KnowledgeSearchError::InvalidCursor);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Opaque public reference used to read a search result without exposing its storage locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeResourceHandle(String);

impl KnowledgeResourceHandle {
    pub fn new(value: &str) -> Result<Self, KnowledgeSearchError> {
        opaque_reference(
            value,
            "resource:v1:",
            KnowledgeSearchError::InvalidResourceHandle,
        )
        .map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Opaque anchor that lets a consumer refer to the bounded source excerpt it received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeCitationAnchor(String);

impl KnowledgeCitationAnchor {
    pub fn new(value: &str) -> Result<Self, KnowledgeSearchError> {
        opaque_reference(
            value,
            "citation:v1:",
            KnowledgeSearchError::InvalidCitationAnchor,
        )
        .map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Opaque revision of the current projection used for freshness and cursor validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSourceRevision(String);

impl KnowledgeSourceRevision {
    pub fn new(value: &str) -> Result<Self, KnowledgeSearchError> {
        opaque_reference(
            value,
            "source-revision:v1:",
            KnowledgeSearchError::InvalidSourceRevision,
        )
        .map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// User-visible title bounded for safe rendering; it is never a filesystem path or machine handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgePresentationTitle(String);

impl KnowledgePresentationTitle {
    pub fn new(value: &str) -> Result<Self, KnowledgeSearchError> {
        visible_text(
            value,
            MAX_VISIBLE_TITLE_LEN,
            KnowledgeSearchError::InvalidPresentationTitle,
        )
        .map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// User-visible excerpt bounded for safe rendering and citation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSnippet(String);

impl KnowledgeSnippet {
    pub fn new(value: &str) -> Result<Self, KnowledgeSearchError> {
        visible_text(value, MAX_SNIPPET_LEN, KnowledgeSearchError::InvalidSnippet).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Public-safe current knowledge result. Storage paths and version pointers are not representable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSearchResult {
    resource: KnowledgeResourceHandle,
    title: KnowledgePresentationTitle,
    snippet: KnowledgeSnippet,
    citation: KnowledgeCitationAnchor,
    source_revision: KnowledgeSourceRevision,
    source_kind: KnowledgeSourceKind,
}

impl KnowledgeSearchResult {
    pub fn new(
        resource: KnowledgeResourceHandle,
        title: KnowledgePresentationTitle,
        snippet: KnowledgeSnippet,
        citation: KnowledgeCitationAnchor,
        source_revision: KnowledgeSourceRevision,
        source_kind: KnowledgeSourceKind,
    ) -> Self {
        Self {
            resource,
            title,
            snippet,
            citation,
            source_revision,
            source_kind,
        }
    }

    pub fn resource(&self) -> &KnowledgeResourceHandle {
        &self.resource
    }

    pub fn title(&self) -> &KnowledgePresentationTitle {
        &self.title
    }

    pub fn snippet(&self) -> &KnowledgeSnippet {
        &self.snippet
    }

    pub fn citation(&self) -> &KnowledgeCitationAnchor {
        &self.citation
    }

    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }

    pub const fn source_kind(&self) -> KnowledgeSourceKind {
        self.source_kind
    }
}

/// A page from one current-projection revision. Its next cursor is valid only for that revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSearchPage {
    results: Vec<KnowledgeSearchResult>,
    source_revision: KnowledgeSourceRevision,
    next_cursor: Option<KnowledgeSearchCursor>,
}

impl KnowledgeSearchPage {
    pub fn new(
        results: Vec<KnowledgeSearchResult>,
        source_revision: KnowledgeSourceRevision,
        next_cursor: Option<KnowledgeSearchCursor>,
    ) -> Result<Self, KnowledgeSearchError> {
        if results
            .iter()
            .any(|result| result.source_revision() != &source_revision)
        {
            return Err(KnowledgeSearchError::RevisionMismatch);
        }
        Ok(Self {
            results,
            source_revision,
            next_cursor,
        })
    }

    pub fn results(&self) -> &[KnowledgeSearchResult] {
        &self.results
    }

    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }

    pub fn next_cursor(&self) -> Option<&KnowledgeSearchCursor> {
        self.next_cursor.as_ref()
    }
}

/// Current-only query boundary. Implementations apply trusted read scope during candidate selection.
pub trait KnowledgeSearchPort {
    fn search_current(
        &self,
        context: &TrustedAccessContext,
        query: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchPortError {
    AccessDenied,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl KnowledgeSearchPortError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::AccessDenied => "knowledge_search.access_denied",
            Self::IndexStale => "knowledge_search.index_stale",
            Self::StorageUnavailable => "knowledge_search.storage_unavailable",
            Self::CorruptedProjection => "knowledge_search.corrupted_projection",
        }
    }
}

/// Transport-neutral, current-only query value for the additive knowledge search contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSearchQuery {
    text: String,
    source_kinds: Vec<KnowledgeSourceKind>,
    limit: usize,
    cursor: Option<KnowledgeSearchCursor>,
}

impl KnowledgeSearchQuery {
    pub fn new(
        text: &str,
        source_kinds: Vec<KnowledgeSourceKind>,
        limit: usize,
        cursor: Option<KnowledgeSearchCursor>,
    ) -> Result<Self, KnowledgeSearchError> {
        let text = text.trim();
        if text.is_empty() || text.chars().any(char::is_control) {
            return Err(KnowledgeSearchError::InvalidQuery);
        }
        if source_kinds.is_empty() {
            return Err(KnowledgeSearchError::EmptySourceKinds);
        }
        if limit == 0 || limit > MAX_KNOWLEDGE_SEARCH_LIMIT {
            return Err(KnowledgeSearchError::InvalidLimit);
        }
        let mut normalized_source_kinds = Vec::new();
        for source_kind in source_kinds {
            if !normalized_source_kinds.contains(&source_kind) {
                normalized_source_kinds.push(source_kind);
            }
        }
        Ok(Self {
            text: text.to_lowercase(),
            source_kinds: normalized_source_kinds,
            limit,
            cursor,
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn source_kinds(&self) -> &[KnowledgeSourceKind] {
        &self.source_kinds
    }

    pub const fn limit(&self) -> usize {
        self.limit
    }

    pub fn cursor(&self) -> Option<&KnowledgeSearchCursor> {
        self.cursor.as_ref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchError {
    InvalidQuery,
    EmptySourceKinds,
    UnsupportedSourceKind,
    InvalidLimit,
    InvalidCursor,
    InvalidResourceHandle,
    InvalidCitationAnchor,
    InvalidSourceRevision,
    InvalidPresentationTitle,
    InvalidSnippet,
    RevisionMismatch,
}

impl KnowledgeSearchError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidQuery => "knowledge_search.invalid_query",
            Self::EmptySourceKinds => "knowledge_search.empty_source_kinds",
            Self::UnsupportedSourceKind => "knowledge_search.unsupported_source_kind",
            Self::InvalidLimit => "knowledge_search.invalid_limit",
            Self::InvalidCursor => "knowledge_search.invalid_cursor",
            Self::InvalidResourceHandle => "knowledge_search.invalid_resource_handle",
            Self::InvalidCitationAnchor => "knowledge_search.invalid_citation_anchor",
            Self::InvalidSourceRevision => "knowledge_search.invalid_source_revision",
            Self::InvalidPresentationTitle => "knowledge_search.invalid_presentation_title",
            Self::InvalidSnippet => "knowledge_search.invalid_snippet",
            Self::RevisionMismatch => "knowledge_search.revision_mismatch",
        }
    }
}

fn opaque_reference(
    value: &str,
    prefix: &str,
    error: KnowledgeSearchError,
) -> Result<String, KnowledgeSearchError> {
    let value = value.trim();
    let Some(payload) = value.strip_prefix(prefix) else {
        return Err(error);
    };
    if payload.is_empty()
        || payload.len() > MAX_CURSOR_PAYLOAD_LEN
        || !payload.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return Err(error);
    }
    Ok(value.to_string())
}

fn visible_text(
    value: &str,
    max_len: usize,
    error: KnowledgeSearchError,
) -> Result<String, KnowledgeSearchError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max_len || value.chars().any(char::is_control) {
        return Err(error);
    }
    Ok(value.to_string())
}
use cabinet_domain::access_context::TrustedAccessContext;
