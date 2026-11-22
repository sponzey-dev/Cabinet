use cabinet_domain::capture_note::{
    CaptureInboxMetadata, CaptureInboxStatus, CaptureMetadataRevision, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_query::{CaptureInboxMetadataPageReader, CaptureInboxQueryError};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;

const MAX_PAGE_SIZE: usize = 100;

pub struct ListInboxInput {
    workspace_id: String,
    cursor: Option<String>,
    status: Option<CaptureInboxStatus>,
    limit: usize,
}
impl ListInboxInput {
    pub fn workspace_id(&self) -> &str { &self.workspace_id }
    pub fn new(
        workspace_id: &str,
        cursor: Option<&str>,
        status: Option<CaptureInboxStatus>,
        limit: usize,
    ) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            cursor: cursor.map(str::to_string),
            status,
            limit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxItem {
    document_id: DocumentId,
    captured_at: CaptureTimestamp,
    status: CaptureInboxStatus,
    revision: CaptureMetadataRevision,
}
impl InboxItem {
    fn from_metadata(metadata: &CaptureInboxMetadata) -> Self {
        Self {
            document_id: metadata.facts().document_id().clone(),
            captured_at: metadata.facts().captured_at(),
            status: metadata.status(),
            revision: metadata.revision(),
        }
    }
    pub const fn captured_at(&self) -> CaptureTimestamp {
        self.captured_at
    }
    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub const fn status(&self) -> CaptureInboxStatus {
        self.status
    }
    pub const fn revision(&self) -> CaptureMetadataRevision {
        self.revision
    }
}

pub struct ListInboxOutput {
    items: Vec<InboxItem>,
    next_cursor: Option<String>,
}
impl ListInboxOutput {
    pub fn items(&self) -> &[InboxItem] {
        &self.items
    }
    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListInboxError {
    InvalidInput,
    CacheLimitExceeded,
    IndexUnavailable,
    CurrentCatalogUnavailable,
}

pub struct ListInboxUsecase;
impl ListInboxUsecase {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute<I: CaptureInboxMetadataPageReader, P: CurrentDocumentVersionPointerPort>(
        &self,
        input: ListInboxInput,
        index: &I,
        pointers: &P,
    ) -> Result<ListInboxOutput, ListInboxError> {
        let workspace =
            WorkspaceId::new(&input.workspace_id).map_err(|_| ListInboxError::InvalidInput)?;
        if input.limit == 0 || input.limit > MAX_PAGE_SIZE {
            return Err(ListInboxError::InvalidInput);
        }
        let page = index
            .list_inbox_metadata(
                &workspace,
                input.cursor.as_deref(),
                input.status,
                input.limit,
            )
            .map_err(map_index_error)?;
        if page.records().len() > input.limit {
            return Err(ListInboxError::IndexUnavailable);
        }
        if page.records().windows(2).any(|pair| {
            pair[0].facts().captured_at().as_unix_millis()
                < pair[1].facts().captured_at().as_unix_millis()
        }) {
            return Err(ListInboxError::IndexUnavailable);
        }
        let mut items = Vec::with_capacity(page.records().len());
        for metadata in page.records() {
            let current = pointers
                .load_current_version(&workspace, metadata.facts().document_id())
                .map_err(|_| ListInboxError::CurrentCatalogUnavailable)?;
            if current.is_some() {
                items.push(InboxItem::from_metadata(metadata));
            }
        }
        Ok(ListInboxOutput {
            items,
            next_cursor: page.next_cursor().map(str::to_string),
        })
    }
}
fn map_index_error(error: CaptureInboxQueryError) -> ListInboxError {
    match error {
        CaptureInboxQueryError::LimitExceeded => ListInboxError::CacheLimitExceeded,
        _ => ListInboxError::IndexUnavailable,
    }
}
