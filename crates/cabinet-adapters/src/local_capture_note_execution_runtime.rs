use std::path::PathBuf;

use cabinet_domain::capture_note::CaptureFacts;
use cabinet_domain::document::DocumentBodyPolicy;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
use cabinet_ports::capture_note_execution::{
    CaptureNoteCanonicalReadback, CaptureNoteCanonicalReadbackPort, CaptureNoteCommittedDocument,
    CaptureNoteDocumentCommitPort, CaptureNoteDocumentCommitRequest, CaptureNoteExecutionError,
    CaptureNoteProjectionHandoffPort,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
use cabinet_usecases::document::DocumentChangeEvent;
use cabinet_usecases::workspace_home_update::UpdateWorkspaceHomeProjectionUsecase;

use crate::local_capture_note_store::LocalCaptureNoteStore;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LocalCreateDocumentRevisionRuntime,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_workspace_home_projection::LocalWorkspaceHomeProjectionStore;

/// Bridges capture commits to the canonical revision and Home recent-document projections.
///
/// The create runtime owns the canonical revision/current projection. The later Home handoff is
/// idempotent and performs no second document write; failure remains recoverable by the capture
/// operation. Canonical readback compares against the still-pending private draft so recovery can
/// be verified after process restart without retaining or returning the body in a response.
pub struct LocalCaptureNoteExecutionRuntime {
    create: LocalCreateDocumentRevisionRuntime,
    current_documents: LocalDocumentRepository,
    current_versions: LocalCurrentDocumentVersionPointer,
    home_projection: LocalWorkspaceHomeProjectionStore,
    drafts: LocalCaptureNoteStore,
}

impl LocalCaptureNoteExecutionRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        Self {
            create: LocalCreateDocumentRevisionRuntime::new(app_data_root.clone(), body_policy),
            current_documents: LocalDocumentRepository::with_body_policy(
                app_data_root.clone().join("authoring-current"),
                body_policy,
            ),
            current_versions: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            home_projection: LocalWorkspaceHomeProjectionStore::new(app_data_root.clone()),
            drafts: LocalCaptureNoteStore::new(app_data_root),
        }
    }
}

impl CaptureNoteDocumentCommitPort for LocalCaptureNoteExecutionRuntime {
    fn commit_canonical_markdown(
        &mut self,
        request: CaptureNoteDocumentCommitRequest,
    ) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError> {
        let output = self
            .create
            .execute(CreateDocumentRevisionInput::new(
                request.facts().operation_id().as_str(),
                request.workspace_id().as_str(),
                request.facts().document_id().as_str(),
                request.body().as_str(),
                "quick-capture",
                "Quick capture",
            ))
            .map_err(|_| CaptureNoteExecutionError::CommitUnavailable)?;
        Ok(CaptureNoteCommittedDocument::new(
            output.version_id().clone(),
            output.revision_number(),
        ))
    }
}

impl CaptureNoteProjectionHandoffPort for LocalCaptureNoteExecutionRuntime {
    fn handoff_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<(), CaptureNoteExecutionError> {
        let current_version = self
            .current_versions
            .load_current_version(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        if current_version.as_ref() != Some(committed.version_id()) {
            return Err(CaptureNoteExecutionError::HandoffUnavailable);
        }
        let current = self
            .current_documents
            .get_current_by_id(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?
            .ok_or(CaptureNoteExecutionError::HandoffUnavailable)?;
        UpdateWorkspaceHomeProjectionUsecase::new(100)
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?
            .execute(
                DocumentChangeEvent::DocumentCreated {
                    workspace_id: workspace_id.as_str().to_string(),
                    document_id: facts.document_id().as_str().to_string(),
                    version_id: committed.version_id().as_str().to_string(),
                    title: current.metadata().title().as_str().to_string(),
                    path: current.path().as_str().to_string(),
                },
                &self.current_documents,
                &mut self.home_projection,
            )
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        Ok(())
    }
}

impl CaptureNoteCanonicalReadbackPort for LocalCaptureNoteExecutionRuntime {
    fn verify_canonical_readback(
        &self,
        workspace_id: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError> {
        let expected_draft = self
            .drafts
            .load_draft(workspace_id)
            .map_err(|_| CaptureNoteExecutionError::ReadbackUnavailable)?;
        let Some(expected_draft) = expected_draft else {
            return Ok(CaptureNoteCanonicalReadback::Missing);
        };
        if expected_draft.facts() != facts {
            return Ok(CaptureNoteCanonicalReadback::Mismatched);
        }
        let current_version = self
            .current_versions
            .load_current_version(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::ReadbackUnavailable)?;
        if current_version.as_ref() != Some(committed.version_id()) {
            return Ok(CaptureNoteCanonicalReadback::Mismatched);
        }
        let current = self
            .current_documents
            .get_current_by_id(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::ReadbackUnavailable)?;
        Ok(match current {
            Some(current) if current.body() == expected_draft.body() => {
                CaptureNoteCanonicalReadback::Verified
            }
            Some(_) => CaptureNoteCanonicalReadback::Mismatched,
            None => CaptureNoteCanonicalReadback::Missing,
        })
    }
}
