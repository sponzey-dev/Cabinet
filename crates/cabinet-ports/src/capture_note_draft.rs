use cabinet_domain::capture_note::CaptureFacts;
use cabinet_domain::document::DocumentBody;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteDraft {
    facts: CaptureFacts,
    body: DocumentBody,
}

impl CaptureNoteDraft {
    pub const fn new(facts: CaptureFacts, body: DocumentBody) -> Self {
        Self { facts, body }
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }

    pub const fn body(&self) -> &DocumentBody {
        &self.body
    }
}

pub trait CaptureNoteDraftPort {
    fn save_draft(
        &mut self,
        workspace: &WorkspaceId,
        draft: CaptureNoteDraft,
    ) -> Result<(), CaptureNoteDraftError>;
    fn load_draft(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Option<CaptureNoteDraft>, CaptureNoteDraftError>;
    fn discard_draft(&mut self, workspace: &WorkspaceId) -> Result<(), CaptureNoteDraftError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteDraftError {
    StorageUnavailable,
    CorruptedRecord,
}
