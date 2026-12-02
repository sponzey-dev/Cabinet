use cabinet_domain::capture_note::{CaptureFacts, CaptureOrigin, CaptureTimestamp};
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_execution::{
    CaptureNoteCanonicalReadback, CaptureNoteCanonicalReadbackPort, CaptureNoteCommittedDocument,
    CaptureNoteDocumentCommitPort, CaptureNoteDocumentCommitRequest, CaptureNoteExecutionError,
    CaptureNoteProjectionHandoffPort,
};

struct FakeExecution;

impl CaptureNoteDocumentCommitPort for FakeExecution {
    fn commit_canonical_markdown(
        &mut self,
        request: CaptureNoteDocumentCommitRequest,
    ) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError> {
        assert_eq!(request.body().as_str(), "# title\nbody");
        Ok(CaptureNoteCommittedDocument::new(
            VersionId::new("version-1").expect("version"),
            DocumentRevisionNumber::new(1).expect("revision"),
        ))
    }
}

impl CaptureNoteProjectionHandoffPort for FakeExecution {
    fn handoff_projection(
        &mut self,
        _workspace_id: &WorkspaceId,
        _facts: &CaptureFacts,
        _committed: &CaptureNoteCommittedDocument,
    ) -> Result<(), CaptureNoteExecutionError> {
        Ok(())
    }
}

impl CaptureNoteCanonicalReadbackPort for FakeExecution {
    fn verify_canonical_readback(
        &self,
        _workspace_id: &WorkspaceId,
        _facts: &CaptureFacts,
        _committed: &CaptureNoteCommittedDocument,
    ) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError> {
        Ok(CaptureNoteCanonicalReadback::Verified)
    }
}

fn request() -> CaptureNoteDocumentCommitRequest {
    CaptureNoteDocumentCommitRequest::new(
        WorkspaceId::new("workspace-1").expect("workspace"),
        CaptureFacts::new(
            DocumentOperationId::new("capture-op-1").expect("operation"),
            DocumentId::new("document-1").expect("document"),
            CaptureTimestamp::new(42).expect("time"),
            CaptureOrigin::GlobalShortcut,
        ),
        DocumentBody::new(
            "# title\r\nbody",
            DocumentBodyPolicy::new(65_536).expect("policy"),
        )
        .expect("body"),
    )
}

#[test]
fn commit_boundary_accepts_only_canonical_markdown_body_and_returns_version_identity() {
    let request = request();
    assert_eq!(request.facts().document_id().as_str(), "document-1");
    assert_eq!(request.body().as_str(), "# title\nbody");

    let committed = FakeExecution
        .commit_canonical_markdown(request)
        .expect("commit");
    assert_eq!(committed.version_id().as_str(), "version-1");
    assert_eq!(committed.revision_number().value(), 1);
}

#[test]
fn handoff_and_readback_are_separate_from_commit_and_return_typed_result() {
    let mut execution = FakeExecution;
    let request = request();
    let workspace = request.workspace_id().clone();
    let facts = request.facts().clone();
    let committed = execution
        .commit_canonical_markdown(request)
        .expect("commit");

    execution
        .handoff_projection(&workspace, &facts, &committed)
        .expect("handoff");
    assert_eq!(
        execution
            .verify_canonical_readback(&workspace, &facts, &committed)
            .expect("readback"),
        CaptureNoteCanonicalReadback::Verified
    );
}
