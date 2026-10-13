use cabinet_domain::capture_note::{
    CaptureCommitReceipt, CaptureFacts, CaptureInboxMetadata, CaptureMetadataRevision, CaptureNoteOperationState as S,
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
    checkpoint_observer: Option<std::rc::Rc<std::cell::RefCell<Option<S>>>>,
    acknowledged_record: Option<std::rc::Rc<std::cell::RefCell<Option<CaptureNoteOperationStateRecord>>>>,
    checkpoints: Vec<(S, S)>,
    created_checkpoints: Vec<S>,
    fail_state_read: bool,
    fail_next_precommit_write: bool,
    reject_next_precommit: Option<Cas>,
    fail_after_precommit_write: bool,
    fail_next_receipt_write: bool,
    fail_next_post_receipt_transition: bool,
    fail_after_metadata_intent_write: bool,
}
impl CaptureNoteOperationStatePort for State {
    fn create(
        &mut self,
        value: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        match self.record.clone() {
            Some(existing) => Ok(CaptureNoteOperationStateUpsert::Existing(existing)),
            None => {
                if value.state() == S::CommittingDocument {
                    if self.fail_next_precommit_write {
                        self.fail_next_precommit_write = false;
                        return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
                    }
                    if self.fail_after_precommit_write {
                        self.fail_after_precommit_write = false;
                        self.record = Some(value);
                        return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
                    }
                }
                self.created_checkpoints.push(value.state());
                if let Some(observer) = &self.checkpoint_observer {
                    *observer.borrow_mut() = Some(value.state());
                }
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
        if self.fail_state_read {
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        Ok(self.record.clone())
    }
    fn compare_and_replace(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentOperationId,
        expected: S,
        replacement: CaptureNoteOperationStateRecord,
    ) -> Result<Cas, CaptureNoteOperationStateRepositoryError> {
        if replacement.state() == S::CommittingDocument && replacement.commit_receipt().is_none() {
            if let Some(result) = self.reject_next_precommit.take() { return Ok(result); }
            if self.fail_after_precommit_write {
                self.fail_after_precommit_write = false;
                self.record = Some(replacement);
                return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
            }
        }
        if self.fail_next_precommit_write && replacement.state() == S::CommittingDocument
            && replacement.commit_receipt().is_none() {
            self.fail_next_precommit_write = false;
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        if self.fail_next_receipt_write && replacement.commit_receipt().is_some() {
            self.fail_next_receipt_write = false;
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        if self.fail_next_post_receipt_transition && replacement.state() == S::RecordingMetadata {
            self.fail_next_post_receipt_transition = false;
            return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
        }
        match self.record.as_ref() {
            Some(current) if current.state() == expected => {
                self.checkpoints.push((expected, replacement.state()));
                if let Some(observer) = &self.checkpoint_observer {
                    *observer.borrow_mut() = Some(replacement.state());
                }
                self.record = Some(replacement);
                if self.fail_after_metadata_intent_write
                    && self.record.as_ref().unwrap().state() == S::RecordingMetadata
                {
                    self.fail_after_metadata_intent_write = false;
                    return Err(CaptureNoteOperationStateRepositoryError::StorageUnavailable);
                }
                if let Some(observer) = &self.acknowledged_record {
                    *observer.borrow_mut() = self.record.clone();
                }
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
    acknowledged_record: Option<std::rc::Rc<std::cell::RefCell<Option<CaptureNoteOperationStateRecord>>>>,
}
impl CaptureInboxMetadataRepositoryPort for Metadata {
    fn create_pending(
        &mut self,
        _: &WorkspaceId,
        value: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        if let Some(observer) = &self.acknowledged_record {
            let checkpoint = observer.borrow();
            let checkpoint = checkpoint.as_ref().expect("acknowledged checkpoint before metadata I/O");
            assert_eq!(checkpoint.state(), S::RecordingMetadata);
            assert!(checkpoint.commit_receipt().is_some());
        }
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
    checkpoint_observer: Option<std::rc::Rc<std::cell::RefCell<Option<S>>>>,
    handoff_fails: bool,
    readback_fails: bool,
    fail_next_commit: bool,
    ambiguous_commit: bool,
    commit_calls: usize,
    canonical_writes: usize,
    committed_request: Option<CaptureNoteDocumentCommitRequest>,
}
impl CaptureNoteDocumentCommitPort for Execution {
    fn commit_canonical_markdown(
        &mut self,
        request: CaptureNoteDocumentCommitRequest,
    ) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError> {
        if let Some(observer) = &self.checkpoint_observer {
            assert_eq!(*observer.borrow(), Some(S::CommittingDocument),
                "canonical I/O requires the acknowledged precommit checkpoint first");
        }
        assert_eq!(request.body().as_str(), "# captured\ncontent");
        self.commit_calls += 1;
        let fail = self.fail_next_commit;
        self.fail_next_commit = false;
        if !fail || self.ambiguous_commit {
            if let Some(existing) = self.committed_request.as_ref() {
                assert_eq!(existing, &request, "only the exact operation may replay");
            } else {
                self.committed_request = Some(request);
                self.canonical_writes += 1;
            }
        }
        if fail {
            return Err(CaptureNoteExecutionError::CommitUnavailable);
        }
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
fn fresh_validated_capture_creates_the_commit_intent_without_a_redundant_draft_publication() {
    let mut journal = Journal::default();
    let observer = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut state = State { checkpoint_observer: Some(observer.clone()), ..State::default() };
    let mut metadata = Metadata::default();
    let mut execution = Execution { checkpoint_observer: Some(observer), ..Execution::default() };
    CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution).unwrap();
    assert_eq!(state.created_checkpoints, vec![S::CommittingDocument]);
    assert!(!state.checkpoints.contains(&(S::Draft, S::CommittingDocument)));
    assert_eq!(execution.canonical_writes, 1);
    assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
    assert!(state.record.as_ref().unwrap().commit_receipt().is_some());
}

#[test]
fn fresh_capture_publishes_receipt_and_metadata_intent_in_one_acknowledged_checkpoint() {
    let mut journal = Journal::default();
    let observer = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut state = State { acknowledged_record: Some(observer.clone()), ..State::default() };
    let mut metadata = Metadata { acknowledged_record: Some(observer), ..Metadata::default() };
    let mut execution = Execution::default();
    CaptureNoteUsecase::new()
        .execute(input(), &mut journal, &mut state, &mut metadata, &mut execution)
        .expect("fresh capture");

    let committed_checkpoints: Vec<_> = state.checkpoints.iter().copied()
        .filter(|(from, _)| *from == S::CommittingDocument)
        .collect();
    assert_eq!(committed_checkpoints, vec![(S::CommittingDocument, S::RecordingMetadata)],
        "receipt and pure metadata intent have no intervening effect to checkpoint separately");
    let completed = state.record.as_ref().unwrap();
    assert_eq!(completed.state(), S::Completed);
    assert!(completed.commit_receipt().is_some());
    assert!(metadata.value.is_some());
    assert_eq!(execution.commit_calls, 1);
    assert_eq!(execution.canonical_writes, 1);
}

#[test]
fn unknown_state_after_failed_initial_publication_is_not_replaced_with_a_draft() {
    let mut journal = Journal::default();
    let mut state = State { fail_next_precommit_write: true, fail_state_read: true, ..State::default() };
    let mut metadata = Metadata::default();
    let mut execution = Execution::default();
    assert_eq!(CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution),
        Err(CaptureNoteError::RecoveryRequired));
    assert!(state.record.is_none());
    assert!(state.created_checkpoints.is_empty(), "unknown is not proof of absence");
    assert_eq!(execution.commit_calls, 0);
    assert!(metadata.value.is_none());
}

#[test]
fn validated_claimed_capture_publishes_one_precommit_checkpoint() {
    let mut journal = Journal::default();
    let observer = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut state = State { record: Some(CaptureNoteOperationStateRecord::new(
        WorkspaceId::new("workspace-1").unwrap(), input_facts(), S::Draft,
    )), checkpoint_observer: Some(observer.clone()), ..State::default() };
    let mut metadata = Metadata::default();
    let mut execution = Execution { checkpoint_observer: Some(observer), ..Execution::default() };
    CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution).unwrap();
    assert_eq!(state.checkpoints[0], (S::Draft, S::CommittingDocument));
    assert!(!state.checkpoints.iter().any(|(_, next)| matches!(next, S::Validating | S::Claiming)));
    assert!(state.checkpoints.contains(&(S::CommittingDocument, S::RecordingMetadata)));
    assert!(state.checkpoints.contains(&(S::RecordingMetadata, S::SecuringProjectionHandoff)));
    assert!(state.checkpoints.contains(&(S::SecuringProjectionHandoff, S::VerifyingCanonicalReadback)));
    assert_eq!(state.checkpoints.last(), Some(&(S::VerifyingCanonicalReadback, S::Completed)));
    assert_eq!(execution.canonical_writes, 1);
}

#[test]
fn failed_precommit_checkpoint_preserves_draft_and_retries_before_any_canonical_write() {
    let mut journal = Journal::default();
    let mut state = State { fail_next_precommit_write: true, ..State::default() };
    let mut metadata = Metadata::default();
    let mut execution = Execution::default();
    assert_eq!(CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution), Err(CaptureNoteError::RecoveryRequired));
    assert_eq!(state.record.as_ref().unwrap().state(), S::Draft);
    assert_eq!(execution.commit_calls, 0);
    assert!(metadata.value.is_none());
    assert_eq!(journal.record.as_ref().unwrap().facts(), &input_facts());
    CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution).unwrap();
    assert_eq!(execution.canonical_writes, 1);
    assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
}

#[test]
fn legacy_interrupted_precommit_states_resume_the_exact_claim_without_duplicate_write() {
    for interrupted in [S::Draft, S::Validating, S::Claiming] {
        let mut journal = Journal::default();
        let mut state = State { record: Some(CaptureNoteOperationStateRecord::new(
            WorkspaceId::new("workspace-1").unwrap(), input_facts(), interrupted,
        )), ..State::default() };
        let mut metadata = Metadata::default();
        let mut execution = Execution::default();
        CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution).unwrap();
        assert_eq!(state.checkpoints[0], (interrupted, S::CommittingDocument));
        assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
        assert_eq!(execution.canonical_writes, 1);
    }
}

#[test]
fn stale_or_missing_precommit_checkpoint_stops_before_canonical_effects() {
    for rejection in [Cas::StaleState, Cas::Missing] {
        let mut journal = Journal::default();
        let mut state = State { record: Some(CaptureNoteOperationStateRecord::new(
            WorkspaceId::new("workspace-1").unwrap(), input_facts(), S::Draft,
        )), reject_next_precommit: Some(rejection), ..State::default() };
        let mut metadata = Metadata::default();
        let mut execution = Execution::default();
        assert_eq!(CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution), Err(CaptureNoteError::RecoveryRequired));
        assert_eq!(execution.commit_calls, 0);
        assert!(metadata.value.is_none());
    }
}

#[test]
fn ambiguously_published_precommit_checkpoint_retries_without_duplicate_write() {
    let mut journal = Journal::default();
    let mut state = State { fail_after_precommit_write: true, ..State::default() };
    let mut metadata = Metadata::default();
    let mut execution = Execution::default();
    assert_eq!(CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution), Err(CaptureNoteError::RecoveryRequired));
    assert_eq!(state.record.as_ref().unwrap().state(), S::CommittingDocument);
    assert_eq!(execution.commit_calls, 0);
    assert!(metadata.value.is_none());
    CaptureNoteUsecase::new().execute(input(), &mut journal, &mut state, &mut metadata, &mut execution).unwrap();
    assert_eq!(execution.canonical_writes, 1);
    assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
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
    assert_eq!(execution.commit_calls, 1);
    assert_eq!(execution.canonical_writes, 1);
}

#[test]
fn receiptless_definite_commit_failure_retries_the_exact_operation() {
    assert_receiptless_retry(false, false);
}

#[test]
fn persisted_receipt_with_interrupted_state_transition_repairs_without_recommit() {
    let mut journal = Journal::default();
    let mut state = State {
        // A legacy writer durably stored the receipt before its next transition.
        record: Some(CaptureNoteOperationStateRecord::new(
            WorkspaceId::new("workspace-1").unwrap(), input_facts(), S::CommittingDocument,
        ).with_commit_receipt(CaptureCommitReceipt::new(
            VersionId::new("v1").unwrap(), DocumentRevisionNumber::new(1).unwrap(),
        ))),
        ..State::default()
    };
    let mut metadata = Metadata::default();
    let mut execution = Execution::default();
    assert_eq!(
        state.record.as_ref().unwrap().state(),
        S::CommittingDocument
    );
    assert!(state.record.as_ref().unwrap().commit_receipt().is_some());
    CaptureNoteUsecase::new()
        .execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution,
        )
        .unwrap();
    assert_eq!(state.record.unwrap().state(), S::Completed);
    assert_eq!(execution.commit_calls, 0);
    assert_eq!(execution.canonical_writes, 0);
    assert!(metadata.value.is_some());
}

#[test]
fn ambiguous_metadata_intent_publication_retries_without_recommit() {
    let mut journal = Journal::default();
    let mut state = State {
        fail_after_metadata_intent_write: true,
        ..State::default()
    };
    let mut metadata = Metadata::default();
    let mut execution = Execution::default();
    assert_eq!(CaptureNoteUsecase::new().execute(
        input(), &mut journal, &mut state, &mut metadata, &mut execution,
    ), Err(CaptureNoteError::RecoveryRequired));
    assert_eq!(state.record.as_ref().unwrap().state(), S::RecordingMetadata);
    assert!(state.record.as_ref().unwrap().commit_receipt().is_some());
    assert!(metadata.value.is_none(), "unacknowledged publication cannot admit metadata I/O");
    CaptureNoteUsecase::new().execute(
        input(), &mut journal, &mut state, &mut metadata, &mut execution,
    ).expect("durable receipt admits repair without another canonical commit");
    assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
    assert_eq!(execution.commit_calls, 1);
    assert_eq!(execution.canonical_writes, 1);
    assert!(metadata.value.is_some());
}

#[test]
fn definite_metadata_intent_publication_failure_retries_the_exact_commit() {
    let mut journal = Journal::default();
    let mut state = State { fail_next_post_receipt_transition: true, ..State::default() };
    let mut metadata = Metadata::default();
    let mut execution = Execution::default();
    assert_eq!(CaptureNoteUsecase::new().execute(
        input(), &mut journal, &mut state, &mut metadata, &mut execution,
    ), Err(CaptureNoteError::RecoveryRequired));
    assert_eq!(state.record.as_ref().unwrap().state(), S::CommittingDocument);
    assert!(state.record.as_ref().unwrap().commit_receipt().is_none());
    assert!(metadata.value.is_none());
    CaptureNoteUsecase::new().execute(
        input(), &mut journal, &mut state, &mut metadata, &mut execution,
    ).unwrap();
    assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
    assert_eq!(execution.commit_calls, 2);
    assert_eq!(execution.canonical_writes, 1);
}

#[test]
fn receiptless_ambiguous_commit_failure_retries_without_duplicate_canonical_write() {
    assert_receiptless_retry(true, false);
}

#[test]
fn receiptless_receipt_write_failure_retries_without_duplicate_canonical_write() {
    assert_receiptless_retry(false, true);
}

fn assert_receiptless_retry(ambiguous_commit: bool, receipt_write_failure: bool) {
    let mut journal = Journal::default();
    let mut state = State {
        fail_next_receipt_write: receipt_write_failure,
        ..State::default()
    };
    let mut metadata = Metadata::default();
    let mut execution = Execution {
        fail_next_commit: !receipt_write_failure,
        ambiguous_commit,
        ..Execution::default()
    };
    assert_eq!(
        CaptureNoteUsecase::new().execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution,
        ),
        Err(CaptureNoteError::RecoveryRequired)
    );
    assert!(state.record.as_ref().unwrap().commit_receipt().is_none());
    assert!(metadata.value.is_none());
    let writes_before_retry = usize::from(ambiguous_commit || receipt_write_failure);
    assert_eq!(execution.canonical_writes, writes_before_retry);
    CaptureNoteUsecase::new()
        .execute(
            input(),
            &mut journal,
            &mut state,
            &mut metadata,
            &mut execution,
        )
        .expect("same immutable capture facts recover a receiptless attempt");
    assert_eq!(state.record.as_ref().unwrap().state(), S::Completed);
    assert_eq!(state.record.as_ref().unwrap().facts(), &input_facts());
    assert_eq!(execution.commit_calls, 2);
    assert_eq!(execution.canonical_writes, 1);
    assert_eq!(journal.record.as_ref().unwrap().facts(), &input_facts());
    assert!(metadata.value.is_some());
}

fn input_facts() -> CaptureFacts {
    CaptureFacts::new(
        DocumentOperationId::new("op-1").unwrap(),
        DocumentId::new("doc-1").unwrap(),
        CaptureTimestamp::new(42).unwrap(),
        CaptureOrigin::GlobalShortcut,
    )
}
