//! Normal restore retains the same-root Root→Doc authority from reads through compensation,
//! durable readback and derived handoff. Borrowed leases require exact port provenance and
//! local namespace identity; complete physical and version/preimage old/new scopes are
//! authorized before any canonical or preimage write. Unknown target attachments explicitly
//! preserve current relations rather than asserting an empty target set.

use std::path::PathBuf;

use cabinet_domain::asset::AssetId;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_revision_projection::{
    CurrentDocumentRevisionProjection, CurrentDocumentRevisionProjectionError,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentRevisionCommitResult,
};
use cabinet_ports::version_store::VersionStore;
use cabinet_usecases::document_revision_commit::CommitDocumentRevisionOutcomeKind;
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsOutcomeKind,
    ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};
use cabinet_usecases::restore_document_revision::{
    RestoreDocumentRevisionError, RestoreDocumentRevisionInput, RestoreDocumentRevisionOutput,
    RestoreDocumentRevisionUsecase,
};
use cabinet_usecases::restore_product_log::{
    NoopRestoreProductLogger, RestoreProductEvent, RestoreProductLogger,
};
use cabinet_usecases::restore_target_asset_preflight::{
    RestoreTargetAssetPreflightError, RestoreTargetAssetPreflightInput,
    RestoreTargetAssetPreflightOutcome, RestoreTargetAssetPreflightUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuard,
    WorkspaceAssetMutationScope,
};

use crate::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use crate::local_asset_availability_resolver::LocalAssetAvailabilityResolver;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_attachment_projection::{
    CurrentAttachmentProjectionSnapshot, LocalCurrentDocumentAttachmentProjection,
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
use crate::local_restore_attachment_preimage::LocalRestoreAttachmentPreimageStore;
use crate::local_version_store::LocalVersionStore;
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;

pub struct LocalRestoreDocumentRevisionRuntime {
    app_data_root: PathBuf,
    workspace_claims: LocalWorkspaceMutationClaim,
    usecase: RestoreDocumentRevisionUsecase,
    fingerprint: LocalDocumentMutationFingerprint,
    metadata: LocalDocumentRevisionMetadataSource,
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    journal: LocalDocumentOperationJournal,
    current_documents: LocalDocumentRepository,
    attachment_projection: LocalCurrentDocumentAttachmentProjection,
    attachment_preimages: LocalRestoreAttachmentPreimageStore,
    projection: LocalCurrentDocumentRevisionProjectionWriter,
    availability: LocalAssetAvailabilityResolver,
    preflight: RestoreTargetAssetPreflightUsecase,
    mutation_lock: LocalDocumentMutationLock,
    #[cfg(test)]
    after_compensation_pointer_check: Option<Box<dyn FnMut() + Send>>,
}

impl LocalRestoreDocumentRevisionRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        let mutation_lock = LocalDocumentMutationLock::new(app_data_root.clone());
        Self {
            app_data_root: app_data_root.clone(),
            workspace_claims: LocalWorkspaceMutationClaim::new(app_data_root.clone()),
            usecase: RestoreDocumentRevisionUsecase::new(body_policy),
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
            attachment_projection: LocalCurrentDocumentAttachmentProjection::new(
                app_data_root.clone(),
            ),
            attachment_preimages: LocalRestoreAttachmentPreimageStore::new(app_data_root.clone()),
            projection: LocalCurrentDocumentRevisionProjectionWriter::new(
                app_data_root.clone(),
                body_policy,
            ),
            availability: LocalAssetAvailabilityResolver::new(app_data_root),
            preflight: RestoreTargetAssetPreflightUsecase::new(),
            mutation_lock,
            #[cfg(test)]
            after_compensation_pointer_check: None,
        }
    }

    pub fn execute(
        &mut self,
        input: RestoreDocumentRevisionInput,
    ) -> Result<RestoreDocumentRevisionOutput, RestoreDocumentRevisionError> {
        self.execute_with_logger(input, &mut NoopRestoreProductLogger)
    }

    pub fn execute_with_logger(
        &mut self,
        input: RestoreDocumentRevisionInput,
        logger: &mut impl RestoreProductLogger,
    ) -> Result<RestoreDocumentRevisionOutput, RestoreDocumentRevisionError> {
        self.execute_with_logger_and_handoff(input, logger, |_, _, _| Ok(()))
    }

    /// Keeps a restore nonterminal until its authoritative derived-work handoff succeeds.
    /// A failed handoff uses the same guarded previous-current compensation as projection failure.
    pub fn execute_with_logger_and_handoff(
        &mut self,
        input: RestoreDocumentRevisionInput,
        logger: &mut impl RestoreProductLogger,
        handoff: impl FnMut(&WorkspaceId, &DocumentId, &VersionId) -> Result<(), ()>,
    ) -> Result<RestoreDocumentRevisionOutput, RestoreDocumentRevisionError> {
        self.execute_with_logger_and_handoff_guarded(input, logger, None, handoff)
    }

    /// Borrows the exact outer Root→Doc authority through compensation and handoff.
    /// The issuing claim instance and its immutable local namespace must match this runtime;
    /// workspace/document identity alone cannot authorize a foreign-root lease.
    pub fn execute_with_logger_and_handoff_with_guards(
        &mut self,
        input: RestoreDocumentRevisionInput,
        logger: &mut impl RestoreProductLogger,
        guard: &LocalDocumentMutationGuard,
        workspace_guard: &WorkspaceAssetMutationGuard<'_>,
        origin: &LocalWorkspaceMutationClaim,
        handoff: impl FnMut(&WorkspaceId, &DocumentId, &VersionId) -> Result<(), ()>,
    ) -> Result<RestoreDocumentRevisionOutput, RestoreDocumentRevisionError> {
        self.execute_with_logger_and_handoff_guarded(
            input,
            logger,
            Some((guard, workspace_guard, origin)),
            handoff,
        )
    }

    fn execute_with_logger_and_handoff_guarded(
        &mut self,
        input: RestoreDocumentRevisionInput,
        logger: &mut impl RestoreProductLogger,
        guard: Option<(
            &LocalDocumentMutationGuard,
            &WorkspaceAssetMutationGuard<'_>,
            &LocalWorkspaceMutationClaim,
        )>,
        mut handoff: impl FnMut(&WorkspaceId, &DocumentId, &VersionId) -> Result<(), ()>,
    ) -> Result<RestoreDocumentRevisionOutput, RestoreDocumentRevisionError> {
        logger.write_restore_product(RestoreProductEvent::Requested);
        let mut primary_committed = false;
        let result =
            self.execute_after_request(input, &mut primary_committed, logger, guard, &mut handoff);
        match &result {
            Ok(_) => {}
            Err(error) => logger.write_restore_product(if primary_committed {
                RestoreProductEvent::RecoveryRequired
            } else {
                restore_failure_event(*error)
            }),
        }
        result
    }

    fn execute_after_request(
        &mut self,
        input: RestoreDocumentRevisionInput,
        primary_committed: &mut bool,
        logger: &mut impl RestoreProductLogger,
        guard: Option<(
            &LocalDocumentMutationGuard,
            &WorkspaceAssetMutationGuard<'_>,
            &LocalWorkspaceMutationClaim,
        )>,
        handoff: &mut impl FnMut(&WorkspaceId, &DocumentId, &VersionId) -> Result<(), ()>,
    ) -> Result<RestoreDocumentRevisionOutput, RestoreDocumentRevisionError> {
        let operation_id = DocumentOperationId::new(input.operation_id())
            .map_err(|_| RestoreDocumentRevisionError::InvalidInput)?;
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| RestoreDocumentRevisionError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| RestoreDocumentRevisionError::InvalidInput)?;
        if self.app_data_root.as_os_str().is_empty() {
            return Err(RestoreDocumentRevisionError::InvalidInput);
        }
        let claims = self.workspace_claims.clone();
        let operations =
            DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone());
        let owned_workspace_guard;
        let workspace_guard = match guard {
            Some((_, workspace_guard, origin)) => {
                if workspace_guard.workspace_id() != &workspace_id
                    || !workspace_guard.was_acquired_from(origin)
                    || !claims.shares_authority_with(origin)
                {
                    return Err(RestoreDocumentRevisionError::RecoveryRequired);
                }
                workspace_guard
                    .authorize_scope(WorkspaceAssetMutationScope::Targets(&[]), &operations)
                    .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
                workspace_guard
            }
            None => {
                owned_workspace_guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
                    .execute(
                        &workspace_id,
                        WorkspaceAssetMutationScope::Targets(&[]),
                        &claims,
                        &operations,
                    )
                    .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
                &owned_workspace_guard
            }
        };
        let _owned_mutation_guard = match guard {
            Some((guard, _, _))
                if guard.matches(&self.mutation_lock, &workspace_id, &document_id) =>
            {
                None
            }
            Some(_) => return Err(RestoreDocumentRevisionError::RecoveryRequired),
            None => Some(
                self.mutation_lock
                    .acquire(&workspace_id, &document_id)
                    .map_err(|_| RestoreDocumentRevisionError::StorageUnavailable)?,
            ),
        };
        let target_version_id = cabinet_domain::version::VersionId::new(input.target_version_id())
            .map_err(|_| RestoreDocumentRevisionError::InvalidInput)?;
        let previous_version = VersionId::new(input.expected_current_version_id())
            .map_err(|_| RestoreDocumentRevisionError::InvalidInput)?;
        let target = self
            .versions
            .get_version_snapshot(&workspace_id, &document_id, &target_version_id)
            .map_err(|_| RestoreDocumentRevisionError::StorageUnavailable)?
            .ok_or(RestoreDocumentRevisionError::NotFound)?;
        match self
            .preflight
            .execute(
                RestoreTargetAssetPreflightInput::new(
                    workspace_id.as_str(),
                    target.attachment_state().clone(),
                ),
                &self.availability,
            )
            .map_err(map_preflight_error)?
        {
            RestoreTargetAssetPreflightOutcome::BlockedMissingAssets(_) => {
                return Err(RestoreDocumentRevisionError::MissingDependency);
            }
            RestoreTargetAssetPreflightOutcome::Available
            | RestoreTargetAssetPreflightOutcome::LegacyPreserved => {}
        }
        let previous_current = self
            .current_documents
            .get_current_by_id(&workspace_id, &document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?
            .ok_or(RestoreDocumentRevisionError::RecoveryRequired)?;
        let path = previous_current.path().clone();
        let previous_attachments = self
            .attachment_projection
            .snapshot_current(&workspace_id, &document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        let existing = self
            .journal
            .load_operation(&operation_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        if existing.is_none() {
            let current_pointer = self
                .pointer
                .load_current_version(&workspace_id, &document_id)
                .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
            if current_pointer.as_ref() != Some(&previous_version) {
                return Err(RestoreDocumentRevisionError::CommitConflict);
            }
        }
        let previous_record = self
            .versions
            .get_committed_version_record(&workspace_id, &document_id, &previous_version)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?
            .ok_or(RestoreDocumentRevisionError::RecoveryRequired)?;
        // The paged projection snapshot cannot authorize effects or a legacy preimage.
        // Validate it against a complete physical catalog while both leases are retained.
        let physical = DurableAssetAssociationCatalog::new(self.app_data_root.clone())
            .list_workspace_associations_complete(&workspace_id, 50_000)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?
            .into_iter()
            .filter(|association| association.document_id() == &document_id)
            .collect::<Vec<_>>();
        if physical.len() != previous_attachments.associations().len()
            || physical.iter().any(|association| {
                !previous_attachments.associations().iter().any(|snapshot| {
                    snapshot.asset_id() == association.asset_id()
                        && snapshot.label() == association.label()
                })
            })
        {
            return Err(RestoreDocumentRevisionError::RecoveryRequired);
        }
        let mut targets: Vec<AssetId> = physical
            .iter()
            .map(|association| association.asset_id().clone())
            .collect();
        if let Some(references) = target.attachment_state().references() {
            targets.extend(
                references
                    .iter()
                    .map(|reference| reference.asset_id().clone()),
            );
        }
        // An unknown target explicitly preserves the complete current relations; it is
        // never treated as an empty target set. Previous unknown retries need exact preimage.
        match previous_record.snapshot().attachment_state().references() {
            Some(references) => targets.extend(
                references
                    .iter()
                    .map(|reference| reference.asset_id().clone()),
            ),
            None if existing.is_some() => {
                let references = self
                    .attachment_preimages
                    .load_references(
                        &operation_id,
                        &workspace_id,
                        &document_id,
                        &previous_version,
                    )
                    .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?
                    .ok_or(RestoreDocumentRevisionError::RecoveryRequired)?;
                targets.extend(
                    references
                        .into_iter()
                        .map(|reference| reference.asset_id().clone()),
                );
            }
            None => {} // Complete physical baseline above is saved before any restore effect.
        }
        targets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        targets.dedup();
        workspace_guard
            .authorize_scope(WorkspaceAssetMutationScope::Targets(&targets), &operations)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        if previous_record
            .snapshot()
            .attachment_state()
            .references()
            .is_none()
        {
            if existing.is_none() {
                self.attachment_preimages
                    .save_if_absent(
                        &operation_id,
                        &workspace_id,
                        &document_id,
                        &previous_version,
                        previous_attachments.associations(),
                    )
                    .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
            }
        }
        let record_reader = self.versions.clone();
        let allocator_reader = self.versions.clone();
        let pointer_reader = self.pointer.clone();
        let allocator =
            LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
        let mut commit = GuardedDocumentRevisionCommit::new(&mut self.versions, &mut self.pointer);
        let output = self.usecase.execute(
            input,
            &record_reader,
            &self.fingerprint,
            &self.metadata,
            &self.metadata,
            &self.metadata,
            &allocator,
            &mut commit,
            &mut self.journal,
        )?;
        *primary_committed = true;
        logger.write_restore_product(RestoreProductEvent::PrimaryCommitted);
        if output.kind() == CommitDocumentRevisionOutcomeKind::Fresh {
            self.journal
                .record_restore_recovery_required(
                    &operation_id,
                    DocumentRevisionCommitResult::new(
                        output.version_id().clone(),
                        output.revision_number(),
                    ),
                )
                .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        }
        if output.kind() == CommitDocumentRevisionOutcomeKind::Resuming {
            let current = self
                .pointer
                .load_current_version(&workspace_id, &document_id)
                .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
            if current.as_ref() == Some(&previous_version) {
                self.pointer
                    .compare_and_set_current_version(
                        &workspace_id,
                        &document_id,
                        Some(&previous_version),
                        output.version_id().clone(),
                    )
                    .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
            } else if current.as_ref() != Some(output.version_id()) {
                return Err(RestoreDocumentRevisionError::RecoveryRequired);
            }
        }
        let projection_result = self.project_and_finalize(
            &workspace_id,
            &document_id,
            &path,
            &operation_id,
            &output,
            handoff,
        );
        if projection_result.is_err() {
            let _ = self.rollback_failed_restore_if_authoritative(
                &workspace_id,
                &document_id,
                &previous_version,
                &previous_current,
                &previous_attachments,
                output.version_id(),
                output.revision_number(),
            );
        }
        projection_result?;
        Ok(output)
    }

    fn project_and_finalize(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        path: &DocumentPath,
        operation_id: &DocumentOperationId,
        output: &RestoreDocumentRevisionOutput,
        handoff: &mut impl FnMut(&WorkspaceId, &DocumentId, &VersionId) -> Result<(), ()>,
    ) -> Result<(), RestoreDocumentRevisionError> {
        let record = self
            .versions
            .get_committed_version_record(workspace_id, document_id, output.version_id())
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?
            .ok_or(RestoreDocumentRevisionError::RecoveryRequired)?;
        ProjectCurrentDocumentAttachmentsUsecase::new()
            .execute(
                ProjectCurrentDocumentAttachmentsInput::new(
                    workspace_id.as_str(),
                    document_id.as_str(),
                    record.clone(),
                ),
                &mut self.attachment_projection,
            )
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        ProjectCurrentDocumentRevisionUsecase::new()
            .execute(
                ProjectCurrentDocumentRevisionInput::new(
                    workspace_id.as_str(),
                    path.as_str(),
                    record.clone(),
                ),
                &mut self.projection,
            )
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        let current_version = self
            .pointer
            .load_current_version(workspace_id, document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        let current = self
            .current_documents
            .get_current_by_id(workspace_id, document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        let expected_title = DocumentTitle::from_markdown_body(record.snapshot().body());
        if current_version.as_ref() != Some(output.version_id())
            || current.as_ref().is_none_or(|current| {
                current.body() != record.snapshot().body()
                    || current.metadata().title() != &expected_title
                    || current.path() != path
            })
        {
            return Err(RestoreDocumentRevisionError::RecoveryRequired);
        }
        let attachment_readback = ProjectCurrentDocumentAttachmentsUsecase::new()
            .execute(
                ProjectCurrentDocumentAttachmentsInput::new(
                    workspace_id.as_str(),
                    document_id.as_str(),
                    record,
                ),
                &mut self.attachment_projection,
            )
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        if attachment_readback.kind() == ProjectCurrentDocumentAttachmentsOutcomeKind::Applied {
            return Err(RestoreDocumentRevisionError::RecoveryRequired);
        }
        if output.kind() != CommitDocumentRevisionOutcomeKind::Replayed {
            handoff(workspace_id, document_id, output.version_id())
                .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
            self.journal
                .finish_restore_recovery(operation_id)
                .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        }
        Ok(())
    }

    fn rollback_failed_restore_if_authoritative(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        previous_version: &VersionId,
        previous_current: &CurrentDocumentRecord,
        previous_attachments: &CurrentAttachmentProjectionSnapshot,
        failed_version: &VersionId,
        failed_revision: DocumentRevisionNumber,
    ) -> Result<(), RestoreDocumentRevisionError> {
        let current_version = self
            .pointer
            .load_current_version(workspace_id, document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        if current_version.as_ref() != Some(failed_version) {
            return Err(RestoreDocumentRevisionError::RecoveryRequired);
        }
        #[cfg(test)]
        if let Some(hook) = self.after_compensation_pointer_check.as_mut() {
            hook();
        }
        self.attachment_projection
            .restore_snapshot_after_failed_revision(previous_attachments, failed_revision)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        let previous_record = self
            .versions
            .get_committed_version_record(workspace_id, document_id, previous_version)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?
            .ok_or(RestoreDocumentRevisionError::RecoveryRequired)?;
        let previous_revision = previous_record
            .entry()
            .revision_number()
            .ok_or(RestoreDocumentRevisionError::RecoveryRequired)?;
        if let Err(error) = self.projection.restore_previous_after_failed_revision(
            workspace_id,
            failed_version,
            failed_revision,
            CurrentDocumentRevisionProjection::new(
                previous_current.clone(),
                previous_version.clone(),
                previous_revision,
            ),
        ) {
            // If the projection identity is unavailable but the public projection already
            // contains the exact previous record, keep that record authoritative rather than
            // leaving the durable current-version pointer on the failed restore candidate.
            // The original failure remains RecoveryRequired, and the final pointer CAS below
            // still refuses to roll back a later operation.
            let current = self
                .current_documents
                .get_current_by_id(workspace_id, document_id)
                .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
            if !matches!(
                error,
                CurrentDocumentRevisionProjectionError::StorageUnavailable
            ) || !self
                .projection
                .current_identity_storage_unavailable(workspace_id, document_id)
                || current.as_ref() != Some(previous_current)
            {
                return Err(RestoreDocumentRevisionError::RecoveryRequired);
            }
        }
        let restored_current = self
            .current_documents
            .get_current_by_id(workspace_id, document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        let associations = self
            .attachment_projection
            .current_associations(workspace_id, document_id)
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)?;
        if restored_current.as_ref() != Some(previous_current)
            || associations.as_slice() != previous_attachments.associations()
        {
            return Err(RestoreDocumentRevisionError::RecoveryRequired);
        }
        self.pointer
            .compare_and_set_current_version(
                workspace_id,
                document_id,
                Some(failed_version),
                previous_version.clone(),
            )
            .map_err(|_| RestoreDocumentRevisionError::RecoveryRequired)
    }
}

const fn restore_failure_event(error: RestoreDocumentRevisionError) -> RestoreProductEvent {
    match error {
        RestoreDocumentRevisionError::CommitConflict
        | RestoreDocumentRevisionError::OperationConflict => RestoreProductEvent::Conflict,
        RestoreDocumentRevisionError::MissingDependency => RestoreProductEvent::BlockedMissingAsset,
        RestoreDocumentRevisionError::RecoveryRequired => RestoreProductEvent::RecoveryRequired,
        RestoreDocumentRevisionError::InvalidInput
        | RestoreDocumentRevisionError::NotFound
        | RestoreDocumentRevisionError::StorageUnavailable
        | RestoreDocumentRevisionError::FingerprintUnavailable
        | RestoreDocumentRevisionError::MetadataUnavailable
        | RestoreDocumentRevisionError::JournalUnavailable
        | RestoreDocumentRevisionError::CommitUnavailable => RestoreProductEvent::Failed,
    }
}

const fn map_preflight_error(
    error: RestoreTargetAssetPreflightError,
) -> RestoreDocumentRevisionError {
    match error {
        RestoreTargetAssetPreflightError::InvalidInput => {
            RestoreDocumentRevisionError::InvalidInput
        }
        RestoreTargetAssetPreflightError::StorageUnavailable => {
            RestoreDocumentRevisionError::StorageUnavailable
        }
        RestoreTargetAssetPreflightError::CorruptedData => {
            RestoreDocumentRevisionError::RecoveryRequired
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use crate::local_create_document_revision_runtime::LocalCreateDocumentRevisionRuntime;
    use crate::local_document_mutation_lock::LocalDocumentMutationLock;
    use crate::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
    use crate::local_update_document_revision_runtime::LocalUpdateDocumentRevisionRuntime;
    use cabinet_domain::asset::AssetId;
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    use cabinet_ports::document_repository::DocumentRepository;
    use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
    use cabinet_usecases::mutate_document_attachments::MutateDocumentAttachmentsInput;
    use cabinet_usecases::update_document_revision::UpdateDocumentRevisionError;
    use cabinet_usecases::update_document_revision::UpdateDocumentRevisionInput;

    static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn failed_restore_compensation_does_not_rewind_concurrent_update_attachments() {
        let temp = TempRoot::new();
        seed_asset(&temp.path);
        let created = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(CreateDocumentRevisionInput::new(
                "create-race",
                "workspace-race",
                "doc-race",
                "# Target\ntarget body",
                "local-user",
                "Create",
            ))
            .unwrap();
        let linked = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
            .execute(MutateDocumentAttachmentsInput::link(
                "link-race",
                "workspace-race",
                "doc-race",
                created.version_id().as_str(),
                asset_id().as_str(),
                "target asset",
                "local-user",
                "Attach",
            ))
            .unwrap();
        let previous = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
            .execute(MutateDocumentAttachmentsInput::unlink(
                "unlink-race",
                "workspace-race",
                "doc-race",
                linked.version_id().as_str(),
                asset_id().as_str(),
                "local-user",
                "Detach",
            ))
            .unwrap();
        assert!(current_associations(&temp.path).is_empty());

        let (checked_tx, checked_rx) = mpsc::sync_channel(0);
        let (release_tx, release_rx) = mpsc::sync_channel(0);
        let mut restore = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy());
        restore.after_compensation_pointer_check = Some(Box::new(move || {
            checked_tx.send(()).unwrap();
            let _ = release_rx.recv();
        }));
        let command = RestoreDocumentRevisionInput::new(
            "restore-race",
            "workspace-race",
            "doc-race",
            linked.version_id().as_str(),
            previous.version_id().as_str(),
            "local-user",
            "Restore",
        );
        let (candidate_tx, candidate_rx) = mpsc::channel();
        let restore_thread = thread::spawn(move || {
            restore.execute_with_logger_and_handoff(
                command,
                &mut NoopRestoreProductLogger,
                |_, _, version_id| {
                    candidate_tx.send(version_id.clone()).unwrap();
                    Err(())
                },
            )
        });
        let _candidate = candidate_rx
            .recv_timeout(Duration::from_secs(3))
            .expect("restore reaches derived handoff");
        checked_rx
            .recv_timeout(Duration::from_secs(3))
            .expect("restore checks candidate pointer before compensation");

        let update_root = temp.path.clone();
        let expected_candidate = current_version(&temp.path);
        let retry_expected_candidate = expected_candidate.clone();
        let (started_tx, started_rx) = mpsc::channel();
        let (update_tx, update_rx) = mpsc::channel();
        let update_thread = thread::spawn(move || {
            started_tx.send(()).unwrap();
            let result = LocalUpdateDocumentRevisionRuntime::new(update_root, policy()).execute(
                UpdateDocumentRevisionInput::new(
                    "update-during-compensation",
                    "workspace-race",
                    "doc-race",
                    expected_candidate.as_str(),
                    "# Newer\nnewer body",
                    "local-user",
                    "Update",
                ),
            );
            update_tx.send(result).unwrap();
        });
        started_rx
            .recv_timeout(Duration::from_secs(3))
            .expect("concurrent update starts while compensation holds the document guard");
        let contender = LocalDocumentMutationLock::new(temp.path.clone())
            .try_acquire(
                &WorkspaceId::new("workspace-race").unwrap(),
                &DocumentId::new("doc-race").unwrap(),
            )
            .expect("inspect same-document lock contention");
        assert!(
            contender.is_none(),
            "restore must retain the same-document guard throughout compensation"
        );
        let update_error = update_rx
            .recv_timeout(Duration::from_secs(3))
            .expect("common Root contention rejects update without waiting on Doc")
            .unwrap_err();
        update_thread.join().unwrap();
        assert_eq!(update_error, UpdateDocumentRevisionError::RecoveryRequired);
        release_tx.send(()).unwrap();
        let restore_error = restore_thread.join().unwrap().unwrap_err();
        let retry_error = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(UpdateDocumentRevisionInput::new(
                "update-during-compensation", "workspace-race", "doc-race",
                retry_expected_candidate.as_str(), "# Newer\nnewer body", "local-user", "Update",
            )).unwrap_err();

        assert_eq!(
            restore_error,
            RestoreDocumentRevisionError::RecoveryRequired
        );
        assert_eq!(retry_error, UpdateDocumentRevisionError::CommitConflict);
        assert_eq!(current_version(&temp.path), *previous.version_id());
        assert_eq!(
            current_body(&temp.path).as_deref(),
            Some("# Target\ntarget body")
        );
        assert_eq!(
            current_associations(&temp.path),
            Vec::new(),
            "the serialized stale update must not reattach the failed restore's asset",
        );
    }

    fn current_version(root: &std::path::Path) -> VersionId {
        LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(
                &WorkspaceId::new("workspace-race").unwrap(),
                &DocumentId::new("doc-race").unwrap(),
            )
            .unwrap()
            .unwrap()
    }

    fn current_body(root: &std::path::Path) -> Option<String> {
        LocalDocumentRepository::with_body_policy(
            root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
            policy(),
        )
        .get_current_by_id(
            &WorkspaceId::new("workspace-race").unwrap(),
            &DocumentId::new("doc-race").unwrap(),
        )
        .unwrap()
        .map(|current| current.body().as_str().to_string())
    }

    fn current_associations(root: &std::path::Path) -> Vec<(String, String)> {
        DurableAssetAssociationCatalog::new(root.to_path_buf())
            .list_assets(
                &WorkspaceId::new("workspace-race").unwrap(),
                &DocumentId::new("doc-race").unwrap(),
                10,
            )
            .unwrap()
            .into_iter()
            .map(|association| {
                (
                    association.asset_id().as_str().to_string(),
                    association.label().to_string(),
                )
            })
            .collect()
    }

    fn seed_asset(root: &std::path::Path) {
        let workspace_hex = "workspace-race"
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let path = root
            .join("assets/objects")
            .join(workspace_hex)
            .join(&asset_id().as_str()[..2])
            .join(format!("{}.bin", asset_id().as_str()));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"asset").unwrap();
    }

    fn asset_id() -> AssetId {
        AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
    }

    fn policy() -> DocumentBodyPolicy {
        DocumentBodyPolicy::new(4096).unwrap()
    }

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "sponzey-restore-compensation-race-{}-{nonce}-{}",
                std::process::id(),
                TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
