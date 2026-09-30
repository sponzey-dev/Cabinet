use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_workspace_catalog::{
    CurrentWorkspaceCatalog, CurrentWorkspaceCatalogError,
};
use cabinet_ports::search_projection_generation::SearchProjectionGeneration;
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepository,
    SearchProjectionGenerationRepositoryError,
};
use cabinet_ports::search_projection_recovery::{
    SearchProjectionRecoveryRunner, SearchProjectionRecoveryRunnerError,
};
use cabinet_usecases::search_projection_recovery_bootstrap::{
    BootstrapSearchProjectionRecoveryError, BootstrapSearchProjectionRecoveryInput,
    BootstrapSearchProjectionRecoveryUsecase,
};

#[test]
fn recovery_reconciles_all_workspaces_before_verified_active_generation() {
    let mut generations = FakeGenerations::default();
    let mut runner = FakeRunner::default();
    let output = BootstrapSearchProjectionRecoveryUsecase::new()
        .execute(
            BootstrapSearchProjectionRecoveryInput::new(10),
            &FakeCatalog {
                values: Ok(vec![workspace("one"), workspace("two")]),
            },
            &mut generations,
            &mut runner,
        )
        .unwrap();
    assert_eq!(output.reconciled_workspace_count(), 2);
    assert_eq!(runner.calls, vec!["one", "two", "verify"]);
    assert!(matches!(
        generations.current,
        Some(SearchProjectionGeneration::Active(_))
    ));
}

#[test]
fn reconciliation_failure_leaves_initial_generation_recovery_required() {
    let mut generations = FakeGenerations::default();
    let mut runner = FakeRunner {
        fail: true,
        ..Default::default()
    };
    let error = BootstrapSearchProjectionRecoveryUsecase::new().execute(
        BootstrapSearchProjectionRecoveryInput::new(10),
        &FakeCatalog {
            values: Ok(vec![workspace("one")]),
        },
        &mut generations,
        &mut runner,
    );
    assert_eq!(
        error,
        Err(BootstrapSearchProjectionRecoveryError::RunnerUnavailable)
    );
    assert!(matches!(
        generations.current,
        Some(SearchProjectionGeneration::RecoveryRequired { .. })
    ));
}

fn workspace(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).unwrap()
}
struct FakeCatalog {
    values: Result<Vec<WorkspaceId>, CurrentWorkspaceCatalogError>,
}
impl CurrentWorkspaceCatalog for FakeCatalog {
    fn list_current_workspaces(
        &self,
        _: usize,
    ) -> Result<Vec<WorkspaceId>, CurrentWorkspaceCatalogError> {
        self.values.clone()
    }
}
#[derive(Default)]
struct FakeGenerations {
    current: Option<SearchProjectionGeneration>,
}
impl SearchProjectionGenerationRepository for FakeGenerations {
    fn get(
        &self,
    ) -> Result<Option<SearchProjectionGeneration>, SearchProjectionGenerationRepositoryError> {
        Ok(self.current.clone())
    }
    fn create(
        &mut self,
        value: SearchProjectionGeneration,
    ) -> Result<SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepositoryError>
    {
        if self.current.is_some() {
            Ok(SearchProjectionGenerationCreateOutcome::AlreadyExists)
        } else {
            self.current = Some(value);
            Ok(SearchProjectionGenerationCreateOutcome::Created)
        }
    }
    fn replace(
        &mut self,
        value: SearchProjectionGeneration,
        expected: SearchProjectionGeneration,
    ) -> Result<(), SearchProjectionGenerationRepositoryError> {
        if self.current != Some(expected) {
            return Err(SearchProjectionGenerationRepositoryError::Conflict);
        }
        self.current = Some(value);
        Ok(())
    }
}
#[derive(Default)]
struct FakeRunner {
    calls: Vec<&'static str>,
    fail: bool,
}
impl SearchProjectionRecoveryRunner for FakeRunner {
    fn reconcile_workspace(
        &mut self,
        workspace: &WorkspaceId,
    ) -> Result<(), SearchProjectionRecoveryRunnerError> {
        self.calls.push(if workspace.as_str() == "one" {
            "one"
        } else {
            "two"
        });
        if self.fail {
            Err(SearchProjectionRecoveryRunnerError::Unavailable)
        } else {
            Ok(())
        }
    }
    fn verify_rebuilt_projection(&mut self) -> Result<(), SearchProjectionRecoveryRunnerError> {
        self.calls.push("verify");
        Ok(())
    }
}
