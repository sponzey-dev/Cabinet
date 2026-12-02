use cabinet_ports::search_projection_generation::{
    GenerationError, GenerationEvent, SearchProjectionGeneration,
};
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepository,
    SearchProjectionGenerationRepositoryError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdvanceSearchProjectionGenerationInput {
    event: GenerationEvent,
}

impl AdvanceSearchProjectionGenerationInput {
    pub const fn new(event: GenerationEvent) -> Self {
        Self { event }
    }

    pub const fn build_requested() -> Self {
        Self {
            event: GenerationEvent::BuildRequested,
        }
    }

    pub const fn event(self) -> GenerationEvent {
        self.event
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvanceSearchProjectionGenerationOutput {
    generation: SearchProjectionGeneration,
}

impl AdvanceSearchProjectionGenerationOutput {
    pub const fn generation(&self) -> &SearchProjectionGeneration {
        &self.generation
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchProjectionGenerationStateError {
    InvalidTransition,
    Conflict,
    RepositoryUnavailable,
    RecoveryRequired,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AdvanceSearchProjectionGenerationUsecase;

impl AdvanceSearchProjectionGenerationUsecase {
    pub const fn new() -> Self {
        Self
    }

    /// Acknowledged writes require exact persisted generation readback. Callers
    /// retain their mutation authority through this read; an unverified transition
    /// cannot be reported as successful activation or silently retried as a new build.
    pub fn execute(
        &self,
        input: AdvanceSearchProjectionGenerationInput,
        repository: &mut impl SearchProjectionGenerationRepository,
    ) -> Result<AdvanceSearchProjectionGenerationOutput, SearchProjectionGenerationStateError> {
        let current = repository.get().map_err(map_repository_error)?;
        let expected = current
            .clone()
            .unwrap_or_else(SearchProjectionGeneration::absent);
        let generation = expected
            .clone()
            .transition(input.event())
            .map_err(map_generation_error)?;
        if current.is_none() {
            match repository
                .create(generation.clone())
                .map_err(map_repository_error)?
            {
                SearchProjectionGenerationCreateOutcome::Created => {}
                SearchProjectionGenerationCreateOutcome::AlreadyExists => {
                    return Err(SearchProjectionGenerationStateError::Conflict);
                }
            }
        } else {
            repository
                .replace(generation.clone(), expected)
                .map_err(map_repository_error)?;
        }
        if repository.get().map_err(map_repository_error)? != Some(generation.clone()) {
            return Err(SearchProjectionGenerationStateError::Conflict);
        }
        Ok(AdvanceSearchProjectionGenerationOutput { generation })
    }
}

const fn map_generation_error(error: GenerationError) -> SearchProjectionGenerationStateError {
    match error {
        GenerationError::InvalidGeneration | GenerationError::InvalidTransition => {
            SearchProjectionGenerationStateError::InvalidTransition
        }
    }
}

const fn map_repository_error(
    error: SearchProjectionGenerationRepositoryError,
) -> SearchProjectionGenerationStateError {
    match error {
        SearchProjectionGenerationRepositoryError::Conflict => {
            SearchProjectionGenerationStateError::Conflict
        }
        SearchProjectionGenerationRepositoryError::StorageUnavailable => {
            SearchProjectionGenerationStateError::RepositoryUnavailable
        }
        SearchProjectionGenerationRepositoryError::CorruptedRecord
        | SearchProjectionGenerationRepositoryError::UnsupportedSchema => {
            SearchProjectionGenerationStateError::RecoveryRequired
        }
    }
}
