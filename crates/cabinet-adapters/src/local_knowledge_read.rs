use cabinet_domain::{access_context::TrustedAccessContext, tool::ToolScope};
use cabinet_ports::{
    document_repository::{DocumentRepository, DocumentRepositoryError},
    knowledge_read::{
        KnowledgeCurrentDocument, KnowledgeDocumentMarkdown, KnowledgeReadPort,
        KnowledgeReadPortError,
    },
    knowledge_search::{KnowledgePresentationTitle, KnowledgeResourceHandle},
};

use crate::{
    durable_local_search_index::DurableLocalSearchIndex,
    local_document_repository::LocalDocumentRepository,
};

/// Local composition of opaque current-resource lookup and canonical document reading.
#[derive(Debug, Clone)]
pub struct LocalKnowledgeReadAdapter {
    search: DurableLocalSearchIndex,
    documents: LocalDocumentRepository,
}

impl LocalKnowledgeReadAdapter {
    pub fn new(search: DurableLocalSearchIndex, documents: LocalDocumentRepository) -> Self {
        Self { search, documents }
    }
}

impl KnowledgeReadPort for LocalKnowledgeReadAdapter {
    fn read_current(
        &self,
        context: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        if !context.allows(ToolScope::Read) {
            return Err(KnowledgeReadPortError::NotFound);
        }
        let document_id = self
            .search
            .resolve_current_resource(context.workspace(), resource)
            .map_err(map_search_error)?
            .ok_or(KnowledgeReadPortError::NotFound)?;
        let record = self
            .documents
            .get_current_by_id(context.workspace(), &document_id)
            .map_err(map_document_error)?
            .ok_or(KnowledgeReadPortError::NotFound)?;
        if !self
            .search
            .is_current_resource_fresh(
                context.workspace(),
                resource,
                &document_id,
                record.metadata().title().as_str(),
                record.body().as_str(),
            )
            .map_err(map_search_error)?
        {
            return Err(KnowledgeReadPortError::IndexStale);
        }
        let title = KnowledgePresentationTitle::new(record.metadata().title().as_str())
            .map_err(|_| KnowledgeReadPortError::CorruptedProjection)?;
        let markdown = KnowledgeDocumentMarkdown::new(record.body().as_str())
            .map_err(|_| KnowledgeReadPortError::CorruptedProjection)?;
        let source_revision = self
            .search
            .current_source_revision(context.workspace())
            .map_err(map_search_error)?;
        Ok(KnowledgeCurrentDocument::new(
            resource.clone(),
            title,
            markdown,
            source_revision,
        ))
    }
}

fn map_search_error(
    error: cabinet_ports::search_index::SearchIndexError,
) -> KnowledgeReadPortError {
    match error {
        cabinet_ports::search_index::SearchIndexError::StorageUnavailable => {
            KnowledgeReadPortError::StorageUnavailable
        }
        cabinet_ports::search_index::SearchIndexError::CorruptedIndex
        | cabinet_ports::search_index::SearchIndexError::InvalidQuery
        | cabinet_ports::search_index::SearchIndexError::InvalidLimit
        | cabinet_ports::search_index::SearchIndexError::InvalidSnippet => {
            KnowledgeReadPortError::CorruptedProjection
        }
    }
}

fn map_document_error(error: DocumentRepositoryError) -> KnowledgeReadPortError {
    match error {
        DocumentRepositoryError::StorageUnavailable => KnowledgeReadPortError::StorageUnavailable,
        DocumentRepositoryError::MismatchedDocumentIdentity
        | DocumentRepositoryError::CorruptedMetadata
        | DocumentRepositoryError::Conflict => KnowledgeReadPortError::CorruptedProjection,
    }
}
