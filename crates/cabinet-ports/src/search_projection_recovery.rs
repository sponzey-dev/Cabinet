use cabinet_domain::workspace::WorkspaceId;

pub trait SearchProjectionRecoveryRunner {
    fn reconcile_workspace(
        &mut self,
        workspace: &WorkspaceId,
    ) -> Result<(), SearchProjectionRecoveryRunnerError>;
    fn verify_rebuilt_projection(&mut self) -> Result<(), SearchProjectionRecoveryRunnerError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchProjectionRecoveryRunnerError {
    Unavailable,
    CorruptedState,
}
