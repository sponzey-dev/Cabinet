use cabinet_domain::capture_note::{CaptureFacts, CaptureOrigin, CaptureTimestamp};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_journal::{
    CaptureNoteJournalClaim, CaptureNoteJournalError, CaptureNoteJournalPort,
    CaptureNoteJournalRecord,
};
use cabinet_usecases::claim_capture_note::{
    CaptureNoteClaimError, CaptureNoteClaimInput, CaptureNoteClaimOutcomeKind,
    ClaimCaptureNoteUsecase,
};

#[derive(Default)]
struct FakeJournal {
    record: Option<CaptureNoteJournalRecord>,
    unavailable: bool,
}

impl CaptureNoteJournalPort for FakeJournal {
    fn claim(
        &mut self,
        record: CaptureNoteJournalRecord,
    ) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError> {
        if self.unavailable {
            return Err(CaptureNoteJournalError::StorageUnavailable);
        }
        match self.record.clone() {
            Some(existing) => Ok(CaptureNoteJournalClaim::Existing(existing)),
            None => {
                self.record = Some(record);
                Ok(CaptureNoteJournalClaim::Claimed)
            }
        }
    }
}

fn input(document_id: &str, captured_at: i64) -> CaptureNoteClaimInput {
    CaptureNoteClaimInput::new(
        "workspace-1",
        CaptureFacts::new(
            DocumentOperationId::new("capture-operation-1").expect("operation"),
            DocumentId::new(document_id).expect("document"),
            CaptureTimestamp::new(captured_at).expect("timestamp"),
            CaptureOrigin::StatusBar,
        ),
    )
}

#[test]
fn claims_facts_once_and_replays_the_same_document_time_and_origin() {
    let usecase = ClaimCaptureNoteUsecase::new();
    let mut journal = FakeJournal::default();

    let claimed = usecase
        .execute(input("document-1", 42), &mut journal)
        .expect("claim");
    assert_eq!(claimed.kind(), CaptureNoteClaimOutcomeKind::Claimed);
    assert_eq!(claimed.facts().document_id().as_str(), "document-1");

    let replayed = usecase
        .execute(input("document-1", 42), &mut journal)
        .expect("replay");
    assert_eq!(replayed.kind(), CaptureNoteClaimOutcomeKind::Replayed);
    assert_eq!(replayed.facts(), claimed.facts());
}

#[test]
fn rejects_reuse_of_an_operation_with_different_immutable_facts() {
    let usecase = ClaimCaptureNoteUsecase::new();
    let mut journal = FakeJournal::default();

    usecase
        .execute(input("document-1", 42), &mut journal)
        .expect("claim");

    assert_eq!(
        usecase.execute(input("document-2", 42), &mut journal),
        Err(CaptureNoteClaimError::OperationConflict),
    );
    assert_eq!(
        usecase.execute(input("document-1", 43), &mut journal),
        Err(CaptureNoteClaimError::OperationConflict),
    );
}

#[test]
fn keeps_storage_failure_typed_and_does_not_return_partial_success() {
    let usecase = ClaimCaptureNoteUsecase::new();
    let mut journal = FakeJournal {
        unavailable: true,
        ..FakeJournal::default()
    };

    assert_eq!(
        usecase.execute(input("document-1", 42), &mut journal),
        Err(CaptureNoteClaimError::JournalUnavailable),
    );
    assert!(journal.record.is_none());
}

#[test]
fn journal_record_keeps_workspace_and_facts_together() {
    let record = CaptureNoteJournalRecord::new(
        WorkspaceId::new("workspace-1").expect("workspace"),
        input("document-1", 42).facts().clone(),
    );

    assert_eq!(record.workspace_id().as_str(), "workspace-1");
    assert_eq!(record.facts().origin(), CaptureOrigin::StatusBar);
}
