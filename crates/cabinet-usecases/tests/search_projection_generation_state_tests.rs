use cabinet_ports::search_projection_generation::SearchProjectionGeneration;
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepository,
    SearchProjectionGenerationRepositoryError,
};
use cabinet_usecases::search_projection_generation_state::{
    AdvanceSearchProjectionGenerationInput, AdvanceSearchProjectionGenerationUsecase,
    SearchProjectionGenerationStateError,
};

#[test]
fn acknowledged_but_unpersisted_generation_transition_is_not_success() {
    for current in [None, Some(SearchProjectionGeneration::absent())] {
        let mut repository = FakeRepository {
            current,
            suppress_write: true,
            ..Default::default()
        };
        assert_eq!(
            AdvanceSearchProjectionGenerationUsecase::new().execute(
                AdvanceSearchProjectionGenerationInput::build_requested(),
                &mut repository
            ),
            Err(SearchProjectionGenerationStateError::Conflict)
        );
    }
}

#[test]
fn build_request_persists_initial_generation_from_absent_state() {
    let mut repository = FakeRepository::default();
    let output = AdvanceSearchProjectionGenerationUsecase::new()
        .execute(
            AdvanceSearchProjectionGenerationInput::build_requested(),
            &mut repository,
        )
        .expect("advance");
    assert!(matches!(
        output.generation(),
        SearchProjectionGeneration::Building { active: None, .. }
    ));
    assert_eq!(repository.current, Some(output.generation().clone()));
}

#[test]
fn repository_conflict_fails_closed_without_reporting_transition() {
    let mut repository = FakeRepository {
        current: Some(SearchProjectionGeneration::absent()),
        replace_error: Some(SearchProjectionGenerationRepositoryError::Conflict),
        ..Default::default()
    };
    let output = AdvanceSearchProjectionGenerationUsecase::new().execute(
        AdvanceSearchProjectionGenerationInput::build_requested(),
        &mut repository,
    );
    assert_eq!(output, Err(SearchProjectionGenerationStateError::Conflict));
}

#[test]
fn unavailable_or_corrupt_generation_state_fails_closed() {
    for (error, expected) in [
        (
            SearchProjectionGenerationRepositoryError::StorageUnavailable,
            SearchProjectionGenerationStateError::RepositoryUnavailable,
        ),
        (
            SearchProjectionGenerationRepositoryError::CorruptedRecord,
            SearchProjectionGenerationStateError::RecoveryRequired,
        ),
    ] {
        let mut repository = FakeRepository {
            get_error: Some(error),
            ..Default::default()
        };
        assert_eq!(
            AdvanceSearchProjectionGenerationUsecase::new().execute(
                AdvanceSearchProjectionGenerationInput::build_requested(),
                &mut repository,
            ),
            Err(expected)
        );
    }
}

#[derive(Default)]
struct FakeRepository {
    suppress_write: bool,
    current: Option<SearchProjectionGeneration>,
    get_error: Option<SearchProjectionGenerationRepositoryError>,
    replace_error: Option<SearchProjectionGenerationRepositoryError>,
}

impl SearchProjectionGenerationRepository for FakeRepository {
    fn get(
        &self,
    ) -> Result<Option<SearchProjectionGeneration>, SearchProjectionGenerationRepositoryError> {
        if let Some(error) = self.get_error {
            return Err(error);
        }
        Ok(self.current.clone())
    }
    fn create(
        &mut self,
        generation: SearchProjectionGeneration,
    ) -> Result<SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepositoryError>
    {
        if self.current.is_some() {
            return Ok(SearchProjectionGenerationCreateOutcome::AlreadyExists);
        }
        if !self.suppress_write {
            self.current = Some(generation);
        }
        Ok(SearchProjectionGenerationCreateOutcome::Created)
    }
    fn replace(
        &mut self,
        generation: SearchProjectionGeneration,
        expected: SearchProjectionGeneration,
    ) -> Result<(), SearchProjectionGenerationRepositoryError> {
        if let Some(error) = self.replace_error {
            return Err(error);
        }
        if self.current != Some(expected) {
            return Err(SearchProjectionGenerationRepositoryError::Conflict);
        }
        if !self.suppress_write {
            self.current = Some(generation);
        }
        Ok(())
    }
}
