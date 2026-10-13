//! Queue discovery is advisory. Guarded execution retains per-work admission authority
//! through live reload, transitions, projection effects and terminal queue readback.
use cabinet_domain::projection_work::{
    ProjectionWorkEvent, ProjectionWorkIdentity, ProjectionWorkState,
};
use cabinet_ports::projection_work::{ProjectionWorkRepository, ProjectionWorkRepositoryError};
use cabinet_ports::projection_worker::{ProjectionProcessorResult, ProjectionWorkProcessor};

#[derive(Debug, Clone, Copy)]
pub struct ProjectionWorkerPolicy {
    batch_limit: usize,
    max_attempts: u32,
}
impl ProjectionWorkerPolicy {
    pub fn new(batch_limit: usize, max_attempts: u32) -> Result<Self, ProjectionWorkerError> {
        if batch_limit == 0 || max_attempts == 0 {
            return Err(ProjectionWorkerError::InvalidPolicy);
        }
        Ok(Self {
            batch_limit,
            max_attempts,
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionWorkerError {
    InvalidPolicy,
    RepositoryFailure,
    InvalidTransition,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectionWorkerOutput {
    ready: usize,
    retry: usize,
    failed: usize,
    deferred: usize,
}
impl ProjectionWorkerOutput {
    /// Admission denial or work no longer resumable; no attempt or queue write occurred.
    pub const fn deferred_count(self) -> usize {
        self.deferred
    }
    pub const fn ready_count(self) -> usize {
        self.ready
    }
    pub const fn retry_scheduled_count(self) -> usize {
        self.retry
    }
    pub const fn failed_count(self) -> usize {
        self.failed
    }
}
pub struct RunProjectionWorkerUsecase {
    policy: ProjectionWorkerPolicy,
}
impl RunProjectionWorkerUsecase {
    pub const fn new(policy: ProjectionWorkerPolicy) -> Self {
        Self { policy }
    }
    pub fn execute(
        &self,
        repository: &mut impl ProjectionWorkRepository,
        processor: &mut impl ProjectionWorkProcessor,
    ) -> Result<ProjectionWorkerOutput, ProjectionWorkerError> {
        self.execute_guarded(repository, processor, |_| Some(()))
    }

    /// Production composition supplies a live per-work authority, or None to defer.
    /// Admission must validate complete affected scope without effects. The returned
    /// lease is retained through live queue reload, processing and terminal readback;
    /// discovery never authorizes mutation. Unguarded execute is for already-owned
    /// authority or isolated test composition, not a cross-process claim substitute.
    pub fn execute_guarded<L>(
        &self,
        repository: &mut impl ProjectionWorkRepository,
        processor: &mut impl ProjectionWorkProcessor,
        mut admit: impl FnMut(&ProjectionWorkIdentity) -> Option<L>,
    ) -> Result<ProjectionWorkerOutput, ProjectionWorkerError> {
        let works = repository
            .list_resumable(self.policy.batch_limit)
            .map_err(map_repo)?;
        let mut out = ProjectionWorkerOutput::default();
        for discovered in works {
            let Some(_lease) = admit(discovered.identity()) else {
                out.deferred += 1;
                continue;
            };
            let Some(mut work) = repository.get(discovered.identity()).map_err(map_repo)? else {
                out.deferred += 1;
                continue;
            };
            if work.identity() != discovered.identity() {
                return Err(ProjectionWorkerError::RepositoryFailure);
            }
            if !work.state().is_resumable() {
                out.deferred += 1;
                continue;
            }
            if work.state() == ProjectionWorkState::Indexing {
                let recovered = work
                    .transition(ProjectionWorkEvent::Interrupted)
                    .map_err(|_| ProjectionWorkerError::InvalidTransition)?;
                repository
                    .replace(recovered.clone(), ProjectionWorkState::Indexing)
                    .map_err(map_repo)?;
                work = recovered;
            }
            let expected = work.state();
            let indexing = work
                .transition(ProjectionWorkEvent::Start)
                .map_err(|_| ProjectionWorkerError::InvalidTransition)?;
            repository
                .replace(indexing.clone(), expected)
                .map_err(map_repo)?;
            let event = match processor.process(indexing.identity()) {
                ProjectionProcessorResult::Succeeded => {
                    out.ready += 1;
                    ProjectionWorkEvent::Succeeded
                }
                ProjectionProcessorResult::PermanentFailure => {
                    out.failed += 1;
                    ProjectionWorkEvent::Failed
                }
                ProjectionProcessorResult::RetryableFailure
                    if indexing.attempt() >= self.policy.max_attempts =>
                {
                    out.failed += 1;
                    ProjectionWorkEvent::Failed
                }
                ProjectionProcessorResult::RetryableFailure => {
                    out.retry += 1;
                    ProjectionWorkEvent::RetryScheduled
                }
            };
            let final_work = indexing
                .transition(event)
                .map_err(|_| ProjectionWorkerError::InvalidTransition)?;
            repository
                .replace(final_work.clone(), ProjectionWorkState::Indexing)
                .map_err(map_repo)?;
            if repository.get(final_work.identity()).map_err(map_repo)? != Some(final_work) {
                return Err(ProjectionWorkerError::RepositoryFailure);
            }
        }
        Ok(out)
    }
}
fn map_repo(_: ProjectionWorkRepositoryError) -> ProjectionWorkerError {
    ProjectionWorkerError::RepositoryFailure
}
