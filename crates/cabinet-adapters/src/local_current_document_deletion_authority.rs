//! Current deletion consumes the same local Root→Doc authority as other writers.
//! Physical, current canonical and expected-history references authorize every retry;
//! history and asset bytes are never removed by this read-only boundary.

use std::path::PathBuf;

use cabinet_domain::{document::DocumentId, version::VersionId, workspace::WorkspaceId};
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_usecases::workspace_asset_mutation_guard::WorkspaceAssetMutationGuard;

use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT;
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_asset_mutation_scope::authorize_document_asset_scope;
use crate::local_document_mutation_lock::{LocalDocumentMutationGuard, LocalDocumentMutationLock};
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_version_store::LocalVersionStore;
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;

/// Adapter-local preflight; callers must retain the returned proof across all deletion,
/// fan-out, Inbox cleanup, pointer removal and success readback effects.
pub struct LocalCurrentDocumentDeletionAuthority {
    root: PathBuf,
}

/// Path-free authorization failure; conflicts precede effects, unavailable evidence
/// must remain retryable rather than being interpreted as an empty reference scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentDocumentDeletionAuthorityError {
    InvalidAuthority,
    Conflict,
    RecoveryRequired,
}

/// Keeps both caller-owned leases borrowed until durable current absence is verified.
/// This is not an asset deletion permit and never certifies historical bytes as unused.
pub struct AuthorizedCurrentDocumentDeletion<'a, 'claim> {
    authority: &'a LocalCurrentDocumentDeletionAuthority,
    workspace: WorkspaceId,
    document: DocumentId,
    _document_guard: &'a LocalDocumentMutationGuard,
    _root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
}

impl LocalCurrentDocumentDeletionAuthority {
    /// Uses the immutable composition-root namespace; construction performs no I/O.
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Validates exact issuing origin, local namespace and document lease before reads.
    /// The expected version's known references remain in scope after current deletion;
    /// Unknown preserves the complete physical baseline without zero-reference promotion.
    pub fn authorize<'a, 'claim>(
        &'a self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected: &VersionId,
        document_guard: &'a LocalDocumentMutationGuard,
        root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &LocalWorkspaceMutationClaim,
    ) -> Result<AuthorizedCurrentDocumentDeletion<'a, 'claim>, CurrentDocumentDeletionAuthorityError>
    {
        use CurrentDocumentDeletionAuthorityError as Error;
        if self.root.as_os_str().is_empty()
            || root_guard.workspace_id() != workspace
            || !root_guard.was_acquired_from(origin)
            || !LocalWorkspaceMutationClaim::new(self.root.clone()).shares_authority_with(origin)
            || !document_guard.matches(
                &LocalDocumentMutationLock::new(self.root.clone()),
                workspace,
                document,
            )
        {
            return Err(Error::InvalidAuthority);
        }
        let current =
            LocalCurrentDocumentVersionPointer::new(self.root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(workspace, document)
                .map_err(|_| Error::RecoveryRequired)?;
        if current.as_ref().is_some_and(|current| current != expected) {
            return Err(Error::Conflict);
        }
        let record = LocalVersionStore::new(self.root.join(LOCAL_DOCUMENT_VERSION_ROOT))
            .get_committed_version_record(workspace, document, expected)
            .map_err(|_| Error::RecoveryRequired)?
            .ok_or(Error::RecoveryRequired)?;
        let targets = record
            .snapshot()
            .attachment_state()
            .references()
            .map(|references| {
                references
                    .iter()
                    .map(|reference| reference.asset_id().clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        authorize_document_asset_scope(&self.root, workspace, document, root_guard, &targets)
            .map_err(|_| Error::RecoveryRequired)?;
        Ok(AuthorizedCurrentDocumentDeletion {
            authority: self,
            workspace: workspace.clone(),
            document: document.clone(),
            _document_guard: document_guard,
            _root_guard: root_guard,
        })
    }
}

impl AuthorizedCurrentDocumentDeletion<'_, '_> {
    /// Checks durable current projection and pointer absence under the retained leases.
    /// A read error or remaining current state is recovery-required, never successful deletion.
    pub fn verify_current_absence(&self) -> Result<(), CurrentDocumentDeletionAuthorityError> {
        use CurrentDocumentDeletionAuthorityError as Error;
        let root = &self.authority.root;
        let current =
            LocalDocumentRepository::new(root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT))
                .get_current_by_id(&self.workspace, &self.document)
                .map_err(|_| Error::RecoveryRequired)?;
        let pointer =
            LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(&self.workspace, &self.document)
                .map_err(|_| Error::RecoveryRequired)?;
        if current.is_some() || pointer.is_some() {
            Err(Error::RecoveryRequired)
        } else {
            Ok(())
        }
    }
}
