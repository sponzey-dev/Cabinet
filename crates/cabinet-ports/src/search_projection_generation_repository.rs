use crate::search_projection_generation::SearchProjectionGeneration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchProjectionGenerationCreateOutcome {
    Created,
    AlreadyExists,
}

pub trait SearchProjectionGenerationRepository {
    fn get(
        &self,
    ) -> Result<Option<SearchProjectionGeneration>, SearchProjectionGenerationRepositoryError>;

    fn create(
        &mut self,
        generation: SearchProjectionGeneration,
    ) -> Result<SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepositoryError>;

    fn replace(
        &mut self,
        generation: SearchProjectionGeneration,
        expected: SearchProjectionGeneration,
    ) -> Result<(), SearchProjectionGenerationRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchProjectionGenerationRepositoryError {
    Conflict,
    StorageUnavailable,
    CorruptedRecord,
    UnsupportedSchema,
}
