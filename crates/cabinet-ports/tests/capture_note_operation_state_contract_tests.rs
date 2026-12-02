use cabinet_domain::capture_note::{
    CaptureCommitReceipt, CaptureFacts, CaptureNoteOperationState as S, CaptureOrigin,
    CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError,
    CaptureNoteOperationStateUpsert,
};

#[derive(Default)]
struct FakeStateRepository {
    record: Option<CaptureNoteOperationStateRecord>,
}

impl CaptureNoteOperationStatePort for FakeStateRepository {
    fn create(
        &mut self,
        record: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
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
        _workspace_id: &WorkspaceId,
        _operation_id: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError>
    {
        Ok(self.record.clone())
    }

    fn compare_and_replace(
        &mut self,
        _workspace_id: &WorkspaceId,
        _operation_id: &DocumentOperationId,
        expected_state: S,
        replacement: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStateRepositoryError>
    {
        match self.record.as_ref() {
            None => Ok(CaptureNoteOperationStateCompareAndReplace::Missing),
            Some(current) if current.state() != expected_state => {
                Ok(CaptureNoteOperationStateCompareAndReplace::StaleState)
            }
            Some(_) => {
                self.record = Some(replacement);
                Ok(CaptureNoteOperationStateCompareAndReplace::Applied)
            }
        }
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

#[test]
fn operation_record_keeps_facts_and_lifecycle_state_together() {
    let state = record(S::RecoveryRequired).with_commit_receipt(CaptureCommitReceipt::new(
        VersionId::new("version-1").expect("version"),
        DocumentRevisionNumber::new(1).expect("revision"),
    ));

    assert_eq!(state.workspace_id().as_str(), "workspace-1");
    assert_eq!(state.facts().document_id().as_str(), "document-1");
    assert_eq!(state.state(), S::RecoveryRequired);
    assert_eq!(
        state
            .commit_receipt()
            .expect("receipt")
            .version_id()
            .as_str(),
        "version-1"
    );
}

#[test]
fn expected_state_compare_and_replace_preserves_recovery_for_safe_retry() {
    let mut repository = FakeStateRepository::default();
    assert_eq!(
        repository.create(record(S::Claiming)).expect("create"),
        CaptureNoteOperationStateUpsert::Created
    );

    assert_eq!(
        repository
            .compare_and_replace(
                record(S::Claiming).workspace_id(),
                record(S::Claiming).facts().operation_id(),
                S::Claiming,
                record(S::RecoveryRequired),
            )
            .expect("replace"),
        CaptureNoteOperationStateCompareAndReplace::Applied
    );
    assert_eq!(
        repository.record.expect("state").state(),
        S::RecoveryRequired
    );
}

#[test]
fn stale_state_and_missing_record_are_explicit_fail_closed_results() {
    let mut repository = FakeStateRepository::default();
    assert_eq!(
        repository
            .compare_and_replace(
                record(S::Draft).workspace_id(),
                record(S::Draft).facts().operation_id(),
                S::Draft,
                record(S::Validating),
            )
            .expect("missing"),
        CaptureNoteOperationStateCompareAndReplace::Missing
    );

    repository.create(record(S::Claiming)).expect("create");
    assert_eq!(
        repository
            .compare_and_replace(
                record(S::Claiming).workspace_id(),
                record(S::Claiming).facts().operation_id(),
                S::Draft,
                record(S::RecoveryRequired),
            )
            .expect("stale"),
        CaptureNoteOperationStateCompareAndReplace::StaleState
    );
}
