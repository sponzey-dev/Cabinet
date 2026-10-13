use cabinet_domain::capture_note::{
    CaptureFacts, CaptureInboxCompletionKind, CaptureInboxMetadata, CaptureInboxMetadataError,
    CaptureInboxStatus, CaptureMetadataRevision, CaptureNoteEvent as E, CaptureNoteOperationError,
    CaptureNoteOperationSideEffect as Fx, CaptureNoteOperationState as S, CaptureOrigin,
    CaptureTimestamp, transition_capture_note,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;

fn facts() -> CaptureFacts {
    CaptureFacts::new(
        DocumentOperationId::new("capture-operation-1").expect("operation"),
        DocumentId::new("capture-document-1").expect("document"),
        CaptureTimestamp::new(1_726_000_000_000).expect("timestamp"),
        CaptureOrigin::GlobalShortcut,
    )
}

#[test]
fn capture_facts_are_validated_immutable_and_default_to_pending_inbox() {
    let facts = facts();

    assert_eq!(facts.operation_id().as_str(), "capture-operation-1");
    assert_eq!(facts.document_id().as_str(), "capture-document-1");
    assert_eq!(facts.captured_at().as_unix_millis(), 1_726_000_000_000);
    assert_eq!(facts.origin(), CaptureOrigin::GlobalShortcut);
    assert_eq!(CaptureInboxStatus::default(), CaptureInboxStatus::Pending);
    assert!(CaptureTimestamp::new(-1).is_err());
}

#[test]
fn inbox_metadata_completes_with_expected_revision_without_changing_capture_facts() {
    let pending = CaptureInboxMetadata::pending(facts());
    assert_eq!(pending.status(), CaptureInboxStatus::Pending);
    assert_eq!(pending.revision(), CaptureMetadataRevision::initial());

    let completed = pending
        .complete(CaptureMetadataRevision::initial())
        .expect("current completion");
    assert_eq!(completed.kind(), CaptureInboxCompletionKind::Applied);
    assert_eq!(completed.metadata().status(), CaptureInboxStatus::Processed);
    assert_eq!(completed.metadata().revision().as_u64(), 2);
    assert_eq!(completed.metadata().facts(), &facts());

    let replay = completed
        .metadata()
        .complete(completed.metadata().revision())
        .expect("processed replay");
    assert_eq!(replay.kind(), CaptureInboxCompletionKind::AlreadyProcessed);
    assert_eq!(replay.metadata(), completed.metadata());
}

#[test]
fn inbox_metadata_rejects_stale_completion_and_invalid_revision() {
    let pending = CaptureInboxMetadata::pending(facts());

    assert_eq!(
        pending.complete(CaptureMetadataRevision::new(2).expect("revision")),
        Err(CaptureInboxMetadataError::StaleRevision),
    );
    assert!(CaptureMetadataRevision::new(0).is_err());
}

#[test]
fn capture_lifecycle_reaches_completed_only_after_claim_commit_metadata_handoff_and_readback() {
    let cases = [
        (
            S::Draft,
            E::ValidationRequested,
            S::Validating,
            Fx::Validate,
        ),
        (
            S::Validating,
            E::ValidationSucceeded,
            S::Claiming,
            Fx::ClaimFacts,
        ),
        (
            S::Claiming,
            E::ClaimPersisted,
            S::CommittingDocument,
            Fx::CommitDocument,
        ),
        (
            S::CommittingDocument,
            E::DocumentCommitted,
            S::RecordingMetadata,
            Fx::RecordMetadata,
        ),
        (
            S::RecordingMetadata,
            E::MetadataRecorded,
            S::SecuringProjectionHandoff,
            Fx::SecureProjectionHandoff,
        ),
        (
            S::SecuringProjectionHandoff,
            E::ProjectionHandoffSecured,
            S::VerifyingCanonicalReadback,
            Fx::VerifyCanonicalReadback,
        ),
        (
            S::VerifyingCanonicalReadback,
            E::CanonicalReadbackMatched,
            S::Completed,
            Fx::PersistTerminalResult,
        ),
    ];

    for (state, event, next_state, side_effect) in cases {
        let transition = transition_capture_note(state, event).expect("valid transition");
        assert_eq!(transition.next_state, next_state);
        assert_eq!(transition.side_effect, side_effect);
    }
}

#[test]
fn cancel_is_terminal_only_before_document_commit_and_uncertain_commit_requires_recovery() {
    for state in [S::Draft, S::Validating, S::Claiming] {
        let transition =
            transition_capture_note(state, E::CancelRequested).expect("pre-commit cancel");
        assert_eq!(transition.next_state, S::Cancelled);
        assert_eq!(transition.side_effect, Fx::DiscardDraft);
    }

    for state in [
        S::CommittingDocument,
        S::RecordingMetadata,
        S::SecuringProjectionHandoff,
        S::VerifyingCanonicalReadback,
    ] {
        let transition = transition_capture_note(state, E::CancelRequested).expect("recovery");
        assert_eq!(transition.next_state, S::RecoveryRequired);
        assert_eq!(transition.side_effect, Fx::RepairAndVerify);
        assert_eq!(transition.error_code, Some("CAPTURE_POST_COMMIT_RECOVERY"));
    }
}

#[test]
fn capture_failure_and_recovery_contracts_are_stable_and_non_sensitive() {
    let validation = transition_capture_note(S::Validating, E::ValidationFailed).expect("failure");
    assert_eq!(validation.next_state, S::Failed);
    assert_eq!(validation.error_code, Some("CAPTURE_VALIDATION_FAILED"));

    for (state, event, code) in [
        (
            S::Claiming,
            E::ClaimFailed,
            "CAPTURE_CLAIM_RECOVERY_REQUIRED",
        ),
        (
            S::CommittingDocument,
            E::DocumentCommitFailed,
            "CAPTURE_DOCUMENT_RECOVERY_REQUIRED",
        ),
        (
            S::RecordingMetadata,
            E::MetadataRecordFailed,
            "CAPTURE_METADATA_RECOVERY_REQUIRED",
        ),
        (
            S::SecuringProjectionHandoff,
            E::ProjectionHandoffFailed,
            "CAPTURE_PROJECTION_RECOVERY_REQUIRED",
        ),
        (
            S::VerifyingCanonicalReadback,
            E::CanonicalReadbackFailed,
            "CAPTURE_READBACK_RECOVERY_REQUIRED",
        ),
    ] {
        let transition = transition_capture_note(state, event).expect("recovery failure");
        assert_eq!(transition.next_state, S::RecoveryRequired);
        assert_eq!(transition.error_code, Some(code));
        assert!(transition.retryable);
    }

    let repaired =
        transition_capture_note(S::RecoveryRequired, E::RepairRequested).expect("repair");
    assert_eq!(repaired.next_state, S::SecuringProjectionHandoff);
    assert_eq!(repaired.side_effect, Fx::RepairAndVerify);
    assert!(repaired.retryable);

    let retry = transition_capture_note(S::RecoveryRequired, E::DocumentCommitRetryRequested)
        .expect("receiptless commit retry event");
    assert_eq!(retry.next_state, S::CommittingDocument);
    assert_eq!(retry.side_effect, Fx::CommitDocument);
    assert!(retry.retryable);
    assert!(transition_capture_note(S::Completed, E::DocumentCommitRetryRequested).is_err());

    assert_eq!(
        transition_capture_note(S::Completed, E::CancelRequested),
        Err(CaptureNoteOperationError::InvalidTransition {
            state: S::Completed,
            event: E::CancelRequested,
        }),
    );
}
