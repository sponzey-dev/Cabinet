use cabinet_core::public_knowledge_schema::{PublicKnowledgeError, PublicKnowledgeSchema};
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::knowledge_search::{
    KnowledgeSearchCursor, KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind,
};
use cabinet_usecases::search_knowledge::{
    SearchKnowledgeError, SearchKnowledgeInput, SearchKnowledgeUsecase,
};

/// Public v1 source selector. Authority and storage identifiers are not request fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V1KnowledgeSearchSource {
    Document,
    AssetMetadata,
}

impl V1KnowledgeSearchSource {
    const fn into_core(self) -> KnowledgeSourceKind {
        match self {
            Self::Document => KnowledgeSourceKind::Document,
            Self::AssetMetadata => KnowledgeSourceKind::AssetMetadata,
        }
    }
}

/// Transport-neutral v1 request payload. Authentication supplies the separate trusted context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1KnowledgeSearchRequest {
    query: KnowledgeSearchQuery,
}

impl V1KnowledgeSearchRequest {
    pub fn new(
        text: &str,
        sources: Vec<V1KnowledgeSearchSource>,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<Self, V1KnowledgeSearchError> {
        let cursor = cursor
            .map(KnowledgeSearchCursor::new)
            .transpose()
            .map_err(|_| V1KnowledgeSearchError::InvalidRequest)?;
        KnowledgeSearchQuery::new(
            text,
            sources
                .into_iter()
                .map(V1KnowledgeSearchSource::into_core)
                .collect(),
            limit,
            cursor,
        )
        .map(|query| Self { query })
        .map_err(|_| V1KnowledgeSearchError::InvalidRequest)
    }

    pub(crate) fn into_query(self) -> KnowledgeSearchQuery {
        self.query
    }
}

/// Safe v1 item; resource/citation/revision are opaque handles, not raw storage locators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1KnowledgeSearchItem {
    resource: String,
    title: String,
    snippet: String,
    citation: String,
    source: V1KnowledgeSearchSource,
}
impl V1KnowledgeSearchItem {
    pub fn resource(&self) -> &str {
        &self.resource
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn snippet(&self) -> &str {
        &self.snippet
    }
    pub fn citation(&self) -> &str {
        &self.citation
    }
    pub fn source(&self) -> V1KnowledgeSearchSource {
        self.source
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1KnowledgeSearchResponse {
    items: Vec<V1KnowledgeSearchItem>,
    source_revision: String,
    next_cursor: Option<String>,
}
impl V1KnowledgeSearchResponse {
    pub(crate) fn from_page(page: &cabinet_ports::knowledge_search::KnowledgeSearchPage) -> Self {
        Self {
            items: page
                .results()
                .iter()
                .map(|result| V1KnowledgeSearchItem {
                    resource: result.resource().as_str().to_string(),
                    title: result.title().as_str().to_string(),
                    snippet: result.snippet().as_str().to_string(),
                    citation: result.citation().as_str().to_string(),
                    source: match result.source_kind() {
                        KnowledgeSourceKind::Document => V1KnowledgeSearchSource::Document,
                        KnowledgeSourceKind::AssetMetadata => {
                            V1KnowledgeSearchSource::AssetMetadata
                        }
                    },
                })
                .collect(),
            source_revision: page.source_revision().as_str().to_string(),
            next_cursor: page.next_cursor().map(|cursor| cursor.as_str().to_string()),
        }
    }
    pub const fn schema_fields(&self) -> [&'static str; 6] {
        PublicKnowledgeSchema::v1().search_fields()
    }
    pub const fn page_schema_fields(&self) -> [&'static str; 3] {
        PublicKnowledgeSchema::v1().search_page_fields()
    }
    pub fn items(&self) -> &[V1KnowledgeSearchItem] {
        &self.items
    }
    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}

/// Server adapter for the common v2 current-only knowledge search usecase. No listener is owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V1KnowledgeSearchUsecaseMapper;
impl V1KnowledgeSearchUsecaseMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        self,
        context: TrustedAccessContext,
        request: V1KnowledgeSearchRequest,
        port: &impl KnowledgeSearchPort,
    ) -> Result<V1KnowledgeSearchResponse, V1KnowledgeSearchError> {
        if context.audience().as_str() != "cabinet-server" {
            return Err(V1KnowledgeSearchError::AccessDenied);
        }
        let output = SearchKnowledgeUsecase::new()
            .execute(SearchKnowledgeInput::new(context, request.query), port)
            .map_err(V1KnowledgeSearchError::from_usecase)?;
        let page = output.page();
        Ok(V1KnowledgeSearchResponse::from_page(page))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V1KnowledgeSearchError {
    InvalidRequest,
    AccessDenied,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}
impl V1KnowledgeSearchError {
    pub const fn public_error(self) -> PublicKnowledgeError {
        match self {
            Self::InvalidRequest => PublicKnowledgeError::InvalidRequest,
            Self::AccessDenied => PublicKnowledgeError::AccessDenied,
            Self::IndexStale => PublicKnowledgeError::IndexStale,
            Self::StorageUnavailable => PublicKnowledgeError::StorageUnavailable,
            Self::CorruptedProjection => PublicKnowledgeError::CorruptedProjection,
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRequest => "v1_knowledge_search.invalid_request",
            Self::AccessDenied => "v1_knowledge_search.access_denied",
            Self::IndexStale => "v1_knowledge_search.index_stale",
            Self::StorageUnavailable => "v1_knowledge_search.storage_unavailable",
            Self::CorruptedProjection => "v1_knowledge_search.corrupted_projection",
        }
    }
    const fn from_usecase(error: SearchKnowledgeError) -> Self {
        match error {
            SearchKnowledgeError::AccessDenied => Self::AccessDenied,
            SearchKnowledgeError::IndexStale => Self::IndexStale,
            SearchKnowledgeError::StorageUnavailable => Self::StorageUnavailable,
            SearchKnowledgeError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
