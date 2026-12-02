use cabinet_domain::{access_context::TrustedAccessContext, document::DocumentId, tool::ToolScope};
use cabinet_ports::{
    document_repository::{DocumentRepository, DocumentRepositoryError},
    knowledge_related::{
        KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelatedPort,
        KnowledgeRelatedPortError, KnowledgeRelatedRequest, KnowledgeRelationKind,
    },
    knowledge_search::KnowledgePresentationTitle,
    link_index::{LinkIndex, LinkIndexError},
};

use crate::{
    durable_local_link_index::DurableLocalLinkIndex,
    durable_local_search_index::DurableLocalSearchIndex,
    local_document_repository::LocalDocumentRepository,
};

/// Local current-only relation adapter. Internal IDs never cross this adapter boundary.
#[derive(Debug, Clone)]
pub struct LocalKnowledgeRelatedAdapter {
    search: DurableLocalSearchIndex,
    links: DurableLocalLinkIndex,
    documents: LocalDocumentRepository,
}

impl LocalKnowledgeRelatedAdapter {
    pub fn new(
        search: DurableLocalSearchIndex,
        links: DurableLocalLinkIndex,
        documents: LocalDocumentRepository,
    ) -> Self {
        Self {
            search,
            links,
            documents,
        }
    }

    fn current_item(
        &self,
        context: &TrustedAccessContext,
        document_id: &DocumentId,
        kind: KnowledgeRelationKind,
    ) -> Result<Option<KnowledgeRelatedItem>, KnowledgeRelatedPortError> {
        let Some(resource) = self
            .search
            .resource_for_current_document(context.workspace(), document_id)
            .map_err(map_search_error)?
        else {
            return Ok(None);
        };
        let Some(document) = self
            .documents
            .get_current_by_id(context.workspace(), document_id)
            .map_err(map_document_error)?
        else {
            return Ok(None);
        };
        let title = KnowledgePresentationTitle::new(document.metadata().title().as_str())
            .map_err(|_| KnowledgeRelatedPortError::CorruptedProjection)?;
        Ok(Some(KnowledgeRelatedItem::new(resource, title, kind)))
    }
}

impl KnowledgeRelatedPort for LocalKnowledgeRelatedAdapter {
    fn list_current_related(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        if !context.allows(ToolScope::Read) {
            return Err(KnowledgeRelatedPortError::NotFound);
        }
        let requested_id = self
            .search
            .resolve_current_resource(context.workspace(), request.resource())
            .map_err(map_search_error)?
            .ok_or(KnowledgeRelatedPortError::NotFound)?;
        if self
            .documents
            .get_current_by_id(context.workspace(), &requested_id)
            .map_err(map_document_error)?
            .is_none()
        {
            return Err(KnowledgeRelatedPortError::NotFound);
        }
        let revision = self
            .links
            .current_relation_revision(context.workspace())
            .map_err(map_link_error)?;
        let outgoing = self
            .links
            .get_document_links(context.workspace(), &requested_id)
            .map_err(map_link_error)?
            .ok_or(KnowledgeRelatedPortError::IndexStale)?;
        let incoming = self
            .links
            .list_backlinks(context.workspace(), &requested_id)
            .map_err(map_link_error)?;
        let mut candidates = outgoing
            .backlinks()
            .iter()
            .map(|link| {
                (
                    link.target_document_id().clone(),
                    KnowledgeRelationKind::OutgoingLink,
                )
            })
            .collect::<Vec<_>>();
        candidates.extend(incoming.into_iter().map(|link| {
            (
                link.source_document_id().clone(),
                KnowledgeRelationKind::IncomingLink,
            )
        }));
        let mut items = Vec::new();
        for (document_id, kind) in candidates {
            if items.len() == request.limit() {
                break;
            }
            if let Some(item) = self.current_item(context, &document_id, kind)? {
                items.push(item);
            }
        }
        items.sort_by(|left, right| {
            (
                left.kind() as u8,
                left.title().as_str(),
                left.resource().as_str(),
            )
                .cmp(&(
                    right.kind() as u8,
                    right.title().as_str(),
                    right.resource().as_str(),
                ))
        });
        KnowledgeRelatedPage::new(items, revision)
            .map_err(|_| KnowledgeRelatedPortError::CorruptedProjection)
    }
}

fn map_search_error(
    error: cabinet_ports::search_index::SearchIndexError,
) -> KnowledgeRelatedPortError {
    match error {
        cabinet_ports::search_index::SearchIndexError::StorageUnavailable => {
            KnowledgeRelatedPortError::StorageUnavailable
        }
        _ => KnowledgeRelatedPortError::CorruptedProjection,
    }
}
fn map_link_error(error: LinkIndexError) -> KnowledgeRelatedPortError {
    match error {
        LinkIndexError::StorageUnavailable => KnowledgeRelatedPortError::StorageUnavailable,
        LinkIndexError::CorruptedProjection => KnowledgeRelatedPortError::IndexStale,
        _ => KnowledgeRelatedPortError::CorruptedProjection,
    }
}
fn map_document_error(error: DocumentRepositoryError) -> KnowledgeRelatedPortError {
    match error {
        DocumentRepositoryError::StorageUnavailable => {
            KnowledgeRelatedPortError::StorageUnavailable
        }
        _ => KnowledgeRelatedPortError::CorruptedProjection,
    }
}
