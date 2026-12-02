use cabinet_domain::document::{DocumentBody, DocumentId, DocumentMetadata, DocumentPath};
use cabinet_domain::version::CurrentDocumentSnapshot;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentDocumentRecord {
    metadata: DocumentMetadata,
    snapshot: CurrentDocumentSnapshot,
    created_at_epoch_ms: Option<u64>,
}

impl CurrentDocumentRecord {
    pub fn new(
        metadata: DocumentMetadata,
        snapshot: CurrentDocumentSnapshot,
    ) -> Result<Self, DocumentRepositoryError> {
        if metadata.id() != snapshot.document_id() {
            return Err(DocumentRepositoryError::MismatchedDocumentIdentity);
        }

        Ok(Self {
            metadata,
            snapshot,
            created_at_epoch_ms: None,
        })
    }

    pub fn with_created_at_epoch_ms(mut self, value: u64) -> Result<Self, DocumentRepositoryError> {
        if value == 0 {
            return Err(DocumentRepositoryError::CorruptedMetadata);
        }
        self.created_at_epoch_ms = Some(value);
        Ok(self)
    }

    pub fn metadata(&self) -> &DocumentMetadata {
        &self.metadata
    }

    pub fn snapshot(&self) -> &CurrentDocumentSnapshot {
        &self.snapshot
    }

    pub fn document_id(&self) -> &DocumentId {
        self.metadata.id()
    }

    pub fn path(&self) -> &DocumentPath {
        self.metadata.path()
    }

    pub fn body(&self) -> &DocumentBody {
        self.snapshot.body()
    }

    pub const fn created_at_epoch_ms(&self) -> Option<u64> {
        self.created_at_epoch_ms
    }
}

pub trait DocumentRepository {
    fn put_current(
        &mut self,
        workspace_id: &WorkspaceId,
        record: CurrentDocumentRecord,
    ) -> Result<(), DocumentRepositoryError>;

    fn get_current_by_id(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Option<CurrentDocumentRecord>, DocumentRepositoryError>;

    fn get_current_by_path(
        &self,
        workspace_id: &WorkspaceId,
        path: &DocumentPath,
    ) -> Result<Option<CurrentDocumentRecord>, DocumentRepositoryError>;

    fn delete_current(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<(), DocumentRepositoryError>;
}

pub struct CurrentDocumentPage {
    records: Vec<CurrentDocumentRecord>,
    next_cursor: Option<String>,
}

impl CurrentDocumentPage {
    pub fn new(records: Vec<CurrentDocumentRecord>, next_cursor: Option<String>) -> Self {
        Self {
            records,
            next_cursor,
        }
    }

    pub fn records(&self) -> &[CurrentDocumentRecord] {
        &self.records
    }

    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}

pub trait CurrentDocumentReader {
    fn list_current_documents(
        &self,
        workspace_id: &WorkspaceId,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CurrentDocumentPage, DocumentRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentRepositoryError {
    MismatchedDocumentIdentity,
    StorageUnavailable,
    CorruptedMetadata,
    Conflict,
}

impl DocumentRepositoryError {
    pub fn code(self) -> &'static str {
        match self {
            Self::MismatchedDocumentIdentity => "document_repository.mismatched_document_identity",
            Self::StorageUnavailable => "document_repository.storage_unavailable",
            Self::CorruptedMetadata => "document_repository.corrupted_metadata",
            Self::Conflict => "document_repository.conflict",
        }
    }
}
