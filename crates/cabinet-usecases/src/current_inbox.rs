use crate::{
    authoritative_document_query::{
        GetAuthoritativeDocumentRevisionError, GetAuthoritativeDocumentRevisionInput,
        GetAuthoritativeDocumentRevisionUsecase,
    },
    list_inbox::{InboxItem, ListInboxError, ListInboxInput, ListInboxUsecase},
};
use cabinet_domain::{
    capture_note::CaptureMetadataRevision,
    document::{DocumentId, DocumentTitle},
    workspace::WorkspaceId,
};
use cabinet_ports::{
    capture_inbox_metadata::CaptureInboxMetadataRepositoryPort,
    capture_inbox_query::CaptureInboxMetadataPageReader,
    committed_version_record_reader::CommittedVersionRecordReader,
    current_document_version::CurrentDocumentVersionPointerPort,
    document_existence::DocumentExistenceReader,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentInboxError {
    InvalidInput,
    NotFound,
    StaleRevision,
    CacheLimitExceeded,
    Unavailable,
    CorruptedData,
}

pub struct CurrentInboxDocumentInput {
    workspace_id: String,
    document_id: String,
    expected_revision: u64,
}
impl CurrentInboxDocumentInput {
    pub fn new(workspace: &str, document: &str, revision: u64) -> Self {
        Self {
            workspace_id: workspace.into(),
            document_id: document.into(),
            expected_revision: revision,
        }
    }
}
pub struct CurrentInboxDocument {
    document_id: DocumentId,
    title: DocumentTitle,
}
impl CurrentInboxDocument {
    pub fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub fn title(&self) -> &DocumentTitle {
        &self.title
    }
}
pub struct CurrentInboxItem {
    item: InboxItem,
    title: DocumentTitle,
}
impl CurrentInboxItem {
    pub fn item(&self) -> &InboxItem {
        &self.item
    }
    pub fn title(&self) -> &DocumentTitle {
        &self.title
    }
}
pub struct ListCurrentInboxOutput {
    items: Vec<CurrentInboxItem>,
    next_cursor: Option<String>,
}
impl ListCurrentInboxOutput {
    pub fn items(&self) -> &[CurrentInboxItem] {
        &self.items
    }
    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}
pub struct ReadCurrentInboxDocumentUsecase;
impl ReadCurrentInboxDocumentUsecase {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        &self,
        input: CurrentInboxDocumentInput,
        metadata: &impl CaptureInboxMetadataRepositoryPort,
        documents: &impl DocumentExistenceReader,
        pointers: &impl CurrentDocumentVersionPointerPort,
        versions: &impl CommittedVersionRecordReader,
    ) -> Result<CurrentInboxDocument, CurrentInboxError> {
        let workspace =
            WorkspaceId::new(&input.workspace_id).map_err(|_| CurrentInboxError::InvalidInput)?;
        let document =
            DocumentId::new(&input.document_id).map_err(|_| CurrentInboxError::InvalidInput)?;
        let revision = CaptureMetadataRevision::new(input.expected_revision)
            .map_err(|_| CurrentInboxError::InvalidInput)?;
        let current = metadata
            .load_current(&workspace, &document)
            .map_err(|_| CurrentInboxError::Unavailable)?
            .ok_or(CurrentInboxError::NotFound)?;
        if current.facts().document_id() != &document {
            return Err(CurrentInboxError::CorruptedData);
        }
        if current.revision() != revision {
            return Err(CurrentInboxError::StaleRevision);
        }
        let title = read_title(&workspace, &document, documents, pointers, versions)?;
        Ok(CurrentInboxDocument {
            document_id: document,
            title,
        })
    }
}
pub struct ListCurrentInboxUsecase;
impl ListCurrentInboxUsecase {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        &self,
        input: ListInboxInput,
        index: &impl CaptureInboxMetadataPageReader,
        documents: &impl DocumentExistenceReader,
        pointers: &impl CurrentDocumentVersionPointerPort,
        versions: &impl CommittedVersionRecordReader,
    ) -> Result<ListCurrentInboxOutput, CurrentInboxError> {
        let workspace =
            WorkspaceId::new(input.workspace_id()).map_err(|_| CurrentInboxError::InvalidInput)?;
        let page = ListInboxUsecase::new()
            .execute(input, index, pointers)
            .map_err(|error| match error {
                ListInboxError::InvalidInput => CurrentInboxError::InvalidInput,
                ListInboxError::CacheLimitExceeded => CurrentInboxError::CacheLimitExceeded,
                _ => CurrentInboxError::Unavailable,
            })?;
        let mut items = Vec::with_capacity(page.items().len());
        for item in page.items() {
            match read_title(
                &workspace,
                item.document_id(),
                documents,
                pointers,
                versions,
            ) {
                Ok(title) => items.push(CurrentInboxItem {
                    item: item.clone(),
                    title,
                }),
                Err(CurrentInboxError::NotFound) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(ListCurrentInboxOutput {
            items,
            next_cursor: page.next_cursor().map(str::to_string),
        })
    }
}

// Current existence is a separate authority from retained pointers/history.
// The single exact committed revision supplies the canonical first-line title;
// no history enumeration or body/path crosses this query's output boundary.
fn read_title(
    workspace: &WorkspaceId,
    document: &DocumentId,
    documents: &impl DocumentExistenceReader,
    pointers: &impl CurrentDocumentVersionPointerPort,
    versions: &impl CommittedVersionRecordReader,
) -> Result<DocumentTitle, CurrentInboxError> {
    if !documents
        .exists(workspace, document)
        .map_err(|_| CurrentInboxError::Unavailable)?
    {
        return Err(CurrentInboxError::NotFound);
    }
    let current = GetAuthoritativeDocumentRevisionUsecase::new()
        .execute(
            GetAuthoritativeDocumentRevisionInput::current(workspace.as_str(), document.as_str()),
            pointers,
            versions,
        )
        .map_err(|error| match error {
            GetAuthoritativeDocumentRevisionError::InvalidInput => CurrentInboxError::InvalidInput,
            GetAuthoritativeDocumentRevisionError::StorageUnavailable => {
                CurrentInboxError::Unavailable
            }
            _ => CurrentInboxError::CorruptedData,
        })?;
    if current.record().document_id() != document {
        return Err(CurrentInboxError::CorruptedData);
    }
    Ok(DocumentTitle::from_markdown_body(
        current.record().snapshot().body(),
    ))
}
