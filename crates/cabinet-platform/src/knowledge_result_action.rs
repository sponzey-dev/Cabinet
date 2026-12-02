use cabinet_ports::knowledge_search::{
    KnowledgeResourceHandle, KnowledgeSearchResult, KnowledgeSourceKind,
};

/// Local-only next action selected from a typed knowledge-search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeResultAction {
    ReadCurrentMarkdown { resource: KnowledgeResourceHandle },
    OpenAssetMetadata { resource: KnowledgeResourceHandle },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeResultActionError {
    AssetMetadataIsNotMarkdown,
}

/// Routes asset metadata away from the document-only Markdown read boundary.
pub fn route_knowledge_result(result: &KnowledgeSearchResult) -> KnowledgeResultAction {
    match result.source_kind() {
        KnowledgeSourceKind::Document => KnowledgeResultAction::ReadCurrentMarkdown {
            resource: result.resource().clone(),
        },
        KnowledgeSourceKind::AssetMetadata => KnowledgeResultAction::OpenAssetMetadata {
            resource: result.resource().clone(),
        },
    }
}

/// Extracts only a document action for the document-only current Markdown read boundary.
pub fn document_markdown_resource(
    action: &KnowledgeResultAction,
) -> Result<&KnowledgeResourceHandle, KnowledgeResultActionError> {
    match action {
        KnowledgeResultAction::ReadCurrentMarkdown { resource } => Ok(resource),
        KnowledgeResultAction::OpenAssetMetadata { .. } => {
            Err(KnowledgeResultActionError::AssetMetadataIsNotMarkdown)
        }
    }
}
