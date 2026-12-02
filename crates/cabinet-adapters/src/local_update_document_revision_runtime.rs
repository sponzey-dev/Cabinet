//! Canonical updates retain Root→Doc authority and publish matching attachment/current versions.
//! Unknown legacy snapshots keep their physical associations without claiming a Ready empty set.

use std::path::PathBuf;

use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::local_current_document_attachment_projection::LocalCurrentDocumentAttachmentProjection;
use crate::local_document_asset_mutation_scope::{
    authorize_document_asset_scope, verify_ready_document_assets,
};
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::version_store::VersionStore;
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};
use cabinet_usecases::update_document_revision::{
    UpdateDocumentRevisionError, UpdateDocumentRevisionInput, UpdateDocumentRevisionOutput,
    UpdateDocumentRevisionUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuard,
    WorkspaceAssetMutationScope,
};

use crate::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_revision_projection::{
    LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT, LocalCurrentDocumentRevisionProjectionWriter,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_mutation_fingerprint::LocalDocumentMutationFingerprint;
use crate::local_document_mutation_lock::{LocalDocumentMutationGuard, LocalDocumentMutationLock};
use crate::local_document_operation_journal::LocalDocumentOperationJournal;
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_document_revision_metadata::{
    LocalDocumentRevisionMetadataSource, LocalDocumentRevisionNumberAllocator,
};
use crate::local_version_store::LocalVersionStore;

pub struct LocalUpdateDocumentRevisionRuntime {
    app_data_root: PathBuf,
    workspace_claims: LocalWorkspaceMutationClaim,
    attachments: LocalCurrentDocumentAttachmentProjection,
    usecase: UpdateDocumentRevisionUsecase,
    fingerprint: LocalDocumentMutationFingerprint,
    metadata: LocalDocumentRevisionMetadataSource,
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    journal: LocalDocumentOperationJournal,
    current_documents: LocalDocumentRepository,
    projection: LocalCurrentDocumentRevisionProjectionWriter,
    mutation_lock: LocalDocumentMutationLock,
}

impl LocalUpdateDocumentRevisionRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        let mutation_lock = LocalDocumentMutationLock::new(app_data_root.clone());
        Self {
            app_data_root: app_data_root.clone(),
            workspace_claims: LocalWorkspaceMutationClaim::new(app_data_root.clone()),
            attachments: LocalCurrentDocumentAttachmentProjection::new(app_data_root.clone()),
            usecase: UpdateDocumentRevisionUsecase::new(body_policy),
            fingerprint: LocalDocumentMutationFingerprint::new(),
            metadata: LocalDocumentRevisionMetadataSource::new(),
            versions: LocalVersionStore::with_body_policy(
                app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                body_policy,
            ),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            journal: LocalDocumentOperationJournal::new(
                app_data_root.join(LOCAL_DOCUMENT_JOURNAL_ROOT),
            ),
            current_documents: LocalDocumentRepository::with_body_policy(
                app_data_root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
                body_policy,
            ),
            projection: LocalCurrentDocumentRevisionProjectionWriter::new(
                app_data_root,
                body_policy,
            ),
            mutation_lock,
        }
    }

    pub fn execute(
        &mut self,
        input: UpdateDocumentRevisionInput,
    ) -> Result<UpdateDocumentRevisionOutput, UpdateDocumentRevisionError> {
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| UpdateDocumentRevisionError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| UpdateDocumentRevisionError::InvalidInput)?;
        if self.app_data_root.as_os_str().is_empty() {
            return Err(UpdateDocumentRevisionError::InvalidInput);
        }
        let claims = self.workspace_claims.clone();
        let root_guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
            .execute(
                &workspace_id,
                WorkspaceAssetMutationScope::Targets(&[]),
                &claims,
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?;
        let guard = self
            .mutation_lock
            .acquire(&workspace_id, &document_id)
            .map_err(|_| UpdateDocumentRevisionError::StorageUnavailable)?;
        self.execute_with_guards(input, &guard, &root_guard, &claims)
    }

    /// Borrows exact same-root Root→Doc authority through both current projections.
    /// An older committed operation cannot repair a newer current's missing marker:
    /// current-version mismatch returns RecoveryRequired before projection writes.
    pub fn execute_with_guards(
        &mut self,
        input: UpdateDocumentRevisionInput,
        guard: &LocalDocumentMutationGuard,
        root_guard: &WorkspaceAssetMutationGuard<'_>,
        origin: &LocalWorkspaceMutationClaim,
    ) -> Result<UpdateDocumentRevisionOutput, UpdateDocumentRevisionError> {
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| UpdateDocumentRevisionError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| UpdateDocumentRevisionError::InvalidInput)?;
        if self.app_data_root.as_os_str().is_empty()
            || !guard.matches(&self.mutation_lock, &workspace_id, &document_id)
            || root_guard.workspace_id() != &workspace_id
            || !root_guard.was_acquired_from(origin)
            || !self.workspace_claims.shares_authority_with(origin)
        {
            return Err(UpdateDocumentRevisionError::RecoveryRequired);
        }
        let expected = VersionId::new(input.expected_current_version_id())
            .map_err(|_| UpdateDocumentRevisionError::InvalidInput)?;
        let snapshot = self
            .versions
            .get_version_snapshot(&workspace_id, &document_id, &expected)
            .map_err(|_| UpdateDocumentRevisionError::StorageUnavailable)?
            .ok_or(UpdateDocumentRevisionError::NotFound)?;
        let references = snapshot
            .attachment_state()
            .references()
            .map(|references| {
                references
                    .iter()
                    .map(|reference| reference.asset_id().clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        // Unknown metadata is not asserted empty: the helper also reads the complete physical baseline.
        authorize_document_asset_scope(
            &self.app_data_root,
            &workspace_id,
            &document_id,
            root_guard,
            &references,
        )
        .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?;
        self.execute_locked(input, workspace_id, document_id)
    }

    fn execute_locked(
        &mut self,
        input: UpdateDocumentRevisionInput,
        workspace_id: WorkspaceId,
        document_id: DocumentId,
    ) -> Result<UpdateDocumentRevisionOutput, UpdateDocumentRevisionError> {
        let path = self
            .current_documents
            .get_current_by_id(&workspace_id, &document_id)
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?
            .ok_or(UpdateDocumentRevisionError::RecoveryRequired)?
            .path()
            .clone();
        let snapshot_reader = self.versions.clone();
        let allocator_reader = self.versions.clone();
        let pointer_reader = self.pointer.clone();
        let allocator =
            LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
        let mut commit = GuardedDocumentRevisionCommit::new(&mut self.versions, &mut self.pointer);
        let output = self.usecase.execute(
            input,
            &snapshot_reader,
            &self.fingerprint,
            &self.metadata,
            &self.metadata,
            &self.metadata,
            &allocator,
            &mut commit,
            &mut self.journal,
        )?;
        let record = self
            .versions
            .get_committed_version_record(&workspace_id, &document_id, output.version_id())
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?
            .ok_or(UpdateDocumentRevisionError::RecoveryRequired)?;
        if self
            .pointer
            .load_current_version(&workspace_id, &document_id)
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?
            .as_ref()
            != Some(output.version_id())
        {
            return Err(UpdateDocumentRevisionError::RecoveryRequired);
        }
        ProjectCurrentDocumentAttachmentsUsecase::new()
            .execute(
                ProjectCurrentDocumentAttachmentsInput::new(
                    workspace_id.as_str(),
                    document_id.as_str(),
                    record.clone(),
                ),
                &mut self.attachments,
            )
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?;
        verify_ready_document_assets(&self.app_data_root, &workspace_id, &document_id, &record)
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?;
        ProjectCurrentDocumentRevisionUsecase::new()
            .execute(
                ProjectCurrentDocumentRevisionInput::new(
                    workspace_id.as_str(),
                    path.as_str(),
                    record,
                ),
                &mut self.projection,
            )
            .map_err(|_| UpdateDocumentRevisionError::RecoveryRequired)?;
        Ok(output)
    }
}
