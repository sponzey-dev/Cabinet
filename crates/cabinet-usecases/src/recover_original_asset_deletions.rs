//! Workspace recovery contract; existing original-deletion states own each operation.
use crate::delete_original_asset::{
    AssetOriginalDeletionProductLogger, DeleteOriginalAssetInput, DeleteOriginalAssetUsecase,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository,
    AssetOriginalDeletionOperationRepositoryError as RepositoryError,
};
use cabinet_ports::asset_search_index::{
    AssetSearchProjectionPresenceReader, AssetSearchProjectionWriter,
};
use cabinet_ports::asset_store::AssetOriginalDeletionStore;
use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReader;
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoverOriginalAssetDeletionsError {
    InvalidInput,
    Claim(WorkspaceMutationClaimError),
    Repository(RepositoryError),
}
impl RecoverOriginalAssetDeletionsError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "asset_original_delete_recovery.invalid_input",
            Self::Claim(error) => error.code(),
            Self::Repository(error) => error.code(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RecoverOriginalAssetDeletionsInput {
    workspace: WorkspaceId,
    limit: usize,
}
impl RecoverOriginalAssetDeletionsInput {
    pub fn new(workspace: &str, limit: usize) -> Result<Self, RecoverOriginalAssetDeletionsError> {
        if limit == 0 {
            return Err(RecoverOriginalAssetDeletionsError::InvalidInput);
        }
        Ok(Self {
            workspace: WorkspaceId::new(workspace)
                .map_err(|_| RecoverOriginalAssetDeletionsError::InvalidInput)?,
            limit,
        })
    }
    pub fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
}

pub struct RecoverOriginalAssetDeletionsUsecase;
impl RecoverOriginalAssetDeletionsUsecase {
    pub const fn new() -> Self {
        Self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn execute<C, M, R, S, O, L>(
        &self,
        input: RecoverOriginalAssetDeletionsInput,
        claims: &C,
        metadata: &mut M,
        references: &R,
        store: &mut S,
        search: &mut (impl AssetSearchProjectionWriter + AssetSearchProjectionPresenceReader),
        operations: &mut O,
        logger: &mut L,
    ) -> Result<RecoverOriginalAssetDeletionsOutput, RecoverOriginalAssetDeletionsError>
    where
        C: WorkspaceMutationClaimPort,
        M: AssetMetadataCatalog,
        R: CurrentAssetReferenceReader,
        S: AssetOriginalDeletionStore,
        O: AssetOriginalDeletionOperationRepository,
        L: AssetOriginalDeletionProductLogger,
    {
        use RecoverOriginalAssetDeletionsError as Error;
        let lease = claims.acquire(&input.workspace).map_err(Error::Claim)?;
        let listed = operations
            .list_active(&input.workspace, input.limit)
            .map_err(Error::Repository)?;
        if listed.len() > input.limit {
            return Err(Error::Repository(RepositoryError::LimitExceeded));
        }
        let mut identities = HashSet::new();
        let mut assets = HashSet::new();
        let mut commands = Vec::with_capacity(listed.len());
        // Validate the entire snapshot before any operation can mutate canonical storage.
        // Missing/drifting reloads must not fall through to the command's new-reservation path.
        for operation in &listed {
            if operation.workspace_id() != &input.workspace
                || operation.state().is_terminal()
                || !identities.insert(operation.operation_id().as_str())
                || !assets.insert(operation.asset_id().as_str())
            {
                return Err(Error::Repository(RepositoryError::CorruptedRecord));
            }
            let current = operations
                .get(&input.workspace, operation.operation_id())
                .map_err(Error::Repository)?
                .ok_or(Error::Repository(RepositoryError::CorruptedRecord))?;
            if &current != operation {
                return Err(Error::Repository(RepositoryError::Conflict));
            }
            commands.push(
                DeleteOriginalAssetInput::new(
                    input.workspace.as_str(),
                    operation.asset_id().as_str(),
                    operation.expected_asset_version(),
                    operation.operation_id().as_str(),
                )
                .map_err(|_| Error::Repository(RepositoryError::CorruptedRecord))?,
            );
        }
        let admission = BorrowedAdmission {
            workspace: &input.workspace,
            lease: lease.as_ref(),
        };
        let mut result = RecoverOriginalAssetDeletionsOutput {
            completed: 0,
            deferred: 0,
        };
        for command in commands {
            match DeleteOriginalAssetUsecase::new().execute(
                command, &admission, metadata, references, store, search, operations, logger,
            ) {
                Ok(_) => result.completed += 1,
                Err(_) => result.deferred += 1,
            }
        }
        Ok(result)
    }
}

// A child command may borrow only this call's retained, exact-workspace authority.
struct BorrowedAdmission<'a> {
    workspace: &'a WorkspaceId,
    lease: &'a dyn WorkspaceMutationClaimLease,
}
struct BorrowedLease<'a> {
    _owner: &'a dyn WorkspaceMutationClaimLease,
}
impl WorkspaceMutationClaimLease for BorrowedLease<'_> {}
impl WorkspaceMutationClaimPort for BorrowedAdmission<'_> {
    fn acquire<'a>(
        &'a self,
        workspace: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        if workspace != self.workspace {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        Ok(Box::new(BorrowedLease { _owner: self.lease }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecoverOriginalAssetDeletionsOutput {
    completed: usize,
    deferred: usize,
}
impl RecoverOriginalAssetDeletionsOutput {
    /// Combines verified batches; bootstrap must first establish a complete workspace list.
    pub fn combine(self, other: Self) -> Self {
        Self {
            completed: self.completed + other.completed,
            deferred: self.deferred + other.deferred,
        }
    }
    pub fn completed(&self) -> usize {
        self.completed
    }
    pub fn deferred(&self) -> usize {
        self.deferred
    }
    pub fn all_operations_completed(&self) -> bool {
        self.deferred == 0
    }
}
