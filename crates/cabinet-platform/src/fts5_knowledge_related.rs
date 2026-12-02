use crate::fts5_search_index::Fts5SearchIndex;
use cabinet_adapters::{
    durable_local_link_index::DurableLocalLinkIndex,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_domain::{access_context::TrustedAccessContext, document::DocumentId, tool::ToolScope};
use cabinet_ports::{
    document_repository::{DocumentRepository, DocumentRepositoryError},
    knowledge_related::{
        KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelatedPort,
        KnowledgeRelatedPortError, KnowledgeRelatedRequest, KnowledgeRelationKind,
    },
    knowledge_search::{KnowledgePresentationTitle, KnowledgeSearchPortError},
    link_index::{LinkIndex, LinkIndexError},
};

/// Current relation projection using selected FTS5 opaque resource resolution.
pub struct Fts5KnowledgeRelatedAdapter {
    search: Fts5SearchIndex,
    links: DurableLocalLinkIndex,
    documents: LocalDocumentRepository,
}
impl Fts5KnowledgeRelatedAdapter {
    pub fn new(
        search: Fts5SearchIndex,
        links: DurableLocalLinkIndex,
        documents: LocalDocumentRepository,
    ) -> Self {
        Self {
            search,
            links,
            documents,
        }
    }
    fn item(
        &self,
        context: &TrustedAccessContext,
        id: &DocumentId,
        kind: KnowledgeRelationKind,
    ) -> Result<Option<KnowledgeRelatedItem>, KnowledgeRelatedPortError> {
        let Some(resource) = self
            .search
            .resource_for_document(context.workspace(), id)
            .map_err(map_search)?
        else {
            return Ok(None);
        };
        let Some(document) = self
            .documents
            .get_current_by_id(context.workspace(), id)
            .map_err(map_doc)?
        else {
            return Ok(None);
        };
        Ok(Some(KnowledgeRelatedItem::new(
            resource,
            KnowledgePresentationTitle::new(document.metadata().title().as_str())
                .map_err(|_| KnowledgeRelatedPortError::CorruptedProjection)?,
            kind,
        )))
    }
}
impl KnowledgeRelatedPort for Fts5KnowledgeRelatedAdapter {
    fn list_current_related(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        if !context.allows(ToolScope::Read) {
            return Err(KnowledgeRelatedPortError::NotFound);
        }
        let requested = self
            .search
            .resolve_document_resource(context.workspace(), request.resource())
            .map_err(map_search)?
            .ok_or(KnowledgeRelatedPortError::NotFound)?;
        if self
            .documents
            .get_current_by_id(context.workspace(), &requested)
            .map_err(map_doc)?
            .is_none()
        {
            return Err(KnowledgeRelatedPortError::NotFound);
        }
        let revision = self
            .links
            .current_relation_revision(context.workspace())
            .map_err(map_link)?;
        let outgoing = self
            .links
            .get_document_links(context.workspace(), &requested)
            .map_err(map_link)?
            .ok_or(KnowledgeRelatedPortError::IndexStale)?;
        let mut candidates = outgoing
            .backlinks()
            .iter()
            .map(|l| {
                (
                    l.target_document_id().clone(),
                    KnowledgeRelationKind::OutgoingLink,
                )
            })
            .collect::<Vec<_>>();
        candidates.extend(
            self.links
                .list_backlinks(context.workspace(), &requested)
                .map_err(map_link)?
                .into_iter()
                .map(|l| {
                    (
                        l.source_document_id().clone(),
                        KnowledgeRelationKind::IncomingLink,
                    )
                }),
        );
        let mut items = Vec::new();
        for (id, kind) in candidates {
            if items.len() == request.limit() {
                break;
            }
            if let Some(item) = self.item(context, &id, kind)? {
                items.push(item)
            }
        }
        items.sort_by(|a, b| {
            (a.kind() as u8, a.title().as_str(), a.resource().as_str()).cmp(&(
                b.kind() as u8,
                b.title().as_str(),
                b.resource().as_str(),
            ))
        });
        KnowledgeRelatedPage::new(items, revision)
            .map_err(|_| KnowledgeRelatedPortError::CorruptedProjection)
    }
}
fn map_search(e: KnowledgeSearchPortError) -> KnowledgeRelatedPortError {
    match e {
        KnowledgeSearchPortError::StorageUnavailable => {
            KnowledgeRelatedPortError::StorageUnavailable
        }
        KnowledgeSearchPortError::IndexStale => KnowledgeRelatedPortError::IndexStale,
        _ => KnowledgeRelatedPortError::CorruptedProjection,
    }
}
fn map_link(e: LinkIndexError) -> KnowledgeRelatedPortError {
    match e {
        LinkIndexError::StorageUnavailable => KnowledgeRelatedPortError::StorageUnavailable,
        LinkIndexError::CorruptedProjection => KnowledgeRelatedPortError::IndexStale,
        _ => KnowledgeRelatedPortError::CorruptedProjection,
    }
}
fn map_doc(e: DocumentRepositoryError) -> KnowledgeRelatedPortError {
    match e {
        DocumentRepositoryError::StorageUnavailable => {
            KnowledgeRelatedPortError::StorageUnavailable
        }
        _ => KnowledgeRelatedPortError::CorruptedProjection,
    }
}
