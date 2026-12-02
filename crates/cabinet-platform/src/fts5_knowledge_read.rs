use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_domain::{access_context::TrustedAccessContext, tool::ToolScope};
use cabinet_ports::{
    document_repository::{DocumentRepository, DocumentRepositoryError},
    knowledge_read::{
        KnowledgeCurrentDocument, KnowledgeDocumentMarkdown, KnowledgeReadPort,
        KnowledgeReadPortError,
    },
    knowledge_search::{
        KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSearchPortError,
    },
};

use crate::fts5_search_index::Fts5SearchIndex;

/// Selected FTS5 resource lookup composed with canonical current Markdown reads.
pub struct Fts5KnowledgeReadAdapter {
    search: Fts5SearchIndex,
    documents: LocalDocumentRepository,
}
impl Fts5KnowledgeReadAdapter {
    pub fn new(search: Fts5SearchIndex, documents: LocalDocumentRepository) -> Self {
        Self { search, documents }
    }
}
impl KnowledgeReadPort for Fts5KnowledgeReadAdapter {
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
            .resolve_document_resource(context.workspace(), resource)
            .map_err(map_search)?
            .ok_or(KnowledgeReadPortError::NotFound)?;
        let record = self
            .documents
            .get_current_by_id(context.workspace(), &document_id)
            .map_err(map_document)?
            .ok_or(KnowledgeReadPortError::NotFound)?;
        Ok(KnowledgeCurrentDocument::new(
            resource.clone(),
            KnowledgePresentationTitle::new(record.metadata().title().as_str())
                .map_err(|_| KnowledgeReadPortError::CorruptedProjection)?,
            KnowledgeDocumentMarkdown::new(record.body().as_str())
                .map_err(|_| KnowledgeReadPortError::CorruptedProjection)?,
            self.search
                .current_source_revision(context.workspace())
                .map_err(map_search)?,
        ))
    }
}
fn map_search(error: KnowledgeSearchPortError) -> KnowledgeReadPortError {
    match error {
        KnowledgeSearchPortError::StorageUnavailable => KnowledgeReadPortError::StorageUnavailable,
        KnowledgeSearchPortError::AccessDenied | KnowledgeSearchPortError::IndexStale => {
            KnowledgeReadPortError::IndexStale
        }
        KnowledgeSearchPortError::CorruptedProjection => {
            KnowledgeReadPortError::CorruptedProjection
        }
    }
}
fn map_document(error: DocumentRepositoryError) -> KnowledgeReadPortError {
    match error {
        DocumentRepositoryError::StorageUnavailable => KnowledgeReadPortError::StorageUnavailable,
        _ => KnowledgeReadPortError::CorruptedProjection,
    }
}
