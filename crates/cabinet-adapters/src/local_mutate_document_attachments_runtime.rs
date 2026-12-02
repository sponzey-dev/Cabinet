//! Canonical append-only attachment mutations over stores initialized by app bootstrap.
//! Callers composing effects with other asset writers retain the common workspace authority
//! through projection/readback/handoff; document guards do not replace that workspace claim.
//! Committed startup recovery owns Root→Doc, reloads exact journal identity and complete
//! old/new references, defers uncertain scopes without writes, and retains both leases
//! through durable current/Ready readback and the composition-supplied Graph handoff.

use std::path::PathBuf;

use cabinet_domain::asset::AssetReference;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId, DocumentTitle};
use cabinet_domain::document_revision::{DocumentExpectedCurrentVersion, DocumentMutationKind};
use cabinet_domain::projection_work::ProjectionChangeKind;
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::{
    AssetAssociationCatalog, AssetAssociationCatalogError,
};
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalState,
};
use cabinet_usecases::mutate_document_attachments::{
    MutateDocumentAttachmentsError, MutateDocumentAttachmentsInput,
    MutateDocumentAttachmentsOutput, MutateDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};
use cabinet_usecases::restore_target_asset_preflight::{
    RestoreTargetAssetPreflightInput, RestoreTargetAssetPreflightOutcome,
    RestoreTargetAssetPreflightUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuard,
    WorkspaceAssetMutationScope,
};

use crate::durable_asset_association_catalog::{
    DurableAssetAssociationCatalog, current_association_record_fits,
};
use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use crate::local_asset_availability_resolver::LocalAssetAvailabilityResolver;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_attachment_projection::{
    LocalCurrentDocumentAttachmentProjection, MAX_DOCUMENT_ATTACHMENTS,
};
use crate::local_current_document_revision_projection::{
    LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT, LocalCurrentDocumentRevisionProjectionWriter,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_asset_mutation_scope::{
    authorize_document_asset_scope, verify_ready_document_assets,
};
use crate::local_document_mutation_fingerprint::LocalDocumentMutationFingerprint;
use crate::local_document_mutation_lock::{LocalDocumentMutationGuard, LocalDocumentMutationLock};
use crate::local_document_operation_journal::{
    LocalDocumentOperationJournal, LocalRestoreCandidateScanError,
};
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_document_revision_metadata::{
    LocalDocumentRevisionMetadataSource, LocalDocumentRevisionNumberAllocator,
};
use crate::local_version_store::LocalVersionStore;
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;

pub struct LocalMutateDocumentAttachmentsRuntime {
    app_data_root: PathBuf,
    usecase: MutateDocumentAttachmentsUsecase,
    fingerprint: LocalDocumentMutationFingerprint,
    metadata: LocalDocumentRevisionMetadataSource,
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    journal: LocalDocumentOperationJournal,
    current_documents: LocalDocumentRepository,
    attachment_projection: LocalCurrentDocumentAttachmentProjection,
    legacy_associations: DurableAssetAssociationCatalog,
    projection: LocalCurrentDocumentRevisionProjectionWriter,
    mutation_lock: LocalDocumentMutationLock,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveredAttachmentMutationProjection {
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    version_id: VersionId,
    change_kind: ProjectionChangeKind,
}

impl RecoveredAttachmentMutationProjection {
    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }

    pub const fn change_kind(&self) -> ProjectionChangeKind {
        self.change_kind
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalAttachmentMutationProjectionRecoveryOutput {
    recovered: Vec<RecoveredAttachmentMutationProjection>,
    skipped_stale_count: usize,
    deferred_count: usize,
}

impl LocalAttachmentMutationProjectionRecoveryOutput {
    pub fn recovered(&self) -> &[RecoveredAttachmentMutationProjection] {
        &self.recovered
    }

    pub const fn skipped_stale_count(&self) -> usize {
        self.skipped_stale_count
    }

    /// Busy, reserved or incomplete candidates left untouched; not a workspace completion proof.
    pub const fn deferred_count(&self) -> usize {
        self.deferred_count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalAttachmentMutationProjectionRecoveryError {
    InvalidPolicy,
    StorageUnavailable,
    CorruptedData,
    RecoveryRequired,
}

impl LocalMutateDocumentAttachmentsRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        let mutation_lock = LocalDocumentMutationLock::new(app_data_root.clone());
        Self {
            app_data_root: app_data_root.clone(),
            usecase: MutateDocumentAttachmentsUsecase::new(),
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
            legacy_associations: DurableAssetAssociationCatalog::new(app_data_root.clone()),
            projection: LocalCurrentDocumentRevisionProjectionWriter::new(
                app_data_root,
                body_policy,
            ),
            mutation_lock,
        }
    }

    pub fn execute(
        &mut self,
        input: MutateDocumentAttachmentsInput,
    ) -> Result<MutateDocumentAttachmentsOutput, MutateDocumentAttachmentsError> {
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| MutateDocumentAttachmentsError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| MutateDocumentAttachmentsError::InvalidInput)?;
        let guard = self
            .mutation_lock
            .acquire(&workspace_id, &document_id)
            .map_err(|_| MutateDocumentAttachmentsError::StorageUnavailable)?;
        self.execute_with_guard(input, &guard)
    }

    pub fn execute_with_guard(
        &mut self,
        input: MutateDocumentAttachmentsInput,
        guard: &LocalDocumentMutationGuard,
    ) -> Result<MutateDocumentAttachmentsOutput, MutateDocumentAttachmentsError> {
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| MutateDocumentAttachmentsError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| MutateDocumentAttachmentsError::InvalidInput)?;
        if !guard.matches(&self.mutation_lock, &workspace_id, &document_id) {
            return Err(MutateDocumentAttachmentsError::RecoveryRequired);
        }
        self.execute_locked(input, workspace_id, document_id)
    }

    fn execute_locked(
        &mut self,
        input: MutateDocumentAttachmentsInput,
        workspace_id: WorkspaceId,
        document_id: DocumentId,
    ) -> Result<MutateDocumentAttachmentsOutput, MutateDocumentAttachmentsError> {
        let path = self
            .current_documents
            .get_current_by_id(&workspace_id, &document_id)
            .map_err(|_| MutateDocumentAttachmentsError::RecoveryRequired)?
            .ok_or(MutateDocumentAttachmentsError::RecoveryRequired)?
            .path()
            .clone();
        let input = self.resolve_legacy_attachment_baseline(input, &workspace_id, &document_id)?;
        let expected_version = VersionId::new(input.expected_current_version())
            .map_err(|_| MutateDocumentAttachmentsError::InvalidInput)?;
        let expected = self
            .versions
            .get_committed_version_record(&workspace_id, &document_id, &expected_version)
            .map_err(|_| MutateDocumentAttachmentsError::StorageUnavailable)?
            .ok_or(MutateDocumentAttachmentsError::NotFound)?;
        let transition =
            input.preview_snapshot_transition(expected.snapshot().attachment_state())?;
        if transition
            .state()
            .references()
            .is_some_and(|references| references.len() > MAX_DOCUMENT_ATTACHMENTS
                || references.iter().any(|reference| !current_association_record_fits(&document_id, reference.label())))
        {
            return Err(MutateDocumentAttachmentsError::InvalidInput);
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
            &pointer_reader,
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
            .map_err(|_| MutateDocumentAttachmentsError::RecoveryRequired)?
            .ok_or(MutateDocumentAttachmentsError::RecoveryRequired)?;
        ProjectCurrentDocumentAttachmentsUsecase::new()
            .execute(
                ProjectCurrentDocumentAttachmentsInput::new(
                    workspace_id.as_str(),
                    document_id.as_str(),
                    record.clone(),
                ),
                &mut self.attachment_projection,
            )
            .map_err(|_| MutateDocumentAttachmentsError::RecoveryRequired)?;
        ProjectCurrentDocumentRevisionUsecase::new()
            .execute(
                ProjectCurrentDocumentRevisionInput::new(
                    workspace_id.as_str(),
                    path.as_str(),
                    record,
                ),
                &mut self.projection,
            )
            .map_err(|_| MutateDocumentAttachmentsError::RecoveryRequired)?;
        Ok(output)
    }

    fn resolve_legacy_attachment_baseline(
        &self,
        input: MutateDocumentAttachmentsInput,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<MutateDocumentAttachmentsInput, MutateDocumentAttachmentsError> {
        let expected_version = VersionId::new(input.expected_current_version())
            .map_err(|_| MutateDocumentAttachmentsError::InvalidInput)?;
        let expected = self
            .versions
            .get_committed_version_record(workspace_id, document_id, &expected_version)
            .map_err(|_| MutateDocumentAttachmentsError::StorageUnavailable)?;
        let Some(expected) = expected else {
            return Ok(input);
        };
        if !expected.snapshot().attachment_state().is_legacy_unknown()
            || input.legacy_attachment_baseline().is_some()
        {
            return Ok(input);
        }
        let page = self
            .legacy_associations
            .list_assets(workspace_id, document_id, 500)
            .map_err(map_legacy_association_error)?;
        if page.len() == MAX_DOCUMENT_ATTACHMENTS {
            return Err(MutateDocumentAttachmentsError::LegacyBaselineRequired);
        }
        let baseline = page
            .into_iter()
            .map(|association| {
                AssetReference::new(association.asset_id().clone(), association.label())
                    .map_err(|_| MutateDocumentAttachmentsError::CorruptedData)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(input.with_legacy_attachment_baseline(baseline))
    }

    /// Storage-only recovery; production uses the leased handoff entry. Discovery is advisory;
    /// each operation is reloaded under Root→Doc, and uncertain scopes defer without writes.
    pub fn recover_committed(
        &mut self,
        limit: usize,
    ) -> Result<
        LocalAttachmentMutationProjectionRecoveryOutput,
        LocalAttachmentMutationProjectionRecoveryError,
    > {
        self.recover_committed_with_handoff(limit, |_, _| Ok(()))
    }

    /// Handoff runs before either lease drops and must borrow, not reacquire, this authority.
    /// Failed handoff withholds success; a later same-operation replay repairs projections
    /// without appending history. Deferred/unknown candidates do not certify empty references.
    pub fn recover_committed_with_handoff(
        &mut self,
        limit: usize,
        mut handoff: impl FnMut(
            &RecoveredAttachmentMutationProjection,
            &WorkspaceAssetMutationGuard<'_>,
        ) -> Result<(), LocalAttachmentMutationProjectionRecoveryError>,
    ) -> Result<
        LocalAttachmentMutationProjectionRecoveryOutput,
        LocalAttachmentMutationProjectionRecoveryError,
    > {
        if self.app_data_root.as_os_str().is_empty() {
            return Err(LocalAttachmentMutationProjectionRecoveryError::InvalidPolicy);
        }
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let mut recovered = Vec::new();
        let mut skipped_stale_count = 0;
        let mut deferred_count = 0;
        let mut after = None;
        loop {
            let candidates = self
                .journal
                .list_committed_attachment_mutation_candidates_after(limit, after.as_ref())
                .map_err(map_recovery_scan_error)?;
            if candidates.is_empty() {
                break;
            }
            after = candidates.last().map(|candidate| candidate.operation_id().clone());
            for candidate in candidates {
                // Only an authoritative stale result permits discovery to advance without
                // consuming the bounded actionable/deferred output budget.
                if recovered.len() + deferred_count >= limit {
                    break;
                }
                let lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                    candidate.workspace_id(),
                    WorkspaceAssetMutationScope::Targets(&[]),
                    &claims,
                    &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
                ) {
                    Ok(lease) => lease,
                    Err(_) => {
                        deferred_count += 1;
                        continue;
                    }
                };
                let Ok(Some(_guard)) = self
                    .mutation_lock
                    .try_acquire(candidate.workspace_id(), candidate.document_id())
                else {
                    deferred_count += 1;
                    continue;
                };
                let Ok(Some(live)) = self.journal.load_operation(candidate.operation_id()) else {
                    deferred_count += 1;
                    continue;
                };
                if live.state() != DocumentOperationJournalState::Committed
                    || live.identity().workspace_id() != candidate.workspace_id()
                    || live.identity().document_id() != candidate.document_id()
                    || !matches!(
                        live.identity().kind(),
                        DocumentMutationKind::AttachAsset
                            | DocumentMutationKind::LinkAsset
                            | DocumentMutationKind::UnlinkAsset
                    )
                    || live
                        .result()
                        .is_none_or(|result| result.version_id() != candidate.version_id())
                {
                    deferred_count += 1;
                    continue;
                }
                let current = self
                    .pointer
                    .load_current_version(candidate.workspace_id(), candidate.document_id())
                    .map_err(|_| LocalAttachmentMutationProjectionRecoveryError::StorageUnavailable)?;
                if current.as_ref() != Some(candidate.version_id()) {
                    skipped_stale_count += 1;
                    continue;
                }
                let record = self
                    .versions
                    .get_committed_version_record(
                        candidate.workspace_id(),
                        candidate.document_id(),
                        candidate.version_id(),
                    )
                    .map_err(|_| LocalAttachmentMutationProjectionRecoveryError::StorageUnavailable)?
                    .ok_or(LocalAttachmentMutationProjectionRecoveryError::CorruptedData)?;
                let Some(target_refs) = record.snapshot().attachment_state().references() else {
                    deferred_count += 1;
                    continue;
                };
                let DocumentExpectedCurrentVersion::MustMatch(previous_id) =
                    live.identity().expected_current()
                else {
                    deferred_count += 1;
                    continue;
                };
                let Ok(Some(previous)) = self.versions.get_committed_version_record(
                    candidate.workspace_id(),
                    candidate.document_id(),
                    previous_id,
                ) else {
                    deferred_count += 1;
                    continue;
                };
                let Some(previous_refs) = previous.snapshot().attachment_state().references() else {
                    deferred_count += 1;
                    continue;
                };
                let mut scope = target_refs
                    .iter()
                    .chain(previous_refs)
                    .map(|reference| reference.asset_id().clone())
                    .collect::<Vec<_>>();
                scope.sort_by(|left, right| left.as_str().cmp(right.as_str()));
                scope.dedup();
                if authorize_document_asset_scope(
                    &self.app_data_root,
                    candidate.workspace_id(),
                    candidate.document_id(),
                    &lease,
                    &scope,
                )
                .is_err()
                    || !matches!(
                        RestoreTargetAssetPreflightUsecase::new().execute(
                            RestoreTargetAssetPreflightInput::new(
                                candidate.workspace_id().as_str(),
                                record.snapshot().attachment_state().clone()
                            ),
                            &LocalAssetAvailabilityResolver::new(self.app_data_root.clone()),
                        ),
                        Ok(RestoreTargetAssetPreflightOutcome::Available)
                    )
                {
                    deferred_count += 1;
                    continue;
                }
                let Ok(Some(current_document)) = self
                    .current_documents
                    .get_current_by_id(candidate.workspace_id(), candidate.document_id())
                else {
                    deferred_count += 1;
                    continue;
                };
                let path = current_document.path().clone();
                ProjectCurrentDocumentAttachmentsUsecase::new()
                    .execute(
                        ProjectCurrentDocumentAttachmentsInput::new(
                            candidate.workspace_id().as_str(),
                            candidate.document_id().as_str(),
                            record.clone(),
                        ),
                        &mut self.attachment_projection,
                    )
                    .map_err(|_| LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired)?;
                ProjectCurrentDocumentRevisionUsecase::new()
                    .execute(
                        ProjectCurrentDocumentRevisionInput::new(
                            candidate.workspace_id().as_str(),
                            path.as_str(),
                            record.clone(),
                        ),
                        &mut self.projection,
                    )
                    .map_err(|_| LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired)?;
                if self
                    .pointer
                    .load_current_version(candidate.workspace_id(), candidate.document_id())
                    .ok()
                    .flatten()
                    .as_ref()
                    != Some(candidate.version_id())
                    || verify_ready_document_assets(
                        &self.app_data_root,
                        candidate.workspace_id(),
                        candidate.document_id(),
                        &record,
                    )
                    .is_err()
                {
                    return Err(LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired);
                }
                let verified = self
                    .current_documents
                    .get_current_by_id(candidate.workspace_id(), candidate.document_id())
                    .map_err(|_| LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired)?
                    .ok_or(LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired)?;
                if verified.body() != record.snapshot().body()
                    || verified.path() != &path
                    || verified.metadata().title()
                        != &DocumentTitle::from_markdown_body(record.snapshot().body())
                {
                    return Err(LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired);
                }
                let receipt = RecoveredAttachmentMutationProjection {
                    workspace_id: candidate.workspace_id().clone(),
                    document_id: candidate.document_id().clone(),
                    version_id: candidate.version_id().clone(),
                    change_kind: candidate.change_kind(),
                };
                handoff(&receipt, &lease)?;
                recovered.push(receipt);
            }
            if recovered.len() + deferred_count >= limit {
                break;
            }
        }
        Ok(LocalAttachmentMutationProjectionRecoveryOutput {
            recovered,
            skipped_stale_count,
            deferred_count,
        })
    }
}

const fn map_recovery_scan_error(
    error: LocalRestoreCandidateScanError,
) -> LocalAttachmentMutationProjectionRecoveryError {
    match error {
        LocalRestoreCandidateScanError::InvalidLimit => {
            LocalAttachmentMutationProjectionRecoveryError::InvalidPolicy
        }
        LocalRestoreCandidateScanError::StorageUnavailable => {
            LocalAttachmentMutationProjectionRecoveryError::StorageUnavailable
        }
        LocalRestoreCandidateScanError::CorruptedJournal => {
            LocalAttachmentMutationProjectionRecoveryError::CorruptedData
        }
    }
}

const fn map_legacy_association_error(
    error: AssetAssociationCatalogError,
) -> MutateDocumentAttachmentsError {
    match error {
        AssetAssociationCatalogError::StorageUnavailable => {
            MutateDocumentAttachmentsError::StorageUnavailable
        }
        AssetAssociationCatalogError::Conflict
        | AssetAssociationCatalogError::InvalidLimit
        | AssetAssociationCatalogError::CorruptedRecord
        | AssetAssociationCatalogError::UnsupportedSchema => {
            MutateDocumentAttachmentsError::CorruptedData
        }
    }
}
