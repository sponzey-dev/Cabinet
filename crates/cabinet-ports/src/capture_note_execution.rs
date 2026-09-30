use cabinet_domain::capture_note::CaptureFacts;
use cabinet_domain::document::DocumentBody;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteDocumentCommitRequest {
    workspace_id: WorkspaceId,
    facts: CaptureFacts,
    body: DocumentBody,
}

impl CaptureNoteDocumentCommitRequest {
    pub const fn new(workspace_id: WorkspaceId, facts: CaptureFacts, body: DocumentBody) -> Self {
        Self {
            workspace_id,
            facts,
            body,
        }
    }

    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }

    pub const fn body(&self) -> &DocumentBody {
        &self.body
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteCommittedDocument {
    version_id: VersionId,
    revision_number: DocumentRevisionNumber,
}

impl CaptureNoteCommittedDocument {
    pub const fn new(version_id: VersionId, revision_number: DocumentRevisionNumber) -> Self {
        Self {
            version_id,
            revision_number,
        }
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }

    pub const fn revision_number(&self) -> DocumentRevisionNumber {
        self.revision_number
    }
}

pub trait CaptureNoteDocumentCommitPort {
    fn commit_canonical_markdown(
        &mut self,
        request: CaptureNoteDocumentCommitRequest,
    ) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError>;
}

pub trait CaptureNoteProjectionHandoffPort {
    fn handoff_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<(), CaptureNoteExecutionError>;
}

pub trait CaptureNoteCanonicalReadbackPort {
    fn verify_canonical_readback(
        &self,
        workspace_id: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteCanonicalReadback {
    Verified,
    Missing,
    Mismatched,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteExecutionError {
    CommitUnavailable,
    HandoffUnavailable,
    ReadbackUnavailable,
    CorruptedRecord,
}

impl CaptureNoteExecutionError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::CommitUnavailable => "capture_note_execution.commit_unavailable",
            Self::HandoffUnavailable => "capture_note_execution.handoff_unavailable",
            Self::ReadbackUnavailable => "capture_note_execution.readback_unavailable",
            Self::CorruptedRecord => "capture_note_execution.corrupted_record",
        }
    }
}
