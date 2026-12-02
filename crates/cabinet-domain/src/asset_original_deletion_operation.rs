use crate::asset::AssetId;
use crate::workspace::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionState {
    Requested,
    Validating,
    Reserving,
    DeletingObject,
    RemovingMetadata,
    ReconcilingSearch,
    Verifying,
    Finalizing,
    RecoveryRequired,
    Resuming,
    Completed,
    BlockedReferenced,
    Conflict,
    Failed,
}

impl AssetOriginalDeletionState {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::BlockedReferenced | Self::Conflict | Self::Failed
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionCheckpoint {
    Reserving,
    DeletingObject,
    RemovingMetadata,
    ReconcilingSearch,
    Verifying,
    Finalizing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionEvent {
    Begin,
    ReferencesClear,
    ReferencesFound,
    PreconditionConflict,
    ValidationFailed,
    ReservationPersisted,
    ObjectDeleted,
    MetadataRemoved,
    SearchTombstoneEnqueued,
    ReadbackMatched,
    ReservationCleared,
    SideEffectUncertain,
    RetryRequested,
    ResumeAtReservation,
    ResumeAtObjectDeletion,
    ResumeAtMetadataRemoval,
    ResumeAtSearchReconciliation,
    ResumeAtReadback,
    ResumeAtFinalization,
    ResumeReferencesFound,
    ResumeValidationFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionSideEffect {
    None,
    ReadAndValidateCurrentReferences,
    PersistReservation,
    DeleteObject,
    RemoveMetadata,
    EnqueueSearchTombstone,
    VerifyDurableReadback,
    ClearReservation,
    PersistRecoveryRequired,
    RevalidateReferencesAndLoadCheckpoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetOriginalDeletionTransition {
    pub previous_state: AssetOriginalDeletionState,
    pub previous_checkpoint: Option<AssetOriginalDeletionCheckpoint>,
    pub event: AssetOriginalDeletionEvent,
    pub next_state: AssetOriginalDeletionState,
    pub next_checkpoint: Option<AssetOriginalDeletionCheckpoint>,
    pub side_effect: AssetOriginalDeletionSideEffect,
    pub product_log_event: Option<&'static str>,
    pub error_code: Option<&'static str>,
    pub retryable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetOriginalDeletionOperationError {
    InvalidOperationId,
    InvalidExpectedAssetVersion,
    InvalidCheckpoint,
    InvalidTransition {
        state: AssetOriginalDeletionState,
        event: AssetOriginalDeletionEvent,
    },
}

impl AssetOriginalDeletionOperationError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidOperationId => "asset_original_deletion.invalid_operation_id",
            Self::InvalidExpectedAssetVersion => {
                "asset_original_deletion.invalid_expected_asset_version"
            }
            Self::InvalidCheckpoint => "asset_original_deletion.invalid_checkpoint",
            Self::InvalidTransition { .. } => "asset_original_deletion.invalid_transition",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AssetOriginalDeletionOperationId(String);

impl AssetOriginalDeletionOperationId {
    pub fn new(value: &str) -> Result<Self, AssetOriginalDeletionOperationError> {
        let value = value.trim();
        if value.is_empty() || value.len() > 128 || value.chars().any(char::is_control) {
            return Err(AssetOriginalDeletionOperationError::InvalidOperationId);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetOriginalDeletionOperation {
    operation_id: AssetOriginalDeletionOperationId,
    workspace_id: WorkspaceId,
    asset_id: AssetId,
    expected_asset_version: u32,
    state: AssetOriginalDeletionState,
    resume_checkpoint: Option<AssetOriginalDeletionCheckpoint>,
}

impl AssetOriginalDeletionOperation {
    pub fn new(
        operation_id: AssetOriginalDeletionOperationId,
        workspace_id: WorkspaceId,
        asset_id: AssetId,
        expected_asset_version: u32,
    ) -> Result<Self, AssetOriginalDeletionOperationError> {
        Self::restore(
            operation_id,
            workspace_id,
            asset_id,
            expected_asset_version,
            AssetOriginalDeletionState::Requested,
            None,
        )
    }

    /// Rehydrates an operation journal record and validates checkpoint/state consistency.
    pub fn restore(
        operation_id: AssetOriginalDeletionOperationId,
        workspace_id: WorkspaceId,
        asset_id: AssetId,
        expected_asset_version: u32,
        state: AssetOriginalDeletionState,
        resume_checkpoint: Option<AssetOriginalDeletionCheckpoint>,
    ) -> Result<Self, AssetOriginalDeletionOperationError> {
        if expected_asset_version == 0 {
            return Err(AssetOriginalDeletionOperationError::InvalidExpectedAssetVersion);
        }
        let requires_checkpoint = matches!(
            state,
            AssetOriginalDeletionState::RecoveryRequired | AssetOriginalDeletionState::Resuming
        );
        if requires_checkpoint != resume_checkpoint.is_some() {
            return Err(AssetOriginalDeletionOperationError::InvalidCheckpoint);
        }
        Ok(Self {
            operation_id,
            workspace_id,
            asset_id,
            expected_asset_version,
            state,
            resume_checkpoint,
        })
    }

    pub fn operation_id(&self) -> &AssetOriginalDeletionOperationId {
        &self.operation_id
    }

    pub fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }

    pub const fn expected_asset_version(&self) -> u32 {
        self.expected_asset_version
    }

    pub const fn state(&self) -> AssetOriginalDeletionState {
        self.state
    }

    pub const fn resume_checkpoint(&self) -> Option<AssetOriginalDeletionCheckpoint> {
        self.resume_checkpoint
    }

    pub fn apply(
        &mut self,
        event: AssetOriginalDeletionEvent,
    ) -> Result<AssetOriginalDeletionTransition, AssetOriginalDeletionOperationError> {
        let transition =
            transition_asset_original_deletion(self.state, self.resume_checkpoint, event)?;
        self.state = transition.next_state;
        self.resume_checkpoint = transition.next_checkpoint;
        Ok(transition)
    }
}

pub fn transition_asset_original_deletion(
    state: AssetOriginalDeletionState,
    resume_checkpoint: Option<AssetOriginalDeletionCheckpoint>,
    event: AssetOriginalDeletionEvent,
) -> Result<AssetOriginalDeletionTransition, AssetOriginalDeletionOperationError> {
    use AssetOriginalDeletionEvent as E;
    use AssetOriginalDeletionSideEffect as Fx;
    use AssetOriginalDeletionState as S;

    // A ResumeAt* event is valid only after the coordinator has revalidated zero current
    // references under the shared claim and loaded this same operation's durable checkpoint.
    if matches!((state, event), (S::RecoveryRequired, E::RetryRequested))
        && resume_checkpoint.is_none()
    {
        return Err(AssetOriginalDeletionOperationError::InvalidCheckpoint);
    }
    if let S::Resuming = state {
        if let Some(expected) = resume_checkpoint_for_event(event) {
            if resume_checkpoint != Some(expected) {
                return Err(AssetOriginalDeletionOperationError::InvalidTransition {
                    state,
                    event,
                });
            }
        } else if !matches!(event, E::ResumeReferencesFound | E::ResumeValidationFailed) {
            return Err(AssetOriginalDeletionOperationError::InvalidTransition { state, event });
        } else if resume_checkpoint.is_none() {
            return Err(AssetOriginalDeletionOperationError::InvalidCheckpoint);
        }
    }
    let result = match (state, event) {
        (S::Requested, E::Begin) => step(
            S::Validating,
            Fx::ReadAndValidateCurrentReferences,
            Some("asset.original_delete.started"),
            None,
            false,
        ),
        (S::Validating, E::ReferencesClear) => {
            step(S::Reserving, Fx::PersistReservation, None, None, false)
        }
        (S::Validating, E::ReferencesFound) => step(
            S::BlockedReferenced,
            Fx::None,
            Some("asset.original_delete.blocked"),
            Some("ASSET_STILL_REFERENCED"),
            false,
        ),
        (S::Validating, E::PreconditionConflict) => step(
            S::Conflict,
            Fx::None,
            Some("asset.original_delete.conflict"),
            Some("ASSET_DELETION_CONFLICT"),
            false,
        ),
        (S::Validating, E::ValidationFailed) => step(
            S::Failed,
            Fx::None,
            Some("asset.original_delete.failed"),
            Some("ASSET_DELETION_VALIDATION_FAILED"),
            false,
        ),
        (S::Reserving, E::ReservationPersisted) => {
            step(S::DeletingObject, Fx::DeleteObject, None, None, false)
        }
        (S::DeletingObject, E::ObjectDeleted) => {
            step(S::RemovingMetadata, Fx::RemoveMetadata, None, None, false)
        }
        (S::RemovingMetadata, E::MetadataRemoved) => step(
            S::ReconcilingSearch,
            Fx::EnqueueSearchTombstone,
            None,
            None,
            false,
        ),
        (S::ReconcilingSearch, E::SearchTombstoneEnqueued) => {
            step(S::Verifying, Fx::VerifyDurableReadback, None, None, false)
        }
        (S::Verifying, E::ReadbackMatched) => {
            step(S::Finalizing, Fx::ClearReservation, None, None, false)
        }
        (S::Finalizing, E::ReservationCleared) => step(
            S::Completed,
            Fx::None,
            Some("asset.original_delete.completed"),
            None,
            false,
        ),
        (
            S::Reserving
            | S::DeletingObject
            | S::RemovingMetadata
            | S::ReconcilingSearch
            | S::Verifying
            | S::Finalizing,
            E::SideEffectUncertain,
        ) => step(
            S::RecoveryRequired,
            Fx::PersistRecoveryRequired,
            Some("asset.original_delete.recovery_required"),
            Some("ASSET_DELETE_RECOVERY_REQUIRED"),
            true,
        ),
        (S::RecoveryRequired, E::RetryRequested) => step(
            S::Resuming,
            Fx::RevalidateReferencesAndLoadCheckpoint,
            Some("asset.original_delete.retry_started"),
            None,
            true,
        ),
        (S::Resuming, E::ResumeReferencesFound | E::ResumeValidationFailed) => step(
            S::RecoveryRequired,
            Fx::PersistRecoveryRequired,
            Some("asset.original_delete.recovery_required"),
            Some("ASSET_DELETE_RECOVERY_BLOCKED"),
            true,
        ),
        (S::Resuming, E::ResumeAtReservation) => {
            step(S::Reserving, Fx::PersistReservation, None, None, true)
        }
        (S::Resuming, E::ResumeAtObjectDeletion) => {
            step(S::DeletingObject, Fx::DeleteObject, None, None, true)
        }
        (S::Resuming, E::ResumeAtMetadataRemoval) => {
            step(S::RemovingMetadata, Fx::RemoveMetadata, None, None, true)
        }
        (S::Resuming, E::ResumeAtSearchReconciliation) => step(
            S::ReconcilingSearch,
            Fx::EnqueueSearchTombstone,
            None,
            None,
            true,
        ),
        (S::Resuming, E::ResumeAtReadback) => {
            step(S::Verifying, Fx::VerifyDurableReadback, None, None, true)
        }
        (S::Resuming, E::ResumeAtFinalization) => {
            step(S::Finalizing, Fx::ClearReservation, None, None, true)
        }
        _ => {
            return Err(AssetOriginalDeletionOperationError::InvalidTransition { state, event });
        }
    };

    Ok(AssetOriginalDeletionTransition {
        previous_state: state,
        previous_checkpoint: resume_checkpoint,
        event,
        next_state: result.0,
        next_checkpoint: match (state, event) {
            (S::Reserving, E::SideEffectUncertain) => {
                Some(AssetOriginalDeletionCheckpoint::Reserving)
            }
            (S::DeletingObject, E::SideEffectUncertain) => {
                Some(AssetOriginalDeletionCheckpoint::DeletingObject)
            }
            (S::RemovingMetadata, E::SideEffectUncertain) => {
                Some(AssetOriginalDeletionCheckpoint::RemovingMetadata)
            }
            (S::ReconcilingSearch, E::SideEffectUncertain) => {
                Some(AssetOriginalDeletionCheckpoint::ReconcilingSearch)
            }
            (S::Verifying, E::SideEffectUncertain) => {
                Some(AssetOriginalDeletionCheckpoint::Verifying)
            }
            (S::Finalizing, E::SideEffectUncertain) => {
                Some(AssetOriginalDeletionCheckpoint::Finalizing)
            }
            (S::Resuming, E::ResumeAtReservation)
            | (S::Resuming, E::ResumeAtObjectDeletion)
            | (S::Resuming, E::ResumeAtMetadataRemoval)
            | (S::Resuming, E::ResumeAtSearchReconciliation)
            | (S::Resuming, E::ResumeAtReadback)
            | (S::Resuming, E::ResumeAtFinalization)
            | (S::Finalizing, E::ReservationCleared) => None,
            _ if result.0.is_terminal() => None,
            _ => resume_checkpoint,
        },
        side_effect: result.1,
        product_log_event: result.2,
        error_code: result.3,
        retryable: result.4,
    })
}

const fn resume_checkpoint_for_event(
    event: AssetOriginalDeletionEvent,
) -> Option<AssetOriginalDeletionCheckpoint> {
    use AssetOriginalDeletionCheckpoint as C;
    use AssetOriginalDeletionEvent as E;
    match event {
        E::ResumeAtReservation => Some(C::Reserving),
        E::ResumeAtObjectDeletion => Some(C::DeletingObject),
        E::ResumeAtMetadataRemoval => Some(C::RemovingMetadata),
        E::ResumeAtSearchReconciliation => Some(C::ReconcilingSearch),
        E::ResumeAtReadback => Some(C::Verifying),
        E::ResumeAtFinalization => Some(C::Finalizing),
        _ => None,
    }
}

const fn step(
    next_state: AssetOriginalDeletionState,
    side_effect: AssetOriginalDeletionSideEffect,
    product_log_event: Option<&'static str>,
    error_code: Option<&'static str>,
    retryable: bool,
) -> (
    AssetOriginalDeletionState,
    AssetOriginalDeletionSideEffect,
    Option<&'static str>,
    Option<&'static str>,
    bool,
) {
    (
        next_state,
        side_effect,
        product_log_event,
        error_code,
        retryable,
    )
}
