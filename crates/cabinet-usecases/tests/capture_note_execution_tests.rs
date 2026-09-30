use cabinet_domain::capture_note::{
    CaptureFacts, CaptureInboxMetadata, CaptureMetadataRevision, CaptureNoteOperationState as S,
    CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataCreate,
    CaptureInboxMetadataRepositoryError, CaptureInboxMetadataRepositoryPort,
};
use cabinet_ports::capture_note_execution::{
    CaptureNoteCanonicalReadback, CaptureNoteCanonicalReadbackPort, CaptureNoteCommittedDocument,
    CaptureNoteDocumentCommitPort, CaptureNoteDocumentCommitRequest, CaptureNoteExecutionError,
    CaptureNoteProjectionHandoffPort,
};
use cabinet_ports::capture_note_journal::{
    CaptureNoteJournalClaim, CaptureNoteJournalError, CaptureNoteJournalPort,
    CaptureNoteJournalRecord,
};
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace as Cas, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError,
    CaptureNoteOperationStateUpsert,
};
use cabinet_usecases::capture_note_execution::{
    CaptureNoteError, CaptureNoteInput, CaptureNoteUsecase,
};

#[derive(Default)]
struct Journal {
    record: Option<CaptureNoteJournalRecord>,
}
impl CaptureNoteJournalPort for Journal {
    fn claim(
        &mut self,
        value: CaptureNoteJournalRecord,
    ) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError> {
        match self.record.clone() {
            Some(existing) => Ok(CaptureNoteJournalClaim::Existing(existing)),
            None => {
                self.record = Some(value);
                Ok(CaptureNoteJournalClaim::Claimed)
            }
        }
    }
}

#[derive(Default)]
struct State {
    record: Option<CaptureNoteOperationStateRecord>,
}
impl CaptureNoteOperationStatePort for State {
    fn create(
        &mut self,
        value: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        match self.record.clone() {
            Some(existing) => Ok(CaptureNoteOperationStateUpsert::Existing(existing)),
            None => {
                self.record = Some(value);
                Ok(CaptureNoteOperationStateUpsert::Created)
            }
        }
    }
    fn load(
        &self,
        _: &WorkspaceId,
        _: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError>
    {
        Ok(self.record.clone())
    }
    fn compare_and_replace(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentOperationId,
        expected: S,
        replacement: CaptureNoteOperationStateRecord,
    ) -> Result<Cas, CaptureNoteOperationStateRepositoryError> {
        match self.record.as_ref() {
            Some(current) if current.state() == expected => {
                self.record = Some(replacement);
                Ok(Cas::Applied)
            }
            Some(_) => Ok(Cas::StaleState),
            None => Ok(Cas::Missing),
        }
    }
}

#[derive(Default)]
struct Metadata {
    value: Option<CaptureInboxMetadata>,
    create_fails: bool,
}
impl CaptureInboxMetadataRepositoryPort for Metadata {
    fn create_pending(
        &mut self,
        _: &WorkspaceId,
        value: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        if self.create_fails {
            return Err(CaptureInboxMetadataRepositoryError::StorageUnavailable);
        }
        match self.value.clone() {
            Some(existing) => Ok(CaptureInboxMetadataCreate::Existing(existing)),
            None => {
                self.value = Some(value);
                Ok(CaptureInboxMetadataCreate::Created)
            }
        }
    }
    fn load_current(
        &self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        Ok(self.value.clone())
    }
    fn compare_and_replace(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: CaptureMetadataRevision,
        _: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError> {
        unreachable!()
    }
}

#[derive(Default)]
struct Execution {
    handoff_fails: bool,
    readback_fails: bool,
}
impl CaptureNoteDocumentCommitPort for Execution {
    fn commit_canonical_markdown(
        &mut self,
        request: CaptureNoteDocumentCommitRequest,
    ) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError> {
        assert_eq!(request.body().as_str(), "# captured\ncontent");
        Ok(CaptureNoteCommittedDocument::new(
            VersionId::new("v1").unwrap(),
            DocumentRevisionNumber::new(1).unwrap(),
        ))
    }
}
impl CaptureNoteProjectionHandoffPort for Execution {
    fn handoff_projection(
        &mut self,
        _: &WorkspaceId,
        _: &CaptureFacts,
        _: &CaptureNoteCommittedDocument,
    ) -> Result<(), CaptureNoteExecutionError> {
        if self.handoff_fails {
            Err(CaptureNoteExecutionError::HandoffUnavailable)
        } else {
            Ok(())
        }
    }
}
impl CaptureNoteCanonicalReadbackPort for Execution {
    fn verify_canonical_readback(
        &self,
        _: &WorkspaceId,
        _: &CaptureFacts,
        _: &CaptureNoteCommittedDocument,
    ) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError> {
        Ok(if self.readback_fails {
            CaptureNoteCanonicalReadback::Missing
        } else {
            CaptureNoteCanonicalReadback::Verified
        })
    }
}

fn input() -> CaptureNoteInput {
    CaptureNoteInput::new(
        "workspace-1",
        CaptureFacts::new(
            DocumentOperationId::new("op-1").unwrap(),
            DocumentId::new("doc-1").unwrap(),
            CaptureTimestamp::new(42).unwrap(),
            CaptureOrigin::GlobalShortcut,
        ),
        "# captured\ncontent",
    )
}

#[test]
fn commits_metadata_handoff_and_readback_before_completed() {
    let mut journal = Journal::default();
    let mut state = State::default();
    let mut metadata = Metadata::default();
    let mut execution = Execution {
        handoff_fails: false,
        ..Execution::default()
    };
    let output = CaptureNoteUsecase::new()
        .execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution,
        )
        .unwrap();
    assert_eq!(output.document_id().as_str(), "doc-1");
    assert_eq!(state.record.unwrap().state(), S::Completed);
    assert!(metadata.value.is_some());
}

#[test]
fn post_commit_handoff_failure_returns_recovery_required_and_preserves_capture_identity() {
    let mut journal = Journal::default();
    let mut state = State::default();
    let mut metadata = Metadata::default();
    let mut execution = Execution {
        handoff_fails: true,
        ..Execution::default()
    };
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution
        ),
        Err(CaptureNoteError::RecoveryRequired)
    );
    let stored = state.record.unwrap();
    assert_eq!(stored.state(), S::RecoveryRequired);
    assert_eq!(
        stored
            .commit_receipt()
            .expect("durable commit receipt")
            .version_id()
            .as_str(),
        "v1"
    );
    assert_eq!(
        journal.record.unwrap().facts().document_id().as_str(),
        "doc-1"
    );
    assert!(metadata.value.is_some());
}

#[test]
fn rejects_empty_or_oversized_markdown_before_claiming_or_committing() {
    let mut journal = Journal::default();
    let mut state = State::default();
    let mut metadata = Metadata::default();
    let mut execution = Execution {
        handoff_fails: false,
        ..Execution::default()
    };
    let facts = input_facts();
    let empty = CaptureNoteInput::new("workspace-1", facts.clone(), " \n");
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            empty,
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution
        ),
        Err(CaptureNoteError::InvalidInput)
    );
    let oversize = CaptureNoteInput::new("workspace-1", facts, &"x".repeat(65_537));
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            oversize,
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution
        ),
        Err(CaptureNoteError::InvalidInput)
    );
    assert!(journal.record.is_none());
    assert!(state.record.is_none());
}

#[test]
fn metadata_or_readback_failure_after_commit_never_reports_success() {
    let mut metadata_journal = Journal::default();
    let mut metadata_state = State::default();
    let mut metadata = Metadata {
        create_fails: true,
        ..Metadata::default()
    };
    let mut metadata_execution = Execution::default();
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            input(),
            &mut metadata_journal,
            &mut metadata_state,
            &mut metadata,
            &mut metadata_execution
        ),
        Err(CaptureNoteError::RecoveryRequired)
    );
    assert_eq!(metadata_state.record.unwrap().state(), S::RecoveryRequired);

    let mut readback_journal = Journal::default();
    let mut readback_state = State::default();
    let mut readback_metadata = Metadata::default();
    let mut readback_execution = Execution {
        readback_fails: true,
        ..Execution::default()
    };
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            input(),
            &mut readback_journal,
            &mut readback_state,
            &mut readback_metadata,
            &mut readback_execution
        ),
        Err(CaptureNoteError::RecoveryRequired)
    );
    assert_eq!(readback_state.record.unwrap().state(), S::RecoveryRequired);
}

#[test]
fn capture_execution_resumes_recovery_from_durable_receipt_without_a_second_document_commit() {
    let mut journal = Journal::default();
    let mut state = State::default();
    let mut metadata = Metadata::default();
    let mut execution = Execution {
        handoff_fails: true,
        ..Execution::default()
    };
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution
        ),
        Err(CaptureNoteError::RecoveryRequired)
    );
    execution.handoff_fails = false;
    CaptureNoteUsecase::new()
        .execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution,
        )
        .expect("resumed");
    assert_eq!(state.record.unwrap().state(), S::Completed);
}

fn input_facts() -> CaptureFacts {
    CaptureFacts::new(
        DocumentOperationId::new("op-1").unwrap(),
        DocumentId::new("doc-1").unwrap(),
        CaptureTimestamp::new(42).unwrap(),
        CaptureOrigin::GlobalShortcut,
    )
}
