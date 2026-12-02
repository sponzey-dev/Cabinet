use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionCheckpoint as Checkpoint, AssetOriginalDeletionEvent as Event,
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationError,
    AssetOriginalDeletionOperationId, AssetOriginalDeletionSideEffect as Fx,
    AssetOriginalDeletionState as State,
};
use cabinet_domain::workspace::WorkspaceId;

#[test]
fn operation_id_and_expected_asset_version_are_validated() {
    assert!(AssetOriginalDeletionOperationId::new(" ").is_err());
    assert!(AssetOriginalDeletionOperationId::new(&"x".repeat(129)).is_err());
    assert!(AssetOriginalDeletionOperationId::new("delete\nasset").is_err());
    assert!(AssetOriginalDeletionOperationId::new(" delete-001 ").is_ok());

    let error = AssetOriginalDeletionOperation::new(
        AssetOriginalDeletionOperationId::new("delete-001").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        asset_id(),
        0,
    )
    .expect_err("version zero is invalid");
    assert_eq!(
        error,
        AssetOriginalDeletionOperationError::InvalidExpectedAssetVersion
    );
}

#[test]
fn original_deletion_requires_reservation_before_writes_and_readback_before_completion() {
    let mut operation = operation();
    let transitions = [
        (
            Event::Begin,
            State::Validating,
            Fx::ReadAndValidateCurrentReferences,
        ),
        (
            Event::ReferencesClear,
            State::Reserving,
            Fx::PersistReservation,
        ),
        (
            Event::ReservationPersisted,
            State::DeletingObject,
            Fx::DeleteObject,
        ),
        (
            Event::ObjectDeleted,
            State::RemovingMetadata,
            Fx::RemoveMetadata,
        ),
        (
            Event::MetadataRemoved,
            State::ReconcilingSearch,
            Fx::EnqueueSearchTombstone,
        ),
        (
            Event::SearchTombstoneEnqueued,
            State::Verifying,
            Fx::VerifyDurableReadback,
        ),
        (
            Event::ReadbackMatched,
            State::Finalizing,
            Fx::ClearReservation,
        ),
        (Event::ReservationCleared, State::Completed, Fx::None),
    ];

    for (event, expected_state, expected_effect) in transitions {
        let transition = operation.apply(event).expect("valid transition");
        assert_eq!(transition.next_state, expected_state);
        assert_eq!(transition.side_effect, expected_effect);
    }
    assert!(operation.state().is_terminal());
}

#[test]
fn referenced_asset_is_blocked_before_reservation_or_destructive_effect() {
    let mut operation = operation();
    operation.apply(Event::Begin).unwrap();

    let transition = operation.apply(Event::ReferencesFound).unwrap();

    assert_eq!(transition.next_state, State::BlockedReferenced);
    assert_eq!(transition.side_effect, Fx::None);
    assert_eq!(transition.error_code, Some("ASSET_STILL_REFERENCED"));
    assert!(operation.state().is_terminal());
    assert!(operation.apply(Event::RetryRequested).is_err());
}

#[test]
fn uncertain_partial_delete_keeps_reservation_and_retry_resumes_same_checkpoint() {
    let mut operation = operation();
    operation.apply(Event::Begin).unwrap();
    operation.apply(Event::ReferencesClear).unwrap();
    operation.apply(Event::ReservationPersisted).unwrap();

    let interrupted = operation.apply(Event::SideEffectUncertain).unwrap();
    assert_eq!(interrupted.next_state, State::RecoveryRequired);
    assert_eq!(interrupted.side_effect, Fx::PersistRecoveryRequired);
    assert!(interrupted.retryable);
    assert_eq!(
        operation.resume_checkpoint(),
        Some(Checkpoint::DeletingObject)
    );
    assert!(operation.apply(Event::ObjectDeleted).is_err());

    let retry = operation.apply(Event::RetryRequested).unwrap();
    assert_eq!(retry.next_state, State::Resuming);
    assert_eq!(retry.side_effect, Fx::RevalidateReferencesAndLoadCheckpoint);
    assert_eq!(
        operation.resume_checkpoint(),
        Some(Checkpoint::DeletingObject)
    );
    assert!(operation.apply(Event::ResumeAtMetadataRemoval).is_err());

    let resume = operation.apply(Event::ResumeAtObjectDeletion).unwrap();
    assert_eq!(resume.next_state, State::DeletingObject);
    assert_eq!(resume.side_effect, Fx::DeleteObject);
    assert_eq!(operation.resume_checkpoint(), None);
}

#[test]
fn recovery_checkpoint_round_trips_and_must_match_operation_state() {
    let operation = AssetOriginalDeletionOperation::restore(
        AssetOriginalDeletionOperationId::new("delete-op-001").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        asset_id(),
        1,
        State::RecoveryRequired,
        Some(Checkpoint::RemovingMetadata),
    )
    .expect("valid recovery state");
    assert_eq!(operation.state(), State::RecoveryRequired);
    assert_eq!(
        operation.resume_checkpoint(),
        Some(Checkpoint::RemovingMetadata)
    );

    let error = AssetOriginalDeletionOperation::restore(
        AssetOriginalDeletionOperationId::new("delete-op-002").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        asset_id(),
        1,
        State::RecoveryRequired,
        None,
    )
    .expect_err("recovery state requires a checkpoint");
    assert_eq!(
        error,
        AssetOriginalDeletionOperationError::InvalidCheckpoint
    );
}

#[test]
fn each_checkpoint_resumes_only_its_own_idempotent_stage() {
    let cases = [
        (
            Checkpoint::Reserving,
            Event::ResumeAtReservation,
            State::Reserving,
            Fx::PersistReservation,
        ),
        (
            Checkpoint::DeletingObject,
            Event::ResumeAtObjectDeletion,
            State::DeletingObject,
            Fx::DeleteObject,
        ),
        (
            Checkpoint::RemovingMetadata,
            Event::ResumeAtMetadataRemoval,
            State::RemovingMetadata,
            Fx::RemoveMetadata,
        ),
        (
            Checkpoint::ReconcilingSearch,
            Event::ResumeAtSearchReconciliation,
            State::ReconcilingSearch,
            Fx::EnqueueSearchTombstone,
        ),
        (
            Checkpoint::Verifying,
            Event::ResumeAtReadback,
            State::Verifying,
            Fx::VerifyDurableReadback,
        ),
        (
            Checkpoint::Finalizing,
            Event::ResumeAtFinalization,
            State::Finalizing,
            Fx::ClearReservation,
        ),
    ];

    for (checkpoint, event, expected_state, expected_effect) in cases {
        let mut operation = AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("delete-op-001").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(),
            asset_id(),
            1,
            State::RecoveryRequired,
            Some(checkpoint),
        )
        .unwrap();
        operation.apply(Event::RetryRequested).unwrap();

        let transition = operation.apply(event).unwrap();

        assert_eq!(transition.next_state, expected_state);
        assert_eq!(transition.side_effect, expected_effect);
        assert_eq!(operation.resume_checkpoint(), None);
    }
}

#[test]
fn new_references_during_recovery_keep_reservation_and_do_not_resume_deletion() {
    let mut operation = operation();
    operation.apply(Event::Begin).unwrap();
    operation.apply(Event::ReferencesClear).unwrap();
    operation.apply(Event::ReservationPersisted).unwrap();
    operation.apply(Event::SideEffectUncertain).unwrap();
    operation.apply(Event::RetryRequested).unwrap();

    let blocked = operation.apply(Event::ResumeReferencesFound).unwrap();

    assert_eq!(blocked.next_state, State::RecoveryRequired);
    assert_eq!(blocked.side_effect, Fx::PersistRecoveryRequired);
    assert_eq!(
        operation.resume_checkpoint(),
        Some(Checkpoint::DeletingObject)
    );
}

#[test]
fn stale_expected_version_ends_without_reservation_or_write() {
    let mut operation = operation();
    operation.apply(Event::Begin).unwrap();

    let transition = operation.apply(Event::PreconditionConflict).unwrap();

    assert_eq!(transition.next_state, State::Conflict);
    assert_eq!(transition.side_effect, Fx::None);
    assert_eq!(transition.error_code, Some("ASSET_DELETION_CONFLICT"));
}

fn operation() -> AssetOriginalDeletionOperation {
    AssetOriginalDeletionOperation::new(
        AssetOriginalDeletionOperationId::new("delete-op-001").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        asset_id(),
        1,
    )
    .unwrap()
}

fn asset_id() -> AssetId {
    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
}
