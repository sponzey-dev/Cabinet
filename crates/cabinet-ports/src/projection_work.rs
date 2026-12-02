use cabinet_domain::projection_work::{
    ProjectionWork, ProjectionWorkIdentity, ProjectionWorkState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionEnqueueOutcome {
    Enqueued,
    AlreadyExists,
}

pub trait ProjectionWorkRepository {
    fn enqueue(
        &mut self,
        work: ProjectionWork,
    ) -> Result<ProjectionEnqueueOutcome, ProjectionWorkRepositoryError>;

    /// Publish one bounded producer batch (up to Search/Links/Graph). Outcomes keep
    /// input order. Success certifies every record; an error may leave a published
    /// prefix, which must remain idempotently retryable. This is not an atomic batch.
    /// Implementations may share a directory durability barrier but must retain
    /// file durability and exact readback for every new or existing record.
    fn enqueue_batch(
        &mut self,
        works: Vec<ProjectionWork>,
    ) -> Result<Vec<ProjectionEnqueueOutcome>, ProjectionWorkRepositoryError> {
        if works.is_empty() || works.len() > 3 {
            return Err(ProjectionWorkRepositoryError::InvalidLimit);
        }
        works.into_iter().map(|work| self.enqueue(work)).collect()
    }

    fn get(
        &self,
        identity: &ProjectionWorkIdentity,
    ) -> Result<Option<ProjectionWork>, ProjectionWorkRepositoryError>;

    fn replace(
        &mut self,
        work: ProjectionWork,
        expected_state: ProjectionWorkState,
    ) -> Result<(), ProjectionWorkRepositoryError>;

    fn list_resumable(
        &self,
        limit: usize,
    ) -> Result<Vec<ProjectionWork>, ProjectionWorkRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionWorkRepositoryError {
    InvalidLimit,
    NotFound,
    Conflict,
    StorageUnavailable,
    CorruptedRecord,
    UnsupportedSchema,
}

impl ProjectionWorkRepositoryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "projection_work.invalid_limit",
            Self::NotFound => "projection_work.not_found",
            Self::Conflict => "projection_work.conflict",
            Self::StorageUnavailable => "projection_work.storage_unavailable",
            Self::CorruptedRecord => "projection_work.corrupted",
            Self::UnsupportedSchema => "projection_work.unsupported_schema",
        }
    }
}
