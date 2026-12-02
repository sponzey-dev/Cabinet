use cabinet_ports::current_workspace_catalog::{
    CurrentWorkspaceCatalog, CurrentWorkspaceCatalogError,
};
use cabinet_ports::search_projection_generation::{GenerationEvent, SearchProjectionGeneration};
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationRepository, SearchProjectionGenerationRepositoryError,
};
use cabinet_ports::search_projection_recovery::{
    SearchProjectionRecoveryRunner, SearchProjectionRecoveryRunnerError,
};

use crate::search_projection_generation_state::{
    AdvanceSearchProjectionGenerationInput, AdvanceSearchProjectionGenerationUsecase,
    SearchProjectionGenerationStateError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootstrapSearchProjectionRecoveryInput {
    workspace_limit: usize,
}
impl BootstrapSearchProjectionRecoveryInput {
    pub const fn new(workspace_limit: usize) -> Self {
        Self { workspace_limit }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootstrapSearchProjectionRecoveryOutput {
    reconciled_workspace_count: usize,
}
impl BootstrapSearchProjectionRecoveryOutput {
    pub const fn reconciled_workspace_count(self) -> usize {
        self.reconciled_workspace_count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootstrapSearchProjectionRecoveryError {
    InvalidInput,
    CatalogUnavailable,
    RecoveryRequired,
    RunnerUnavailable,
    StateUnavailable,
    Conflict,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BootstrapSearchProjectionRecoveryUsecase;
impl BootstrapSearchProjectionRecoveryUsecase {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        &self,
        input: BootstrapSearchProjectionRecoveryInput,
        catalog: &impl CurrentWorkspaceCatalog,
        generations: &mut impl SearchProjectionGenerationRepository,
        runner: &mut impl SearchProjectionRecoveryRunner,
    ) -> Result<BootstrapSearchProjectionRecoveryOutput, BootstrapSearchProjectionRecoveryError>
    {
        if input.workspace_limit == 0 {
            return Err(BootstrapSearchProjectionRecoveryError::InvalidInput);
        }
        let current = generations.get().map_err(map_repository_error)?;
        let build_event = match current.unwrap_or_else(SearchProjectionGeneration::absent) {
            SearchProjectionGeneration::Absent => GenerationEvent::BuildRequested,
            SearchProjectionGeneration::Active(_) => GenerationEvent::CorruptionDetected,
            SearchProjectionGeneration::Degraded { .. } => GenerationEvent::RebuildRequested,
            SearchProjectionGeneration::RecoveryRequired { .. } => {
                GenerationEvent::RecoveryRequested
            }
            _ => return Err(BootstrapSearchProjectionRecoveryError::RecoveryRequired),
        };
        advance(build_event, generations)?;
        if build_event == GenerationEvent::CorruptionDetected {
            advance(GenerationEvent::RebuildRequested, generations)?;
        }
        let workspaces = catalog
            .list_current_workspaces(input.workspace_limit)
            .map_err(map_catalog_error);
        let workspaces = match workspaces {
            Ok(value) => value,
            Err(error) => return fail_build(generations, error),
        };
        for workspace in &workspaces {
            if let Err(error) = runner.reconcile_workspace(workspace) {
                return fail_build(generations, map_runner_error(error));
            }
        }
        if let Err(error) = runner.verify_rebuilt_projection() {
            return fail_build(generations, map_runner_error(error));
        }
        advance(GenerationEvent::BuildSucceeded, generations)?;
        advance(GenerationEvent::ValidationRequested, generations)?;
        advance(GenerationEvent::ValidationSucceeded, generations)?;
        Ok(BootstrapSearchProjectionRecoveryOutput {
            reconciled_workspace_count: workspaces.len(),
        })
    }
}

fn advance(
    event: GenerationEvent,
    repository: &mut impl SearchProjectionGenerationRepository,
) -> Result<(), BootstrapSearchProjectionRecoveryError> {
    AdvanceSearchProjectionGenerationUsecase::new()
        .execute(
            AdvanceSearchProjectionGenerationInput::new(event),
            repository,
        )
        .map(|_| ())
        .map_err(map_state_error)
}
fn fail_build<T>(
    repository: &mut impl SearchProjectionGenerationRepository,
    error: BootstrapSearchProjectionRecoveryError,
) -> Result<T, BootstrapSearchProjectionRecoveryError> {
    advance(GenerationEvent::BuildFailed, repository).and(Err(error))
}
const fn map_catalog_error(
    error: CurrentWorkspaceCatalogError,
) -> BootstrapSearchProjectionRecoveryError {
    match error {
        CurrentWorkspaceCatalogError::InvalidLimit => {
            BootstrapSearchProjectionRecoveryError::InvalidInput
        }
        CurrentWorkspaceCatalogError::LimitExceeded
        | CurrentWorkspaceCatalogError::CorruptedRecord => {
            BootstrapSearchProjectionRecoveryError::RecoveryRequired
        }
        CurrentWorkspaceCatalogError::StorageUnavailable => {
            BootstrapSearchProjectionRecoveryError::CatalogUnavailable
        }
    }
}
const fn map_runner_error(
    error: SearchProjectionRecoveryRunnerError,
) -> BootstrapSearchProjectionRecoveryError {
    match error {
        SearchProjectionRecoveryRunnerError::Unavailable => {
            BootstrapSearchProjectionRecoveryError::RunnerUnavailable
        }
        SearchProjectionRecoveryRunnerError::CorruptedState => {
            BootstrapSearchProjectionRecoveryError::RecoveryRequired
        }
    }
}
const fn map_state_error(
    error: SearchProjectionGenerationStateError,
) -> BootstrapSearchProjectionRecoveryError {
    match error {
        SearchProjectionGenerationStateError::InvalidTransition
        | SearchProjectionGenerationStateError::RecoveryRequired => {
            BootstrapSearchProjectionRecoveryError::RecoveryRequired
        }
        SearchProjectionGenerationStateError::Conflict => {
            BootstrapSearchProjectionRecoveryError::Conflict
        }
        SearchProjectionGenerationStateError::RepositoryUnavailable => {
            BootstrapSearchProjectionRecoveryError::StateUnavailable
        }
    }
}

const fn map_repository_error(
    error: SearchProjectionGenerationRepositoryError,
) -> BootstrapSearchProjectionRecoveryError {
    match error {
        SearchProjectionGenerationRepositoryError::Conflict => {
            BootstrapSearchProjectionRecoveryError::Conflict
        }
        SearchProjectionGenerationRepositoryError::StorageUnavailable => {
            BootstrapSearchProjectionRecoveryError::StateUnavailable
        }
        SearchProjectionGenerationRepositoryError::CorruptedRecord
        | SearchProjectionGenerationRepositoryError::UnsupportedSchema => {
            BootstrapSearchProjectionRecoveryError::RecoveryRequired
        }
    }
}
