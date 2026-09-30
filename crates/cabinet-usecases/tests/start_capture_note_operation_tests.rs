use cabinet_domain::capture_note::{
    CaptureFacts, CaptureNoteOperationState as S, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_journal::{
    CaptureNoteJournalClaim, CaptureNoteJournalError, CaptureNoteJournalPort,
    CaptureNoteJournalRecord,
};
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError,
    CaptureNoteOperationStateUpsert,
};
use cabinet_usecases::start_capture_note_operation::{
    StartCaptureNoteOperationError, StartCaptureNoteOperationInput,
    StartCaptureNoteOperationOutcomeKind, StartCaptureNoteOperationUsecase,
};

#[derive(Default)]
struct FakeJournal {
    record: Option<CaptureNoteJournalRecord>,
}
impl CaptureNoteJournalPort for FakeJournal {
    fn claim(
        &mut self,
        record: CaptureNoteJournalRecord,
    ) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError> {
        match self.record.clone() {
            Some(existing) => Ok(CaptureNoteJournalClaim::Existing(existing)),
            None => {
                self.record = Some(record);
                Ok(CaptureNoteJournalClaim::Claimed)
            }
        }
    }
}

struct FakeStatePort {
    record: Option<CaptureNoteOperationStateRecord>,
    unavailable: bool,
}
impl CaptureNoteOperationStatePort for FakeStatePort {
    fn create(
        &mut self,
        record: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        if self.unavailable {
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        match self.record.clone() {
            Some(existing) => Ok(CaptureNoteOperationStateUpsert::Existing(existing)),
            None => {
                self.record = Some(record);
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
        _: S,
        _: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStateRepositoryError>
    {
        unreachable!("not used")
    }
}

fn facts(document_id: &str) -> CaptureFacts {
    CaptureFacts::new(
        DocumentOperationId::new("capture-op-1").unwrap(),
        DocumentId::new(document_id).unwrap(),
        CaptureTimestamp::new(42).unwrap(),
        CaptureOrigin::StatusBar,
    )
}
fn input(document_id: &str) -> StartCaptureNoteOperationInput {
    StartCaptureNoteOperationInput::new("workspace-1", facts(document_id))
}

#[test]
fn starts_draft_state_after_claiming_immutable_facts() {
    let mut journal = FakeJournal::default();
    let mut state = FakeStatePort {
        record: None,
        unavailable: false,
    };
    let output = StartCaptureNoteOperationUsecase::new()
        .execute(input("document-1"), &mut journal, &mut state)
        .unwrap();
    assert_eq!(output.kind(), StartCaptureNoteOperationOutcomeKind::Started);
    assert_eq!(output.state(), S::Draft);
    assert_eq!(state.record.unwrap().facts(), &facts("document-1"));
}

#[test]
fn exact_replay_returns_existing_state_but_conflicting_facts_are_rejected() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut journal = FakeJournal {
        record: Some(CaptureNoteJournalRecord::new(
            workspace.clone(),
            facts("document-1"),
        )),
    };
    let mut state = FakeStatePort {
        record: Some(CaptureNoteOperationStateRecord::new(
            workspace,
            facts("document-1"),
            S::RecoveryRequired,
        )),
        unavailable: false,
    };
    let output = StartCaptureNoteOperationUsecase::new()
        .execute(input("document-1"), &mut journal, &mut state)
        .unwrap();
    assert_eq!(
        output.kind(),
        StartCaptureNoteOperationOutcomeKind::Replayed
    );
    assert_eq!(output.state(), S::RecoveryRequired);
    assert_eq!(
        StartCaptureNoteOperationUsecase::new().execute(
            input("document-2"),
            &mut journal,
            &mut state
        ),
        Err(StartCaptureNoteOperationError::OperationConflict)
    );
}

#[test]
fn state_persistence_failure_after_claim_requires_recovery() {
    let mut journal = FakeJournal::default();
    let mut state = FakeStatePort {
        record: None,
        unavailable: true,
    };
    assert_eq!(
        StartCaptureNoteOperationUsecase::new().execute(
            input("document-1"),
            &mut journal,
            &mut state
        ),
        Err(StartCaptureNoteOperationError::RecoveryRequired)
    );
    assert!(journal.record.is_some());
}
