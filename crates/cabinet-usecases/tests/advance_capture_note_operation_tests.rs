use cabinet_domain::capture_note::{
    CaptureFacts, CaptureNoteEvent as E, CaptureNoteOperationSideEffect as Fx,
    CaptureNoteOperationState as S, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace as Cas, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError,
    CaptureNoteOperationStateUpsert,
};
use cabinet_usecases::advance_capture_note_operation::{
    AdvanceCaptureNoteOperationError, AdvanceCaptureNoteOperationInput,
    AdvanceCaptureNoteOperationUsecase,
};

struct FakeStatePort {
    record: Option<CaptureNoteOperationStateRecord>,
    stale: bool,
    unavailable: bool,
}

impl CaptureNoteOperationStatePort for FakeStatePort {
    fn create(
        &mut self,
        _record: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        unreachable!("not used")
    }

    fn load(
        &self,
        _workspace_id: &WorkspaceId,
        _operation_id: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError>
    {
        if self.unavailable {
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        Ok(self.record.clone())
    }

    fn compare_and_replace(
        &mut self,
        _workspace_id: &WorkspaceId,
        _operation_id: &DocumentOperationId,
        _expected_state: S,
        replacement: CaptureNoteOperationStateRecord,
    ) -> Result<Cas, CaptureNoteOperationStateRepositoryError> {
        if self.unavailable {
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        if self.stale {
            return Ok(Cas::StaleState);
        }
        self.record = Some(replacement);
        Ok(Cas::Applied)
    }
}

fn record(state: S) -> CaptureNoteOperationStateRecord {
    CaptureNoteOperationStateRecord::new(
        WorkspaceId::new("workspace-1").expect("workspace"),
        CaptureFacts::new(
            DocumentOperationId::new("capture-op-1").expect("operation"),
            DocumentId::new("document-1").expect("document"),
            CaptureTimestamp::new(42).expect("time"),
            CaptureOrigin::GlobalShortcut,
        ),
        state,
    )
}

fn input(event: E) -> AdvanceCaptureNoteOperationInput {
    AdvanceCaptureNoteOperationInput::new("workspace-1", "capture-op-1", event)
}

#[test]
fn commit_retry_event_rejects_a_durable_receipt_without_mutating_state() {
    use cabinet_domain::capture_note::CaptureCommitReceipt;
    use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
    let original = record(S::RecoveryRequired).with_commit_receipt(CaptureCommitReceipt::new(
        VersionId::new("v1").unwrap(),
        DocumentRevisionNumber::new(1).unwrap(),
    ));
    let mut port = FakeStatePort {
        record: Some(original.clone()),
        stale: false,
        unavailable: false,
    };
    assert_eq!(
        AdvanceCaptureNoteOperationUsecase::new()
            .execute(input(E::DocumentCommitRetryRequested), &mut port),
        Err(AdvanceCaptureNoteOperationError::InvalidTransition)
    );
    assert_eq!(port.record, Some(original));
}

#[test]
fn advances_durable_state_and_returns_the_domain_side_effect_request() {
    let usecase = AdvanceCaptureNoteOperationUsecase::new();
    let mut port = FakeStatePort {
        record: Some(record(S::RecoveryRequired)),
        stale: false,
        unavailable: false,
    };

    let output = usecase
        .execute(input(E::RepairRequested), &mut port)
        .expect("advance");
    assert_eq!(output.transition().next_state, S::SecuringProjectionHandoff);
    assert_eq!(output.transition().side_effect, Fx::RepairAndVerify);
    assert_eq!(
        port.record.expect("stored").state(),
        S::SecuringProjectionHandoff
    );
}

#[test]
fn maps_missing_stale_and_unavailable_state_without_executing_side_effects() {
    let usecase = AdvanceCaptureNoteOperationUsecase::new();
    let mut missing = FakeStatePort {
        record: None,
        stale: false,
        unavailable: false,
    };
    assert_eq!(
        usecase.execute(input(E::RepairRequested), &mut missing),
        Err(AdvanceCaptureNoteOperationError::NotFound)
    );

    let mut stale = FakeStatePort {
        record: Some(record(S::RecoveryRequired)),
        stale: true,
        unavailable: false,
    };
    assert_eq!(
        usecase.execute(input(E::RepairRequested), &mut stale),
        Err(AdvanceCaptureNoteOperationError::StaleState)
    );

    let mut unavailable = FakeStatePort {
        record: Some(record(S::RecoveryRequired)),
        stale: false,
        unavailable: true,
    };
    assert_eq!(
        usecase.execute(input(E::RepairRequested), &mut unavailable),
        Err(AdvanceCaptureNoteOperationError::StateUnavailable)
    );
}
