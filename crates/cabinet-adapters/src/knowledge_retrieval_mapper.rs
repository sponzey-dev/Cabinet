use cabinet_domain::retrieval::{
    CitationSpan, RetrievalCandidate, RetrievalDecision, RetrievalFreshness,
    RetrievalSnippetReference, RetrievalSourceId, RetrievalSourceKind,
};
use cabinet_ports::knowledge_search::{KnowledgeSearchPage, KnowledgeSourceKind};

/// Maps the common v2 safe search result to the existing provider-neutral retrieval boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KnowledgeRetrievalMapper;

impl KnowledgeRetrievalMapper {
    pub const fn new() -> Self {
        Self
    }

    pub fn map_page(
        self,
        page: &KnowledgeSearchPage,
    ) -> Result<Vec<RetrievalCandidate>, KnowledgeRetrievalMapperError> {
        page.results().iter().map(Self::map_result).collect()
    }

    fn map_result(
        result: &cabinet_ports::knowledge_search::KnowledgeSearchResult,
    ) -> Result<RetrievalCandidate, KnowledgeRetrievalMapperError> {
        let source_id = RetrievalSourceId::new(result.resource().as_str())
            .map_err(|_| KnowledgeRetrievalMapperError::InvalidSafeResult)?;
        let citation = CitationSpan::new(
            source_id.clone(),
            result.citation().as_str(),
            0,
            result.snippet().as_str().len().max(1) as u32,
        )
        .map_err(|_| KnowledgeRetrievalMapperError::InvalidSafeResult)?;
        let snippet_reference =
            RetrievalSnippetReference::new(&format!("snippet:{}", result.resource().as_str()))
                .map_err(|_| KnowledgeRetrievalMapperError::InvalidSafeResult)?;
        RetrievalCandidate::new(
            source_id,
            match result.source_kind() {
                KnowledgeSourceKind::Document => RetrievalSourceKind::Document,
                KnowledgeSourceKind::AssetMetadata => RetrievalSourceKind::AssetMetadata,
            },
            RetrievalDecision::Allowed,
            citation,
            snippet_reference,
            RetrievalFreshness::Current,
            estimate_tokens(result.snippet().as_str()),
        )
        .map_err(|_| KnowledgeRetrievalMapperError::InvalidSafeResult)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRetrievalMapperError {
    InvalidSafeResult,
}

impl KnowledgeRetrievalMapperError {
    pub const fn code(self) -> &'static str {
        "knowledge_retrieval_mapper.invalid_safe_result"
    }
}

fn estimate_tokens(snippet: &str) -> u32 {
    ((snippet.len() as u32).saturating_add(3) / 4).max(1)
}
